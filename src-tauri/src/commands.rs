//! 全部 `#[tauri::command]`。

use tauri::AppHandle;

use crate::api::{
    AlbumBrief, AlbumDetail, CategoryInfo, CategorySort, Chapter, CommentInfo, CommentPost, DailyChk, DailyInfo,
    FavoriteSort, FavoriteToggleResp, LikeInfo, Paged, PromoteSection, SearchInfo, SearchSort, UpdateInfo, UserInfo,
    WeekInfo,
};
use crate::error::CmdResult;
use crate::state;
use crate::store::Shelf;

// ---- 域名 ----

/// 候选 API 域名；拉取失败只返回内置列表。
#[tauri::command]
#[specta::specta]
pub async fn domains_get_api(app: AppHandle) -> Vec<String> {
    state(&app).api.api_hosts().await
}

/// 候选图片域名；推荐项在前，拉取失败只返回内置列表。
#[tauri::command]
#[specta::specta]
pub async fn domains_get_image(app: AppHandle) -> Vec<String> {
    state(&app).api.image_hosts().await
}

#[tauri::command]
#[specta::specta]
pub fn domain_set_api(app: AppHandle, host: String) {
    state(&app).api.set_api_host(&host);
}

#[tauri::command]
#[specta::specta]
pub fn domain_set_image(app: AppHandle, host: String) {
    state(&app).api.set_image_host(&host);
}

// ---- 内容 API ----

#[tauri::command]
#[specta::specta]
pub async fn album_get(app: AppHandle, id: u32) -> CmdResult<AlbumDetail> {
    state(&app).api.album(id).await
}

/// 章节详情（含分块还原所需的 `scrambleId`）。
#[tauri::command]
#[specta::specta]
pub async fn chapter_get(app: AppHandle, id: u32) -> CmdResult<Chapter> {
    state(&app).api.chapter(id).await
}

#[tauri::command]
#[specta::specta]
pub async fn search(app: AppHandle, keyword: String, page: u32, sort: SearchSort) -> CmdResult<SearchInfo> {
    state(&app).api.search(&keyword, page, sort).await
}

#[tauri::command]
#[specta::specta]
pub async fn promote_get(app: AppHandle) -> CmdResult<Vec<PromoteSection>> {
    state(&app).api.promote().await
}

#[tauri::command]
#[specta::specta]
pub async fn promote_list(app: AppHandle, id: u32, page: u32) -> CmdResult<Paged<AlbumBrief>> {
    state(&app).api.promote_list(id, page).await
}

#[tauri::command]
#[specta::specta]
pub async fn serialization_get(app: AppHandle, date: String, kind: String, page: u32) -> CmdResult<Vec<AlbumBrief>> {
    state(&app).api.serialization(&date, &kind, page).await
}

#[tauri::command]
#[specta::specta]
pub async fn categories_get(app: AppHandle) -> CmdResult<CategoryInfo> {
    state(&app).api.categories().await
}

#[tauri::command]
#[specta::specta]
pub async fn categories_filter(
    app: AppHandle,
    category: String,
    page: u32,
    sort: CategorySort,
) -> CmdResult<SearchInfo> {
    state(&app).api.categories_filter(&category, page, sort).await
}

#[tauri::command]
#[specta::specta]
pub async fn week_info_get(app: AppHandle) -> CmdResult<WeekInfo> {
    state(&app).api.week().await
}

#[tauri::command]
#[specta::specta]
pub async fn week_filter(app: AppHandle, category_id: u32, type_id: String) -> CmdResult<Vec<AlbumBrief>> {
    state(&app).api.week_filter(category_id, &type_id).await
}

#[tauri::command]
#[specta::specta]
pub async fn favorite_list(
    app: AppHandle,
    folder_id: u32,
    page: u32,
    sort: FavoriteSort,
) -> CmdResult<Paged<AlbumBrief>> {
    state(&app).api.favorite(folder_id, page, sort).await
}

#[tauri::command]
#[specta::specta]
pub async fn favorite_toggle(app: AppHandle, album_id: u32) -> CmdResult<FavoriteToggleResp> {
    state(&app).api.toggle_favorite(album_id).await
}

#[tauri::command]
#[specta::specta]
pub async fn like_album(app: AppHandle, album_id: u32) -> CmdResult<LikeInfo> {
    state(&app).api.like(album_id).await
}

#[tauri::command]
#[specta::specta]
pub async fn comments_get(app: AppHandle, album_id: u32, page: u32) -> CmdResult<Paged<CommentInfo>> {
    state(&app).api.comments(album_id, page).await
}

#[tauri::command]
#[specta::specta]
pub async fn comment_post(
    app: AppHandle,
    album_id: u32,
    content: String,
    comment_id: Option<u32>,
) -> CmdResult<CommentPost> {
    state(&app).api.post_comment(album_id, &content, comment_id).await
}

