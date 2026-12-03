use laravel::console::{Console, command};
use laravel::hash;
use laravel::model::update;

use crate::adminauth;
use crate::models::AdminUser;

/// Reset an admin user's password and revoke all active sessions.
#[command("admin:reset-password")]
pub async fn reset_admin_password(
    /// Admin username or email address.
    #[arg(long)]
    username: Option<String>,
    /// New password (min 8 characters).
    #[arg(long)]
    password: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let raw_identifier = match username.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()) {
        Some(v) => v,
        None => {
            console
                .ask("请输入管理员账号 (username) 或邮箱")
                .default("admin")
                .required(true)
                .await?
        }
    };
    let identifier = raw_identifier.trim().to_lowercase();

    let Some(mut admin) = AdminUser::query()
        .filter(AdminUser::username.eq(&identifier) | AdminUser::email.eq(&identifier))
        .first()
        .await?
    else {
        console.error(format!("未找到管理员账号：{identifier}"));
        return Ok(1);
    };

    let plain = match password.filter(|s| !s.is_empty()) {
        Some(pwd) => {
            if pwd.len() < 8 || pwd.len() > 72 {
                console.error("密码长度需在 8 到 72 字节之间");
                return Ok(1);
            }
            pwd
        }
        None => {
            console
                .password("请输入新密码（至少 8 位）")
                .required(true)
                .validate(|s: &String| {
                    if s.len() < 8 {
                        Err("密码长度不能少于 8 位")
                    } else if s.len() > 72 {
                        Err("密码字节长度不能超过 72 字节")
                    } else {
                        Ok(())
                    }
                })
                .await?
        }
    };

    let hashed = hash::make(&plain).await?;
    update!(admin { password: hashed }).await?;
    adminauth::force_logout_all(&mut admin).await?;

    console.success(format!(
        "管理员 [{}] 密码已重置，并已强制下线所有历史会话。",
        admin.username
    ));

    Ok(0)
}
