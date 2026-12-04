use laravel::http::{Method, Next, middleware};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use subtle::ConstantTimeEq;

use crate::adminauth::{
    self, REMEMBER_COOKIE_NAME, SESSION_KEY_ADMIN_ID, SESSION_KEY_INTENDED, SESSION_KEY_PASSWORD_FP, SESSION_KEY_TOKEN,
    clear_admin_session_keys, forget_remember_cookie, hash_token, password_fingerprint,
    try_restore_from_remember_cookie,
};
use crate::models::{AdminMenuNode, AdminSession, AdminStatus, AdminUser};
use crate::{filestore, settings};

pub fn is_admin_path(path: &str) -> bool {
    path == "/admin" || path.starts_with("/admin/")
}

#[derive(Clone, Debug, Serialize)]
pub struct SharedAdminUser {
    pub id: i64,
    pub username: String,
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
    pub is_super_admin: bool,
    pub roles: Vec<String>,
    pub last_login_at: Option<Timestamp>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SharedAdminPayload {
    pub user: SharedAdminUser,
    pub menus: Vec<AdminMenuNode>,
    pub permissions: Vec<String>,
    pub copyright: String,
}

pub async fn avatar_public_url(avatar_path: Option<&str>) -> Option<String> {
    let raw = avatar_path.filter(|p| !p.is_empty())?;
    let (disk_name, rel_path) = filestore::decode_avatar_ref(raw);
    let url = filestore::resolve_url(disk_name, rel_path).await;
    if url.is_empty() { None } else { Some(url) }
}

pub async fn build_shared_admin_payload(admin: &AdminUser) -> SharedAdminPayload {
    let access = adminauth::access().await.unwrap_or_default();

    let role_names = admin
        .roles
        .try_loaded()
        .map(|roles| {
            roles
                .iter()
                .filter(|r| r.status == AdminStatus::Active)
                .map(|r| r.name.clone())
                .collect::<Vec<String>>()
        })
        .unwrap_or_default();

    let copyright = settings::string("site.copyright", "© 2026 Laravel Rust Admin").await;

    SharedAdminPayload {
        user: SharedAdminUser {
            id: admin.id,
            username: admin.username.clone(),
            name: admin.name.clone(),
            email: admin.email.clone(),
            avatar_url: avatar_public_url(admin.avatar.as_deref()).await,
            is_super_admin: admin.is_super_admin(),
            roles: role_names,
            last_login_at: admin.last_login_at,
        },
        menus: access.menus,
        permissions: access.permissions,
        copyright,
    }
}

#[middleware]
pub async fn resolve_session(request: Request, next: Next) -> Response {
    if !is_admin_path(request.path()) {
        return next.run(request).await;
    }

    let mut resolved_admin: Option<AdminUser> = None;
    let mut resolved_sess: Option<AdminSession> = None;
    let mut clear_bad_cookie = false;

    if let Ok(session) = request.session() {
        let admin_id = session.get::<i64>(SESSION_KEY_ADMIN_ID);
        let raw_token = session.get::<String>(SESSION_KEY_TOKEN);
        let stored_fp = session.get::<String>(SESSION_KEY_PASSWORD_FP);

        if let (Some(id), Some(token), Some(fp)) = (admin_id, raw_token, stored_fp)
            && id > 0
            && !token.is_empty()
        {
            let now = laravel::now().timestamp();
            if let Ok(Some(mut sess)) = AdminSession::query()
                .filter(AdminSession::admin_user_id.eq(id))
                .filter(AdminSession::token_hash.eq(hash_token(&token)))
                .filter(AdminSession::expires_at.gt(now))
                .first()
                .await
                && let Ok(Some(admin)) = AdminUser::query()
                    .filter(AdminUser::id.eq(id))
                    .filter(AdminUser::status.eq(AdminStatus::Active))
                    .with(AdminUser::roles)
                    .first()
                    .await
            {
                let expected_fp = password_fingerprint(admin.password.as_str());
                if bool::from(expected_fp.as_bytes().ct_eq(fp.as_bytes())) {
                    if sess.last_active_at.plus(1.minute()).is_past() {
                        let ip = request.ip().to_string();
                        let _ = update!(sess {
                            last_active_at: now,
                            ip_address: Some(ip),
                        })
                        .await;
                    }
                    resolved_admin = Some(admin);
                    resolved_sess = Some(sess);
                }
            }

            if resolved_admin.is_none() {
                clear_admin_session_keys(session);
                clear_bad_cookie = true;
            }
        } else if admin_id.is_none() {
            if let Some((admin, sess)) = try_restore_from_remember_cookie(&request).await {
                resolved_admin = Some(admin);
                resolved_sess = Some(sess);
            } else if request.cookie(REMEMBER_COOKIE_NAME).is_some() {
                clear_bad_cookie = true;
            }
        }
    }

    if let Some(ref admin) = resolved_admin {
        laravel::context::add("admin_user_id", admin.id);
    }

    adminauth::set_current(resolved_admin, resolved_sess).await;

    let response = next.run(request).await;
    if clear_bad_cookie {
        response.without_cookie(forget_remember_cookie())
    } else {
        response
    }
}

#[middleware]
pub async fn authenticate(request: Request, next: Next) -> laravel::Result<Response> {
    if adminauth::current().await.is_none() {
        if request.wants_json() {
            laravel::abort!(401);
        }
        if request.method() == Method::GET
            && let Ok(session) = request.session()
        {
            let full = request.full_url();
            let origin = request.origin();
            let relative = full.strip_prefix(&origin).unwrap_or(request.path());
            session.put(SESSION_KEY_INTENDED, relative);
        }
        return Ok(Redirect::to("/admin/login").into_response());
    }
    Ok(next.run(request).await)
}

#[middleware]
pub async fn redirect_if_authenticated(request: Request, next: Next) -> Response {
    if adminauth::current().await.is_some() {
        return Redirect::to("/admin").into_response();
    }
    next.run(request).await
}

#[middleware]
pub async fn require_permission(request: Request, next: Next, permission: &'static str) -> laravel::Result<Response> {
    adminauth::authorize(permission).await?;
    Ok(next.run(request).await)
}
