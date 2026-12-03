use std::collections::HashMap;

use laravel::db::{self, Driver};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::adminauth;
use crate::models::{
    AdminAttachment, AdminAuditLog, AdminDictItem, AdminLoginLog, AdminMenu, AdminRole, AdminSession, AdminSetting,
    AdminStatus, AdminUser, MenuType,
};

#[derive(Serialize)]
pub struct OnlineSessionItem {
    pub id: i64,
    pub admin_name: String,
    pub username: String,
    pub device_name: String,
    pub ip_address: String,
    pub last_active_at: Timestamp,
    pub is_current: bool,
}

#[derive(Serialize)]
pub struct DailyTrendPoint {
    pub date: String,
    pub logins: usize,
    pub operations: usize,
}

#[derive(Serialize)]
pub struct RecentAuditItem {
    pub id: i64,
    pub username: String,
    pub module: String,
    pub method: String,
    pub path: String,
    pub status_code: i32,
    pub duration_ms: i64,
    pub created_at: Timestamp,
}

pub async fn show() -> laravel::Result<Page> {
    adminauth::authorize("admin.dashboard.view").await?;

    let now = laravel::now();
    let now_ts = now.timestamp();

    let total_admins = AdminUser::query().count().await?;
    let active_admins = AdminUser::query()
        .filter(AdminUser::status.eq(AdminStatus::Active))
        .count()
        .await?;
    let total_roles = AdminRole::query().count().await?;

    let all_menus = AdminMenu::all().await?;
    let total_menus = all_menus.len();
    let mut dir_count = 0_usize;
    let mut page_menu_count = 0_usize;
    let mut button_perm_count = 0_usize;
    for m in &all_menus {
        match m.menu_type {
            MenuType::Directory => dir_count += 1,
            MenuType::Menu => page_menu_count += 1,
            MenuType::Button => button_perm_count += 1,
        }
    }

    let online_count = AdminSession::query()
        .filter(AdminSession::expires_at.gt(now_ts))
        .count()
        .await?;
    let media_count = AdminAttachment::query().count().await?;
    let audit_count = AdminAuditLog::query().count().await?;
    let dict_count = AdminDictItem::query().count().await?;
    let setting_count = AdminSetting::query().count().await?;

    let today_start = now.start_of_day()?;
    let seven_days_ago = today_start.minus(6.days());
    let cutoff = seven_days_ago.minus(1.second()).timestamp();

    let login_rows = AdminLoginLog::query()
        .filter(AdminLoginLog::created_at.gt(cutoff))
        .get()
        .await?;
    let audit_rows = AdminAuditLog::query()
        .filter(AdminAuditLog::created_at.gt(cutoff))
        .get()
        .await?;

    let mut login_buckets: HashMap<String, usize> = HashMap::with_capacity(7);
    for row in &login_rows {
        let key = row.created_at.format("%m-%d");
        *login_buckets.entry(key).or_insert(0) += 1;
    }

    let mut audit_buckets: HashMap<String, usize> = HashMap::with_capacity(7);
    for row in &audit_rows {
        let key = row.created_at.format("%m-%d");
        *audit_buckets.entry(key).or_insert(0) += 1;
    }

    let mut trend_series = Vec::with_capacity(7);
    for i in 0_i64..7 {
        let day = seven_days_ago.plus(i.days());
        let key = day.format("%m-%d");
        trend_series.push(DailyTrendPoint {
            logins: login_buckets.get(&key).copied().unwrap_or(0),
            operations: audit_buckets.get(&key).copied().unwrap_or(0),
            date: key,
        });
    }

    let recent_audits_raw = AdminAuditLog::query()
        .order_by(AdminAuditLog::id.desc())
        .limit(5)
        .get()
        .await?;
    let recent_audits: Vec<RecentAuditItem> = recent_audits_raw
        .into_iter()
        .map(|a| RecentAuditItem {
            id: a.id,
            username: a.username,
            module: a.module,
            method: a.method,
            path: a.path,
            status_code: a.status_code,
            duration_ms: a.duration_ms,
            created_at: a.created_at,
        })
        .collect();

    let recent_sessions = AdminSession::query()
        .filter(AdminSession::expires_at.gt(now_ts))
        .with(AdminSession::admin_user)
        .order_by(AdminSession::last_active_at.desc())
        .limit(6)
        .get()
        .await?;

    let current_sess_id = adminauth::current_session().await.map(|s| s.id).unwrap_or(0);

    let items: Vec<OnlineSessionItem> = recent_sessions
        .into_iter()
        .map(|s| {
            let ip = s.ip_address.filter(|v| !v.is_empty()).unwrap_or_else(|| "-".to_owned());
            let (admin_name, username) = match s.admin_user.try_loaded() {
                Some(u) => (u.name.clone(), u.username.clone()),
                None => ("未知管理员".to_owned(), "-".to_owned()),
            };
            OnlineSessionItem {
                id: s.id,
                admin_name,
                username,
                device_name: s.device_name,
                ip_address: ip,
                last_active_at: s.last_active_at,
                is_current: s.id == current_sess_id,
            }
        })
        .collect();

    let driver_label = match db::default_connection().map(|c| c.driver()) {
        Ok(Driver::Sqlite) => "SQLite",
        Ok(Driver::Postgres) => "PostgreSQL",
        Ok(Driver::MySql) => "MySQL",
        Ok(Driver::MariaDb) => "MariaDB",
        _ => "SQL",
    };

    let rust_runtime = format!("Rust {}", env!("CARGO_PKG_RUST_VERSION"));
    let os_arch = format!("{}/{}", std::env::consts::OS, std::env::consts::ARCH);

    Ok(inertia::render(
        "Admin/Dashboard/Index",
        props! {
            stats => json!({
                "total_admins": total_admins,
                "active_admins": active_admins,
                "total_roles": total_roles,
                "total_menus": total_menus,
                "online_sessions": online_count,
                "total_media": media_count,
                "total_audit_logs": audit_count,
                "dir_count": dir_count,
                "page_menu_count": page_menu_count,
                "button_perm_count": button_perm_count,
                "dict_count": dict_count,
                "setting_count": setting_count,
            }),
            trendSeries => trend_series,
            recentAudits => recent_audits,
            recentSessions => items,
            systemInfo => json!({
                "laravel_version": laravel::VERSION,
                "rust_version": rust_runtime,
                "go_version": rust_runtime,
                "database_driver": driver_label,
                "os_arch": os_arch,
            }),
        },
    ))
}
