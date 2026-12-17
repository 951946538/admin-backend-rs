//! 请求日志中间件（等价于 Go 版 middleware.GinLogger）：
//! 记录每个请求的方法、路径、状态码、IP、耗时；超过 500ms 记为慢请求

use std::net::SocketAddr;
use std::time::Instant;

use axum::extract::connect_info::ConnectInfo;
use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

pub async fn request_logger(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    let start = Instant::now();
    let method = req.method().to_string();
    let path = req.uri().path().to_string();
    let query = req.uri().query().unwrap_or("").to_string();

    let resp = next.run(req).await;

    let latency_ms = start.elapsed().as_millis() as i64;
    let status = resp.status().as_u16();
    if latency_ms > 500 {
        tracing::warn!(
            status = status,
            method = %method,
            path = %path,
            query = %query,
            ip = %addr.ip(),
            latency_ms = latency_ms,
            "慢请求"
        );
    } else {
        tracing::info!(
            status = status,
            method = %method,
            path = %path,
            query = %query,
            ip = %addr.ip(),
            latency_ms = latency_ms,
            "请求"
        );
    }
    resp
}
