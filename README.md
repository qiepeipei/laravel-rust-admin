<div align="center">

# Laravel Rust Admin (`laravel-rust-admin`)

**A modern, batteries-included open-source Rust RBAC admin panel & dashboard starter kit built on official [Laravel for Rust](https://laravel.com/rust/docs).**

[![Rust Version](https://img.shields.io/badge/Rust-1.99+-DEA584?logo=rust&logoColor=black)](https://www.rust-lang.org/)
[![Laravel for Rust](https://img.shields.io/badge/Laravel_for_Rust-v0.1+-FF2D20?logo=laravel&logoColor=white)](https://laravel.com/rust/docs)
[![Inertia v3](https://img.shields.io/badge/Inertia.js-v3-9553E9)](https://inertiajs.com/)
[![React 19](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](https://react.dev/)
[![Tailwind CSS v4](https://img.shields.io/badge/Tailwind_CSS-v4-06B6D4?logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![S3 & R2 Ready](https://img.shields.io/badge/Storage-Local_%7C_S3_%7C_R2_%7C_OSS-F38020?logo=cloudflare&logoColor=white)](#universal-s3--oss-object-storage)
[![License: MIT](https://img.shields.io/badge/License-MIT-10B981.svg)](./LICENSE)

**English** | [简体中文 (Simplified Chinese)](./README.zh-CN.md)

</div>

<br />

<p align="center">
  <img src="./docs/screenshots/dashboard-en.png" alt="Laravel Rust Admin (laravel-rust-admin) Dashboard Overview — Rust RBAC Admin Panel built with Laravel for Rust, Inertia v3, React 19, and Tailwind CSS v4" width="100%" />
</p>

---

## What is Laravel Rust Admin?

**Laravel Rust Admin** (`laravel-rust-admin`) is a production-ready, full-stack **Rust admin panel and back-office management template** built natively on the official **[Laravel for Rust](https://laravel.com/rust/docs)** framework (`laravel-rust`), **Inertia.js v3**, **React 19**, **TypeScript**, **Radix UI (`shadcn/ui`)**, **Recharts**, and **Tailwind CSS v4**.

Unlike traditional Rust web projects that require stitching together separate HTTP routers, ORMs, auth crates, and duplicated SPA REST glue layers, `laravel-rust-admin` compiles into a **memory-safe native Rust binary** while delivering a SaaS-grade developer experience out of the box:

- Physically isolated `/admin` authentication guard & multi-device session revocation
- Fine-grained 3-in-1 **RBAC** permission tree (Directories, Routes & Action Buttons)
- Non-intrusive **Security & Operation Audit Logs** with automatic recursive secret redaction
- Runtime **AES-256 encrypted System Settings** & split-pane **Data Dictionaries**
- Zero-restart **Universal S3-Compatible Object Storage** (Cloudflare R2, AWS S3, Aliyun OSS, Tencent COS, MinIO)
- Real-time **English / 中文** bilingual UI switching, **5 live brand color themes**, Dark Mode & `Ctrl/⌘ + K` command palette

---

## Core Features

| Module | Highlights |
| :--- | :--- |
| **Isolated Admin Auth (`src/adminauth`)** | Dedicated `admin_users` & `admin_sessions` tables completely decoupled from foreground `users` (`auth.session::<model::Users<User>>()`), preventing cross-guard privilege leaks. |
| **Multi-Device Session Control** | Tracks device OS/browser, IP address, and last active timestamp; supports single-device kickout, one-click sign-out of other devices, constant-time password-fingerprint rotation, and Inertia `encrypt_history`. |
| **3-in-1 RBAC Governance** | Unified tree for **Directories**, **Page Menus**, and **Button Permission Codes**, enforced on both backend (`#[policy]` compile-time policies) and frontend (`<Can permission="...">`). |
| **Security Audit Center** | Automatic `audit_logger` middleware records HTTP method, route, latency, status code, and redacted JSON payloads (`[REDACTED]` for passwords, tokens, API keys & encrypted settings), plus login & rate-limit trails. |
| **Dynamic Settings & Dictionaries** | Cached key-value runtime configuration (`laravel::cache::remember`) with **AES-256 encryption at rest** (`laravel::crypt`), paired with a visual Data Dictionary enum & badge manager. |
| **Universal S3 / OSS Media Hub** | Switch live between local `public` disk and any S3v4 object store (**Cloudflare R2**, **AWS S3**, **Aliyun OSS**, **Tencent COS**, **Huawei OBS**, **MinIO**) with 1-click connectivity probing; routes both media uploads and admin avatars automatically. |
| **Modern SaaS UI & Telemetry** | Floating Sidebar-Inset layout, Recharts 7-day activity area & governance bar charts, Radix UI popovers/switches/drawers, 5 live accent presets, anti-FOUC dark mode, `EN / 中文` instant i18n, and `⌘K` palette. |
| **SQLite / PostgreSQL / MySQL** | Zero-config **SQLite** enabled by default for instant local startup; switch to **PostgreSQL** or **MySQL / MariaDB** via `.env` configuration. |

---

## Requirements

- **Rust** `1.99+` (`rustup` stable toolchain; on Windows, Visual Studio C++ Build Tools / MSVC)
- **Node.js** `22.18+` / `24.11+` / `26+`
- **Laravel CLI** *(optional — every command also runs directly via `cargo run -- <command>`; see [Laravel for Rust Installation](https://laravel.com/rust/docs/installation))*

```bash
# Install Laravel CLI on macOS / Linux
curl -fsSL https://laravel.com/rust/install.sh | sh

# Install Laravel CLI on Windows PowerShell
irm https://laravel.com/rust/install.ps1 | iex
```

---

## 30-Second Quick Start

By default, `laravel-rust-admin` uses local **SQLite** (`storage/app/database.sqlite`), so you can run it immediately with zero external database setup:

```bash
# 1. Clone the repository and install frontend dependencies
git clone https://github.com/qiepeipei/laravel-rust-admin.git
cd laravel-rust-admin
cp .env.example .env
npm install

# 2. Generate APP_KEY and run database migrations + RBAC seeders
laravel key:generate
laravel migrate:fresh --seed
# (Or without Laravel CLI: cargo run -- key:generate && cargo run -- migrate:fresh --seed)

# 3. Launch the full-stack hot-reload dev environment (Rust Web + Queue + Vite Plus)
npm run dev
```

Open **`http://localhost:8000/admin`** in your browser and sign in with the seeded demo accounts:

| Role | Username | Password | Access Scope |
| :--- | :--- | :--- | :--- |
| **Super Admin** | `admin` | `password` | Full wildcard access (`*`) across all modules; protected from deletion |
| **Operator** | `operator` | `password` | Can manage users, dictionaries, and media uploads; destructive deletes & role edits are restricted |

> Prefer Chinese UI? Click the **`中文 / EN`** toggle in the top-right header at any time — [view the Chinese dashboard preview in README.zh-CN.md](./README.zh-CN.md).

---

## Universal S3 / OSS Object Storage

Configure cloud storage directly in **`/admin/settings` → `Upload & S3 OSS`** without restarting the Rust server process:

1. Select **S3-Compatible OSS** as the global storage driver (`upload.driver = s3`).
2. Pick a quick provider preset (**Cloudflare R2**, **Aliyun OSS**, **Tencent COS**, **AWS S3**, or **MinIO**) and enter your **Endpoint**, **Bucket**, **Access Key ID**, **Secret Access Key** *(AES-256 encrypted in DB)*, and optional **Public / CDN URL** (e.g., `https://pub-xxxx.r2.dev`).
3. Click **Test S3 Connection** to run a live write/delete probe and preview the generated public URL, then click **Save Changes**. Every upload endpoint (Media Library, `<MediaPickerModal />`, and Profile Avatars) automatically routes to your bucket.

---

## Switching Databases (SQLite / PostgreSQL / MySQL)

`database-sqlite`, `database-postgres`, and `database-mysql` Cargo features are pre-enabled in `Cargo.toml` and configured in `src/config/database.rs`. Update `DB_CONNECTION` and `DATABASE_URL` in `.env`, then run `laravel migrate --seed`:

```dotenv
# SQLite (Default zero-config local setup)
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc

# PostgreSQL (Recommended for production)
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres:secret@127.0.0.1:5432/laravel_rust_admin

# MySQL 8+ / MariaDB
DB_CONNECTION=mysql
DATABASE_URL=mysql://root:secret@127.0.0.1:3306/laravel_rust_admin
```

---

## CLI & Automated Quality Suite

```bash
# List all /admin routes and attached middleware
laravel route:list --path=admin

# Emergency CLI password reset (rotates hash & revokes all active sessions)
laravel admin:reset-password --username=admin --password=new-password-123

# Run end-to-end Rust feature tests (guard isolation, multi-device kickout, RBAC, audit redaction, S3v4 OSS)
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check

# Run TypeScript typecheck and Vite Plus (Oxlint + Oxfmt) checks
npm run types:check
npm run check
```

---

## Production Native Binary Deployment

Compile your frontend assets and build an optimized native release binary:

```bash
npm run build
cargo build --release

./target/release/laravel-rust-admin migrate --force
./target/release/laravel-rust-admin
```

---

## Project Architecture

```text
├── database/              # Forward-only schema migrations & RBAC/dict/setting seeders
├── docs/screenshots/      # Retina HD Dashboard UI previews (English & Simplified Chinese)
├── resources/
│   ├── css/               # Tailwind CSS v4 theme variables & live brand accent presets
│   ├── js/                # Inertia v3 + React 19 + Radix UI + Recharts + Tailwind v4 frontend
│   └── views/app.html     # MiniJinja root Inertia HTML shell
├── src/
│   ├── adminauth/         # Physically isolated admin guard, multi-device sessions, RBAC & audit_logger
│   ├── app.rs             # Application wiring (migrations, foreground auth, routing, web middleware)
│   ├── config/            # Typed config sections (database, cors, services)
│   ├── console/           # Custom Artisan-style CLI commands (admin:reset-password) & schedule
│   ├── filestore.rs       # Universal S3v4 / R2 / OSS / Local dynamic storage router & probe engine
│   ├── http/handlers/     # Resource handlers (dashboard, users, roles, menus, settings, dicts, media, audits, profile)
│   ├── http/middleware/   # HandleInertiaRequests shared props & error page integration
│   ├── models/            # Typed ORM models, relationships, protected-record Hooks & factories
│   ├── policies/          # Compile-time #[policy] authorization policies
│   ├── queryutil.rs       # Column allow-list sorting & pagination helpers
│   ├── routes/admin.rs    # /admin route group & RBAC middleware bindings
│   └── settings.rs        # Cached runtime settings reader with transparent AES-256 decryption
└── tests/                 # Full-stack #[laravel::test] HTTP feature & S3 OSS regression tests
```

---

## Keywords & Topics

`laravel-rust` · `laravel-rust-admin` · `rust-admin` · `rust-admin-panel` · `rbac-dashboard` · `inertiajs-react` · `tailwindcss-v4` · `shadcn-ui` · `cloudflare-r2` · `s3-storage`

## License

Released under the [MIT License](./LICENSE).
