//! 命令边界唯一的错误类型。

use serde::Serialize;

/// 错误大类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ErrorKind {
    /// 连不上上游：DNS、连接、超时、非 2xx。
    Network,
    /// 上游要求登录，或登录态已失效。
    Unauthorized,
    /// 上游返回业务错误。
    Api,
    /// 响应解密或反序列化失败。
    Decode,
    /// 本地 SQLite 失败。
    Db,
    /// 图片下载、解码或还原失败。
    Image,
    /// 其余内部错误。
    Internal,
}

/// `invoke` 失败时前端拿到的对象。
#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct AppError {
    pub kind: ErrorKind,
    pub message: String,
}

impl AppError {
    fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn network(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Network, message)
    }

    pub fn unauthorized() -> Self {
        Self::new(ErrorKind::Unauthorized, "登录已失效，请重新登录")
    }

    pub fn api(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Api, message)
    }

    pub fn decode(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Decode, message)
    }

    pub fn db(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Db, message)
    }

    pub fn image(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Image, message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Internal, message)
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for AppError {}

/// `anyhow` 错误统一归为内部错误。
impl From<anyhow::Error> for AppError {
    fn from(error: anyhow::Error) -> Self {
        // `{:#}` 把 context 链拼成一行。
        Self::internal(format!("{error:#}"))
    }
}

pub type CmdResult<T> = Result<T, AppError>;
