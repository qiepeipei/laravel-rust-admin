use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::AdminUser;

#[model]
pub struct AdminAttachment {
    pub id: i64,
    pub admin_user_id: Option<i64>,
    #[default]
    pub disk: String,
    #[default]
    pub category: String,
    pub original_name: String,
    pub path: String,
    pub mime_type: String,
    pub extension: String,
    #[default]
    pub size_bytes: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "admin_user_id")]
    pub admin_user: BelongsTo<Option<AdminUser>>,
}

impl AdminAttachment {
    pub fn is_image(&self) -> bool {
        self.mime_type.to_ascii_lowercase().starts_with("image/")
    }
}
