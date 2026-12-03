use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::AdminStatus;

#[model]
pub struct AdminDictType {
    pub id: i64,
    pub name: String,
    pub name_en: Option<String>,
    pub code: String,
    pub description: Option<String>,
    #[default]
    pub status: AdminStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "dict_type_id")]
    pub items: HasMany<AdminDictItem>,
}

#[model]
pub struct AdminDictItem {
    pub id: i64,
    pub dict_type_id: i64,
    pub label: String,
    pub label_en: Option<String>,
    pub value: String,
    #[default]
    pub color: String,
    #[default]
    pub sort: i32,
    #[default]
    pub status: AdminStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "dict_type_id")]
    pub dict_type: BelongsTo<AdminDictType>,
}
