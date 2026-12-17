//! 用户管理业务逻辑（等价于 Go 版 service.UserSvc）

use sqlx::MySqlPool;

use crate::model::role::ROLE_USER;
use crate::model::user::UserResponse;
use crate::repository;

/// 用户分页列表（参数归一化与 Go 版一致：page>=1，1<=pageSize<=100，否则回退默认值）
pub async fn page(
    db: &MySqlPool,
    mut page: i64,
    mut page_size: i64,
) -> Result<(Vec<UserResponse>, i64, i64, i64), sqlx::Error> {
    if page < 1 {
        page = 1;
    }
    if page_size < 1 || page_size > 100 {
        page_size = 10;
    }
    let (list, total) = repository::user::page(db, page, page_size).await?;
    let responses = list.iter().map(|u| u.to_response()).collect();
    Ok((responses, total, page, page_size))
}

/// 新增用户（创建无密码用户，仅超管场景使用；角色取数据库默认 user，与 Go 版一致）
pub async fn create(db: &MySqlPool, username: &str) -> Result<UserResponse, sqlx::Error> {
    // 密码存空串（与 Go 版 GORM Create(User{Username}) 一致），该账号无法登录直到设置密码
    repository::user::create(db, username, "", ROLE_USER)
        .await
        .map(|u| u.to_response())
}

/// 删除用户
pub async fn delete(db: &MySqlPool, id: u64) -> Result<u64, sqlx::Error> {
    repository::user::delete(db, id).await
}
