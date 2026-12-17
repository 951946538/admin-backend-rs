//! 路由注册（唯一登记所有接口的地方）
//! 权限约定：新增接口必须显式声明所需权限（开放 / 登录 / 超管），见 docs/AI实现规范.md
//! - 开放：不挂认证提取器（仅限 /health、login、register）
//! - 需登录：handler 参数声明 AuthUser
//! - 仅超管：handler 参数声明 RequireSuperAdmin（实时读库校验）

use std::time::Duration;

use axum::http::header::{AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE, ORIGIN};
use axum::http::{HeaderName, Method};
use axum::middleware;
use axum::routing::{delete, get, post};
use axum::Router;
use tower_http::cors::{Any, CorsLayer};

use crate::handler;
use crate::middleware::request_logger;
use crate::state::AppState;

/// 注册所有路由
pub fn setup(state: AppState) -> Router {
    // CORS：开发环境放开所有来源，生产环境应改为白名单（与 Go 版一致）
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            ORIGIN,
            CONTENT_TYPE,
            AUTHORIZATION,
            HeaderName::from_static("x-requested-with"),
        ])
        .expose_headers([CONTENT_LENGTH])
        .max_age(Duration::from_secs(86400));

    // 认证接口（开放）+ 用户管理（仅超管，权限由 handler 提取器强制校验）
    let api = Router::new()
        .route("/login", post(handler::auth::login))
        .route("/register", post(handler::auth::register))
        .route(
            "/users",
            get(handler::user::list).post(handler::user::create),
        )
        .route("/users/{id}", delete(handler::user::delete));

    Router::new()
        .route("/health", get(handler::health::health))
        .nest("/api/v1", api)
        .layer(cors)
        .layer(middleware::from_fn(request_logger))
        .with_state(state)
}
