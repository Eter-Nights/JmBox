//! 上游 JSON 的模型层：取值助手 + 输出模型 + 业务整形规则。

use serde::{Deserialize, Serialize};
use serde_json::Value;

// ---- 取值助手 ----

/// 数字或数字字符串 → `u32`（非法为 0，超界饱和）。
pub fn as_u32(value: &Value) -> u32 {
    let raw = match value {
        Value::Number(number) => number
            .as_u64()
            .or_else(|| number.as_f64().filter(|f| *f > 0.0).map(|f| f as u64))
            .unwrap_or(0),
        Value::String(text) => text.trim().parse::<u64>().unwrap_or(0),
        _ => 0,
    };
    u32::try_from(raw).unwrap_or(u32::MAX)
}

/// `null` → `None`，其余同 [`as_u32`]。
pub fn as_opt_u32(value: &Value) -> Option<u32> {
    (!value.is_null()).then(|| as_u32(value))
}

/// 字符串；其他类型转成字面量。
pub fn as_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(flag) => flag.to_string(),
        _ => String::new(),
    }
}

/// 布尔；`"1"` / `"true"` / 非零数字为真。
pub fn as_bool(value: &Value) -> bool {
    match value {
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_u64().is_some_and(|n| n != 0),
        Value::String(text) => matches!(text.trim(), "1" | "true"),
        _ => false,
    }
}

/// `null` → `None`，其余同 [`as_bool`]。
pub fn as_opt_bool(value: &Value) -> Option<bool> {
    (!value.is_null()).then(|| as_bool(value))
}

/// 字符串数组；非数组为空数组。
pub fn as_strings(value: &Value) -> Vec<String> {
    as_list(value, as_text)
}

/// 数组逐项转换；非数组为空数组。
pub fn as_list<T>(value: &Value, f: impl Fn(&Value) -> T) -> Vec<T> {
    match value {
        Value::Array(items) => items.iter().map(f).collect(),
        _ => Vec::new(),
    }
}

/// 嵌套数组逐层转换。
pub fn as_nested<T>(value: &Value, f: impl Fn(&Value) -> T) -> Vec<Vec<T>> {
    as_list(value, |week| as_list(week, &f))
}

/// 按顺序取第一个非空字段。
pub fn first_text(value: &Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .map(|key| as_text(&value[*key]))
        .find(|text| !text.is_empty())
}

// ---- 通用结构 ----

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AlbumBrief {
    pub id: u32,
    pub name: String,
    pub author: String,
}

impl AlbumBrief {
    pub fn parse(value: &Value) -> Self {
        Self {
            id: as_u32(&value["id"]),
            name: as_text(&value["name"]),
            author: as_text(&value["author"]),
        }
    }
}

/// 章节条目；`sort` 保留接口原值。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Series {
    pub id: u32,
    pub name: String,
    pub sort: String,
}

impl Series {
    fn parse(value: &Value) -> Self {
        Self {
            id: as_u32(&value["id"]),
            name: as_text(&value["name"]),
            sort: as_text(&value["sort"]),
        }
    }
}

/// 分页结果，前端统一从 1 起。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Paged<T> {
    pub items: Vec<T>,
    pub total: u32,
}

impl<T> Paged<T> {
    pub fn parse(value: &Value, f: impl Fn(&Value) -> T) -> Self {
        Self {
            items: as_list(&value["list"], f),
            total: as_u32(&value["total"]),
        }
    }
}

// ---- 专辑 / 章节 ----

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AlbumDetail {
    pub id: u32,
    pub name: String,
    pub author: Vec<String>,
    pub description: String,
    pub tags: Vec<String>,
    pub total_photos: u32,
    /// 原样透传。
    pub addtime: String,
    pub total_views: u32,
    pub likes: u32,
    /// 已兜底并排序。
    pub series: Vec<Series>,
    pub comment_total: u32,
    pub liked: bool,
    pub is_favorite: bool,
}

