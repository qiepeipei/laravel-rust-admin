---
name: admin-panel
description: Guides building new admin modules, RBAC permissions, isolated adminauth handlers, and shadcn/ui Inertia pages in laravel-rust-admin. Use when adding or modifying routes, handlers, models, or React pages under /admin.
---

# Developing Admin Modules in `laravel-rust-admin`

## Architecture Essentials

1. **Physical Guard Isolation (`crate::adminauth`)**
   - Foreground `models::User` uses Laravel's built-in `auth.session::<model::Users<User>>()` in `src/app.rs`.
   - Admin `models::AdminUser` uses `adminauth::resolve_session` (in `middleware.web` before `HandleInertiaRequests`) + `adminauth::authenticate` mounted on `/admin` in `src/routes/admin.rs`.
   - Read the signed-in admin via `adminauth::current().await` or `adminauth::require_current().await?` (never `request.user::<User>()`, which returns the foreground user).
   - Shared Inertia props on `/admin/*` are available under `admin.user`, `admin.menus`, `admin.permissions`, and `admin.copyright` via `useAdmin()` in `@/hooks/use-admin`.

2. **RBAC Menu & Button Permissions**
   - Permissions follow `<scope>.<resource>.<action>`, e.g. `admin.orders.view`, `admin.orders.create`, `admin.orders.update`, `admin.orders.delete`.
   - Protect `GET` index/show routes in `src/routes/admin.rs` with `.middleware(adminauth::require_permission("admin.<resource>.view"))`.
   - Protect `POST`/`PUT`/`DELETE` handlers or `ValidatesRequest::authorize` implementations with `adminauth::authorize("admin.<resource>.<action>").await?` or typed policies (`actor.authorize(AdminUserPolicy::delete, &target).await?`).
   - On the frontend, wrap action buttons in `<Can permission="admin.<resource>.<action>">...</Can>`.

3. **Safe Sorting & Pagination (`crate::queryutil`)**
   - Always pass user-supplied sort fields through `queryutil::resolve_sort(sort, direction, ALLOWED_SORT_COLUMNS, default_col, default_desc)` and map the returned static column name to typed `Model::column` expressions (`q.order_by(Model::created_at.desc())`).
   - Clamp `per_page` with `queryutil::clamp_per_page(filters.per_page, default, max)`.

4. **Audit Logging, Dynamic Settings, i18n & Media (`P0` Core)**
   - **Audit Logging**: `adminauth::audit_logger` middleware automatically records `POST`/`PUT`/`PATCH`/`DELETE` mutations into `admin_audit_logs` with recursive sensitive-field redaction (`password`, `secret`, `token`, `api_key`, plus any `admin_settings` key marked `is_encrypted = true`).
   - **System Settings**: Read runtime configuration via `settings::string("key", fallback).await`, `settings::int(...)`, or `settings::boolean(...)` (`crate::settings`). Secrets stored with `type = "secret"` are AES-256 encrypted at rest via `laravel::crypt` and cached via `laravel::cache::remember`; call `settings::invalidate().await` after mutating `admin_settings`.
   - **Bilingual UI (`EN / 中文`)**: Use `const { locale, t } = useI18n()` from `@/lib/i18n` (`t('中文文案', 'English text')`), and populate both `title` (Chinese) and `title_en` (English) when creating `admin_menus` entries.
   - **Media & Universal S3/OSS Uploads (`crate::filestore`)**: Always store uploaded files via `filestore::store_upload(&file, dir).await?`, resolve URLs via `filestore::resolve_url(disk, path).await`, and delete via `filestore::delete(disk, path).await` so all uploads automatically route through S3-compatible OSS (Cloudflare R2, Aliyun OSS, Tencent COS, AWS S3, MinIO) whenever `upload.driver = "s3"` is enabled in `/admin/settings`. On the frontend, reuse `<MediaPickerModal />` from `@/components/admin/MediaPickerModal`.

5. **Frontend Page Structure**
   - Place admin pages in `resources/js/pages/Admin/<Resource>/Index.tsx` and wrap them in `<AdminLayout title="..." breadcrumbs={[...]}>`.
   - Reuse UI primitives from `@/components/ui/primitives` (`Button`, `Input`, `Select`, `Badge`, `Card`, `Modal`, `FieldError`) and `@/components/admin/Pagination`.
