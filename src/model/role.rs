//! 角色表模型与角色编码常量（与 roles 表内置数据保持一致）

/// 角色编码常量（与 admin-sql 仓库 roles 表种子数据保持一致）
pub const ROLE_SUPER_ADMIN: &str = "super_admin"; // 超级管理员
pub const ROLE_USER: &str = "user"; // 普通用户

/// 内置角色种子（启动时幂等写入；新增角色需用户确认后在此登记并同步 admin-sql 仓库）
pub const ROLE_SEEDS: [(&str, &str, &str); 2] = [
    (ROLE_SUPER_ADMIN, "超级管理员", "拥有全部权限"),
    (ROLE_USER, "普通用户", "基础权限"),
];
