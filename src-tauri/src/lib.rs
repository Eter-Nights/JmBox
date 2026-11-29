//! Tauri 装配层：注册命令、托管状态、把 `jmbox://` 转发给 `media`。

pub mod api;
pub mod commands;
pub mod error;
pub mod media;
pub mod store;

use std::path::PathBuf;

use anyhow::Context;
use tauri::{AppHandle, Manager};
use tauri_specta::{Builder, collect_commands};

use crate::api::JmService;
use crate::media::ImageCache;
use crate::store::Store;

/// 运行期共享状态。
pub(crate) struct AppState {
    pub api: JmService,
    pub store: Store,
    pub images: ImageCache,
}

/// 取共享状态。
pub(crate) fn state(app: &AppHandle) -> tauri::State<'_, AppState> {
    app.state::<AppState>()
}

#[cfg(debug_assertions)]
fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("jmbox_lib=debug,warn"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}

/// 应用数据目录：`jmbox.db` 与 `images/` 所在。
pub(crate) fn data_dir(app: &AppHandle) -> anyhow::Result<PathBuf> {
    app.path().app_data_dir().context("取应用数据目录失败")
}

/// 命令注册表，导出绑定与运行期共用。
pub fn bindings() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .disable_serde_phases()
        .commands(collect_commands![
            commands::domains_get_api,
            commands::domains_get_image,
            commands::domain_set_api,
            commands::domain_set_image,
            commands::album_get,
            commands::chapter_get,
            commands::photo_prefetch,
            commands::search,
            commands::promote_get,
            commands::promote_list,
            commands::serialization_get,
            commands::categories_get,
            commands::categories_filter,
            commands::week_info_get,
            commands::week_filter,
            commands::favorite_list,
            commands::favorite_toggle,
            commands::like_album,
            commands::comments_get,
            commands::comment_post,
            commands::session_login,
            commands::session_logout,
            commands::daily_get,
            commands::daily_check,
            commands::bookshelf_list,
            commands::bookshelf_add,
            commands::bookshelf_remove,
            commands::bookshelf_contains,
            commands::history_list,
            commands::history_add,
            commands::history_remove,
            commands::progress_get,
            commands::progress_save,
            commands::search_history_list,
            commands::search_history_add,
            commands::search_history_remove,
            commands::search_history_clear,
            commands::image_cache_size,
            commands::image_cache_clear,
            commands::update_check,
        ])
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(debug_assertions)]
    init_tracing();

    let builder = bindings();

    // 只在桌面 debug 导出（移动端不可写源码树）。
    #[cfg(all(debug_assertions, not(mobile)))]
    builder
        .export(
            specta_typescript::Typescript::default(),
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/bindings.ts"),
        )
        .expect("导出 TypeScript 绑定失败");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(builder.invoke_handler())
        .register_asynchronous_uri_scheme_protocol("jmbox", |context, request, responder| {
            let app = context.app_handle().clone();
            let path = request.uri().path().to_owned();
            tauri::async_runtime::spawn(async move {
                responder.respond(media::respond(&app, &path).await);
            });
        })
        .setup(|app| {
            let data_dir = data_dir(app.handle())?;
            let cache_dir = data_dir.join("images");
            std::fs::create_dir_all(&cache_dir)?;
            // 裁剪放后台，避免拖慢启动。
            let trim_dir = cache_dir.clone();
            tauri::async_runtime::spawn_blocking(move || media::trim(&trim_dir, media::CACHE_MAX_BYTES));
            let store = tauri::async_runtime::block_on(Store::open(&data_dir.join("jmbox.db")))?;
            app.manage(AppState {
                api: JmService::new()?,
                store,
                images: ImageCache::new(cache_dir),
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
