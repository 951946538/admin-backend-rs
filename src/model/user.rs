//! 用户表模型（对应 users 表；密码永不出现在任何接口响应中）

use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct User {
    pub id: u64,
    pub username: String,
    pub password: String,
    pub role: String,
}

/// 接口响应中的用户对象（对齐 Go 版 JSON 序列化：仅 id / username / role）
#[derive(Debug, Clone, Serialize)]
pub struct UserResponse {
    pub id: u64,
    pub username: String,
    pub role: String,
}

impl User {
    /// 转换为响应对象（隐藏密码字段，等价于 Go 版 `json:"-"`）
    pub fn to_response(&self) -> UserResponse {
        UserResponse {
            id: self.id,
            username: self.username.clone(),
            role: self.role.clone(),
        }
    }
}
