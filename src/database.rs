//! 数据库层：连接 MySQL → 自动建库 → 自动建表（与 admin-sql init.sql v0.5.0 一致）→ 写入角色种子
//! （等价于 Go 版 GORM AutoMigrate + RoleSeeds；表结构以 admin-sql 仓库脚本为准）

use sqlx::mysql::{MySqlConnectOptions, MySqlPool, MySqlPoolOptions};
use sqlx::Executor;

use crate::config::DatabaseConfig;
use crate::model::role::ROLE_SEEDS;

/// 与 admin-sql 仓库 init.sql v0.5.0 保持一致的角色表结构（幂等，可重复执行）
const CREATE_ROLES_SQL: &str = "\
CREATE TABLE IF NOT EXISTS `roles` (\
  `id` BIGINT UNSIGNED NOT NULL AUTO_INCREMENT, \
  `code` VARCHAR(32) NOT NULL COMMENT '角色编码', \
  `name` VARCHAR(64) NOT NULL COMMENT '角色名称', \
  `remark` VARCHAR(255) DEFAULT '' COMMENT '备注', \
  `created_at` DATETIME(3) DEFAULT NULL, \
  `updated_at` DATETIME(3) DEFAULT NULL, \
  PRIMARY KEY (`id`), \
  UNIQUE KEY `uk_code` (`code`)\
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COMMENT = '角色表'";

/// 与 admin-sql 仓库 init.sql v0.5.0 保持一致的用户表结构（幂等，可重复执行）
const CREATE_USERS_SQL: &str = "\
CREATE TABLE IF NOT EXISTS `users` (\
  `id` BIGINT UNSIGNED NOT NULL AUTO_INCREMENT, \
  `username` VARCHAR(64) NOT NULL COMMENT '用户名', \
  `password` VARCHAR(128) NOT NULL COMMENT 'bcrypt 哈希', \
  `role` VARCHAR(20) NOT NULL DEFAULT 'user' COMMENT '角色编码，关联 roles.code', \
  PRIMARY KEY (`id`), \
  UNIQUE KEY `uk_username` (`username`)\
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COMMENT = '用户表'";

/// 连接 MySQL：自动创建数据库（若不存在）→ 建立连接池 → 建表 → 幂等写入角色种子
pub async fn init(cfg: &DatabaseConfig) -> Result<MySqlPool, sqlx::Error> {
    // 1. 先用无库连接自动创建数据库
    let admin_opts = MySqlConnectOptions::new()
        .host(&cfg.host)
        .port(cfg.port)
        .username(&cfg.username)
        .password(&cfg.password);
    let admin_pool = MySqlPoolOptions::new()
        .max_connections(2)
        .connect_with(admin_opts.clone())
        .await?;
    let create_db_sql = format!(
        "CREATE DATABASE IF NOT EXISTS `{}` DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_general_ci",
        cfg.dbname
    );
    admin_pool
        .acquire()
        .await?
        .execute(create_db_sql.as_str())
        .await?;
    admin_pool.close().await;

    // 2. 正式连接业务库（连接池参数对齐 Go 版：max_open / max_idle）
    let pool = MySqlPoolOptions::new()
        .max_connections(cfg.max_open_conns.max(1))
        .min_connections(cfg.max_idle_conns)
        .connect_with(admin_opts.database(&cfg.dbname))
        .await?;

    // 3. 建表（幂等；生产环境结构变更走 admin-sql 仓库迁移脚本）
    pool.execute(CREATE_ROLES_SQL).await?;
    pool.execute(CREATE_USERS_SQL).await?;

    // 4. 写入内置角色种子（幂等：已存在则跳过）
    for (code, name, remark) in ROLE_SEEDS {
        sqlx::query("INSERT IGNORE INTO `roles` (`code`, `name`, `remark`) VALUES (?, ?, ?)")
            .bind(code)
            .bind(name)
            .bind(remark)
            .execute(&pool)
            .await?;
    }

    tracing::info!(
        host = %cfg.host,
        database = %cfg.dbname,
        "MySQL 连接成功"
    );
    Ok(pool)
}
