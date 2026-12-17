//! JWT 签发与解析（HS256，对齐 Go 版 internal/auth）：
//! claims 结构相同（uid / username / role / exp / iat），密钥一致时两侧 token 互相可用

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::config::AuthConfig;

/// JWT 载荷：用户身份与角色（字段名与 Go 版 Claims 一致）
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub uid: u64,
    pub username: String,
    pub role: String,
    /// 过期时间（Unix 秒）
    pub exp: u64,
    /// 签发时间（Unix 秒）
    pub iat: u64,
}

/// 签发 JWT
pub fn generate(cfg: &AuthConfig, uid: u64, username: &str, role: &str) -> Result<String, ()> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| ())?
        .as_secs();
    let claims = Claims {
        uid,
        username: username.to_string(),
        role: role.to_string(),
        iat: now,
        exp: now + (cfg.expire_hours.max(0) as u64) * 3600,
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(cfg.jwt_secret.as_bytes()),
    )
    .map_err(|_| ())
}

/// 解析并校验 JWT（无宽限期，过期即无效，与 Go 版一致）
pub fn parse(cfg: &AuthConfig, token_str: &str) -> Result<Claims, ()> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.leeway = 0;
    validation.validate_exp = true;
    decode::<Claims>(
        token_str,
        &DecodingKey::from_secret(cfg.jwt_secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|_| ())
}
