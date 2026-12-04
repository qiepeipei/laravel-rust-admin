<div align="center">

# Laravel Rust Admin (`laravel-rust-admin`)

**基于官方 [Laravel for Rust](https://laravel.com/rust/docs) 打造的现代化、开箱即用 Rust 语言 RBAC 后台管理系统与全栈脚手架。**

[![Rust Version](https://img.shields.io/badge/Rust-1.99+-DEA584?logo=rust&logoColor=black)](https://www.rust-lang.org/)
[![Laravel for Rust](https://img.shields.io/badge/Laravel_for_Rust-v0.1+-FF2D20?logo=laravel&logoColor=white)](https://laravel.com/rust/docs)
[![Inertia v3](https://img.shields.io/badge/Inertia.js-v3-9553E9)](https://inertiajs.com/)
[![React 19](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](https://react.dev/)
[![Tailwind CSS v4](https://img.shields.io/badge/Tailwind_CSS-v4-06B6D4?logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![S3 & OSS](https://img.shields.io/badge/Storage-Local_%7C_R2_%7C_OSS_%7C_COS_%7C_S3-F38020?logo=cloudflare&logoColor=white)](#通用-s3--oss-云存储动态切流)
[![License: MIT](https://img.shields.io/badge/License-MIT-10B981.svg)](./LICENSE)

[English](./README.md) | **简体中文**

</div>

<br />

<p align="center">
  <img src="./docs/screenshots/dashboard-zh.png" alt="Laravel Rust Admin (laravel-rust-admin) 中文工作台预览 — 基于官方 Laravel for Rust、Inertia v3、React 19 与 Tailwind CSS v4 的开源 Rust RBAC 后台管理系统" width="100%" />
</p>

---

## 项目简介

**Laravel Rust Admin**（`laravel-rust-admin`）是一套面向生产环境的 **Rust 全栈中后台管理系统模板**，直接构建于官方 **[Laravel for Rust](https://laravel.com/rust/docs)**（`laravel-rust`）、**Inertia.js v3**、**React 19**、**TypeScript**、**Radix UI（`shadcn/ui` 风格）**、**Recharts** 与 **Tailwind CSS v4** 之上。

告别传统 Rust Web 开发中繁琐的底层库拼装与前后端双份接口胶水代码，`laravel-rust-admin` 支持**内存安全的原生二进制编译部署**，并开箱内置企业级后台治理能力：

- 前后台物理隔离的 `/admin` 认证守卫与多终端在线会话实时踢出
- 目录、页面路由、按钮动作码三合一的细粒度 **RBAC 权限树**
- 无侵入式 **安全登录日志与写操作脱敏审计中心**（支持右侧滑出载荷抽屉检视）
- **AES-256 加密落盘的动态系统配置**与分栏式**数据字典管理**
- 零重启热切换的**通用 S3 协议对象存储**（兼容 Cloudflare R2、阿里云 OSS、腾讯云 COS、AWS S3、MinIO）
- 毫秒级 **`EN / 中文` 实时双语切换**、**5 套动态品牌主题色**、零闪烁暗黑模式与 `Ctrl/⌘ + K` 全局命令面板

---

## 核心功能矩阵

| 功能模块 | 核心亮点 |
| :--- | :--- |
| **前后台物理隔离 (`src/adminauth`)** | 独立 `admin_users` 与 `admin_sessions` 表及专属守卫，完整保留框架原生 `users` 表供前台 C 端与 API 业务自由扩展，彻底杜绝越权串号。 |
| **多端会话追踪与精准踢出** | 实时感知每台登录终端的浏览器/OS、IP 与活跃时间；支持单设备精准吊销、一键踢出其他所有设备、常量时间改密哈希指纹自动轮换及 Inertia `encrypt_history` 防后退泄密。 |
| **三合一 RBAC 权限树** | 统一树形结构维护「目录分组 · 页面菜单 · 按钮权限码」，后端编译期类型安全策略 `#[policy]` 与前端 `<Can permission="...">` 双重闭环，内置超管防删保护 `Hooks`。 |
| **全链路安全审计中心** | `audit_logger` 中间件自动拦截记录后台所有写操作的方法、耗时、状态码及 JSON 快照，自动递归脱敏密码、Token、API Key 与自定义加密参数，并提供历史日志按天清理。 |
| **动态配置与数据字典** | 基于 `laravel::cache::remember` 缓存加速读取，敏感配置通过 `laravel::crypt` 自动执行 **AES-256 密文落盘**；配备左分类、右枚举项的分栏式字典与徽标预览。 |
| **通用 S3 / OSS 媒体中心** | 支持本地 `public` 磁盘与任意 S3v4 对象存储（**Cloudflare R2、阿里云 OSS、腾讯云 COS、华为云 OBS、AWS S3、MinIO**）后台一键测速探针与热切流，媒体库与管理员头像上传自动走云端。 |
| **现代 SaaS 视觉与图表工作台** | 悬浮内嵌式（Sidebar Inset）立体布局、Recharts 近 7 日趋势面积图与规模分布柱状图、Radix UI 浮层下拉与 Switch 开关、5 套品牌色实时切换及 `⌘K` 快捷指令。 |
| **多数据库驱动开箱即用** | 默认启用零外部依赖的本地 **SQLite**（克隆即跑），修改 `.env` 即可无缝切换至 **PostgreSQL** 或 **MySQL / MariaDB**。 |

---

## 环境要求

- **Rust** `1.99+`（通过 `rustup` 安装稳定版工具链；Windows 环境需安装 Visual Studio C++ Build Tools / MSVC）
- **Node.js** `22.18+` / `24.11+` / `26+`
- **Laravel CLI** *(可选，所有命令也可直接通过 `cargo run -- <command>` 执行；详见 [Laravel for Rust 安装文档](https://laravel.com/rust/docs/installation))*

```bash
# macOS / Linux 安装 Laravel CLI
curl -fsSL https://laravel.com/rust/install.sh | sh

# Windows PowerShell 安装 Laravel CLI
irm https://laravel.com/rust/install.ps1 | iex
```

---

## 30 秒快速启动

项目默认使用零外部服务依赖的本地 **SQLite**（`storage/app/database.sqlite`），无需预先安装数据库服务即可直接体验：

```bash
# 1. 克隆仓库并安装前端依赖
git clone https://github.com/qiepeipei/laravel-rust-admin.git
cd laravel-rust-admin
cp .env.example .env
npm install

# 2. 生成应用加密密钥并执行数据库迁移与 RBAC 初始种子
laravel key:generate
laravel migrate:fresh --seed
# （若未安装 Laravel CLI，也可直接执行：cargo run -- key:generate && cargo run -- migrate:fresh --seed）

# 3. 一键启动全栈热重载服务（Rust Web + 队列 Worker + Vite Plus）
npm run dev
```

浏览器访问 **`http://localhost:8000/admin`**，可使用内置演示账号一键填充登录：

| 演示身份 | 登录账号 | 默认密码 | 权限说明 |
| :--- | :--- | :--- | :--- |
| **超级管理员** | `admin` | `password` | 拥有全站菜单与全部操作权限（`*`，内置防误删保护） |
| **系统运营** | `operator` | `password` | 可管理管理员、数据字典与上传媒体资产，限制高危删除与角色变更 |

---

## 通用 S3 / OSS 云存储动态切流

无需修改环境变量或重启 Rust 进程，直接进入后台 **`/admin/settings` → 「上传与对象存储 (OSS)」** 即可启用云存储：

1. 将全局存储驱动切换为 **「通用 S3 对象存储 (OSS)」**；
2. 点击顶部快捷模板（**Cloudflare R2 / 阿里云 OSS / 腾讯云 COS / AWS S3 / MinIO**），填入 **Endpoint**（支持直接粘贴末尾带 `/bucket` 的 R2 控制台地址，系统自动拆解桶名并适配 Path-Style）、**Bucket**、**Access Key ID**、**Secret Access Key**（自动 AES-256 加密存储）及 **公开访问 / CDN 域名**；
3. 点击 **「测试 S3 / OSS 连通性与读写」** 验证桶写入签名与外链预览，通过后点击保存，全站媒体库、选择器弹窗与个人头像上传即刻自动切流至 OSS。

---

## 切换数据库（SQLite / PostgreSQL / MySQL）

项目已在 `Cargo.toml` 与 `src/config/database.rs` 中同时开启 `sqlite`、`postgres` 与 `mysql` 驱动支持，修改 `.env` 中的 `DB_CONNECTION` 与 `DATABASE_URL` 后执行 `laravel migrate --seed` 即可切换：

```dotenv
# SQLite（默认零配置本地开发）
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc

# PostgreSQL（官方生产环境推荐）
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres:secret@127.0.0.1:5432/laravel_rust_admin

# MySQL 8+ / MariaDB
DB_CONNECTION=mysql
DATABASE_URL=mysql://root:secret@127.0.0.1:3306/laravel_rust_admin
```

---

## 常用运维与自动化测试命令

```bash
# 查看全部后台路由与权限中间件
laravel route:list --path=admin

# 命令行应急重置管理员密码并强制下线其所有在线终端
laravel admin:reset-password --username=admin --password=new-password-123

# 运行全套 Rust 端到端特性测试（含前后台隔离、多端互踢、RBAC、审计脱敏与模拟 S3v4 上传测试）
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check

# 运行前端 TypeScript 类型检查与 Vite Plus (Oxlint + Oxfmt) 规范校验
npm run types:check
npm run check
```

---

## 生产环境原生单文件编译部署

打包前端静态资源后，通过 Cargo 编译生成开启全量优化的原生可执行程序：

```bash
npm run build
cargo build --release

./target/release/laravel-rust-admin migrate --force
./target/release/laravel-rust-admin
```

---

## 目录结构

```text
├── database/              # 前向 Schema 迁移与默认角色/菜单/配置/字典种子
├── docs/screenshots/      # 中英文后台工作台 Retina 高清实景预览图
├── resources/
│   ├── css/               # Tailwind CSS v4 主题变量与 5 套品牌色预设
│   ├── js/                # Inertia v3 + React 19 + Radix UI + Recharts + Tailwind v4 前端源码
│   └── views/app.html     # MiniJinja 根模板与防闪烁主题初始化脚本
├── src/
│   ├── adminauth/         # 物理隔离后台守卫、多端会话管控、RBAC 解析与脱敏审计中间件
│   ├── app.rs             # 框架核心装配（迁移、前台认证、路由、Web 中间件栈）
│   ├── config/            # 配置模块（database, cors, services）
│   ├── console/           # 自定义命令行工具（admin:reset-password）与定时任务
│   ├── filestore.rs       # 通用 S3v4 / R2 / OSS / 本地动态存储路由与连通性探针引擎
│   ├── http/handlers/     # 后台模块处理器（dashboard, users, roles, menus, settings, dicts, media, audits, profile）
│   ├── http/middleware/   # HandleInertiaRequests 共享 Props 与自定义错误页集成
│   ├── models/            # 强类型 ORM 模型、关联定义、超管防删 Hooks 与测试工厂
│   ├── policies/          # 基于 #[policy] 的编译期类型安全授权策略
│   ├── queryutil.rs       # 白名单字段安全排序与分页工具
│   ├── routes/admin.rs    # /admin 路由组与细粒度权限中间件绑定
│   └── settings.rs        # 带缓存与透明 AES-256 解密的动态系统配置服务
└── tests/                 # 全栈 #[laravel::test] HTTP 集成测试与 S3 OSS 协议回归测试套件
```

---

## 检索关键词（Topics）

`laravel-rust` · `laravel-rust-admin` · `rust后台管理系统` · `rust-admin` · `rbac权限管理` · `inertiajs` · `react19` · `tailwindcss-v4` · `shadcn-ui` · `cloudflare-r2` · `s3对象存储`

## 开源协议

本项目基于 [MIT License](./LICENSE) 协议开源。
