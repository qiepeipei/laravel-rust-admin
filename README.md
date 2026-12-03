<div align="center">

# Laravel Rust Admin

**A modern, batteries-included open-source admin panel starter kit built on official [Laravel for Rust](https://laravel.com/rust/docs).**

[![Rust Version](https://img.shields.io/badge/Rust-1.99+-DEA584?logo=rust&logoColor=black)](https://www.rust-lang.org/)
[![Laravel Rust](https://img.shields.io/badge/Laravel_Rust-v0.1+-FF2D20?logo=laravel&logoColor=white)](https://laravel.com/rust/docs)
[![Inertia v3](https://img.shields.io/badge/Inertia-v3-9553E9)](https://inertiajs.com/)
[![React 19](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](https://react.dev/)
[![Tailwind CSS v4](https://img.shields.io/badge/Tailwind_CSS-v4-06B6D4?logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![License: MIT](https://img.shields.io/badge/License-MIT-10B981.svg)](./LICENSE)

**English** | [简体中文](./README.zh-CN.md)

</div>

---

## Overview

**Laravel Rust Admin** is a production-ready full-stack management system starter kit powered by **Rust 1.99+**, **Laravel for Rust**, **Inertia v3**, **React 19**, **TypeScript**, and **Tailwind CSS v4** (`shadcn/ui` design language). It compiles to a memory-safe native binary with physically isolated admin authentication, real-time multi-device session control, fine-grained RBAC permissions, dark/light mode, bilingual UI (`EN / 中文`), and built-in AI coding agent skills.

## Key Features

- **Native Full-Stack, Zero API Boilerplate** — Built directly on Laravel for Rust's Tokio + Axum HTTP foundation with Inertia v3, React 19, TypeScript, and Vite Plus (Rolldown) for sub-second frontend builds without maintaining a duplicated REST glue layer.
- **Physically Isolated Admin Guard (`src/adminauth`)** — Dedicated `admin_users` table and isolated Session / Remember-Cookie guard, leaving Laravel's default `users` table and `auth.session::<model::Users<User>>()` clean for customer-facing web and API features.
- **Multi-Device Session Tracking & Instant Kickout (`admin_sessions`)**
  - Tracks active browser/OS, IP address, and last active timestamp per device;
  - Supports **single-device kickout** and **one-click logout of all other devices** from the personal security center;
  - Rotates SHA-256 password-hash fingerprints (`admin-pwd-fp:`) in constant time (`subtle::ConstantTimeEq`) on password change or account suspension so other active sessions are invalidated on their very next request;
  - Enables Inertia `encrypt_history(true)` and `clear_history()` to prevent browser "Back" button data leaks after signing out.
- **3-in-1 RBAC Permission Tree** — Unified hierarchical model for **Directories**, **Page Menus**, and **Button Permission Codes**, backed by transactional `.sync(...)`, compile-time type-safe `#[policy]` policies (`AdminUserPolicy`, `AdminRolePolicy`), built-in super-admin protection `Hooks`, and `<Can permission="...">` React guards.
- **Security Audit Center (`admin_audit_logs` & `admin_login_logs`)** — Non-intrusive `audit_logger` middleware automatically captures mutating admin actions with latency, HTTP status, and recursively redacted request JSON snapshots (including custom `secret` settings), paired with full login attempt & dynamic rate-limit tracking.
- **Dynamic Settings & Data Dictionaries** — Grouped runtime configuration (`src/settings.rs`) backed by `laravel::cache::remember` and **AES-256 encrypted secrets** (`laravel::crypt`), plus a split-pane Data Dictionary manager with live badge previews.
- **Media Library & Asset Picker (`admin_attachments`)** — Unified attachment management built on `laravel::storage` (local `public` disk or S3 / R2 / MinIO / Laravel Cloud Object Storage) with content-sniffed extension checks and a reusable `<MediaPickerModal />` component.
- **Instant Bilingual UI (`EN / 中文`) & `⌘K` Command Palette** — Zero-reload reactive English / Simplified Chinese switching across navigation and pages, plus a keyboard-first `Ctrl/⌘ + K` global menu & quick-action search palette.
- **Multi-Database Drivers Out of the Box** — Ships with **SQLite**, **PostgreSQL**, and **MySQL / MariaDB** SQLx drivers enabled out of the box, defaulting to zero-config local SQLite (`storage/app/database.sqlite`) and switchable via `DB_CONNECTION` + `DATABASE_URL`.
- **AI-Ready Architecture** — Includes `AGENTS.md` and `.agents/skills/` (with a dedicated `admin-panel` skill) so AI coding agents automatically follow your RBAC, safe sorting, and UI conventions when building new modules.

---

## Requirements

- **Rust** `1.99+` (`rustup` stable toolchain; on Windows, Visual Studio C++ Build Tools / MSVC)
- **Node.js** `22.18+` / `24.11+` / `26+`
- **Laravel CLI** *(optional — every command can also be run directly via `cargo run -- <command>`; see [Laravel for Rust Installation](https://laravel.com/rust/docs/installation))*

```bash
# Install Laravel CLI on macOS / Linux
curl -fsSL https://laravel.com/rust/install.sh | sh

# Install Laravel CLI on Windows PowerShell
irm https://laravel.com/rust/install.ps1 | iex
```

---

## Quick Start

By default, `.env.example` uses local **SQLite** (`storage/app/database.sqlite`), so you can launch immediately without installing an external database server:

```bash
# 1. Clone the repository and install frontend dependencies
git clone https://github.com/qiepeipei/laravel-rust-admin.git
cd laravel-rust-admin
cp .env.example .env
npm install

# 2. Generate APP_KEY and run migrations with RBAC seeders
laravel key:generate
laravel migrate:fresh --seed
# (Or without Laravel CLI: cargo run -- key:generate && cargo run -- migrate:fresh --seed)

# 3. Start the full-stack hot-reload dev server (Rust Web + Queue + Vite Plus)
npm run dev
```

Visit **`http://localhost:8000/admin`** in your browser and sign in with one of the seeded demo accounts:

| Role | Username | Password | Access Scope |
| :--- | :--- | :--- | :--- |
| **Super Admin** | `admin` | `password` | Full access to all menus and actions (`*`, protected from deletion) |
| **Operator** | `operator` | `password` | Can view modules and create/edit admin users, dicts & media; destructive deletes & role edits are restricted |

---

## Switching Databases (SQLite / PostgreSQL / MySQL)

`database-sqlite`, `database-postgres`, and `database-mysql` Cargo features are all enabled in `Cargo.toml` and configured in `src/config/database.rs`. Update `DB_CONNECTION` and `DATABASE_URL` in `.env`, then run `laravel migrate --seed`:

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

## CLI & Quality Commands

```bash
# Inspect all registered /admin routes and middleware
laravel route:list --path=admin

# Reset an admin user's password and revoke all active sessions via CLI
laravel admin:reset-password
laravel admin:reset-password --username=admin --password=new-password-123

# Run the Rust feature test suite (in-memory SQLite, auth isolation, rate limits, multi-device kickout, RBAC 403)
cargo test
cargo clippy --all-targets
cargo fmt --check

# Run TypeScript typecheck and Vite Plus lint/format checks
npm run types:check
npm run check
```

---

## Production Build

Compile your frontend assets and build an optimized native release binary:

```bash
npm run build
cargo build --release

# Run migrations and start the production server
./target/release/laravel-rust-admin migrate --force
./target/release/laravel-rust-admin
```

---

## Project Structure

```text
├── database/
│   ├── migrations/        # Forward-only schema migrations (users, cache, jobs, admin_* tables)
│   └── seeders/           # Default super-admin, demo roles & RBAC menu/button permission tree seeders
├── resources/
│   ├── css/               # Tailwind CSS v4 theme variables & accent presets
│   ├── js/                # Inertia v3 + React 19 + TypeScript (shadcn/ui style) frontend source
│   └── views/app.html     # MiniJinja root Inertia HTML shell
├── src/
│   ├── adminauth/         # Isolated admin Session/Cookie guard, multi-device sessions, RBAC & audit logger
│   ├── app.rs             # Application builder (migrations, foreground auth, routing, web middleware)
│   ├── config/            # Typed config sections (database, cors, services)
│   ├── console/           # Custom console commands (admin:reset-password, inspire) & schedule
│   ├── http/
│   │   ├── handlers/admin/# Admin HTTP handlers (sessions, dashboard, profile, users, roles, menus, settings, dictionaries, media, audits)
│   │   └── middleware/    # HandleInertiaRequests shared props & error page integration
│   ├── models/            # Typed ORM models, relationships, protection Hooks & model factories
│   ├── policies/          # Compile-time #[policy] authorization policies
│   ├── queryutil.rs       # Safe pagination & column allow-list sorting helpers
│   ├── routes/            # Route groups (web.rs, admin.rs, api.rs, channels.rs)
│   └── settings.rs        # Cached runtime settings with AES-256 encryption at rest
└── tests/                 # End-to-end #[laravel::test] HTTP & CLI feature tests
```

---

## License

Released under the [MIT License](./LICENSE).
