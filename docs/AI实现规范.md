# AI 实现规范（后端 Rust 版）

> 本文档是所有 AI 助手（及开发者）在本仓库实现功能时**必须遵守**的规范。
> 与 Go 版 admin-backend 的规范保持同一套分层与纪律，仅按 Rust 习惯调整表述。
> 每次实现新功能前请先通读本文档；规范如有更新须同步登记到文末变更记录。

## 1. 目录结构（强制）

新增文件必须放入对应层级，禁止在 src 根目录散放业务文件：

```
src/
├── main.rs          # 唯一入口，只做装配（配置→日志→DB→路由），不写业务
├── state.rs         # 共享状态 AppState（DB 连接池 + 认证配置）
├── config.rs        # 配置结构与加载（config.local.yaml 覆盖）
├── logger.rs        # 日志初始化（tracing，控制台 + log/）
├── database.rs      # MySQL 连接、连接池、建表、角色种子
├── response.rs      # 统一响应 OK/Fail（唯一构造 { code, msg, data } 的地方）
├── auth/token.rs    # JWT 签发与解析
├── extractor.rs     # 认证提取器（AuthUser / RequireSuperAdmin）
├── middleware.rs    # 请求日志等 axum 中间件
├── router.rs        # 路由注册（唯一登记所有接口的地方）
├── handler/         # 表现层：参数校验、调用 service、组装响应
├── service/         # 业务层：业务规则、参数归一化
├── repository/      # 数据层：所有 SQL/sqlx 操作集中于此
└── model/           # 数据模型（与表一一对应）
```

## 2. 分层职责（强制）

- **handler**：只做「解析请求 → 校验参数 → 调 service → 返回统一响应」，禁止出现 sqlx 调用；请求体解析统一用 `Result<Json<T>, JsonRejection>` 并映射为统一错误文案
- **service**：业务逻辑与参数归一化；禁止出现 axum 的 Request/Response 类型；可调用多个 repository
- **repository**：唯一允许持有 `MySqlPool` 并执行 SQL 的地方；函数命名 `find_by_xxx / page / create / delete`
- **model**：字段变更必须同步 admin-sql 仓库（迁移脚本 + init.sql + 变更记录）
- 调用链只能是 `router → handler → service → repository → DB`，禁止跨层或反向调用

## 3. 角色与权限（强制）

- 角色常量集中在 `model/role.rs`（当前：`super_admin` / `user`），种子数据 `ROLE_SEEDS` 启动时幂等写入；新增角色必须先获得用户对 SQL 变更的审批（见 admin-sql 仓库 `docs/AI实现规范.md` 第 1 条），再同步常量、种子与 admin-sql 迁移脚本
- **任何数据库结构变更必须先经用户确认**，后端建表语句须与 admin-sql 的 init.sql 保持一致
- 登录态采用 JWT（`auth/token.rs`）；签名密钥只存放在 `config.local.yaml`，禁止硬编码、禁止提交仓库
- **每个接口必须在 `router.rs` 及 handler 签名中显式声明权限级别**：
  - 开放：不挂认证提取器（仅限 /health、login、register）
  - 需登录：handler 参数声明 `AuthUser`
  - 仅超管：handler 参数声明 `RequireSuperAdmin`（实时读库校验）
- 权限校验**以后端为准**（超管校验实时读库）；前端隐藏菜单只是体验优化，不构成安全边界
- 新增管理类接口默认从最严标准起步：至少登录，涉及全局数据/其他用户的必须超管
- handler 内从 `AuthUser` 提取当前用户，禁止信任请求体中提交的 uid/role

## 4. 编码约定

- 统一响应 `{ code, msg, data }`，只用 `response.rs` 的 `ok/fail/ok_null`，禁止 handler 手写 JSON 业务响应
- 所有错误用 `tracing::error!` 记录后再返回失败响应，禁止 panic 穿透到请求处理（配置加载除外）
- 敏感信息（数据库密码、密钥）只写 `config.local.yaml`，禁止硬编码、禁止提交到仓库
- 注释使用中文；每个 pub 函数/类型必须有简短注释
- 新增依赖后运行 `cargo build` 确认可编译，禁止引入未使用的依赖；警告不得新增

## 5. 文档同步（强制，缺一不可）

每次功能实现必须同步更新：

1. **接口变更** → admin-backend 仓库 `docs/API_CHANGELOG.md`（接口权威定义仍在 Go 版仓库登记，Rust 版跟随）
2. **表结构变更** → **admin-sql 仓库**：新增迁移脚本、更新 init.sql、登记变更记录
3. **重大变更** → 本仓库 `README.md` 的目录结构段与「与 Go 版差异」表同步更新

## 6. 提交规范

- commit message 格式：`<类型>: <描述>`，类型：feat / fix / refactor / docs / chore
- 示例：`feat: 新增角色列表接口`、`docs: 登记与Go版差异说明`

## 变更记录

| 日期 | 内容 |
|------|------|
| 2026-12-17 | 初版：从 Go 版规范移植，适配 Rust/Axum/SQLx 表述；v0.5.0 API 契约对齐 |
