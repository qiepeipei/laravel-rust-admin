use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::AdminUser;

#[model]
pub struct AdminSession {
    pub id: i64,
    pub admin_user_id: i64,
    #[serde(skip)]
    pub token_hash: String,
    #[default]
    pub device_name: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub last_active_at: Timestamp,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "admin_user_id")]
    pub admin_user: BelongsTo<AdminUser>,
}

pub fn summarize_user_agent(ua: &str) -> String {
    if ua.trim().is_empty() {
        return "未知设备".to_owned();
    }
    let lower = ua.to_lowercase();

    let browser = if lower.contains("edg/") {
        "Edge"
    } else if lower.contains("chrome/") && !lower.contains("edg/") {
        "Chrome"
    } else if lower.contains("firefox/") {
        "Firefox"
    } else if lower.contains("safari/") && !lower.contains("chrome/") {
        "Safari"
    } else if lower.contains("curl/") {
        "cURL"
    } else {
        "Browser"
    };

    let os_name = if lower.contains("windows") {
        "Windows"
    } else if lower.contains("iphone") || lower.contains("ipad") {
        "iOS"
    } else if lower.contains("mac os x") || lower.contains("macintosh") {
        "macOS"
    } else if lower.contains("android") {
        "Android"
    } else if lower.contains("linux") {
        "Linux"
    } else {
        "Unknown OS"
    };

    format!("{browser} · {os_name}")
}
