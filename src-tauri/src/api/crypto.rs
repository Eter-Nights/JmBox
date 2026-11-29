//! JM 协议原语：Token 头、AES-256-ECB 解密、分块数与分块还原。

use std::time::{SystemTime, UNIX_EPOCH};

use aes::cipher::{BlockModeDecrypt, KeyInit, block_padding::Pkcs7};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::{APP_VERSION, DATA_SECRET, TOKEN_SECRET, TOKEN_SECRET_CONTENT};
use crate::error::AppError;

type Aes256EcbDec = ecb::Decryptor<aes::Aes256>;

/// 当前 Unix 时间戳（秒）；Token 与解密必须共用同一次取值。
pub fn now_secs() -> u32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| u32::try_from(elapsed.as_secs()).unwrap_or(u32::MAX))
}

/// `Tokenparam` 头：`{time},{appVersion}`。
pub fn tokenparam(time: u32) -> String {
    format!("{time},{APP_VERSION}")
}

/// `Token` 头；`scramble` 为真时用 content 专用密钥。
pub fn token(time: u32, scramble: bool) -> String {
    let secret = if scramble { TOKEN_SECRET_CONTENT } else { TOKEN_SECRET };
    md5_hex(&format!("{time}{secret}"))
}

/// 解密信封的 `data`；密钥是 `md5("{time}{DATA_SECRET}")` 的 32 字节 ASCII。
pub fn decrypt(time: u32, data: &str) -> Result<String, AppError> {
    let key = md5_hex(&format!("{time}{DATA_SECRET}"));
    decrypt_with_key(key.as_bytes(), data)
}

/// 用固定密钥解密。
pub fn decrypt_with_key(key: &[u8], data: &str) -> Result<String, AppError> {
    let cipher_text = STANDARD
        .decode(data.trim())
        .map_err(|_| AppError::decode("响应不是有效的 Base64"))?;
    if cipher_text.is_empty() || !cipher_text.len().is_multiple_of(16) {
        return Err(AppError::decode("密文长度不是 16 的整数倍"));
    }
    let plain = Aes256EcbDec::new_from_slice(key)
        .map_err(|_| AppError::decode("AES 密钥长度不是 32 字节"))?
        .decrypt_padded_vec::<Pkcs7>(&cipher_text)
        .map_err(|_| AppError::decode("PKCS7 去填充失败"))?;
    String::from_utf8(plain).map_err(|_| AppError::decode("响应解密后不是 UTF-8"))
}

/// 章节图片的分块数：未打乱为 0，打乱为 2~18 的偶数。
pub fn block_num(scramble_id: u32, id: u32, filename: &str) -> u32 {
    let name = match filename.rfind('.') {
        Some(dot) if dot > 0 => &filename[..dot],
        _ => filename,
    };

    if id < scramble_id {
        return 0;
    }
    if id < 268_850 {
        return 10;
    }
    // 取 md5 尾字符对 10（旧编号）或 8（新编号）取模，再映射成 2~18 的偶数。
    let modulus = if id < 421_926 { 10 } else { 8 };
    let digest = md5_hex(&format!("{id}{name}"));
    let last = digest.as_bytes().last().copied().unwrap_or(0);
    (u32::from(last) % modulus) * 2 + 2
}

/// `md5` 的 32 位小写 hex。
pub(crate) fn md5_hex(text: &str) -> String {
    format!("{:x}", md5::compute(text.as_bytes()))
}

// ---- 分块还原 ----

/// 分块还原：按行切段后上下颠倒拼接。
pub(crate) fn restore_blocks(raw: &[u8], block_num: u32) -> Result<Vec<u8>, AppError> {
    let format = image::guess_format(raw).map_err(|_| AppError::image("无法识别的图片格式"))?;
    let decoding = image::load_from_memory_with_format(raw, format)
        .map_err(|error| AppError::image(format!("图片解码失败：{error}")))?;
    let (width, height) = (decoding.width(), decoding.height());
    if block_num <= 1 || height < block_num {
        return Ok(raw.to_vec());
    }

    let source = decoding.to_rgb8();
    let mut output = image::RgbImage::new(width, height);
    let base = height / block_num;
    let remainder = height % block_num;
    let row_bytes = width as usize * 3;

    for index in 0..block_num {
        let (source_y, block_height, target_y) = if index == 0 {
            (height - base - remainder, base + remainder, 0)
        } else {
            (height - base * (index + 1) - remainder, base, base * index + remainder)
        };
        for row in 0..block_height {
            let from = ((source_y + row) as usize) * row_bytes;
            let to = ((target_y + row) as usize) * row_bytes;
            output.as_mut()[to..to + row_bytes].copy_from_slice(&source.as_raw()[from..from + row_bytes]);
        }
    }

    encode(&output, format)
}

/// PNG 保持无损，其余编码成有损 WebP。
fn encode(image: &image::RgbImage, source: image::ImageFormat) -> Result<Vec<u8>, AppError> {
    const WEBP_QUALITY: f32 = 80.0;

    let mut out = Vec::new();
    match source {
        image::ImageFormat::Png => {
            use image::ImageEncoder as _;

            image::codecs::png::PngEncoder::new(&mut out)
                .write_image(
                    image.as_raw(),
                    image.width(),
                    image.height(),
                    image::ExtendedColorType::Rgb8,
                )
                .map_err(|error| AppError::image(format!("图片编码失败：{error}")))?;
        }
        _ => {
            let encoded = webp::Encoder::from_rgb(image.as_raw(), image.width(), image.height()).encode(WEBP_QUALITY);
            out.extend_from_slice(&encoded);
        }
    }
    Ok(out)
}
