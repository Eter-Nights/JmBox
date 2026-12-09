//! 本地数据：SQLite（WAL）承载书架 / 历史 / 章节进度 / 搜索历史。

use std::path::Path;

use tokio_rusqlite::Connection;
use tokio_rusqlite::rusqlite::{self, OptionalExtension, params};

use crate::api::AlbumBrief;
use crate::error::AppError;

/// 搜索历史保留上限。
const MAX_SEARCH_HISTORY: usize = 20;

pub struct Store {
    conn: Connection,
}

#[derive(Clone, Copy)]
pub enum Shelf {
    Bookshelf,
    History,
}

impl Shelf {
    fn kind(self) -> &'static str {
        match self {
            Self::Bookshelf => "bookshelf",
            Self::History => "history",
        }
    }
}

impl Store {
    /// 打开数据库并建表。
    pub async fn open(path: &Path) -> Result<Self, AppError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| AppError::db(format!("创建数据目录失败：{error}")))?;
        }
        let conn = Connection::open(path)
            .await
            .map_err(|error| AppError::db(format!("打开数据库失败：{error}")))?;
        conn.call(|conn| {
            conn.execute_batch(
                "PRAGMA journal_mode = WAL;
                 PRAGMA synchronous  = NORMAL;
                 PRAGMA busy_timeout = 5000;
                 PRAGMA foreign_keys = ON;

                 CREATE TABLE IF NOT EXISTS shelf (
                   kind     TEXT    NOT NULL CHECK (kind IN ('bookshelf', 'history')),
                   album_id INTEGER NOT NULL,
                   name     TEXT    NOT NULL,
                   author   TEXT    NOT NULL,
                   position INTEGER NOT NULL,
                   PRIMARY KEY (kind, album_id)
                 );

                 CREATE INDEX IF NOT EXISTS shelf_order ON shelf (kind, position DESC);

                 CREATE TABLE IF NOT EXISTS progress (
                   album_id   INTEGER PRIMARY KEY,
                   chapter_id INTEGER NOT NULL,
                   page       INTEGER NOT NULL DEFAULT 0,
                   updated_at INTEGER NOT NULL
                 );

                 CREATE TABLE IF NOT EXISTS search_history (
                   keyword    TEXT    PRIMARY KEY,
                   created_at INTEGER NOT NULL
                 );",
            )?;
            // 旧版升级到最新版暂时保留，后续删除。
            let has_page: bool = conn.query_row(
                "SELECT COUNT(*) FROM pragma_table_info('progress') WHERE name = 'page'",
                [],
                |row| row.get::<_, i64>(0),
            )? > 0;
            if !has_page {
                conn.execute("ALTER TABLE progress ADD COLUMN page INTEGER NOT NULL DEFAULT 0", [])?;
            }
            Ok(())
        })
        .await
        .map_err(db)?;
        Ok(Self { conn })
    }

    // ---- 书架 / 历史 ----

    pub async fn shelf(&self, shelf: Shelf) -> Result<Vec<AlbumBrief>, AppError> {
        let kind = shelf.kind();
        self.call(move |conn| {
            let mut stmt =
                conn.prepare("SELECT album_id, name, author FROM shelf WHERE kind = ?1 ORDER BY position DESC")?;
            let rows = stmt.query_map([kind], |row| {
                Ok(AlbumBrief {
                    id: row.get::<_, i64>(0)? as u32,
                    name: row.get(1)?,
                    author: row.get(2)?,
                })
            })?;
            rows.collect()
        })
        .await
    }

    /// 新加入置顶；重复加入即移到顶部。
    pub async fn shelf_upsert(&self, shelf: Shelf, album: AlbumBrief) -> Result<(), AppError> {
        let kind = shelf.kind();
        self.call(move |conn| {
            conn.execute(
                "INSERT INTO shelf (kind, album_id, name, author, position)
                 VALUES (?1, ?2, ?3, ?4,
                         (SELECT COALESCE(MAX(position), 0) + 1 FROM shelf WHERE kind = ?1))
                 ON CONFLICT(kind, album_id) DO UPDATE SET
                   name     = excluded.name,
                   author   = excluded.author,
                   position = excluded.position",
                params![kind, i64::from(album.id), album.name, album.author],
            )?;
            Ok(())
        })
        .await
    }

    /// 移除历史时一并清掉章节进度。
    pub async fn shelf_remove(&self, shelf: Shelf, ids: &[u32]) -> Result<(), AppError> {
        if ids.is_empty() {
            return Ok(());
        }
        let kind = shelf.kind();
        let clear_progress = matches!(shelf, Shelf::History);
        let ids: Vec<i64> = ids.iter().map(|id| i64::from(*id)).collect();
        self.call(move |conn| {
            let tx = conn.transaction()?;
            {
                let mut stmt = tx.prepare("DELETE FROM shelf WHERE kind = ?1 AND album_id = ?2")?;
                let mut clear = tx.prepare("DELETE FROM progress WHERE album_id = ?1")?;
                for id in &ids {
                    stmt.execute(params![kind, id])?;
                    if clear_progress {
                        clear.execute(params![id])?;
                    }
                }
            }
            tx.commit()
        })
        .await
    }

    /// 只查书架。
    pub async fn contains(&self, album_id: u32) -> Result<bool, AppError> {
        self.call(move |conn| {
            conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM shelf WHERE kind = 'bookshelf' AND album_id = ?1)",
                params![i64::from(album_id)],
                |row| row.get(0),
            )
        })
        .await
    }

    // ---- 章节进度 ----

    /// 返回 `(章节 id, 页码)`。
    pub async fn progress(&self, album_id: u32) -> Result<Option<(u32, u32)>, AppError> {
        self.call(move |conn| {
            conn.query_row(
                "SELECT chapter_id, page FROM progress WHERE album_id = ?1",
                params![i64::from(album_id)],
                |row| Ok((row.get::<_, i64>(0)? as u32, row.get::<_, i64>(1)? as u32)),
            )
            .optional()
        })
        .await
    }

    pub async fn save_progress(&self, album_id: u32, chapter_id: u32, page: u32) -> Result<(), AppError> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs() as i64);
        self.call(move |conn| {
            conn.execute(
                "INSERT INTO progress (album_id, chapter_id, page, updated_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(album_id) DO UPDATE SET
                   chapter_id = excluded.chapter_id,
                   page       = excluded.page,
                   updated_at = excluded.updated_at",
                params![i64::from(album_id), i64::from(chapter_id), i64::from(page), now],
            )?;
            Ok(())
        })
        .await
    }

    // ---- 搜索历史 ----

    pub async fn search_history(&self) -> Result<Vec<String>, AppError> {
        self.call(|conn| {
            let mut stmt = conn.prepare("SELECT keyword FROM search_history ORDER BY created_at DESC")?;
            let rows = stmt.query_map([], |row| row.get(0))?;
            rows.collect()
        })
        .await
    }

    /// 空词忽略；超过上限的旧词在同一事务里删掉。
    pub async fn add_search_history(&self, keyword: &str) -> Result<(), AppError> {
        let keyword = keyword.trim().to_owned();
        if keyword.is_empty() {
            return Ok(());
        }
        self.call(move |conn| {
            let tx = conn.transaction()?;
            tx.execute(
                "INSERT INTO search_history (keyword, created_at)
                 VALUES (?1, (SELECT COALESCE(MAX(created_at), 0) + 1 FROM search_history))
                 ON CONFLICT(keyword) DO UPDATE SET created_at = excluded.created_at",
                params![keyword],
            )?;
            tx.execute(
                "DELETE FROM search_history WHERE keyword NOT IN (
                   SELECT keyword FROM search_history ORDER BY created_at DESC LIMIT ?1
                 )",
                params![MAX_SEARCH_HISTORY as i64],
            )?;
            tx.commit()
        })
        .await
    }

    pub async fn remove_search_history(&self, keyword: &str) -> Result<(), AppError> {
        let keyword = keyword.to_owned();
        self.call(move |conn| {
            conn.execute("DELETE FROM search_history WHERE keyword = ?1", params![keyword])?;
            Ok(())
        })
        .await
    }

    pub async fn clear_search_history(&self) -> Result<(), AppError> {
        self.call(|conn| {
            conn.execute("DELETE FROM search_history", [])?;
            Ok(())
        })
        .await
    }

    // ---- 内部 ----

    async fn call<T, F>(&self, f: F) -> Result<T, AppError>
    where
        T: Send + 'static,
        F: FnOnce(&mut rusqlite::Connection) -> rusqlite::Result<T> + Send + 'static,
    {
        self.conn.call(f).await.map_err(db)
    }
}

fn db(error: tokio_rusqlite::Error) -> AppError {
    AppError::db(format!("本地存储失败：{error}"))
}
