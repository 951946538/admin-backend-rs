//! 用户管理接口（仅超管：登录校验 + 数据库实时超管校验，由提取器声明）
//! GET /api/v1/users、POST /api/v1/users、DELETE /api/v1/users/:id

use std::collections::HashMap;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::json;

use crate::extractor::RequireSuperAdmin;
use crate::response::{fail, ok, ok_null};
use crate::service;
use crate::state::AppState;

/// 解析查询参数（对齐 Go 版 strconv.Atoi：缺失或非法均视为 0，由 service 归一化）
fn parse_query_i64(params: &HashMap<String, String>, key: &str) -> i64 {
    params
        .get(key)
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0)
}

/// 用户列表（分页）
pub async fn list(
    State(state): State<AppState>,
    _admin: RequireSuperAdmin,
    Query(params): Query<HashMap<String, String>>,
) -> axum::response::Response {
    let page = parse_query_i64(&params, "page");
    let page_size = parse_query_i64(&params, "page_size");

    match service::user::page(&state.db, page, page_size).await {
        Ok((list, total, page, page_size)) => ok(json!({
            "list": list,
            "total": total,
            "page": page,
            "page_size": page_size,
        })),
        Err(e) => {
            tracing::error!(error = %e, "用户列表查询失败");
            fail(StatusCode::INTERNAL_SERVER_ERROR, "查询失败")
        }
    }
}

/// 新增用户
pub async fn create(
    State(state): State<AppState>,
    _admin: RequireSuperAdmin,
    req: Result<Json<CreateRequest>, JsonRejection>,
) -> axum::response::Response {
    let body = match req {
        Ok(Json(v)) => v,
        Err(_) => return fail(StatusCode::BAD_REQUEST, CREATE_BAD_REQUEST_MSG),
    };
    // 用户名 2-64 字符（Unicode 字符计数）
    let Some(username) = body.username else {
        return fail(StatusCode::BAD_REQUEST, CREATE_BAD_REQUEST_MSG);
    };
    let count = username.chars().count();
    if !(2..=64).contains(&count) {
        return fail(StatusCode::BAD_REQUEST, CREATE_BAD_REQUEST_MSG);
    }

    match service::user::create(&state.db, &username).await {
        Ok(user) => ok(json!(user)),
        Err(e) => {
            tracing::error!(error = %e, "创建用户失败");
            fail(StatusCode::INTERNAL_SERVER_ERROR, "创建失败（用户名可能已存在）")
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateRequest {
    #[serde(default)]
    pub username: Option<String>,
}

const CREATE_BAD_REQUEST_MSG: &str = "用户名需为 2-64 个字符";

/// 删除用户
pub async fn delete(
    State(state): State<AppState>,
    _admin: RequireSuperAdmin,
    Path(id): Path<String>,
) -> axum::response::Response {
    let Ok(id) = id.parse::<u64>() else {
        return fail(StatusCode::BAD_REQUEST, "无效的用户 ID");
    };

    match service::user::delete(&state.db, id).await {
        Ok(_) => ok_null(),
        Err(e) => {
            tracing::error!(error = %e, "删除用户失败");
            fail(StatusCode::INTERNAL_SERVER_ERROR, "删除失败")
        }
    }
}
