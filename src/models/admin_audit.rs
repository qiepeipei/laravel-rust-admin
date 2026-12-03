use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::AdminUser;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum LoginLogStatus {
    Success,
    Failed,
    Throttled,
}

#[model]
pub struct AdminLoginLog {
    pub id: i64,
    pub admin_user_id: Option<i64>,
    pub username: String,
    pub status: LoginLogStatus,
    pub reason: Option<String>,
    pub ip_address: Option<String>,
    #[default]
    pub device_name: String,
    pub user_agent: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "admin_user_id")]
    pub admin_user: BelongsTo<Option<AdminUser>>,
}

#[model]
pub struct AdminAuditLog {
    pub id: i64,
    pub admin_user_id: Option<i64>,
    pub username: String,
    pub module: String,
    pub action: String,
    pub method: String,
    pub path: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    #[default]
    pub status_code: i32,
    #[default]
    pub duration_ms: i64,
    pub request_payload: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "admin_user_id")]
    pub admin_user: BelongsTo<Option<AdminUser>>,
}
