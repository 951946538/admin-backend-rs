//! 统一响应结构：{ "code": 0, "msg": "success", "data": ... }
//! 等价于 Go 版 handler/common 的 OK/Fail，所有 handler 禁止手写 JSON 业务响应

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

/// 成功响应：HTTP 200 + code=0
pub fn ok(data: Value) -> Response {
    (
        StatusCode::OK,
        Json(json!({"code": 0, "msg": "success", "data": data})),
    )
        .into_response()
}

/// 成功响应（data 为 null），对齐 Go 版 OK(c, nil)
pub fn ok_null() -> Response {
    ok(Value::Null)
}

/// 失败响应：指定 HTTP 状态码 + code=-1
pub fn fail(status: StatusCode, msg: &str) -> Response {
    (
        status,
        Json(json!({"code": -1, "msg": msg, "data": Value::Null})),
    )
        .into_response()
}
