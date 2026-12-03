use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, ValidRequest, ValidatesRequest, invalid};
use serde::Serialize;

use crate::adminauth;
use crate::models::{AdminMenu, AdminRole, AdminStatus, SUPER_ADMIN_ROLE_SLUG, build_menu_tree};
use crate::policies::AdminRolePolicy;

#[derive(Serialize)]
pub struct RoleItem {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub status: AdminStatus,
    pub sort: i32,
    pub is_protected: bool,
    pub users_count: usize,
    pub menu_ids: Vec<i64>,
    pub created_at: Timestamp,
}

pub async fn index() -> laravel::Result<Page> {
    let roles = AdminRole::query()
        .with(AdminRole::menus)
        .with(AdminRole::users)
        .order_by(AdminRole::sort)
        .order_by(AdminRole::id)
        .get()
        .await?;

    let items: Vec<RoleItem> = roles
        .into_iter()
        .map(|role| {
            let menu_ids = role
                .menus
                .try_loaded()
                .map(|menus| menus.iter().map(|m| m.id).collect())
                .unwrap_or_default();
            let users_count = role.users.try_loaded().map(|u| u.len()).unwrap_or(0);
            let is_protected = role.slug == SUPER_ADMIN_ROLE_SLUG;

            RoleItem {
                id: role.id,
                name: role.name,
                slug: role.slug,
                description: role.description,
                status: role.status,
                sort: role.sort,
                is_protected,
                users_count,
                menu_ids,
                created_at: role.created_at,
            }
        })
        .collect();

    let all_menus = AdminMenu::query()
        .order_by(AdminMenu::sort)
        .order_by(AdminMenu::id)
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Roles/Index",
        props! {
            roles => items,
            menuTree => build_menu_tree(&all_menus, false),
        },
    ))
}

#[laravel::input]
pub struct StoreRoleForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(bail, required, max_length(100), alpha_dash, unique(AdminRole::slug))]
    pub slug: String,
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[validate(required, one_of("active", "disabled"))]
    pub status: String,
    #[serde(default)]
    #[validate(between(0, 9999))]
    pub sort: i32,
    #[serde(default)]
    #[validate(each(exists(AdminMenu::id)))]
    pub menu_ids: Vec<i64>,
}

impl ValidatesRequest for StoreRoleForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.roles.create").await?;
        Ok(true)
    }
}

pub async fn store(Valid(form): Valid<StoreRoleForm>) -> laravel::Result<Redirect> {
    let status = if form.status == "disabled" {
        AdminStatus::Disabled
    } else {
        AdminStatus::Active
    };

    db::transaction(async |_| {
        let role = create!(AdminRole {
            name: &form.name,
            slug: &form.slug,
            description: form.description.clone(),
            status,
            sort: form.sort,
        })
        .await?;

        if role.slug != SUPER_ADMIN_ROLE_SLUG {
            role.menus().sync(&form.menu_ids).await?;
        }

        Ok(())
    })
    .await?;

    inertia::flash("toast", "角色创建成功。")?;
    Ok(Redirect::back())
}

#[laravel::input]
pub struct UpdateRoleForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(bail, required, max_length(100), alpha_dash)]
    pub slug: String,
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[validate(required, one_of("active", "disabled"))]
    pub status: String,
    #[serde(default)]
    #[validate(between(0, 9999))]
    pub sort: i32,
    #[serde(default)]
    #[validate(each(exists(AdminMenu::id)))]
    pub menu_ids: Vec<i64>,
}

impl ValidatesRequest for UpdateRoleForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.roles.update").await?;
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let role_id: i64 = request.route_as("role")?;
        Ok(rules.field("slug", [Rule::unique(AdminRole::slug).ignore(role_id)]))
    }
}

pub async fn update(Params(role_id): Params<i64>, input: ValidRequest<UpdateRoleForm>) -> laravel::Result<Redirect> {
    let (form, _request) = input.into_parts();
    let mut role = AdminRole::find_or_fail(role_id).await?;

    if role.slug == SUPER_ADMIN_ROLE_SLUG {
        if form.slug != SUPER_ADMIN_ROLE_SLUG {
            invalid!(slug => "内置超级管理员角色标识不可修改。");
        }
        if form.status != "active" {
            invalid!(status => "内置超级管理员角色不可被禁用。");
        }
    }

    let status = if form.status == "disabled" {
        AdminStatus::Disabled
    } else {
        AdminStatus::Active
    };

    db::transaction(async |_| {
        role.update()
            .name(&form.name)
            .slug(&form.slug)
            .description(form.description.clone())
            .status(status)
            .sort(form.sort)
            .await?;

        if role.slug != SUPER_ADMIN_ROLE_SLUG {
            role.menus().sync(&form.menu_ids).await?;
        }

        Ok(())
    })
    .await?;

    inertia::flash("toast", "角色与菜单权限已保存。")?;
    Ok(Redirect::back())
}

pub async fn destroy(Params(role_id): Params<i64>) -> laravel::Result<Redirect> {
    let actor = adminauth::require_current().await?;
    let role = AdminRole::find_or_fail(role_id).await?;

    actor.authorize(AdminRolePolicy::delete, &role).await?;
    role.delete().await?;

    inertia::flash("toast", "角色已删除。")?;
    Ok(Redirect::back())
}
