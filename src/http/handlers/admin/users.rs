use std::collections::HashMap;

use laravel::db;
use laravel::hash::{self, Password};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, ValidRequest, ValidatesRequest, invalid};
use serde::Serialize;
use serde_json::json;

use crate::adminauth;
use crate::models::{AdminRole, AdminSession, AdminStatus, AdminUser};
use crate::policies::AdminUserPolicy;
use crate::queryutil;

#[laravel::query]
pub struct UserFilters {
    #[default]
    pub search: String,
    #[default]
    pub status: String,
    #[default]
    pub sort: String,
    #[default]
    pub direction: String,
    pub per_page: Option<u64>,
}

#[derive(Clone, Serialize)]
pub struct RoleOption {
    pub id: i64,
    pub name: String,
    pub slug: String,
}

#[derive(Serialize)]
pub struct AdminUserItem {
    pub id: i64,
    pub username: String,
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
    pub status: AdminStatus,
    pub is_super_admin: bool,
    pub roles: Vec<RoleOption>,
    pub role_ids: Vec<i64>,
    pub active_sessions_count: usize,
    pub last_login_at: Option<Timestamp>,
    pub last_login_ip: Option<String>,
    pub created_at: Timestamp,
}

const ALLOWED_SORT_COLUMNS: &[&str] = &["id", "username", "name", "email", "last_login_at", "created_at"];

pub async fn index(Query(filters): Query<UserFilters>) -> laravel::Result<Page> {
    let (sort_col, sort_desc) = queryutil::resolve_sort(
        Some(&filters.sort),
        Some(&filters.direction),
        ALLOWED_SORT_COLUMNS,
        "id",
        false,
    );
    let per_page = queryutil::clamp_per_page(filters.per_page, 10, 100);

    let mut q = AdminUser::query().with(AdminUser::roles);

    if !filters.search.is_empty() {
        let term = &filters.search;
        q = q.filter(
            AdminUser::username.contains(term) | AdminUser::name.contains(term) | AdminUser::email.contains(term),
        );
    }

    match filters.status.as_str() {
        "active" => q = q.filter(AdminUser::status.eq(AdminStatus::Active)),
        "disabled" => q = q.filter(AdminUser::status.eq(AdminStatus::Disabled)),
        _ => {}
    }

    q = match (sort_col, sort_desc) {
        ("username", true) => q.order_by(AdminUser::username.desc()),
        ("username", false) => q.order_by(AdminUser::username),
        ("name", true) => q.order_by(AdminUser::name.desc()),
        ("name", false) => q.order_by(AdminUser::name),
        ("email", true) => q.order_by(AdminUser::email.desc()),
        ("email", false) => q.order_by(AdminUser::email),
        ("last_login_at", true) => q.order_by(AdminUser::last_login_at.desc()),
        ("last_login_at", false) => q.order_by(AdminUser::last_login_at),
        ("created_at", true) => q.order_by(AdminUser::created_at.desc()),
        ("created_at", false) => q.order_by(AdminUser::created_at),
        (_, true) => q.order_by(AdminUser::id.desc()),
        (_, false) => q.order_by(AdminUser::id),
    };

    let paginator = q.paginate(per_page).await?;
    let user_ids = paginator.items().keys();

    let mut session_count_by_user: HashMap<i64, usize> = HashMap::new();
    let mut avatar_urls: HashMap<i64, Option<String>> = HashMap::new();

    if !user_ids.is_empty() {
        let now = laravel::now().timestamp();
        let active_sessions = AdminSession::query()
            .filter(AdminSession::admin_user_id.is_in(user_ids))
            .filter(AdminSession::expires_at.gt(now))
            .get()
            .await?;
        for s in active_sessions {
            *session_count_by_user.entry(s.admin_user_id).or_insert(0) += 1;
        }
    }

    for u in paginator.items() {
        let url = adminauth::avatar_public_url(u.avatar.as_deref()).await;
        avatar_urls.insert(u.id, url);
    }

    let mapped = paginator
        .map(|u| {
            let loaded_roles = u.roles.try_loaded().map(|r| r.to_vec()).unwrap_or_default();
            let role_opts: Vec<RoleOption> = loaded_roles
                .iter()
                .map(|r| RoleOption {
                    id: r.id,
                    name: r.name.clone(),
                    slug: r.slug.clone(),
                })
                .collect();
            let role_ids: Vec<i64> = loaded_roles.iter().map(|r| r.id).collect();
            let is_super = u.is_super_admin();
            let avatar_url = avatar_urls.remove(&u.id).flatten();
            let active_count = session_count_by_user.get(&u.id).copied().unwrap_or(0);

            AdminUserItem {
                id: u.id,
                username: u.username,
                name: u.name,
                email: u.email,
                avatar_url,
                status: u.status,
                is_super_admin: is_super,
                roles: role_opts,
                role_ids,
                active_sessions_count: active_count,
                last_login_at: u.last_login_at,
                last_login_ip: u.last_login_ip,
                created_at: u.created_at,
            }
        })
        .with_query_string();

    let roles = AdminRole::query()
        .filter(AdminRole::status.eq(AdminStatus::Active))
        .order_by(AdminRole::sort)
        .order_by(AdminRole::id)
        .get()
        .await?;

    let role_options: Vec<RoleOption> = roles
        .into_iter()
        .map(|r| RoleOption {
            id: r.id,
            name: r.name,
            slug: r.slug,
        })
        .collect();

    Ok(inertia::render(
        "Admin/Users/Index",
        props! {
            users => mapped,
            roles => role_options,
            filters => json!({
                "search": filters.search,
                "status": filters.status,
                "sort": sort_col,
                "direction": if sort_desc { "desc" } else { "asc" },
            }),
        },
    ))
}

