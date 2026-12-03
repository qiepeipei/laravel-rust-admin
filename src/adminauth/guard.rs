use laravel::cookie::Cookie;
use laravel::hash::{self, PasswordHash};
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use rand::RngCore;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::adminauth;
use crate::models::{AdminSession, AdminStatus, AdminUser, summarize_user_agent};

pub const SESSION_KEY_ADMIN_ID: &str = "admin.user_id";
pub const SESSION_KEY_TOKEN: &str = "admin.session_token";
pub const SESSION_KEY_PASSWORD_FP: &str = "admin.password_fp";
pub const SESSION_KEY_INTENDED: &str = "admin.intended";

pub const REMEMBER_COOKIE_NAME: &str = "remember_admin";

// Prevents username enumeration timing leaks when an account does not exist.
const DUMMY_BCRYPT_HASH: &str = "$2a$04$usesomesillystringfore7hnbRJHxXVLeakoG8K30oukPsA.ztMG";

pub fn password_fingerprint(hashed_password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"admin-pwd-fp:");
    hasher.update(hashed_password.as_bytes());
    let digest = hasher.finalize();
    hex::encode(&digest[..16])
}

pub fn hash_token(raw_token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw_token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn random_hex(bytes_len: usize) -> String {
    let mut buf = vec![0_u8; bytes_len];
    rand::rng().fill_bytes(&mut buf);
    hex::encode(buf)
}

pub fn build_remember_cookie(value: String) -> Cookie {
    Cookie::new(REMEMBER_COOKIE_NAME, value).path("/admin").forever()
}

pub fn forget_remember_cookie() -> Cookie {
    Cookie::new(REMEMBER_COOKIE_NAME, "").path("/admin")
}

pub struct LoginResult {
    pub user: AdminUser,
    pub remember_cookie: Option<Cookie>,
}

pub enum AttemptOutcome {
    Authenticated(Box<LoginResult>),
    Failed(&'static str),
}

pub async fn attempt(
    request: &Request,
    identifier: &str,
    password: &str,
    remember: bool,
) -> laravel::Result<AttemptOutcome> {
    let normalized = identifier.trim().to_lowercase();

    let maybe_admin = AdminUser::query()
        .filter(AdminUser::username.eq(&normalized) | AdminUser::email.eq(&normalized))
        .with(AdminUser::roles)
        .first()
        .await?;

    let Some(mut admin) = maybe_admin else {
        let dummy = PasswordHash::from(DUMMY_BCRYPT_HASH.to_owned());
        let _ = hash::check(password, &dummy).await;
        return Ok(AttemptOutcome::Failed("账号或密码不正确。"));
    };

    if !hash::check(password, &admin.password).await {
        return Ok(AttemptOutcome::Failed("账号或密码不正确。"));
    }

    if admin.status != AdminStatus::Active {
        return Ok(AttemptOutcome::Failed("该管理员账号已被禁用，请联系超级管理员。"));
    }

    if hash::needs_rehash(&admin.password)
        && let Ok(rehashed) = hash::make(password).await
    {
        let _ = update!(admin { password: rehashed }).await;
    }

    let result = start_session_for(request, admin, remember).await?;
    Ok(AttemptOutcome::Authenticated(Box::new(result)))
}

pub async fn start_session_for(
    request: &Request,
    mut admin: AdminUser,
    remember: bool,
) -> laravel::Result<LoginResult> {
    let raw_token = random_hex(32);
    let now = laravel::now();
    let expires_at = if remember {
        now.plus(30.days()).timestamp()
    } else {
        now.plus(7.days()).timestamp()
    };

    let ip = request.ip().to_string();
    let ua = request.header("user-agent").unwrap_or_default().to_owned();

    let sess = create!(AdminSession {
        admin_user_id: admin.id,
        token_hash: hash_token(&raw_token),
        device_name: summarize_user_agent(&ua),
        ip_address: Some(ip.clone()),
        user_agent: Some(ua),
        last_active_at: now.timestamp(),
        expires_at,
    })
    .await?;

    let _ = update!(admin {
        last_login_at: Some(now.timestamp()),
        last_login_ip: Some(ip),
    })
    .await;

    let session = request.session()?;
    session.regenerate()?;
    session.put(SESSION_KEY_ADMIN_ID, admin.id);
    session.put(SESSION_KEY_TOKEN, &raw_token);
    session.put(SESSION_KEY_PASSWORD_FP, password_fingerprint(admin.password.as_str()));

    let remember_cookie = if remember {
        let rem_token = match admin.remember_token.clone().filter(|t| !t.is_empty()) {
            Some(existing) => existing,
            None => {
                let generated = random_hex(30);
                update!(admin {
                    remember_token: Some(generated.clone()),
                })
                .await?;
                generated
            }
        };
        let payload = format!(
            "{}|{}|{}",
            admin.id,
            rem_token,
            password_fingerprint(admin.password.as_str())
        );
        Some(build_remember_cookie(payload))
    } else {
        None
    };

    adminauth::set_current(Some(admin.clone()), Some(sess)).await;

    Ok(LoginResult {
        user: admin,
        remember_cookie,
    })
}

pub async fn logout(session: &Session, redirect_to: &str) -> laravel::Result<Response> {
    if let Some(raw_token) = session.get::<String>(SESSION_KEY_TOKEN).filter(|t| !t.is_empty()) {
        let _ = AdminSession::query()
            .filter(AdminSession::token_hash.eq(hash_token(&raw_token)))
            .delete()
            .await;
    }

    clear_admin_session_keys(session);
    session.regenerate()?;
    let _ = inertia::clear_history();
    adminauth::set_current(None, None).await;

    Ok(Redirect::to(redirect_to)
        .without_cookie(forget_remember_cookie())
        .into_response())
}

pub fn clear_admin_session_keys(session: &Session) {
    session.forget(SESSION_KEY_ADMIN_ID);
    session.forget(SESSION_KEY_TOKEN);
    session.forget(SESSION_KEY_PASSWORD_FP);
}

pub fn redirect_intended(session: &Session, fallback: &str) -> Redirect {
    if let Some(intended) = session.pull::<String>(SESSION_KEY_INTENDED)
        && (intended == "/admin" || intended.starts_with("/admin/") || intended.starts_with("/admin?"))
    {
        return Redirect::to(intended);
    }
    Redirect::to(fallback)
}

pub async fn revoke_session(admin_user_id: i64, session_id: i64) -> laravel::Result<u64> {
    AdminSession::query()
        .filter(AdminSession::admin_user_id.eq(admin_user_id))
        .filter(AdminSession::id.eq(session_id))
        .delete()
        .await
}

pub async fn logout_other_devices(session: &Session, admin: &mut AdminUser) -> laravel::Result<()> {
    let new_rem_token = random_hex(30);
    update!(admin {
        remember_token: Some(new_rem_token),
    })
    .await?;

    let mut q = AdminSession::query().filter(AdminSession::admin_user_id.eq(admin.id));
    if let Some(curr_sess) = adminauth::current_session().await {
        q = q.filter(AdminSession::id.ne(curr_sess.id));
    }
    q.delete().await?;

    session.put(SESSION_KEY_PASSWORD_FP, password_fingerprint(admin.password.as_str()));
    Ok(())
}

pub async fn force_logout_all(admin: &mut AdminUser) -> laravel::Result<()> {
    update!(admin {
        remember_token: None::<String>,
    })
    .await?;

    AdminSession::query()
        .filter(AdminSession::admin_user_id.eq(admin.id))
        .delete()
        .await?;

    Ok(())
}

pub async fn try_restore_from_remember_cookie(request: &Request) -> Option<(AdminUser, AdminSession)> {
    let raw_cookie = request.cookie(REMEMBER_COOKIE_NAME)?;
    if raw_cookie.is_empty() {
        return None;
    }

    let mut parts = raw_cookie.split('|');
    let id_part = parts.next()?;
    let cookie_token = parts.next()?;
    let cookie_fp = parts.next()?;
    if parts.next().is_some() {
        return None;
    }

    let admin_id: i64 = id_part.parse().ok().filter(|&id| id > 0)?;

    let admin = AdminUser::query()
        .filter(AdminUser::id.eq(admin_id))
        .filter(AdminUser::status.eq(AdminStatus::Active))
        .with(AdminUser::roles)
        .first()
        .await
        .ok()??;

    let stored_rem = admin.remember_token.as_deref().filter(|t| !t.is_empty())?;
    if !bool::from(stored_rem.as_bytes().ct_eq(cookie_token.as_bytes())) {
        return None;
    }

    let expected_fp = password_fingerprint(admin.password.as_str());
    if !bool::from(expected_fp.as_bytes().ct_eq(cookie_fp.as_bytes())) {
        return None;
    }

    let raw_token = random_hex(32);
    let now = laravel::now();
    let ip = request.ip().to_string();
    let ua = request.header("user-agent").unwrap_or_default().to_owned();

    let sess = create!(AdminSession {
        admin_user_id: admin.id,
        token_hash: hash_token(&raw_token),
        device_name: summarize_user_agent(&ua),
        ip_address: Some(ip),
        user_agent: Some(ua),
        last_active_at: now.timestamp(),
        expires_at: now.plus(30.days()).timestamp(),
    })
    .await
    .ok()?;

    if let Ok(session) = request.session() {
        let _ = session.regenerate();
        session.put(SESSION_KEY_ADMIN_ID, admin.id);
        session.put(SESSION_KEY_TOKEN, &raw_token);
        session.put(SESSION_KEY_PASSWORD_FP, &expected_fp);
    }

    Some((admin, sess))
}
