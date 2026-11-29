//! JM 协议服务层。

mod client;
mod crypto;
mod model;

pub use model::*;

use bytes::Bytes;
use serde_json::Value;

use crate::error::AppError;
use client::JmClient;

// ---- 协议常量 ----

/// 请求 User-Agent。
pub const USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 16; PTP-AN10 Build/HONORPTP-AN10) \
     AppleWebKit/537.36 (KHTML, like Gecko) Chrome/138.0.7204.179 Mobile Safari/537.36";

/// 客户端版本号。
pub const APP_VERSION: &str = "2.1.14";

/// 内容接口语言；服务端按此返回简繁转换后的文本。
pub const API_LANG: &str = "CN";

/// 普通接口的 Token 密钥。
pub const TOKEN_SECRET: &str = "18comicAPP";

/// scramble 接口专用 Token 密钥。
pub const TOKEN_SECRET_CONTENT: &str = "18comicAPPContent";

/// 响应数据的解密派生密钥。
pub const DATA_SECRET: &str = "185Hcomic3PAPP7R";

/// 默认 scramble id（解析失败时回退）。
pub const DEFAULT_SCRAMBLE_ID: u32 = 220980;

/// 内置 API 域名。
pub const DEFAULT_API_DOMAINS: &[&str] = &[
    "https://www.cdngwc.net",
    "https://www.cdngwc.club",
    "https://www.cdnhjk.net",
];

/// 内置图片域名。
pub const DEFAULT_IMAGE_DOMAINS: &[&str] = &[
    "https://cdn-msp.jmapiproxy1.cc",
    "https://cdn-msp.jmapiproxy2.cc",
    "https://cdn-msp2.jmapiproxy2.cc",
    "https://cdn-msp3.jmapiproxy2.cc",
];

/// 域名服务器列表。
pub const DOMAIN_SERVERS: &[&str] = &[
    "https://rup4a04-c01.tos-ap-southeast-1.bytepluses.com/newsvr-2025.txt",
    "https://rup4a04-c02.tos-cn-hongkong.bytepluses.com/newsvr-2025.txt",
    "https://rup4a04-c03.tos-cn-beijing.bytepluses.com.cn/newsvr-2025.txt",
];

/// 域名服务器响应的解密密钥（固定，不参与时间戳派生）。
pub const DOMAIN_SERVER_SECRET: &str = "diosfjckwpqpdfjkvnqQjsik";

/// 发布清单地址。
const RELEASE_MANIFEST: &str = "https://github.com/Eter-Nights/JmBox/releases/latest/download/version.json";

// ---- 接口路径 ----

const ALBUM: &str = "/album";
const CHAPTER: &str = "/chapter";
const SCRAMBLE: &str = "/chapter_view_template";
const SEARCH: &str = "/search";
const PROMOTE: &str = "/promote";
const PROMOTE_LIST: &str = "/promote_list";
const SERIALIZATION: &str = "/serialization";
const CATEGORIES: &str = "/categories";
const CATEGORIES_FILTER: &str = "/categories/filter";
const WEEK: &str = "/week";
const WEEK_FILTER: &str = "/week/filter";
const SETTING: &str = "/setting";
const LOGIN: &str = "/login";
const LOGOUT: &str = "/logout";
const FAVORITE: &str = "/favorite";
const LIKE: &str = "/like";
const FORUM: &str = "/forum";
const COMMENT: &str = "/comment";
const DAILY: &str = "/daily";
const DAILY_CHK: &str = "/daily_chk";

// ---- 图片路径 ----

const MEDIA_ALBUMS: &str = "/media/albums";
const MEDIA_PHOTOS: &str = "/media/photos";

pub struct JmService {
    client: JmClient,
}

