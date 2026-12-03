<div align="center">

# Laravel Rust Admin

**基于官方 [Laravel for Rust](https://laravel.com/rust/docs) 构建的现代化开箱即用后台管理系统脚手架。**

[![Rust Version](https://img.shields.io/badge/Rust-1.99+-DEA584?logo=rust&logoColor=black)](https://www.rust-lang.org/)
[![Laravel Rust](https://img.shields.io/badge/Laravel_Rust-v0.1+-FF2D20?logo=laravel&logoColor=white)](https://laravel.com/rust/docs)
[![Inertia v3](https://img.shields.io/badge/Inertia-v3-9553E9)](https://inertiajs.com/)
[![React 19](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](https://react.dev/)
[![Tailwind CSS v4](https://img.shields.io/badge/Tailwind_CSS-v4-06B6D4?logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![License: MIT](https://img.shields.io/badge/License-MIT-10B981.svg)](./LICENSE)

[English](./README.md) | **简体中文**

</div>

---

## 项目简介

**Laravel Rust Admin** 是基于 **Rust 1.99+**、**[Laravel for Rust](https://laravel.com/rust/docs)**、**Inertia v3**、**React 19**、**TypeScript** 与 **Tailwind CSS v4**（`shadcn/ui` 设计语言）打造的全栈后台管理系统脚手架。支持内存安全的原生二进制编译部署、前后台账号物理隔离、多端活跃会话实时追踪与单点踢出、三合一 RBAC 菜单按钮权限树、中英双语与深浅色主题切换，并内置 AI 编程代理规范（`AGENTS.md` 与 `.agents/skills/`）。

## 核心特性

- **原生全栈零冗余** — 直接构建在 Laravel for Rust 官方 Tokio + Axum 异步底座之上，配合 Inertia v3 + React 19 + Vite Plus（Rolldown）实现毫秒级构建，无需重复编写前后端 JSON 胶水层。
- **前后台物理隔离认证 (`src/adminauth`)** — 独立 `admin_users` 表与专属 Session / Remember Cookie 守卫，完整保留框架默认 `users` 表与 `auth.session::<model::Users<User>>()` 供前台 C 端与 API 业务自由扩展，前后台会话互不干扰。
- **可视化多端会话与精准踢出 (`admin_sessions`)**
  - 实时记录各登录终端的浏览器/操作系统、IP 地址与最后活跃时间；
  - 个人中心支持查看所有在线设备、**单设备精准踢出**与**一键下线其他所有设备**；
  - 修改密码或超管禁用账号后，基于常量时间比对（`subtle::ConstantTimeEq`）的密码哈希指纹自动轮换，其余在线终端下次请求秒级失效下线；
  - 默认开启 Inertia `encrypt_history(true)` 历史加密与退出 `clear_history()`，退出后点击浏览器“后退”绝不泄露后台缓存页面。
- **三合一 RBAC 权限模型** — 统一树形结构管理「目录分组 · 页面路由 · 按钮级权限码」，配合事务级 `.sync(...)` 关联同步、后端 `#[policy]` 编译期类型安全策略（`AdminUserPolicy`、`AdminRolePolicy`）、超管防误删保护 `Hooks` 与前端 `<Can permission="...">` 组件实现前后端双重权限闭环。
- **全链路安全审计中心 (`admin_audit_logs` & `admin_login_logs`)** — 无侵入 `audit_logger` 中间件自动记录后台写操作模块、耗时、状态码及递归自动脱敏的 JSON 请求载荷快照（含自定义加密配置项），同时完整追踪登录成功、失败与动态限流拦截记录。
- **动态系统配置与数据字典** — 支持分组管理运行时参数（`src/settings.rs` 自动联动 `cache::remember` 缓存与 `crypt` **AES-256 敏感密钥加密落库**），并提供分栏式数据字典与徽标样式管理。
- **统一媒体文件库 (`admin_attachments`)** — 基于 `laravel::storage`（兼容本地 `public` 磁盘、Laravel Cloud 对象存储及 S3 / R2 / MinIO）的可视化媒体库，内置文件魔数类型嗅探校验与可复用的 `<MediaPickerModal />` 弹窗选择组件。
- **后台界面中英双语切换 (`EN / 中文`) + `⌘K` 全局命令面板** — 基于 React 19 `useSyncExternalStore` 实现无刷新毫秒级中英切换，支持 `Ctrl/⌘ + K` 键盘全局模糊搜索菜单与快捷指令。
- **三数据库驱动开箱切换** — 同时开启 **SQLite**（默认零外部服务依赖，Clone 即跑）、**PostgreSQL** 与 **MySQL / MariaDB** 驱动，修改 `.env` 即可一键切换开发与生产环境。
- **AI-Ready 架构** — 内置版本匹配的框架技能包与 `.agents/skills/admin-panel` 后台扩展指南，让 AI Agent 扩展业务模块时自动遵循项目的鉴权、白名单排序与 UI 规范。

---

## 环境要求

- **Rust** `1.99+`（通过 `rustup` 安装稳定版工具链；Windows 环境需安装 Visual Studio C++ Build Tools / MSVC）
- **Node.js** `22.18+` / `24.11+` / `26+`
- **Laravel CLI** *(可选，所有命令亦可通过 `cargo run -- <command>` 直接运行；详见 [Laravel for Rust 安装文档](https://laravel.com/rust/docs/installation))*

```bash
# macOS / Linux 安装 Laravel CLI
curl -fsSL https://laravel.com/rust/install.sh | sh

# Windows PowerShell 安装 Laravel CLI
irm https://laravel.com/rust/install.ps1 | iex
```

---

## 快速启动

默认配置使用零外部依赖的本地 **SQLite**（`storage/app/database.sqlite`），无需预先安装数据库服务即可直接运行：

```bash
# 1. 克隆仓库并安装前端依赖
git clone https://github.com/qiepeipei/laravel-rust-admin.git
cd laravel-rust-admin
cp .env.example .env
npm install

# 2. 生成应用加密密钥并执行迁移与初始 RBAC 种子
laravel key:generate
laravel migrate:fresh --seed
# （若未安装 Laravel CLI，也可直接执行：cargo run -- key:generate && cargo run -- migrate:fresh --seed）

# 3. 启动全栈热重载开发服务（Rust Web + Queue + Vite Plus）
npm run dev
```

打开浏览器访问 **`http://localhost:8000/admin`** 即可使用内置演示账号登录：

| 演示角色 | 登录账号 | 默认密码 | 权限范围 |
| :--- | :--- | :--- | :--- |
| **超级管理员** | `admin` | `password` | 拥有全量系统菜单与全部按钮权限（内置防误删保护） |
| **系统运营** | `operator` | `password` | 可浏览权限模块并新增/编辑管理员、字典与媒体文件，无高危删除与角色变更权限 |

---

## 切换数据库（SQLite / PostgreSQL / MySQL）

项目已在 `Cargo.toml` 与 `src/config/database.rs` 中同时内置 `sqlite`、`postgres` 与 `mysql` 支持，修改 `.env` 中的 `DB_CONNECTION` 与 `DATABASE_URL` 后重新执行 `laravel migrate --seed` 即可：

```dotenv
# SQLite（默认本地零配置体验）
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc

# PostgreSQL（官方生产环境首选）
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres:secret@127.0.0.1:5432/laravel_rust_admin

# MySQL 8+ / MariaDB
DB_CONNECTION=mysql
DATABASE_URL=mysql://root:secret@127.0.0.1:3306/laravel_rust_admin
```

---

## 常用运维与质量检查命令

```bash
# 查看全部后台路由与中间件
laravel route:list --path=admin

# 命令行应急重置管理员密码并强制下线其所有历史会话
laravel admin:reset-password
laravel admin:reset-password --username=admin --password=new-password-123

# 运行全量 Rust 自动化测试（内存 SQLite 隔离运行，覆盖会话隔离、限流、多端踢出、RBAC 越权与加密审计）
cargo test
cargo clippy --all-targets
cargo fmt --check

# 前端 TypeScript 类型检查与 Vite Plus 代码规范校验
npm run types:check
npm run check
```

---

## 生产环境原生构建

构建前端静态资源后，通过 Cargo 编译开启全量优化的原生可执行程序：

```bash
npm run build
cargo build --release

# 生产服务器执行数据库迁移并启动服务
./target/release/laravel-rust-admin migrate --force
./target/release/laravel-rust-admin
```

---

## 目录结构

```text
├── database/
│   ├── migrations/        # 前向数据库 Schema 迁移（users, cache, jobs, admin_* 核心治理表）
│   └── seeders/           # 超管账号、示范角色与 RBAC 菜单按钮权限树种子
├── resources/
│   ├── css/               # Tailwind CSS v4 主题变量与多主题色预设
│   ├── js/                # Inertia v3 + React 19 + TypeScript (shadcn/ui 风格) 前端源码
│   └── views/app.html     # MiniJinja 根模板与主题初始化脚本
├── src/
│   ├── adminauth/         # 后台物理隔离 Session/Cookie 守卫、多端会话管理、RBAC 解析与脱敏审计中间件
│   ├── app.rs             # 框架核心装配（迁移、前台认证、路由、Web 中间件栈）
│   ├── config/            # 配置模块（database, cors, services）
│   ├── console/           # 自定义终端命令（admin:reset-password, inspire）与定时任务
│   ├── http/
│   │   ├── handlers/admin/# 后台业务处理器（sessions, dashboard, profile, users, roles, menus, settings, dictionaries, media, audits）
│   │   └── middleware/    # HandleInertiaRequests 共享 Props 与自定义错误页集成
│   ├── models/            # 强类型 ORM 模型、关联关系、超管保护 Hooks 与测试工厂
│   ├── policies/          # 基于 #[policy] 的编译期类型安全授权策略
│   ├── queryutil.rs       # 安全的分页与排序字段白名单工具
│   ├── routes/            # 路由组定义（web.rs, admin.rs, api.rs, channels.rs）
│   └── settings.rs        # 基于缓存与 AES-256 加密落库的动态系统配置服务
└── tests/                 # 端到端 #[laravel::test] HTTP 与命令行特性测试套件
```

---

## 开源协议

本项目基于 [MIT License](./LICENSE) 开源。
