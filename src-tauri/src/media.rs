//! `jmbox://img/...` 的协议入口、磁盘缓存与章节图预取。

use std::collections::HashMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use futures_util::future::join_all;
use tauri::AppHandle;
use tauri::http::{Response, StatusCode, header};
use tokio::sync::Semaphore;

use crate::error::AppError;

/// 下载 / 还原的并发上限。
pub const IMAGE_CONCURRENCY: usize = 10;

/// 预取并发上限。
pub const PREFETCH_CONCURRENCY: usize = 3;

/// 缓存上限（字节）。
pub const CACHE_MAX_BYTES: u64 = 512 * 1024 * 1024;

/// 每写这么多个文件检查一次是否超限。
const TRIM_EVERY: u64 = 32;

// ---- 协议入口 ----

/// 响应 `jmbox://img/...`：成功回图片字节，任何失败一律 404。
pub(crate) async fn respond(app: &AppHandle, path: &str) -> Response<Vec<u8>> {
    match load(app, path).await {
        Ok(bytes) => Response::builder()
            .header(header::CONTENT_TYPE, mime_of(&bytes))
            .header(header::CACHE_CONTROL, "max-age=31536000, immutable")
            .body(bytes)
            .expect("构造图片响应"),
        Err(error) => {
            tracing::debug!(%error, %path, "图片请求失败");
            Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Vec::new())
                .expect("构造失败响应")
        }
    }
}

/// 路径 → 缓存文件 → 字节；缓存键在此拼接。
async fn load(app: &AppHandle, path: &str) -> Result<Vec<u8>, AppError> {
    let state = crate::state(app);
    let segments: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let file = match segments.as_slice() {
        ["img", "cover", album_id] => {
            let album_id = album_id.parse().map_err(|_| AppError::image("album_id 不是数字"))?;
            state
                .images
                .fetch(&format!("cover:{album_id}"), state.api.cover(album_id))
                .await?
        }
        ["img", "photo", scramble_id, chapter_id, name] => {
            let scramble_id = scramble_id
                .parse()
                .map_err(|_| AppError::image("scramble_id 不是数字"))?;
            let chapter_id = chapter_id.parse().map_err(|_| AppError::image("chapter_id 不是数字"))?;
            state
                .images
                .fetch(
                    &format!("photo:{scramble_id}:{chapter_id}:{name}"),
                    state.api.photo(scramble_id, chapter_id, name),
                )
                .await?
        }
        _ => return Err(AppError::image(format!("未知的图片路径：{path}"))),
    };
    tokio::fs::read(&file)
        .await
        .map_err(|error| AppError::image(format!("读取图片失败：{}：{error}", file.display())))
}

// ---- 预取 ----

/// 预取章节图到磁盘缓存，返回落盘页数。
pub(crate) async fn prefetch_photos(app: &AppHandle, scramble_id: u32, chapter_id: u32, names: &[String]) -> u32 {
    let state = crate::state(app);
    let state = &*state;
    let downloads = names.iter().map(|name| async move {
        let _permit = state.images.prefetch_permits.acquire().await.ok()?;
        let key = format!("photo:{scramble_id}:{chapter_id}:{name}");
        state
            .images
            .fetch(&key, state.api.photo(scramble_id, chapter_id, name))
            .await
            .ok()
    });
    join_all(downloads).await.into_iter().flatten().count() as u32
}

// ---- 缓存 ----

/// 临时文件名的进程内序号。
static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// 图片磁盘缓存；文件存在即命中。
pub(crate) struct ImageCache {
    root: PathBuf,
    /// 下载到落盘的许可。
    permits: Semaphore,
    /// 预取专用许可。
    pub(crate) prefetch_permits: Semaphore,
    /// 同键在途表，保证只下载一次。
    pending: Mutex<HashMap<PathBuf, Arc<tokio::sync::Mutex<()>>>>,
    /// 已落盘文件数，用于定期裁剪。
    writes: AtomicU64,
}

impl ImageCache {
    pub(crate) fn new(root: PathBuf) -> Self {
        Self {
            root,
            permits: Semaphore::new(IMAGE_CONCURRENCY),
            prefetch_permits: Semaphore::new(PREFETCH_CONCURRENCY),
            pending: Mutex::new(HashMap::new()),
            writes: AtomicU64::new(0),
        }
    }

