use laravel::hash::{self, Password};
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, ValidRequest, ValidatesRequest, invalid};
use serde::Serialize;

use crate::models::{AdminSession, AdminUser};
use crate::{adminauth, filestore};

#[derive(Serialize)]
pub struct DeviceSessionView {
    pub id: i64,
    pub device_name: String,
    pub ip_address: String,
    pub user_agent: String,
    pub last_active_at: Timestamp,
    pub created_at: Timestamp,
    pub is_current: bool,
}

pub async fn edit() -> laravel::Result<Page> {
    let admin = adminauth::require_current().await?;
    let now = laravel::now().timestamp();

    let sessions = AdminSession::query()
        .filter(AdminSession::admin_user_id.eq(admin.id))
        .filter(AdminSession::expires_at.gt(now))
        .order_by(AdminSession::last_active_at.desc())
        .get()
        .await?;

    let current_id = adminauth::current_session().await.map(|s| s.id).unwrap_or(0);

    let device_list: Vec<DeviceSessionView> = sessions
        .into_iter()
        .map(|s| DeviceSessionView {
            id: s.id,
            device_name: s.device_name,
            ip_address: s.ip_address.filter(|v| !v.is_empty()).unwrap_or_else(|| "-".to_owned()),
            user_agent: s.user_agent.unwrap_or_default(),
            last_active_at: s.last_active_at,
            created_at: s.created_at,
            is_current: s.id == current_id,
        })
        .collect();

    Ok(inertia::render(
        "Admin/Profile/Edit",
        props! { sessions => device_list },
    ))
}

#[laravel::input]
pub struct UpdateProfileForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(bail, required, email, max_length(255))]
    pub email: String,
}

impl ValidatesRequest for UpdateProfileForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(adminauth::check().await)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let admin = adminauth::require_current().await?;
        Ok(rules.field("email", [Rule::unique(AdminUser::email).ignore(admin.id)]))
    }
}

pub async fn update(Valid(form): Valid<UpdateProfileForm>) -> laravel::Result<Redirect> {
    let mut admin = adminauth::require_current().await?;

    update!(admin {
        name: form.name,
        email: form.email,
    })
    .await?;

    inertia::flash("toast", "个人资料已更新。")?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateAvatarForm {
    #[validate(required, image, max_kilobytes(2048))]
    pub avatar: UploadedFile,
}

pub async fn update_avatar(Valid(form): Valid<UpdateAvatarForm>) -> laravel::Result<Redirect> {
    let mut admin = adminauth::require_current().await?;

    let (disk_name, path, _) = match filestore::store_upload(&form.avatar, "admin-avatars", None).await {
        Ok(res) => res,
        Err(err) => invalid!(avatar => err.to_string()),
    };
    let stored_ref = filestore::encode_avatar_ref(&disk_name, &path);
    let old_avatar = admin.avatar.clone();

    if let Err(err) = update!(admin {
        avatar: Some(stored_ref.clone()),
    })
    .await
    {
        let _ = filestore::delete(&disk_name, &path).await;
        return Err(err);
    }

    if let Some(old) = old_avatar.filter(|o| !o.is_empty() && o != &stored_ref) {
        let (old_disk, old_path) = filestore::decode_avatar_ref(&old);
        let _ = filestore::delete(old_disk, old_path).await;
    }

    inertia::flash("toast", "头像上传成功。")?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdatePasswordForm {
    #[validate(required)]
    pub current_password: Password,
    #[validate(required, min_length(8), password, confirmed)]
    pub password: Password,
}

pub async fn update_password(input: ValidRequest<UpdatePasswordForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let mut admin = adminauth::require_current().await?;

    if !hash::check(&form.current_password, &admin.password).await {
        invalid!(current_password => "当前密码不正确。");
    }

    let hashed = hash::make(&form.password).await?;
    update!(admin { password: hashed }).await?;

    let session = request.session()?;
    adminauth::logout_other_devices(session, &mut admin).await?;

    inertia::flash("toast", "密码修改成功，其他登录设备已自动下线。")?;
    Ok(Redirect::back())
}

pub async fn destroy_session(Params(session_id): Params<i64>) -> laravel::Result<Redirect> {
    let admin = adminauth::require_current().await?;

    if let Some(curr) = adminauth::current_session().await
        && curr.id == session_id
    {
        inertia::flash("error", "当前设备会话请通过右上角「退出登录」下线。")?;
        return Ok(Redirect::back());
    }

    let removed = adminauth::revoke_session(admin.id, session_id).await?;
    if removed == 0 {
        inertia::flash("error", "未找到该登录设备或会话已过期。")?;
        return Ok(Redirect::back());
    }

    inertia::flash("toast", "该登录设备已被踢出下线。")?;
    Ok(Redirect::back())
}

#[laravel::input]
#[validate(anyone)]
pub struct LogoutOthersForm {
    #[validate(required)]
    pub logout_password: Password,
}

pub async fn destroy_other_sessions(input: ValidRequest<LogoutOthersForm>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let mut admin = adminauth::require_current().await?;

    if !hash::check(&form.logout_password, &admin.password).await {
        invalid!(logout_password => "密码验证失败，无法踢出其他设备。");
    }

    let session = request.session()?;
    adminauth::logout_other_devices(session, &mut admin).await?;

    inertia::flash("toast", "除当前浏览器外的其他所有登录设备均已安全下线。")?;
    Ok(Redirect::back())
}
