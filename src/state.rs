//! 应用共享状态（等价于 Go 版通过包级变量传递的 DB 与认证配置）

use sqlx::MySqlPool;

use crate::config::AuthConfig;

#[derive(Clone)]
pub struct AppState {
    /// MySQL 连接池（repository 层唯一使用的 DB 句柄）
    pub db: MySqlPool,
    /// 认证配置（JWT 密钥与有效期）
    pub auth: AuthConfig,
}
