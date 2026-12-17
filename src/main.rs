//! admin-backend-rs：admin-backend（Go）的 Rust 重构版
//!
//! 分层调用链：router → handler → service → repository → DB（与 Go 版一致）
//! main 只做装配（配置 → 日志 → DB → 路由），不写业务

mod auth;
mod config;
mod database;
mod extractor;
mod handler;
mod logger;
mod middleware;
mod model;
mod repository;
mod response;
mod router;
mod service;
mod state;

use std::net::SocketAddr;
use std::path::PathBuf;

use state::AppState;

/// 解析 --config 参数（与 Go 版 flag 兼容：-c x / -config x / --config x / --config=x）
fn parse_config_path() -> PathBuf {
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        let a = &args[i];
        if (a == "--config" || a == "-config" || a == "-c") && i + 1 < args.len() {
            return PathBuf::from(&args[i + 1]);
        }
        if let Some(rest) = a.strip_prefix("--config=") {
            return PathBuf::from(rest);
        }
        i += 1;
    }
    PathBuf::from("config.yaml")
}

#[tokio::main]
async fn main() {
    let cfg_path = parse_config_path();

    // 1. 加载配置（config.local.yaml 中的同名配置覆盖主配置）
    let cfg = config::load(&cfg_path);

    // 2. 初始化日志（控制台 + log/ 目录 JSON 文件，按天轮转）
    let _log_guard = logger::init(&cfg.log);
    tracing::info!(port = cfg.server.port, "服务启动中");

    // 3. 初始化 MySQL 连接（自动建库、建表、写角色种子）
    let db = match database::init(&cfg.database).await {
        Ok(pool) => pool,
        Err(e) => {
            tracing::error!(error = %e, "连接 MySQL 失败，请检查 config.yaml / config.local.yaml 中的数据库配置");
            std::process::exit(1);
        }
    };

    // 4. 注册路由并启动 HTTP 服务
    let app = router::setup(AppState {
        db,
        auth: cfg.auth.clone(),
    });

    let addr = SocketAddr::from(([0, 0, 0, 0], cfg.server.port));
    match tokio::net::TcpListener::bind(addr).await {
        Ok(listener) => {
            tracing::info!("HTTP 服务已启动");
            if let Err(e) = axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await {
                tracing::error!(error = %e, "服务启动失败");
                std::process::exit(1);
            }
        }
        Err(e) => {
            tracing::error!(error = %e, "端口监听失败");
            std::process::exit(1);
        }
    }
}
