//! 配置结构与加载：config.yaml + config.local.yaml 同名键深度覆盖（对齐 Go 版 viper 行为）

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_yaml::Value;

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub dbname: String,
    pub max_idle_conns: u32,
    pub max_open_conns: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LogConfig {
    pub level: String,
    pub dir: String,
    pub filename: String,
    // 以下为 Go 版 lumberjack 的占位字段（Rust 版按天轮转），保留以兼容同一份配置文件
    #[allow(dead_code)]
    pub max_size: i64,
    #[allow(dead_code)]
    pub max_backups: i64,
    #[allow(dead_code)]
    pub max_age: i64,
    #[allow(dead_code)]
    pub compress: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub expire_hours: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub log: LogConfig,
    pub auth: AuthConfig,
}

/// 加载配置文件。
/// 若存在 config.local.yaml（已被 .gitignore 忽略），其中的同名配置会覆盖主配置，
/// 用于在本地存放真实密码等敏感信息，避免提交到仓库。
pub fn load(path: &Path) -> Config {
    let main_text = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("读取配置文件失败: {e}"));
    let mut merged: Value = serde_yaml::from_str(&main_text)
        .unwrap_or_else(|e| panic!("解析配置文件失败: {e}"));

    let local = local_path(path);
    if local.exists() {
        let local_text = fs::read_to_string(&local)
            .unwrap_or_else(|e| panic!("读取本地覆盖配置 {} 失败: {e}", local.display()));
        let local_value: Value = serde_yaml::from_str(&local_text)
            .unwrap_or_else(|e| panic!("解析本地覆盖配置 {} 失败: {e}", local.display()));
        deep_merge(&mut merged, &local_value);
    }

    serde_yaml::from_value(merged).unwrap_or_else(|e| panic!("解析配置文件失败: {e}"))
}

/// 将 config.yaml 转换为 config.local.yaml
fn local_path(path: &Path) -> PathBuf {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let name = match path.extension() {
        Some(ext) => format!("{stem}.local.{}", ext.to_string_lossy()),
        None => format!("{stem}.local"),
    };
    path.with_file_name(name)
}

/// 深度合并：覆盖值中的 Mapping 递归合并进主配置，其余类型整体替换
fn deep_merge(base: &mut Value, overlay: &Value) {
    if let (Value::Mapping(base_map), Value::Mapping(overlay_map)) = (base, overlay) {
        for (k, v) in overlay_map {
            // 判断是否需要递归合并（共用借用在判断后立即结束）
            let needs_merge =
                matches!(base_map.get(k), Some(b) if b.is_mapping()) && v.is_mapping();
            if needs_merge {
                let sub = base_map.get_mut(k).unwrap();
                deep_merge(sub, v);
            } else {
                base_map.insert(k.clone(), v.clone());
            }
        }
    }
}
