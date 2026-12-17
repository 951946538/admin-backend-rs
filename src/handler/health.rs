//! 健康检查接口
//! GET /health（开放，不走统一响应包装，对齐 Go 版原始 JSON 结构）
//! 差异说明：Go 版返回 {"status":"ok","go":"go1.27.1"}；Rust 版 runtime 字段返回 rustc 版本

use axum::Json;
use serde_json::json;

pub async fn health() -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "runtime": env!("RUSTC_VERSION"),
    }))
}