#[laravel::input]
pub struct StoreUserForm {
    #[transform(lowercase)]
    #[validate(
        bail,
        required,
        min_length(3),
        max_length(64),
        alpha_dash,
        unique(AdminUser::username)
    )]
    pub username: String,
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(bail, required, email, max_length(255), unique(AdminUser::email))]
    pub email: String,
    #[validate(required, min_length(8), password)]
    pub password: Password,
    #[validate(required, one_of("active", "disabled"))]
    pub status: String,
    #[serde(default)]
    #[validate(bail, max_items(50), each(exists(AdminRole::id)))]
    pub role_ids: Vec<i64>,
}

impl ValidatesRequest for StoreUserForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.users.create").await?;
        Ok(true)
    }
}

pub async fn store(Valid(form): Valid<StoreUserForm>) -> laravel::Result<Redirect> {
    let hashed = hash::make(&form.password).await?;
    let status = if form.status == "disabled" {
        AdminStatus::Disabled
    } else {
        AdminStatus::Active
    };

    db::transaction(async |_| {
        let user = create!(AdminUser {
            username: &form.username,
            name: &form.name,
            email: &form.email,
            password: hashed.clone(),
            status,
        })
        .await?;
        user.roles().sync(&form.role_ids).await?;
        Ok(())
    })
    .await?;

    inertia::flash("toast", "管理员创建成功。")?;
    Ok(Redirect::back())
}

#[laravel::input]
pub struct UpdateUserForm {
    #[transform(lowercase)]
    #[validate(bail, required, min_length(3), max_length(64), alpha_dash)]
    pub username: String,
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(bail, required, email, max_length(255))]
    pub email: String,
    #[validate(min_length(8), password)]
    pub password: Option<Password>,
    #[validate(required, one_of("active", "disabled"))]
    pub status: String,
    #[serde(default)]
    #[validate(bail, max_items(50), each(exists(AdminRole::id)))]
    pub role_ids: Vec<i64>,
}

impl ValidatesRequest for UpdateUserForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.users.update").await?;
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let target_id: i64 = request.route_as("user")?;
        Ok(rules
            .field("username", [Rule::unique(AdminUser::username).ignore(target_id)])
            .field("email", [Rule::unique(AdminUser::email).ignore(target_id)]))
    }
}

pub async fn update(Params(target_id): Params<i64>, input: ValidRequest<UpdateUserForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let mut target = AdminUser::find_or_fail(target_id).await?;

    if target.id == 1 && form.status != "active" {
        invalid!(status => "初始超级管理员账号不可被禁用。");
    }

    let status = if form.status == "disabled" {
        AdminStatus::Disabled
    } else {
        AdminStatus::Active
    };

    let new_password_hash = if let Some(ref pwd) = form.password {
        Some(hash::make(pwd).await?)
    } else {
        None
    };
    let password_changed = new_password_hash.is_some();

    let curr_admin = adminauth::current().await;
    let editing_self_active = curr_admin.as_ref().is_some_and(|c| c.id == target.id) && status == AdminStatus::Active;

    let mut updated_target = db::transaction(async |_| {
        let mut upd = target
            .update()
            .username(&form.username)
            .name(&form.name)
            .email(&form.email)
            .status(status);

        if let Some(ref hashed) = new_password_hash {
            upd = upd.password(hashed.clone());
        }
        upd.await?;

        if target.id != 1 {
            target.roles().sync(&form.role_ids).await?;
        }

        if status == AdminStatus::Disabled || (password_changed && !editing_self_active) {
            adminauth::force_logout_all(&mut target).await?;
        }

        Ok(target)
    })
    .await?;

    if password_changed && editing_self_active {
        let session = request.session()?;
        adminauth::logout_other_devices(session, &mut updated_target).await?;
    }

    inertia::flash("toast", "管理员信息已更新。")?;
    Ok(Redirect::back())
}

pub async fn destroy(Params(target_id): Params<i64>) -> laravel::Result<Redirect> {
    let actor = adminauth::require_current().await?;
    let target = AdminUser::find_or_fail(target_id).await?;

    actor.authorize(AdminUserPolicy::delete, &target).await?;
    target.delete().await?;

    inertia::flash("toast", "管理员账号已删除。")?;
    Ok(Redirect::back())
}

pub async fn kick(Params(target_id): Params<i64>, request: Request) -> laravel::Result<Redirect> {
    adminauth::authorize("admin.users.kick").await?;

    let mut target = AdminUser::find_or_fail(target_id).await?;

    if let Some(curr) = adminauth::current().await
        && curr.id == target.id
    {
        let session = request.session()?;
        adminauth::logout_other_devices(session, &mut target).await?;
        inertia::flash("toast", "已强制下线您账号在其他设备上的全部会话。")?;
        return Ok(Redirect::back());
    }

    adminauth::force_logout_all(&mut target).await?;
    inertia::flash("toast", format!("已强制下线管理员 [{}] 的全部在线会话。", target.name))?;
    Ok(Redirect::back())
}
