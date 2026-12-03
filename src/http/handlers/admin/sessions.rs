use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::adminauth::{self, AttemptOutcome};
use crate::models::LoginLogStatus;
use crate::settings;

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, max_length(120))]
    pub username: String,
    #[validate(required)]
    pub password: String,
    #[serde(default)]
    pub remember: bool,
}

pub async fn create() -> Page {
    let site_name = settings::string("site.name", &laravel::config().app.name).await;
    let copyright = settings::string("site.copyright", "© 2026 Laravel Rust Admin").await;

    inertia::render(
        "Admin/Auth/Login",
        props! {
            siteName => site_name,
            copyright,
        },
    )
}

pub async fn store(input: ValidRequest<LoginForm>) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();

    let max_attempts = settings::int("security.login_rate_limit", 5).await.clamp(3, 60) as u32;
    let limit = Limit::per_minute(max_attempts);
    let key = format!("admin_login:{}|{}", form.username.to_lowercase(), request.ip());

    if rate_limit::check(&key, limit).await?.is_err() {
        adminauth::record_login_log(
            &request,
            None,
            &form.username,
            LoginLogStatus::Throttled,
            "登录频率超限拦截",
        )
        .await;
        invalid!(username => "登录尝试次数过多，请稍后再试。");
    }

    match adminauth::attempt(&request, &form.username, &form.password, form.remember).await? {
        AttemptOutcome::Failed(message) => {
            let _ = rate_limit::hit(&key, limit).await;
            adminauth::record_login_log(
                &request,
                None,
                &form.username,
                LoginLogStatus::Failed,
                "账号密码错误或账号已禁用",
            )
            .await;
            invalid!(username => message);
        }
        AttemptOutcome::Authenticated(result) => {
            let _ = rate_limit::clear(&key).await;
            adminauth::record_login_log(
                &request,
                Some(result.user.id),
                &result.user.username,
                LoginLogStatus::Success,
                "登录成功",
            )
            .await;

            inertia::flash("toast", format!("欢迎回来，{}！", result.user.name))?;

            let session = request.session()?;
            let redirect = adminauth::redirect_intended(session, "/admin");
            if let Some(cookie) = result.remember_cookie {
                Ok(redirect.with_cookie(cookie).into_response())
            } else {
                Ok(redirect.into_response())
            }
        }
    }
}

pub async fn destroy(request: Request) -> laravel::Result<Response> {
    if let Some(curr) = adminauth::current().await {
        adminauth::record_login_log(
            &request,
            Some(curr.id),
            &curr.username,
            LoginLogStatus::Success,
            "主动安全退出",
        )
        .await;
    }

    let session = request.session()?;
    adminauth::logout(session, "/admin/login").await
}
