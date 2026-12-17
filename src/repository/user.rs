//! 用户表数据访问层（等价于 Go 版 repository.User）

use sqlx::MySqlPool;

use crate::model::user::User;

/// 按用户名查找
pub async fn find_by_username(db: &MySqlPool, username: &str) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT id, username, password, role FROM users WHERE username = ?")
        .bind(username)
        .fetch_optional(db)
        .await
}

/// 按 ID 查找
pub async fn find_by_id(db: &MySqlPool, id: u64) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT id, username, password, role FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(db)
        .await
}

/// 创建用户（等价于 Go 版 GORM Create：创建后回读完整记录）
pub async fn create(
    db: &MySqlPool,
    username: &str,
    password: &str,
    role: &str,
) -> Result<User, sqlx::Error> {
    let result =
        sqlx::query("INSERT INTO users (username, password, role) VALUES (?, ?, ?)")
            .bind(username)
            .bind(password)
            .bind(role)
            .execute(db)
            .await?;
    find_by_id(db, result.last_insert_id())
        .await?
        .ok_or(sqlx::Error::RowNotFound)
}

/// 按 ID 删除（users 表无软删除字段，为硬删除，与 Go 版一致）；返回受影响行数
pub async fn delete(db: &MySqlPool, id: u64) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id)
        .execute(db)
        .await?;
    Ok(result.rows_affected())
}

/// 分页查询（page 从 1 开始，按 id 升序；对齐 Go 版 Page）
pub async fn page(
    db: &MySqlPool,
    page: i64,
    page_size: i64,
) -> Result<(Vec<User>, i64), sqlx::Error> {
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(db)
        .await?;
    let list = sqlx::query_as::<_, User>(
        "SELECT id, username, password, role FROM users ORDER BY id ASC LIMIT ? OFFSET ?",
    )
    .bind(page_size)
    .bind((page - 1) * page_size)
    .fetch_all(db)
    .await?;
    Ok((list, total.0))
}
