use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AdminAuditLog, AdminLoginLog, LoginLogStatus};
use crate::{adminauth, queryutil};

#[laravel::query]
pub struct AuditFilters {
    #[default]
    pub search: String,
    #[default]
    pub method: String,
    #[default]
    pub module: String,
    pub per_page: Option<u64>,
}

pub async fn operation_index(Query(filters): Query<AuditFilters>) -> laravel::Result<Page> {
    let per_page = queryutil::clamp_per_page(filters.per_page, 15, 100);

    let mut q = AdminAuditLog::query();
    if !filters.search.is_empty() {
        let term = &filters.search;
        q = q.filter(
            AdminAuditLog::username.contains(term)
                | AdminAuditLog::action.contains(term)
                | AdminAuditLog::path.contains(term),
        );
    }
    if !filters.method.is_empty() {
        q = q.filter(AdminAuditLog::method.eq(&filters.method));
    }
    if !filters.module.is_empty() {
        q = q.filter(AdminAuditLog::module.eq(&filters.module));
    }

    let logs = q
        .order_by(AdminAuditLog::id.desc())
        .paginate(per_page)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "Admin/Audits/Operations",
        props! {
            logs => logs,
            filters => json!({
                "search": filters.search,
                "method": filters.method,
                "module": filters.module,
            }),
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct PruneForm {
    #[serde(default)]
    #[validate(between(0, 3650))]
    pub keep_days: i64,
}

pub async fn prune_operations(Valid(form): Valid<PruneForm>) -> laravel::Result<Redirect> {
    adminauth::authorize("admin.audits.prune").await?;

    let mut q = AdminAuditLog::query();
    if form.keep_days > 0 {
        let cutoff = laravel::now().timestamp().minus((form.keep_days * 24).hours());
        q = q.filter(AdminAuditLog::created_at.lt(cutoff));
    }
    q.delete().await?;

    inertia::flash("toast", "过期操作审计日志已清理。")?;
    Ok(Redirect::back())
}

#[laravel::query]
pub struct LoginLogFilters {
    #[default]
    pub search: String,
    #[default]
    pub status: String,
    pub per_page: Option<u64>,
}

pub async fn login_index(Query(filters): Query<LoginLogFilters>) -> laravel::Result<Page> {
    let per_page = queryutil::clamp_per_page(filters.per_page, 15, 100);

    let mut q = AdminLoginLog::query();
    if !filters.search.is_empty() {
        let term = &filters.search;
        q = q.filter(
            AdminLoginLog::username.contains(term)
                | AdminLoginLog::ip_address.contains(term)
                | AdminLoginLog::device_name.contains(term),
        );
    }
    match filters.status.as_str() {
        "success" => q = q.filter(AdminLoginLog::status.eq(LoginLogStatus::Success)),
        "failed" => q = q.filter(AdminLoginLog::status.eq(LoginLogStatus::Failed)),
        _ => {}
    }

    let logs = q
        .order_by(AdminLoginLog::id.desc())
        .paginate(per_page)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "Admin/Audits/Logins",
        props! {
            logs => logs,
            filters => json!({
                "search": filters.search,
                "status": filters.status,
            }),
        },
    ))
}

pub async fn prune_logins(Valid(form): Valid<PruneForm>) -> laravel::Result<Redirect> {
    adminauth::authorize("admin.login_logs.prune").await?;

    let mut q = AdminLoginLog::query();
    if form.keep_days > 0 {
        let cutoff = laravel::now().timestamp().minus((form.keep_days * 24).hours());
        q = q.filter(AdminLoginLog::created_at.lt(cutoff));
    }
    q.delete().await?;

    inertia::flash("toast", "过期登录日志已清理。")?;
    Ok(Redirect::back())
}