impl JmService {
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self {
            client: JmClient::new()?,
        })
    }

    // ---- 域名 ----

    pub fn set_api_host(&self, host: &str) {
        self.client.set_api_domain(host);
    }

    pub fn set_image_host(&self, host: &str) {
        self.client.set_image_domain(host);
    }

    /// 候选 API 域名；拉取失败只返回内置列表。
    pub async fn api_hosts(&self) -> Vec<String> {
        let servers = DOMAIN_SERVERS;
        let url = servers[rand::random_range(..servers.len())];
        let fetched = match self.client.host_text(url).await {
            Ok(plain) => serde_json::from_str::<Value>(&plain)
                .ok()
                .and_then(|root| root["Server"].as_array().cloned())
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .filter(|host| !host.is_empty())
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default(),
            Err(error) => {
                tracing::debug!(%error, %url, "域名服务器刷新失败，使用内置 API 域名");
                Vec::new()
            }
        };
        merge_hosts(fetched, DEFAULT_API_DOMAINS)
    }

    /// 候选图片域名；推荐项在前，拉取失败只返回内置列表。
    pub async fn image_hosts(&self) -> Vec<String> {
        let recommended = match self.client.get(SETTING, &[("t", crypto::now_secs().to_string())]).await {
            Ok(json) => first_text(&json, &["img_host", "imgHost"]),
            Err(error) => {
                tracing::debug!(%error, "拉取 /setting 推荐图片域名失败");
                None
            }
        };
        merge_hosts(recommended.into_iter().collect(), DEFAULT_IMAGE_DOMAINS)
    }

    // ---- 账号 ----

    pub async fn login(&self, username: &str, password: &str) -> Result<UserInfo, AppError> {
        let json = self
            .client
            .post(
                LOGIN,
                &[("username", username.to_string()), ("password", password.to_string())],
            )
            .await?;
        Ok(UserInfo::parse(&json))
    }

    pub async fn logout(&self) -> Result<(), AppError> {
        self.client.post(LOGOUT, &[]).await.map(|_| ())
    }

    // ---- 专辑 / 章节 ----

    pub async fn album(&self, id: u32) -> Result<AlbumDetail, AppError> {
        let json = self.client.get(ALBUM, &[("id", id.to_string())]).await?;
        Ok(AlbumDetail::parse(&json))
    }

    /// 章节详情；顺带从章节页 HTML 里取 `scramble_id`，失败回退默认值。
    pub async fn chapter(&self, id: u32) -> Result<Chapter, AppError> {
        let query = [("id", id.to_string())];
        let scramble_query = [
            ("id", id.to_string()),
            ("v", crypto::now_secs().to_string()),
            ("mode", "vertical".to_string()),
            ("page", "0".to_string()),
            ("app_img_shunt", "1".to_string()),
            ("express", "off".to_string()),
        ];
        let (chapter, scramble) = tokio::join!(
            self.client.get(CHAPTER, &query),
            self.client.scramble(SCRAMBLE, &scramble_query),
        );

        let scramble_id = match scramble {
            Ok(html) => parse_scramble_id(&html).unwrap_or_else(|| {
                tracing::debug!("章节页未找到 scramble_id，回退默认值");
                DEFAULT_SCRAMBLE_ID
            }),
            Err(error) => {
                tracing::debug!(%error, "拉取 scramble_id 失败，回退默认值");
                DEFAULT_SCRAMBLE_ID
            }
        };

        Ok(Chapter::parse(&chapter?, scramble_id))
    }

    // ---- 搜索 / 推荐 / 连载 / 分类 / 每周 ----

    /// 命中禁漫号时列表为空，用专辑详情补一条。
    pub async fn search(&self, keyword: &str, page: u32, sort: SearchSort) -> Result<SearchInfo, AppError> {
        let json = self
            .client
            .get(
                SEARCH,
                &[
                    ("search_query", keyword.to_string()),
                    ("page", page.to_string()),
                    ("o", sort.code().to_string()),
                ],
            )
            .await?;
        let mut info = SearchInfo::parse(&json);
        if let Some(album_id) = info.redirect_aid {
            let detail = self.album(album_id).await?;
            info.content = vec![AlbumBrief {
                id: detail.id,
                name: detail.name,
                author: detail.author.join(" "),
            }];
        }
        Ok(info)
    }

    pub async fn promote(&self) -> Result<Vec<PromoteSection>, AppError> {
        let json = self
            .client
            .get(PROMOTE, &[("_", crypto::now_secs().to_string())])
            .await?;
        Ok(as_list(&json, PromoteSection::parse))
    }

    /// 接口页从 0 起，前端从 1 起。
    pub async fn promote_list(&self, id: u32, page: u32) -> Result<Paged<AlbumBrief>, AppError> {
        let json = self
            .client
            .get(
                PROMOTE_LIST,
                &[("id", id.to_string()), ("page", page.saturating_sub(1).to_string())],
            )
            .await?;
        Ok(Paged::parse(&json, AlbumBrief::parse))
    }

    /// 只有 `{list}`，没有总数。
    pub async fn serialization(&self, date: &str, kind: &str, page: u32) -> Result<Vec<AlbumBrief>, AppError> {
        let json = self
            .client
            .get(
                SERIALIZATION,
                &[
                    ("date", date.to_string()),
                    ("type", kind.to_string()),
                    ("page", page.to_string()),
                ],
            )
            .await?;
        Ok(as_list(&json["list"], AlbumBrief::parse))
    }

    pub async fn categories(&self) -> Result<CategoryInfo, AppError> {
        let json = self.client.get(CATEGORIES, &[]).await?;
        Ok(CategoryInfo::parse(&json))
    }

    /// 「禁漫汉化组」走繁体搜索，其余原样传。
    pub async fn categories_filter(
        &self,
        category: &str,
        page: u32,
        sort: CategorySort,
    ) -> Result<SearchInfo, AppError> {
        let category = if category == "禁漫汉化组" {
            "禁漫漢化組"
        } else {
            category
        };
        let json = self
            .client
            .get(
                CATEGORIES_FILTER,
                &[
                    ("c", category.to_string()),
                    ("o", sort.code().to_string()),
                    ("page", page.to_string()),
                ],
            )
            .await?;
        Ok(SearchInfo::parse(&json))
    }

    pub async fn week(&self) -> Result<WeekInfo, AppError> {
        let json = self.client.get(WEEK, &[]).await?;
        Ok(WeekInfo::parse(&json))
    }

    pub async fn week_filter(&self, category_id: u32, type_id: &str) -> Result<Vec<AlbumBrief>, AppError> {
        let json = self
            .client
            .get(
                WEEK_FILTER,
                &[("id", category_id.to_string()), ("type", type_id.to_string())],
            )
            .await?;
        Ok(as_list(&json["list"], AlbumBrief::parse))
    }

    // ---- 用户 / 收藏 / 点赞 / 评论 / 签到 ----

    pub async fn favorite(&self, folder_id: u32, page: u32, sort: FavoriteSort) -> Result<Paged<AlbumBrief>, AppError> {
        let json = self
            .client
            .get(
                FAVORITE,
                &[
                    ("folder_id", folder_id.to_string()),
                    ("page", page.to_string()),
                    ("o", sort.code().to_string()),
                ],
            )
            .await?;
        Ok(Paged::parse(&json, AlbumBrief::parse))
    }

    /// 收藏 / 取消收藏同一接口，动作看响应 `type`。
    pub async fn toggle_favorite(&self, album_id: u32) -> Result<FavoriteToggleResp, AppError> {
        let json = self.client.post(FAVORITE, &[("aid", album_id.to_string())]).await?;
        Ok(FavoriteToggleResp::parse(&json))
    }

    pub async fn like(&self, album_id: u32) -> Result<LikeInfo, AppError> {
        let json = self.client.post(LIKE, &[("id", album_id.to_string())]).await?;
        Ok(LikeInfo::parse(&json))
    }

    pub async fn comments(&self, album_id: u32, page: u32) -> Result<Paged<CommentInfo>, AppError> {
        let json = self
            .client
            .get(
                FORUM,
                &[
                    ("mode", "manhua".to_string()),
                    ("aid", album_id.to_string()),
                    ("page", page.to_string()),
                ],
            )
            .await?;
        Ok(Paged::parse(&json, CommentInfo::parse))
    }

    /// 带 `comment_id` 即回复该评论。
    pub async fn post_comment(
        &self,
        album_id: u32,
        content: &str,
        comment_id: Option<u32>,
    ) -> Result<CommentPost, AppError> {
        let mut form = vec![("aid", album_id.to_string()), ("comment", content.to_string())];
        if let Some(comment_id) = comment_id {
            form.push(("comment_id", comment_id.to_string()));
        }
        let json = self.client.post(COMMENT, &form).await?;
        Ok(CommentPost::parse(&json))
    }

    /// `user_id` 就是登录返回的 uid。
    pub async fn daily(&self, user_id: &str) -> Result<DailyInfo, AppError> {
        let json = self.client.get(DAILY, &[("user_id", user_id.to_string())]).await?;
        Ok(DailyInfo::parse(&json))
    }

    /// `daily_id` 取自 [`JmService::daily`]。
    pub async fn check_daily(&self, user_id: &str, daily_id: u32) -> Result<DailyChk, AppError> {
        let json = self
            .client
            .post(
                DAILY_CHK,
                &[("user_id", user_id.to_string()), ("daily_id", daily_id.to_string())],
            )
            .await?;
        Ok(DailyChk::parse(&json))
    }

    // ---- 更新 ----

    /// 检查更新；无新版返回 `None`。
    pub async fn check_update(&self, current: &str) -> Result<Option<UpdateInfo>, AppError> {
        let text = self.client.manifest_text(RELEASE_MANIFEST, current).await?;
        let manifest: VersionManifest = serde_json::from_str(&text)
            .map_err(|error| AppError::decode(format!("发布清单解析失败：{error}")))?;
        Ok(manifest.is_newer_than(current).then(|| manifest.into_info()))
    }

    // ---- 图片 ----

    /// 封面缩略图字节。
    pub async fn cover(&self, album_id: u32) -> Result<Bytes, AppError> {
        let path = format!("{MEDIA_ALBUMS}/{album_id}_3x4.jpg");
        self.client.image(&path, &[]).await
    }

    /// 章节页图字节（已还原分块）。
    pub async fn photo(&self, scramble_id: u32, chapter_id: u32, name: &str) -> Result<Bytes, AppError> {
        let path = format!("{MEDIA_PHOTOS}/{chapter_id}/{name}");
        let raw = self.client.image(&path, &[]).await?;

        let block_num = crypto::block_num(scramble_id, chapter_id, name);
        // GIF 不打乱分块。
        if block_num <= 1 || raw.starts_with(b"GIF8") {
            return Ok(raw);
        }
        // CPU 密集，扔阻塞线程池。
        let restored = tokio::task::spawn_blocking(move || crypto::restore_blocks(&raw, block_num))
            .await
            .map_err(|error| AppError::image(format!("图片还原线程异常退出：{error}")))??;
        Ok(Bytes::from(restored))
    }
}

/// 从章节页 HTML 里取 `var scramble_id = N;`。
fn parse_scramble_id(html: &str) -> Option<u32> {
    html.split_once("var scramble_id = ")
        .and_then(|(_, rest)| rest.split(';').next())
        .and_then(|value| value.trim().parse().ok())
}

/// 合并候选域名；下发的是裸主机名，需补协议。
fn merge_hosts(preferred: Vec<String>, fallback: &[&str]) -> Vec<String> {
    let mut hosts: Vec<String> = Vec::new();
    for raw in preferred
        .into_iter()
        .chain(fallback.iter().map(|host| (*host).to_string()))
    {
        let text = raw.trim();
        let text = if text.contains("://") {
            text.to_string()
        } else {
            format!("https://{text}")
        };
        let Some((scheme, rest)) = text.split_once("://") else {
            continue;
        };
        if scheme != "http" && scheme != "https" {
            continue;
        }
        // 去掉路径 / query，只保留 host。
        let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
        let valid = !host.is_empty()
            && host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'));
        if !valid {
            continue;
        }

        let normalized = format!("{scheme}://{host}");
        if !hosts.contains(&normalized) {
            hosts.push(normalized);
        }
    }
    hosts
}
