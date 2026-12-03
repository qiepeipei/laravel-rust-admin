mod admin_attachment;
mod admin_audit;
mod admin_dictionary;
mod admin_menu;
mod admin_role;
mod admin_session;
mod admin_setting;
mod admin_user;
mod user;

use laravel::errors::Status;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

pub use admin_attachment::AdminAttachment;
pub use admin_audit::{AdminAuditLog, AdminLoginLog, LoginLogStatus};
pub use admin_dictionary::{AdminDictItem, AdminDictType};
pub use admin_menu::{AdminMenu, AdminMenuNode, MenuType, build_menu_tree};
pub use admin_role::{AdminRole, AdminRoleFactory, SUPER_ADMIN_ROLE_SLUG};
pub use admin_session::{AdminSession, summarize_user_agent};
pub use admin_setting::{AdminSetting, SettingType};
pub use admin_user::{AdminUser, AdminUserFactory};
pub use user::{User, UserFactory};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum AdminStatus {
    #[default]
    Active,
    Disabled,
}

impl AdminStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Disabled => "disabled",
        }
    }
}

#[derive(Debug, thiserror::Error, Status)]
#[error("{message}")]
#[status(403)]
pub struct ProtectedRecordError {
    pub message: String,
}

impl ProtectedRecordError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}