    /// 命中直接返回；否则同键串行后下载落盘。
    async fn fetch(
        &self,
        key: &str,
        source: impl Future<Output = Result<Bytes, AppError>>,
    ) -> Result<PathBuf, AppError> {
        let file = self.root.join(format!("{:x}", md5::compute(key.as_bytes())));
        if file.is_file() {
            return Ok(file);
        }

        let gate = {
            let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
            Arc::clone(
                pending
                    .entry(file.clone())
                    .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(()))),
            )
        };
        let result = async {
            let _gate = gate.lock().await;
            // 等锁期间可能已被其他请求写完。
            if file.is_file() {
                return Ok(file.clone());
            }

            let _permit = self
                .permits
                .acquire()
                .await
                .map_err(|_| AppError::image("图片并发许可已关闭"))?;
            write_atomic(&file, &source.await?).await?;
            Ok(file.clone())
        }
        .await;

        self.pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&file);

        if result.is_ok() && self.writes.fetch_add(1, Ordering::Relaxed).is_multiple_of(TRIM_EVERY) {
            let root = self.root.clone();
            tauri::async_runtime::spawn_blocking(move || trim(&root, CACHE_MAX_BYTES));
        }
        result
    }

    /// 缓存占用字节数。
    pub(crate) async fn size(&self) -> Result<f64, AppError> {
        let root = self.root.clone();
        tokio::task::spawn_blocking(move || {
            std::fs::read_dir(root)
                .map(|entries| {
                    entries
                        .flatten()
                        .filter_map(|entry| entry.metadata().ok())
                        .map(|meta| meta.len())
                        .sum::<u64>()
                })
                .unwrap_or(0)
        })
        .await
        .map(|bytes| bytes as f64)
        .map_err(|error| AppError::image(format!("统计缓存线程异常退出：{error}")))
    }

    /// 清空缓存目录；目录不存在也算成功。
    pub(crate) async fn clear(&self) -> Result<(), AppError> {
        let root = self.root.clone();
        tokio::task::spawn_blocking(move || match std::fs::remove_dir_all(&root) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                Err(AppError::image(format!("清理缓存失败：{error}")))
            }
            _ => Ok(()),
        })
        .await
        .map_err(|error| AppError::image(format!("清理缓存线程异常退出：{error}")))?
    }
}

/// 先写临时文件再 rename，避免读到写了一半的文件。
async fn write_atomic(file: &Path, bytes: &[u8]) -> Result<(), AppError> {
    if let Some(parent) = file.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|error| AppError::image(format!("创建缓存目录失败：{error}")))?;
    }
    let mut temp_name = file.as_os_str().to_os_string();
    temp_name.push(format!(".{}.part", TEMP_SEQ.fetch_add(1, Ordering::Relaxed)));
    let temp = PathBuf::from(temp_name);

    let result = async {
        tokio::fs::write(&temp, bytes)
            .await
            .map_err(|error| AppError::image(format!("写入缓存失败：{error}")))?;
        tokio::fs::rename(&temp, file)
            .await
            .map_err(|error| AppError::image(format!("提交缓存失败：{error}")))
    }
    .await;
    if result.is_err() {
        let _ = tokio::fs::remove_file(&temp).await;
    }
    result
}

/// 按最旧优先裁剪缓存到上限。
pub(crate) fn trim(root: &Path, max_bytes: u64) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut files: Vec<(SystemTime, u64, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            let time = meta.modified().unwrap_or(UNIX_EPOCH);
            meta.is_file().then(|| (time, meta.len(), entry.path()))
        })
        .collect();
    let mut total: u64 = files.iter().map(|(_, len, _)| len).sum();
    if total <= max_bytes {
        return;
    }

    files.sort_by_key(|(time, _, _)| *time);
    for (_, len, path) in files {
        if total <= max_bytes {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= len;
        }
    }
    tracing::debug!(total, "图片缓存超出上限，已裁剪");
}

/// 按魔数判断类型；缓存文件名不带扩展名。
fn mime_of(bytes: &[u8]) -> &'static str {
    infer::get(bytes).map_or("application/octet-stream", |kind| kind.mime_type())
}
