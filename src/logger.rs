//! 日志初始化（对齐 Go 版 zap 行为）：
//! - 控制台：人类可读格式，便于开发调试
//! - log/ 文件：JSON 格式
//! 轮转差异：Go 版按大小（lumberjack），Rust 版按天（tracing-appender），见 README

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{fmt, EnvFilter};

/// 初始化全局日志。返回的 WorkerGuard 必须在 main 中存活到进程结束，保证日志落盘。
pub fn init(cfg: &crate::config::LogConfig) -> WorkerGuard {
    let filter = EnvFilter::try_new(&cfg.level).unwrap_or_else(|_| EnvFilter::new("info"));

    // 文件输出（JSON，按天轮转；非阻塞写入）
    let file_appender = tracing_appender::rolling::daily(&cfg.dir, &cfg.filename);
    let (file_writer, guard) = tracing_appender::non_blocking(file_appender);
    let file_layer = fmt::layer().json().with_ansi(false).with_writer(file_writer);

    // 控制台输出（紧凑可读）
    let console_layer = fmt::layer().compact();

    tracing_subscriber::registry()
        .with(filter)
        .with(console_layer)
        .with(file_layer)
        .init();

    guard
}
