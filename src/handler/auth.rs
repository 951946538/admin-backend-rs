//! 认证接口（开放，不挂认证提取器）
//! POST /api/v1/login、POST /api/v1/register
//! 响应 data: { token, user: { id, username, role } }

use axum::extract::rejection::JsonRejection;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::json;

use crate::auth::token;
use crate::response::{fail, ok};
use crate::service;
use crate::state::AppState;

/// 登录/注册共用请求结构（与 Go 版 binding 规则一致：用户名 2-64 字符，密码 6-64 字符）
#[derive(Debug, Deserialize)]
pub struct AuthRequest {
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
}

/// 校验请求（字符数按 Unicode 字符计，对齐 Go 版 validator 行为）
fn validate(req: &AuthRequest) -> Option<(String, String)> {
    let username = req.username.as_deref()?;
    let password = req.password.as_deref()?;
    let u = username.chars().count();
    let p = password.chars().count();
    if (2..=64).contains(&u) && (6..=64).contains(&p) {
        Some((username.to_string(), password.to_string()))
    } else {
        None
    }
}

const BAD_REQUEST_MSG: &str = "用户名需 2-64 位，密码需 6-64 位";

/// 登录：校验通过后签发 JWT
pub async fn login(
    State(state): State<AppState>,
    req: Result<Json<AuthRequest>, JsonRejection>,
) -> axum::response::Response {
    let body = match req {
        Ok(Json(v)) => v,
        Err(_) => return fail(StatusCode::BAD_REQUEST, BAD_REQUEST_MSG),
    };
    let Some((username, password)) = validate(&body) else {
        return fail(StatusCode::BAD_REQUEST, BAD_REQUEST_MSG);
    };

    let user = match service::auth::login(&state.db, &username, &password).await {
        Ok(u) => u,
        Err(service::auth::AuthError::InvalidCredential) => {
            return fail(StatusCode::UNAUTHORIZED, "用户名或密码错误");
        }
        Err(e) => {
            tracing::error!(error = ?e, "登录失败");
            return fail(StatusCode::INTERNAL_SERVER_ERROR, "登录失败");
        }
    };

    let token_str = match token::generate(&state.auth, user.id, &user.username, &user.role) {
        Ok(t) => t,
        Err(_) => return fail(StatusCode::INTERNAL_SERVER_ERROR, "签发凭证失败"),
    };
    ok(json!({"token": token_str, "user": user}))
}

/// 注册：注册用户一律为普通用户
pub async fn register(
    State(state): State<AppState>,
    req: Result<Json<AuthRequest>, JsonRejection>,
) -> axum::response::Response {
    let body = match req {
        Ok(Json(v)) => v,
        Err(_) => return fail(StatusCode::BAD_REQUEST, BAD_REQUEST_MSG),
    };
    let Some((username, password)) = validate(&body) else {
        return fail(StatusCode::BAD_REQUEST, BAD_REQUEST_MSG);
    };

    let user = match service::auth::register(&state.db, &username, &password).await {
        Ok(u) => u,
        Err(service::auth::AuthError::UsernameExists) => {
            return fail(StatusCode::CONFLICT, "用户名已存在");
        }
        Err(e) => {
            tracing::error!(error = ?e, "注册失败");
            return fail(StatusCode::INTERNAL_SERVER_ERROR, "注册失败");
        }
    };

    let token_str = match token::generate(&state.auth, user.id, &user.username, &user.role) {
        Ok(t) => t,
        Err(_) => return fail(StatusCode::INTERNAL_SERVER_ERROR, "签发凭证失败"),
    };
    ok(json!({"token": token_str, "user": user}))
}
