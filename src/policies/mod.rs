use laravel::auth::{Access, policy};

use crate::adminauth;
use crate::models::{AdminRole, AdminUser, SUPER_ADMIN_ROLE_SLUG};

pub struct AdminUserPolicy;

#[policy]
impl AdminUserPolicy {
    pub async fn delete(actor: &AdminUser, target: &AdminUser) -> laravel::Result<Access> {
        if target.id == 1 {
            return Ok(Access::deny("初始超级管理员账号不可被删除。"));
        }
        if actor.id == target.id {
            return Ok(Access::deny("不能删除当前正在登录的管理员账号。"));
        }
        if adminauth::can("admin.users.delete").await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny(
                "您没有执行该操作的权限（缺少权限码：admin.users.delete）。",
            ))
        }
    }
}

pub struct AdminRolePolicy;

#[policy]
impl AdminRolePolicy {
    pub async fn delete(_actor: &AdminUser, role: &AdminRole) -> laravel::Result<Access> {
        if role.slug == SUPER_ADMIN_ROLE_SLUG {
            return Ok(Access::deny("内置超级管理员角色不可被删除。"));
        }
        if adminauth::can("admin.roles.delete").await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny(
                "您没有执行该操作的权限（缺少权限码：admin.roles.delete）。",
            ))
        }
    }
}
