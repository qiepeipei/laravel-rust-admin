use laravel::auth::Authorizable;
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Changes, Faker, HasMany, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{AdminRole, AdminSession, AdminStatus, ProtectedRecordError, SUPER_ADMIN_ROLE_SLUG};

#[model(hooks)]
pub struct AdminUser {
    pub id: i64,
    pub username: String,
    pub name: String,
    pub email: String,
    pub avatar: Option<String>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<String>,
    #[default]
    pub status: AdminStatus,
    pub last_login_at: Option<Timestamp>,
    pub last_login_ip: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(
        table = "admin_role_user",
        foreign_join_key = "admin_user_id",
        related_join_key = "admin_role_id"
    )]
    pub roles: BelongsToMany<AdminRole>,

    #[has_many(foreign_key = "admin_user_id")]
    pub sessions: HasMany<AdminSession>,
}

impl Authorizable for AdminUser {}

impl AdminUser {
    pub fn is_super_admin(&self) -> bool {
        if self.id == 1 {
            return true;
        }
        if let Some(roles) = self.roles.try_loaded() {
            return roles
                .iter()
                .any(|role| role.slug == SUPER_ADMIN_ROLE_SLUG && role.status == AdminStatus::Active);
        }
        false
    }
}

impl Hooks for AdminUser {
    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if self.id == 1 && changes.has(AdminUser::status) && self.status != AdminStatus::Active {
            return Err(ProtectedRecordError::new("初始超级管理员账号不可被禁用。").into());
        }
        Ok(())
    }

    async fn deleting(&self) -> laravel::Result<()> {
        if self.id == 1 {
            return Err(ProtectedRecordError::new("初始超级管理员账号不可被删除。").into());
        }
        Ok(())
    }
}

#[factory(AdminUser)]
pub struct AdminUserFactory;

impl AdminUserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AdminUser> {
        let username = format!("admin_{}", fake.unique().number(1000..=999_999));
        create!(AdminUser {
            username,
            name: fake.name(),
            email: fake.unique().email(),
            password: "password",
            status: AdminStatus::Active,
        })
    }

    pub fn disabled(self) -> Self {
        self.state(|user, _| user.status(AdminStatus::Disabled))
    }
}
