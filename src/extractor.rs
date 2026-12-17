//! 认证提取器（等价于 Go 版 middleware.AuthRequired / RequireSuperAdmin）：
//! - AuthUser：登录校验，解析 Authorization: Bearer <token>
//! - RequireSuperAdmin：超管校验，角色以数据库实时值为准（防止 token 签发后角色被修改而未失效）
//!
//! 用法：handler 参数中按顺序声明提取器，校验失败直接返回统一错误响应

use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::Response;

use crate::auth::token;
use crate::model::role::ROLE_SUPER_ADMIN;
use crate::repository;
use crate::response::fail;
use crate::state::AppState;

/// 已通过登录校验的当前用户（等价于 Go 版 CtxUID/CtxUsername/CtxRole）
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub uid: u64,
    /// 与 Go 版 Context 键保持对齐，供后续接口（如个人信息）使用
    #[allow(dead_code)]
    pub username: String,
    /// token 中的角色（仅参考；超管判定以数据库实时值为准）
    #[allow(dead_code)]
    pub role: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        let Some(token_str) = header.strip_prefix("Bearer ") else {
            return Err(fail(StatusCode::UNAUTHORIZED, "未登录或凭证缺失"));
        };
        match token::parse(&state.auth, token_str) {
            Ok(claims) => Ok(AuthUser {
                uid: claims.uid,
                username: claims.username,
                role: claims.role,
            }),
            Err(_) => Err(fail(StatusCode::UNAUTHORIZED, "登录已过期，请重新登录")),
        }
    }
}

/// 已通过超管校验的请求（等价于 Go 版 middleware.RequireSuperAdmin）
/// 内部保留 AuthUser 供 handler 取当前用户；当前接口暂未读取，标注以通过 dead-code 检查
#[derive(Debug)]
#[allow(dead_code)]
pub struct RequireSuperAdmin(pub AuthUser);

impl FromRequestParts<AppState> for RequireSuperAdmin {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // 1. 登录校验（未登录/凭证无效 → 401）
        let user = AuthUser::from_request_parts(parts, state).await?;
        // 2. 实时读库校验角色（查库失败或角色不符 → 403，与 Go 版行为一致）
        let db_user = match repository::user::find_by_id(&state.db, user.uid).await {
            Ok(u) => u,
            Err(e) => {
                tracing::error!(error = %e, "超管校验查询用户失败");
                return Err(fail(StatusCode::FORBIDDEN, "需要超级管理员权限"));
            }
        };
        match db_user {
            Some(u) if u.role == ROLE_SUPER_ADMIN => Ok(RequireSuperAdmin(user)),
            _ => Err(fail(StatusCode::FORBIDDEN, "需要超级管理员权限")),
        }
    }
}