impl AlbumDetail {
    pub fn parse(value: &Value) -> Self {
        let id = as_u32(&value["id"]);
        Self {
            id,
            name: as_text(&value["name"]),
            author: as_strings(&value["author"]),
            description: as_text(&value["description"]),
            tags: as_strings(&value["tags"]),
            total_photos: as_u32(&value["total_photos"]),
            addtime: as_text(&value["addtime"]),
            total_views: as_u32(&value["total_views"]),
            likes: as_u32(&value["likes"]),
            series: series(&value["series"], id),
            comment_total: as_u32(&value["comment_total"]),
            liked: as_bool(&value["liked"]),
            is_favorite: as_bool(&value["is_favorite"]),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Chapter {
    pub id: u32,
    /// 已兜底并排序。
    pub series: Vec<Series>,
    pub images: Vec<String>,
    /// 分块还原所需，由章节页 HTML 解析后填入。
    pub scramble_id: u32,
}

impl Chapter {
    pub fn parse(value: &Value, scramble_id: u32) -> Self {
        let id = as_u32(&value["id"]);
        Self {
            id,
            series: series(&value["series"], id),
            images: as_strings(&value["images"]),
            scramble_id,
        }
    }
}

// ---- 搜索 / 推荐 / 连载 / 分类 / 每周 ----

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchInfo {
    pub search_query: String,
    pub total: u32,
    pub content: Vec<AlbumBrief>,
    /// 按 JM 号搜索时返回的专辑 id。
    pub redirect_aid: Option<u32>,
}

impl SearchInfo {
    pub fn parse(value: &Value) -> Self {
        Self {
            search_query: as_text(&value["search_query"]),
            total: as_u32(&value["total"]),
            content: as_list(&value["content"], AlbumBrief::parse),
            redirect_aid: as_opt_u32(&value["redirect_aid"]),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PromoteSection {
    pub id: u32,
    /// 已去掉箭头后的提示后缀。
    pub title: String,
    pub slug: String,
    pub section_type: String,
    pub content: Vec<AlbumBrief>,
}

impl PromoteSection {
    pub fn parse(value: &Value) -> Self {
        Self {
            id: as_u32(&value["id"]),
            title: cut_hint(&as_text(&value["title"])),
            slug: as_text(&value["slug"]),
            section_type: as_text(&value["type"]),
            content: as_list(&value["content"], AlbumBrief::parse),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CategorySub {
    pub id: u32,
    pub name: String,
    pub slug: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CategoryItem {
    pub id: u32,
    pub name: String,
    pub slug: String,
    pub total_albums: u32,
    pub sub_categories: Vec<CategorySub>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CategoryBlock {
    pub title: String,
    pub content: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CategoryInfo {
    pub categories: Vec<CategoryItem>,
    pub blocks: Vec<CategoryBlock>,
}

impl CategoryInfo {
    pub fn parse(value: &Value) -> Self {
        Self {
            categories: as_list(&value["categories"], |item| CategoryItem {
                id: as_u32(&item["id"]),
                name: as_text(&item["name"]),
                slug: as_text(&item["slug"]),
                total_albums: as_u32(&item["total_albums"]),
                sub_categories: as_list(&item["sub_categories"], |sub| CategorySub {
                    // 子分类 id 字段是 `CID`。
                    id: as_u32(&sub["CID"]),
                    name: as_text(&sub["name"]),
                    slug: as_text(&sub["slug"]),
                }),
            }),
            blocks: as_list(&value["blocks"], |block| CategoryBlock {
                title: as_text(&block["title"]),
                content: as_strings(&block["content"]),
            }),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WeekCategory {
    pub id: u32,
    pub title: String,
    pub time: String,
}

/// 每周类型；`id` 是接口里的字符串键。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WeekType {
    pub id: String,
    pub title: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WeekInfo {
    pub categories: Vec<WeekCategory>,
    pub week_types: Vec<WeekType>,
}

impl WeekInfo {
    pub fn parse(value: &Value) -> Self {
        Self {
            categories: as_list(&value["categories"], |item| WeekCategory {
                id: as_u32(&item["id"]),
                title: as_text(&item["title"]),
                time: as_text(&item["time"]),
            }),
            // 类型列表的键是 `type`。
            week_types: as_list(&value["type"], |item| WeekType {
                id: as_text(&item["id"]),
                title: as_text(&item["title"]),
            }),
        }
    }
}

// ---- 用户 / 收藏 / 点赞 / 评论 / 签到 ----

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UserInfo {
    pub uid: u32,
    pub username: String,
    pub email: String,
    pub coin: u32,
    pub album_favorites: u32,
    pub album_favorites_max: u32,
    pub level_name: String,
    pub level: u32,
    pub next_level_exp: u32,
    pub exp: u32,
}

impl UserInfo {
    pub fn parse(value: &Value) -> Self {
        Self {
            uid: as_u32(&value["uid"]),
            username: as_text(&value["username"]),
            email: as_text(&value["email"]),
            coin: as_u32(&value["coin"]),
            album_favorites: as_u32(&value["album_favorites"]),
            album_favorites_max: as_u32(&value["album_favorites_max"]),
            level_name: as_text(&value["level_name"]),
            level: as_u32(&value["level"]),
            next_level_exp: as_u32(&value["nextLevelExp"]),
            exp: as_u32(&value["exp"]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum ToggleType {
    Add,
    Remove,
}

impl ToggleType {
    /// 解析接口动作；其余 → `None`。
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "add" => Some(Self::Add),
            "remove" => Some(Self::Remove),
            _ => None,
        }
    }
}

/// 收藏 / 取消收藏的响应；`action` 为 `None` 即失败。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteToggleResp {
    pub status: String,
    pub msg: String,
    pub action: Option<ToggleType>,
}

impl FavoriteToggleResp {
    pub fn parse(value: &Value) -> Self {
        Self {
            status: as_text(&value["status"]),
            msg: as_text(&value["msg"]),
            action: ToggleType::parse(&as_text(&value["type"])),
        }
    }
}

/// 点赞响应（不可取消）。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LikeInfo {
    /// `"success"` / `"error"`。
    pub status: String,
    pub msg: String,
}

impl LikeInfo {
    pub fn parse(value: &Value) -> Self {
        Self {
            status: as_text(&value["status"]),
            msg: as_text(&value["msg"]),
        }
    }
}

/// 评论；正文已剥掉 `<div>` 包裹。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CommentInfo {
    pub cid: u32,
    pub username: String,
    pub content: String,
    pub addtime: String,
    pub replys: Vec<CommentInfo>,
}

impl CommentInfo {
    pub fn parse(value: &Value) -> Self {
        Self {
            cid: as_u32(&value["CID"]),
            username: as_text(&value["username"]),
            content: strip_div(&as_text(&value["content"])),
            addtime: as_text(&value["addtime"]),
            replys: as_list(&value["replys"], CommentInfo::parse),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CommentPost {
    pub msg: String,
    /// `"ok"` / `"fail"`。
    pub status: String,
}

impl CommentPost {
    pub fn parse(value: &Value) -> Self {
        Self {
            msg: as_text(&value["msg"]),
            status: as_text(&value["status"]),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DailyRecord {
    /// 当月第几天，形如 `"01"`。
    pub date: String,
    /// 当日是否已签到；未来日期为 `null`。
    pub signed: Option<bool>,
    pub bonus: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DailyInfo {
    /// 传给 `daily_check` 的 `daily_id`。
    pub daily_id: u32,
    pub three_days_coin: String,
    pub three_days_exp: String,
    pub seven_days_coin: String,
    pub seven_days_exp: String,
    pub event_name: String,
    pub current_progress: String,
    /// 签到记录，按周分组。
    pub record: Vec<Vec<DailyRecord>>,
}

impl DailyInfo {
    pub fn parse(value: &Value) -> Self {
        Self {
            daily_id: as_u32(&value["daily_id"]),
            three_days_coin: as_text(&value["three_days_coin"]),
            three_days_exp: as_text(&value["three_days_exp"]),
            seven_days_coin: as_text(&value["seven_days_coin"]),
            seven_days_exp: as_text(&value["seven_days_exp"]),
            event_name: as_text(&value["event_name"]),
            current_progress: as_text(&value["currentProgress"]),
            record: as_nested(&value["record"], |item| DailyRecord {
                date: as_text(&item["date"]),
                signed: as_opt_bool(&item["signed"]),
                bonus: as_bool(&item["bonus"]),
            }),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DailyChk {
    pub msg: String,
}

impl DailyChk {
    pub fn parse(value: &Value) -> Self {
        Self {
            msg: as_text(&value["msg"]),
        }
    }
}

// ---- 更新 ----

/// 最新版本信息。
#[derive(Serialize, specta::Type)]
pub struct UpdateInfo {
    pub version: String,
    pub notes: String,
    pub page: String,
}

/// Release 上的 `version.json`。
#[derive(Deserialize)]
pub struct VersionManifest {
    pub version: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub page: String,
}

impl VersionManifest {
    /// 是否比 `current` 新；只比较前三段数字。
    pub fn is_newer_than(&self, current: &str) -> bool {
        parse_version(&self.version) > parse_version(current)
    }

    /// 转成前端展示信息。
    pub fn into_info(self) -> UpdateInfo {
        UpdateInfo {
            version: self.version.clone(),
            notes: if self.notes.is_empty() {
                "暂无更新说明".to_string()
            } else {
                self.notes
            },
            page: if self.page.is_empty() {
                format!("https://github.com/Eter-Nights/JmBox/releases/tag/v{}", self.version)
            } else {
                self.page
            },
        }
    }
}

// ---- 排序枚举 ----

/// 搜索排序；[`SearchSort::code`] 是上游参数值。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum SearchSort {
    #[default]
    Latest,
    View,
    Picture,
    Like,
}

impl SearchSort {
    pub fn code(self) -> &'static str {
        match self {
            Self::Latest => "mr",
            Self::View => "mv",
            Self::Picture => "mp",
            Self::Like => "tf",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum CategorySort {
    #[default]
    Latest,
    Like,
    TotalRanking,
    MonthRanking,
}

impl CategorySort {
    pub fn code(self) -> &'static str {
        match self {
            Self::Latest => "mr",
            Self::Like => "tf",
            Self::TotalRanking => "mv",
            Self::MonthRanking => "mv_m",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum FavoriteSort {
    #[default]
    FavoriteTime,
    UpdateTime,
}

impl FavoriteSort {
    pub fn code(self) -> &'static str {
        match self {
            Self::FavoriteTime => "mr",
            Self::UpdateTime => "mp",
        }
    }
}

// ---- 整形规则 ----

/// 章节列表兜底并排序。
fn series(value: &Value, fallback_id: u32) -> Vec<Series> {
    let mut list = as_list(value, Series::parse);
    for item in &mut list {
        if item.name.is_empty() {
            item.name = format!("第{}话", item.sort);
        }
    }
    if list.is_empty() {
        list.push(Series {
            id: fallback_id,
            name: "第1话".to_string(),
            sort: "1".to_string(),
        });
    }
    list.sort_by_key(|item| item.sort.parse::<i64>().unwrap_or(0));
    list
}

/// 从首个箭头处截断。
fn cut_hint(title: &str) -> String {
    let cut = title.find(['→', '➡', '»', '›']).unwrap_or(title.len());
    title[..cut].trim().to_string()
}

/// 取前三段版本数字；非法段记 0。
fn parse_version(version: &str) -> [u64; 3] {
    let mut out = [0; 3];
    let text = version.trim().trim_start_matches(['v', 'V']);
    for (slot, part) in out.iter_mut().zip(text.split(['.', '-', '+'])) {
        *slot = part.parse().unwrap_or(0);
    }
    out
}

/// 剥掉评论正文外的单个 `<div>`。
fn strip_div(raw: &str) -> String {
    let Some(body) = raw.strip_prefix("<div").and_then(|body| body.strip_suffix("</div>")) else {
        return raw.to_string();
    };
    match body.find('>') {
        Some(gt) => body[gt + 1..].to_string(),
        None => raw.to_string(),
    }
}
