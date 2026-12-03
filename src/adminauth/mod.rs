mod audit;
mod context;
mod guard;
mod middleware;

pub use audit::{audit_logger, record_login_log};
pub use context::{
    ResolvedAccess, access, authorize, can, check, current, current_session, require_current, set_current,
};
pub use guard::{
    AttemptOutcome, LoginResult, REMEMBER_COOKIE_NAME, SESSION_KEY_ADMIN_ID, SESSION_KEY_INTENDED,
    SESSION_KEY_PASSWORD_FP, SESSION_KEY_TOKEN, attempt, build_remember_cookie, clear_admin_session_keys,
    force_logout_all, forget_remember_cookie, hash_token, logout, logout_other_devices, password_fingerprint,
    random_hex, redirect_intended, revoke_session, start_session_for, try_restore_from_remember_cookie,
};
pub use middleware::{
    SharedAdminPayload, SharedAdminUser, authenticate, avatar_public_url, build_shared_admin_payload, is_admin_path,
    redirect_if_authenticated, require_permission, resolve_session,
};
