# admin-backend-rs

admin-backend（Go 版）的 **Rust 重构版**。API 契约与 Go 版 **v0.5.0 完全一致**，前端 admin-frontend 零改动即可切换。

> Go 版仓库保留为回退方案；接口权威定义见 admin-backend 仓库 `docs/API_CHANGELOG.md`。

## 技术栈

Axum 0.8 + SQLx（MySQL）+ jsonwebtoken + bcrypt + tracing（控制台 + log/ JSON 文件日志）。

## 目录结构（分层与 Go 版一致）

```
admin-backend-rs/
├── build.rs                     # 编译期捕获 rustc 版本（/health 返回用）
├── config.yaml                  # 主配置（占位密码，可提交）
├── config.local.yaml            # 本地覆盖配置（真实密码，已 gitignore，禁止提交）
├── src/
│   ├── main.rs                  # 唯一入口，只做装配（配置→日志→DB→路由），不写业务
│   ├── state.rs                 # 应用共享状态（DB 连接池 + 认证配置）
│   ├── config.rs                # 配置加载（config.local.yaml 同名键深度覆盖）
│   ├── logger.rs                # tracing 初始化（控制台 + log/ JSON 文件，按天轮转）
│   ├── database.rs              # MySQL 连接池、自动建库建表、角色种子（幂等）
│   ├── response.rs              # 统一响应 OK/Fail（{ code, msg, data }）
│   ├── auth/token.rs            # JWT 签发/解析（HS256，claims 与 Go 版一致）
│   ├── extractor.rs             # 认证提取器：AuthUser（登录）/ RequireSuperAdmin（超管，实时读库）
│   ├── middleware.rs            # 请求日志中间件（方法/路径/状态码/IP/耗时，>500ms 慢请求）
│   ├── router.rs                # 路由注册（唯一登记所有接口，权限级别显式声明）
│   ├── handler/                 # 表现层：参数校验、调用 service、组装响应
│   ├── service/                 # 业务层：业务规则、参数归一化
│   ├── repository/              # 数据层：所有 SQL 集中于此
│   └── model/                   # 数据模型（与表一一对应；密码字段永不出现在响应中）
├── log/                         # 运行日志输出目录
└── docs/AI实现规范.md           # AI/开发者实现规范（必须遵守）
```

调用链：`router → handler → service → repository → DB`

## 与 Go 版的已知差异（API 契约之外）

| 项 | Go 版 | Rust 版 |
|----|-------|---------|
| `/health` 响应 | `{"status":"ok","go":"go1.27.1"}` | `{"status":"ok","runtime":"rustc 1.x.x"}`（前端未消费该字段） |
| 日志文件轮转 | 按大小（lumberjack） | 按天（tracing-appender） |
| CORS 预检状态码 | `204 No Content` | `200 OK`（tower-http 行为；CORS 响应头完全一致，浏览器均兼容） |
| 空用户列表 | `"list": null`（Go nil 切片） | `"list": []`（更规范，前端兼容两种） |
| 启动建表 | GORM AutoMigrate | 幂等 `CREATE TABLE IF NOT EXISTS`（与 admin-sql init.sql v0.5.0 一致） |
| 配置文件参数 | `-config x` | `-c x` / `-config x` / `--config x` / `--config=x` 均可 |

其余接口路径、请求/响应结构、状态码、错误文案、JWT claims、bcrypt 哈希（cost=10，存量密码可直接登录）完全一致。

## 快速开始

```bash
# 需已安装 Rust（windows-gnu 或 msvc 工具链均可）
cargo build --release
cargo run
```

验证：`curl http://localhost:8080/health`

与 Go 版同时运行时用 `-c` 切换端口/数据库（详见下文联调）。

## 常见问题（本机环境相关）

- **中文路径导致链接失败**：windows-gnu 工具链的 mingw `ld`/`dlltool` 无法处理非 ASCII 路径，
  而本仓库位于 `J:\项目文件\` 下，编译产物会写入失败（`cannot open output file`）。
  已通过本仓库 `.cargo/config.toml`（未提交）把 target 目录指向 ASCII 路径解决；
  若日后把仓库移到纯 ASCII 路径，可删除该文件。
- **dlltool 找不到**（`error calling dlltool 'dlltool.exe': program not found`）：
  构建时需把工具链的 self-contained 目录加入 PATH：
  `~/.rustup/toolchains/stable-x86_64-pc-windows-gnu/lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained`
- **crates.io 下载慢**：已配置 `~/.cargo/config.toml` 使用 rsproxy.cn 国内镜像。

## 提交规范

- commit message 格式：`<类型>: <描述>`，类型：feat / fix / refactor / docs / chore
