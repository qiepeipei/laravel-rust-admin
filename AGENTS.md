# Laravel for Rust Application

This is a full-stack Laravel for Rust admin starter kit (`laravel-rust-admin`) with an Inertia v3 + React 19 + TypeScript + Tailwind CSS v4 frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, foreground auth, routing, and web middleware (`adminauth::resolve_session` + `HandleInertiaRequests`).
- `src/adminauth/` — Physically isolated `/admin` authentication guard, multi-device session manager (`admin_sessions`), RBAC permission/menu tree resolver, and automatic redacting `audit_logger` middleware.
- `src/filestore.rs` — Universal S3v4 / R2 / OSS / Local dynamic storage router, avatar reference codec, and live connectivity probe engine.
- `src/settings.rs` — Runtime dynamic configuration service (`admin_settings`) backed by `laravel::cache::remember` and `laravel::crypt` AES-256 encryption at rest.
- `src/policies/` — Compile-time typed `#[policy]` authorization policies (`AdminUserPolicy`, `AdminRolePolicy`).
- `src/queryutil.rs` — Safe pagination clamping and allow-listed column sorting helpers.
- `src/routes/` — Route definitions (`web.rs`, `admin.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource (`welcome.rs` and `admin/*`).
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests` sharing `/admin` user, menu tree, permissions, and flash messages).
- `src/models/` — Database models, relationships, protection `Hooks`, and factories.
- `src/config/` — Application configuration sections (`cors.rs`, `database.rs`, `services.rs`).
- `src/console/` — Console commands and scheduled tasks (including `admin:reset-password`).
- `database/migrations/` — Forward-only schema migrations (`users`, `cache`, `jobs`, `admin_*` RBAC & P0 governance tables).
- `database/seeders/` — Database seeders (`seeders::database` and `seeders::admin`).
- `resources/js/pages/` — Inertia React page components (`Welcome.tsx`, `Error.tsx`, and `Admin/**`).
- `tests/` — End-to-end HTTP feature and CLI tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test admin_rbac`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list --path=admin`, `laravel list`, `laravel migrate:fresh --seed`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first (`https://laravel.com/rust/docs`). Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Keep `/admin` authentication physically isolated through `crate::adminauth` (`adminauth::current().await`) rather than mixing foreground `User` sessions with `AdminUser` sessions.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). Remember body-consuming extractors (`Valid<T>`, `ValidRequest<T>`, `Request`) must always be the last parameter in a handler signature.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`storage::fake`, `queue::fake`, `mail::fake`, etc.), and verify changes with real `#[laravel::test]` feature tests.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `admin-panel` — Building `/admin` RBAC modules with `adminauth` physical session isolation, `queryutil` column allow-lists, and `AdminLayout` React components.
