//! JM 传输层：客户端构造、当前域名、信封解包。

use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use bytes::Bytes;
use reqwest::cookie::Jar;
use reqwest::{Method, StatusCode};
use reqwest_middleware::{ClientBuilder, ClientWithMiddleware};
use reqwest_retry::{Jitter, RetryTransientMiddleware, policies::ExponentialBackoff};
use serde_json::Value;

use super::crypto;
use super::{API_LANG, DEFAULT_API_DOMAINS, DEFAULT_IMAGE_DOMAINS, DOMAIN_SERVER_SECRET, USER_AGENT};
use crate::error::AppError;

/// 请求参数：键是接口字段名，值是字符串。
pub(crate) type Params<'a> = &'a [(&'a str, String)];

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const READ_TIMEOUT: Duration = Duration::from_secs(5);
/// 非接口请求（域名服务器、发布清单）的总超时。
const PLAIN_TIMEOUT: Duration = Duration::from_secs(15);

/// 统一构造客户端；Android 上改用内置根证书。
fn builder() -> reqwest::ClientBuilder {
    let builder = reqwest::Client::builder();
    #[cfg(target_os = "android")]
    let builder = builder.tls_backend_preconfigured(tls_config());
    builder
}

/// Android 默认校验器需要 JVM 初始化，改用内置根证书，否则首个 HTTPS 请求会 abort。
#[cfg(target_os = "android")]
fn tls_config() -> rustls::ClientConfig {
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    let mut config =
        rustls::ClientConfig::builder_with_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
            .with_safe_default_protocol_versions()
            .expect("配置 TLS 协议版本失败")
            .with_root_certificates(roots)
            .with_no_client_auth();
    // 未启用 http2，只协商 HTTP/1.1。
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    config
}

pub(crate) struct JmClient {
    /// 带 Cookie Jar（登录态）。
    api: ClientWithMiddleware,
    /// 不带 Cookie。
    image: ClientWithMiddleware,
    /// 域名服务器与发布清单（不带 Cookie、不重试）。
    plain: reqwest::Client,
    api_domain: RwLock<String>,
    image_domain: RwLock<String>,
}

impl JmClient {
    pub fn new() -> anyhow::Result<Self> {
        let base = || {
            builder()
                .user_agent(USER_AGENT)
                .connect_timeout(CONNECT_TIMEOUT)
                .read_timeout(READ_TIMEOUT)
        };
        // base(1) 让退避成常数，总时长 5s 封顶。
        let api = ClientBuilder::new(base().cookie_provider(Arc::new(Jar::default())).build()?)
            .with(RetryTransientMiddleware::new_with_policy(
                ExponentialBackoff::builder()
                    .base(1)
                    .jitter(Jitter::Bounded)
                    .build_with_total_retry_duration(Duration::from_secs(5)),
            ))
            .build();
        // 图片最多重试 2 次。
        let image = ClientBuilder::new(base().build()?)
            .with(RetryTransientMiddleware::new_with_policy(
                ExponentialBackoff::builder().build_with_max_retries(2),
            ))
            .build();
        Ok(Self {
            api,
            image,
            plain: base().timeout(PLAIN_TIMEOUT).build()?,
            api_domain: RwLock::new(DEFAULT_API_DOMAINS[0].to_string()),
            image_domain: RwLock::new(DEFAULT_IMAGE_DOMAINS[0].to_string()),
        })
    }

    pub fn set_api_domain(&self, host: &str) {
        *self.api_domain.write().unwrap_or_else(PoisonError::into_inner) = host.to_string();
    }

    pub fn set_image_domain(&self, host: &str) {
        *self.image_domain.write().unwrap_or_else(PoisonError::into_inner) = host.to_string();
    }

    // ---- 请求入口 ----

    /// GET，返回信封 `data` 解密后的 JSON。
    pub async fn get(&self, path: &str, params: Params<'_>) -> Result<Value, AppError> {
        self.send(Method::GET, path, params).await
    }

    /// POST（urlencoded），返回信封 `data` 解密后的 JSON。
    pub async fn post(&self, path: &str, params: Params<'_>) -> Result<Value, AppError> {
        self.send(Method::POST, path, params).await
    }

    /// scramble 接口专用：返回 HTML，用 content 专用密钥。
    pub async fn scramble(&self, path: &str, params: Params<'_>) -> Result<String, AppError> {
        let time = crypto::now_secs();
        let url = self.url(&self.api_domain, path);
        let response = self
            .api
            .get(&url)
            .query(params)
            .header("Tokenparam", crypto::tokenparam(time))
            .header("Token", crypto::token(time, true))
            .send()
            .await
            .map_err(|error| AppError::network(format!("发送请求失败：GET {path}：{error}")))?;
        read_text(response, path).await
    }

    /// 图片字节；CDN 可能回 200 + 0 字节，带时间戳重试一次。
    pub async fn image(&self, path: &str, params: Params<'_>) -> Result<Bytes, AppError> {
        let url = self.url(&self.image_domain, path);
        let mut bytes = Bytes::new();
        for attempt in 0..2 {
            let request = if attempt == 0 {
                self.image.get(&url).query(params)
            } else {
                self.image.get(&url).query(&[("ts", crypto::now_secs().to_string())])
            };
            let response = request
                .send()
                .await
                .map_err(|error| AppError::network(format!("图片请求失败：{path}：{error}")))?;
            let response = response
                .error_for_status()
                .map_err(|error| AppError::network(format!("图片请求失败：{path}：{error}")))?;
            bytes = response
                .bytes()
                .await
                .map_err(|error| AppError::network(format!("读取图片数据失败：{path}：{error}")))?;
            if !bytes.is_empty() {
                break;
            }
            tracing::debug!(%path, "图片响应为空，带时间戳重试");
        }
        if bytes.is_empty() {
            return Err(AppError::image(format!("图片数据为空：{path}")));
        }
        Ok(bytes)
    }

    /// 域名服务器：拉取并解密，返回明文。
    pub async fn host_text(&self, url: &str) -> Result<String, AppError> {
        let text = self
            .plain
            .get(url)
            .send()
            .await
            .map_err(|error| AppError::network(format!("请求域名服务器失败：{error}")))?
            .error_for_status()
            .map_err(|error| AppError::network(format!("域名服务器返回错误状态：{error}")))?
            .text()
            .await
            .map_err(|error| AppError::network(format!("读取域名服务器响应失败：{error}")))?;
        let trimmed = text.trim_start_matches(|c: char| !c.is_ascii()).trim();
        let key = crypto::md5_hex(DOMAIN_SERVER_SECRET);
        crypto::decrypt_with_key(key.as_bytes(), trimmed)
    }

    /// 拉取发布清单原文。
    pub async fn manifest_text(&self, url: &str, current: &str) -> Result<String, AppError> {
        let response = self
            .plain
            .get(url)
            .header("User-Agent", format!("JmBox/{current}"))
            .send()
            .await
            .map_err(|error| AppError::network(format!("请求发布清单失败：{error}")))?;
        let status = response.status();
        if !status.is_success() {
            return Err(AppError::network(format!(
                "发布清单不可用（HTTP {}）",
                status.as_u16()
            )));
        }
        response
            .text()
            .await
            .map_err(|error| AppError::network(format!("读取发布清单失败：{error}")))
    }

    // ---- 内部 ----

    fn url(&self, domain: &RwLock<String>, path: &str) -> String {
        // 读域名必须在 await 前完成（guard 不是 Send）。
        format!("{}{path}", *domain.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// 发请求、解信封、解密，返回 `data` 的 JSON。
    async fn send(&self, method: Method, path: &str, params: Params<'_>) -> Result<Value, AppError> {
        let time = crypto::now_secs();
        let url = self.url(&self.api_domain, path);
        let request = self
            .api
            .request(method.clone(), &url)
            .header("Tokenparam", crypto::tokenparam(time))
            .header("Token", crypto::token(time, false));
        // urlencoded：中间件要 clone 请求，流式 body 无法复制。
        let request = if method == Method::POST {
            request.form(params)
        } else {
            request.query(&with_lang(params))
        };
        let response = request
            .send()
            .await
            .map_err(|error| AppError::network(format!("发送请求失败：{method} {path}：{error}")))?;
        let text = read_text(response, path).await?;

        let json: Value =
            serde_json::from_str(&text).map_err(|error| AppError::decode(format!("响应不是有效的 JSON：{error}")))?;
        let code = json.get("code").and_then(Value::as_u64).unwrap_or(0);
        if code != 200 {
            let message = json
                .get("errorMsg")
                .and_then(Value::as_str)
                .filter(|message| !message.is_empty())
                .unwrap_or("(服务器未返回错误信息)");
            tracing::debug!(code, message, "JM 业务错误");
            return Err(match code {
                401 => AppError::unauthorized(),
                _ => AppError::api(format!("请求失败：{message}")),
            });
        }
        let data = json
            .get("data")
            .and_then(Value::as_str)
            .ok_or_else(|| AppError::decode("接口返回数据为空"))?;
        let plain = crypto::decrypt(time, data)?;
        // `data` 解密后可能不是 JSON，原样透出。
        Ok(serde_json::from_str(&plain).unwrap_or(Value::String(plain)))
    }
}

/// GET 请求补上 `lang`，调用方显式传入时不覆盖。
fn with_lang<'a>(params: Params<'a>) -> Vec<(&'a str, String)> {
    if params.iter().any(|(key, _)| *key == "lang") {
        params.to_vec()
    } else {
        params
            .iter()
            .cloned()
            .chain(std::iter::once(("lang", API_LANG.to_string())))
            .collect()
    }
}

/// 解出响应明文；非 2xx 转错误，优先取 `errorMsg`。
async fn read_text(response: reqwest::Response, path: &str) -> Result<String, AppError> {
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|error| AppError::network(format!("读取响应体失败：{path}：{error}")))?;
    if status.is_success() {
        return Ok(text);
    }
    if status == StatusCode::UNAUTHORIZED {
        return Err(AppError::unauthorized());
    }
    let message = serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|json| json.get("errorMsg")?.as_str().map(str::to_string))
        .filter(|message| !message.is_empty())
        .unwrap_or_else(|| match text.trim() {
            "" => "(服务器未返回错误信息)".to_string(),
            other => other.to_string(),
        });
    Err(AppError::network(format!(
        "请求失败，状态码：{} {message}",
        status.as_u16()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned(params: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
        params.iter().map(|(key, value)| (*key, (*value).to_string())).collect()
    }

    #[test]
    fn appends_default_lang() {
        let input = [("id", "1".to_string())];
        let params = with_lang(&input);

        assert_eq!(params, owned(&[("id", "1"), ("lang", "CN")]));
    }

    #[test]
    fn keeps_explicit_lang() {
        let input = [("lang", "TW".to_string())];
        let params = with_lang(&input);

        assert_eq!(params, owned(&[("lang", "TW")]));
    }

    #[test]
    fn lang_is_urlencoded_as_query_param() {
        let input = [("id", "1".to_string())];
        let request = reqwest::Client::new()
            .get("https://example.com/album")
            .query(&with_lang(&input))
            .build()
            .expect("请求应能构建");

        assert_eq!(request.url().query(), Some("id=1&lang=CN"));
    }
}