// ---- 账号（纯端点，无状态） ----

#[tauri::command]
#[specta::specta]
pub async fn session_login(app: AppHandle, username: String, password: String) -> CmdResult<UserInfo> {
    state(&app).api.login(&username, &password).await
}

#[tauri::command]
#[specta::specta]
pub async fn session_logout(app: AppHandle) -> CmdResult<()> {
    state(&app).api.logout().await
}

#[tauri::command]
#[specta::specta]
pub async fn daily_get(app: AppHandle, user_id: String) -> CmdResult<DailyInfo> {
    state(&app).api.daily(&user_id).await
}

#[tauri::command]
#[specta::specta]
pub async fn daily_check(app: AppHandle, user_id: String, daily_id: u32) -> CmdResult<DailyChk> {
    state(&app).api.check_daily(&user_id, daily_id).await
}

// ---- 本地数据 ----

#[tauri::command]
#[specta::specta]
pub async fn bookshelf_list(app: AppHandle) -> CmdResult<Vec<AlbumBrief>> {
    state(&app).store.shelf(Shelf::Bookshelf).await
}

#[tauri::command]
#[specta::specta]
pub async fn bookshelf_add(app: AppHandle, album: AlbumBrief) -> CmdResult<()> {
    state(&app).store.shelf_upsert(Shelf::Bookshelf, album).await
}

#[tauri::command]
#[specta::specta]
pub async fn bookshelf_remove(app: AppHandle, ids: Vec<u32>) -> CmdResult<()> {
    state(&app).store.shelf_remove(Shelf::Bookshelf, &ids).await
}

#[tauri::command]
#[specta::specta]
pub async fn bookshelf_contains(app: AppHandle, album_id: u32) -> CmdResult<bool> {
    state(&app).store.contains(album_id).await
}

#[tauri::command]
#[specta::specta]
pub async fn history_list(app: AppHandle) -> CmdResult<Vec<AlbumBrief>> {
    state(&app).store.shelf(Shelf::History).await
}

#[tauri::command]
#[specta::specta]
pub async fn history_add(app: AppHandle, album: AlbumBrief) -> CmdResult<()> {
    state(&app).store.shelf_upsert(Shelf::History, album).await
}

#[tauri::command]
#[specta::specta]
pub async fn history_remove(app: AppHandle, ids: Vec<u32>) -> CmdResult<()> {
    state(&app).store.shelf_remove(Shelf::History, &ids).await
}

#[tauri::command]
#[specta::specta]
pub async fn progress_get(app: AppHandle, album_id: u32) -> CmdResult<Option<(u32, u32)>> {
    state(&app).store.progress(album_id).await
}

#[tauri::command]
#[specta::specta]
pub async fn progress_save(app: AppHandle, album_id: u32, chapter_id: u32, page: u32) -> CmdResult<()> {
    state(&app).store.save_progress(album_id, chapter_id, page).await
}

#[tauri::command]
#[specta::specta]
pub async fn search_history_list(app: AppHandle) -> CmdResult<Vec<String>> {
    state(&app).store.search_history().await
}

#[tauri::command]
#[specta::specta]
pub async fn search_history_add(app: AppHandle, keyword: String) -> CmdResult<()> {
    state(&app).store.add_search_history(&keyword).await
}

#[tauri::command]
#[specta::specta]
pub async fn search_history_remove(app: AppHandle, keyword: String) -> CmdResult<()> {
    state(&app).store.remove_search_history(&keyword).await
}

#[tauri::command]
#[specta::specta]
pub async fn search_history_clear(app: AppHandle) -> CmdResult<()> {
    state(&app).store.clear_search_history().await
}

// ---- 图片 ----

/// 预取章节图到磁盘缓存，返回落盘页数。
#[tauri::command]
#[specta::specta]
pub async fn photo_prefetch(app: AppHandle, scramble_id: u32, chapter_id: u32, names: Vec<String>) -> u32 {
    crate::media::prefetch_photos(&app, scramble_id, chapter_id, &names).await
}

/// 缓存占用字节数；`f64` 是为了 specta。
#[tauri::command]
#[specta::specta]
pub async fn image_cache_size(app: AppHandle) -> CmdResult<f64> {
    state(&app).images.size().await
}

/// 清空缓存目录；目录不存在也算成功。
#[tauri::command]
#[specta::specta]
pub async fn image_cache_clear(app: AppHandle) -> CmdResult<()> {
    state(&app).images.clear().await
}

// ---- 更新 ----

/// 检查更新；无新版返回 `None`。
#[tauri::command]
#[specta::specta]
pub async fn update_check(app: AppHandle) -> CmdResult<Option<UpdateInfo>> {
    let current = app.package_info().version.to_string();
    state(&app).api.check_update(&current).await
}
