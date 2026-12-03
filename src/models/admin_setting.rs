use laravel::model::{Hooks, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::ProtectedRecordError;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum SettingType {
    #[default]
    Text,
    Textarea,
    Number,
    Boolean,
    Secret,
}

#[model(hooks)]
pub struct AdminSetting {
    pub id: i64,
    pub group_key: String,
    pub key: String,
    pub label: String,
    pub label_en: Option<String>,
    #[column("type")]
    #[serde(rename = "type")]
    #[default]
    pub setting_type: SettingType,
    pub value: Option<String>,
    #[default]
    pub is_encrypted: bool,
    #[default]
    pub is_builtin: bool,
    #[default]
    pub sort: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Hooks for AdminSetting {
    async fn deleting(&self) -> laravel::Result<()> {
        if self.is_builtin {
            return Err(ProtectedRecordError::new("系统内置配置项不可删除。").into());
        }
        Ok(())
    }
}
