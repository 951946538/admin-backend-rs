//! 认证业务逻辑（等价于 Go 版 service.AuthSvc）

use sqlx::MySqlPool;

use crate::model::role::ROLE_USER;
use crate::model::user::UserResponse;
use crate::repository;

/// 认证相关错误（handler 层根据错误类型返回不同提示）
#[derive(Debug)]
pub enum AuthError {
    /// 用户名已存在 → 409
    UsernameExists,
    /// 用户名或密码错误（不区分用户不存在与密码错误，避免暴露用户名是否存在）→ 401
    InvalidCredential,
    /// 其他内部错误 → 500
    Internal,
}

/// bcrypt 输入：Go 版 bcrypt 对超 72 字节的输入静默截断，此处保持一致
/// （密码上限 64 个字符，中文等多字节字符可能超过 72 字节）
fn bcrypt_input(password: &str) -> &[u8] {
    let bytes = password.as_bytes();
    if bytes.len() > 72 {
        &bytes[..72]
    } else {
        bytes
    }
}

/// 注册：密码 bcrypt 哈希（cost=10，与 Go 版 DefaultCost 一致）后存储。
/// 角色规则：注册用户一律为普通用户（user）；
/// 超级管理员只能通过 SQL 手动指定或后续的角色管理接口分配。
pub async fn register(
    db: &MySqlPool,
    username: &str,
    password: &str,
) -> Result<UserResponse, AuthError> {
    // 用户名已存在检查（查库出错时与 Go 版一致：视为不存在，继续创建流程）
    if let Ok(Some(_)) = repository::user::find_by_username(db, username).await {
        return Err(AuthError::UsernameExists);
    }

    let hash = bcrypt::hash(bcrypt_input(password), 10).map_err(|e| {
        tracing::error!(error = %e, "密码哈希失败");
        AuthError::Internal
    })?;

    let user = repository::user::create(db, username, &hash, ROLE_USER)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "注册写入数据库失败");
            AuthError::Internal
        })?;
    Ok(user.to_response())
}

/// 登录：bcrypt 比对密码
/// 安全提示：用户不存在、查库出错与密码错误返回同一错误，避免暴露用户名是否存在
pub async fn login(
    db: &MySqlPool,
    username: &str,
    password: &str,
) -> Result<UserResponse, AuthError> {
    let user = match repository::user::find_by_username(db, username).await {
        Ok(Some(u)) => u,
        Ok(None) => return Err(AuthError::InvalidCredential),
        Err(e) => {
            tracing::error!(error = %e, "登录查询数据库失败");
            return Err(AuthError::InvalidCredential);
        }
    };
    let ok = bcrypt::verify(bcrypt_input(password), &user.password).unwrap_or(false);
    if !ok {
        return Err(AuthError::InvalidCredential);
    }
    Ok(user.to_response())
}
