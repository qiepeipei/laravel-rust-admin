use laravel::model::{BelongsToMany, Changes, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{AdminMenu, AdminStatus, AdminUser, ProtectedRecordError};

pub const SUPER_ADMIN_ROLE_SLUG: &str = "super-admin";

#[model(hooks)]
pub struct AdminRole {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub status: AdminStatus,
    #[default]
    pub sort: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(
        table = "admin_role_user",
        foreign_join_key = "admin_role_id",
        related_join_key = "admin_user_id"
    )]
    pub users: BelongsToMany<AdminUser>,

    #[belongs_to_many(
        table = "admin_menu_role",
        foreign_join_key = "admin_role_id",
        related_join_key = "admin_menu_id"
    )]
    pub menus: BelongsToMany<AdminMenu>,
}

impl Hooks for AdminRole {
    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        let was_super = if changes.has(AdminRole::slug) {
            changes.old(AdminRole::slug) == SUPER_ADMIN_ROLE_SLUG
        } else {
            self.slug == SUPER_ADMIN_ROLE_SLUG
        };

        if was_super {
            if changes.has(AdminRole::slug) && self.slug != SUPER_ADMIN_ROLE_SLUG {
                return Err(ProtectedRecordError::new("内置超级管理员角色标识不可修改。").into());
            }
            if changes.has(AdminRole::status) && self.status != AdminStatus::Active {
                return Err(ProtectedRecordError::new("内置超级管理员角色不可禁用。").into());
            }
        }
        Ok(())
    }

    async fn deleting(&self) -> laravel::Result<()> {
        if self.slug == SUPER_ADMIN_ROLE_SLUG {
            return Err(ProtectedRecordError::new("内置超级管理员角色不可删除。").into());
        }
        Ok(())
    }
}

#[factory(AdminRole)]
pub struct AdminRoleFactory;

impl AdminRoleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AdminRole> {
        let slug = format!("role-{}", fake.unique().slug());
        create!(AdminRole {
            name: format!("Role {}", fake.word()),
            slug,
            status: AdminStatus::Active,
            sort: 10,
        })
    }
}
