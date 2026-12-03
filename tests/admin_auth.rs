use app::models::{AdminSession, AdminUser, User};
use app::seeders;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn foreground_user_cannot_access_admin_panel(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admin).await;

    let fg_user = User::factory().create().await?;

    // Physical isolation: an authenticated foreground User is still a guest on /admin
    app.get("/admin")
        .acting_as(&fg_user)
        .await
        .assert_redirect_to("/admin/login");

    Ok(())
}

#[laravel::test]
async fn admin_login_logout_and_rate_limiting(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admin).await;

    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Auth/Login");

    // Successful login as seeded admin
    let login_res = app
        .post("/admin/login")
        .form([("username", "admin"), ("password", "password"), ("remember", "true")])
        .await;

    login_res
        .assert_redirect_to("/admin")
        .assert_cookie_present("remember_admin");

    app.get("/admin")
        .with_cookies_from(&login_res)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard/Index")
        .equals("admin.user.username", "admin")
        .equals("admin.user.is_super_admin", true);

    // Logout clears session and revokes remember_admin
    let logout_res = app.post("/admin/logout").with_cookies_from(&login_res).await;

    logout_res
        .assert_redirect_to("/admin/login")
        .assert_cookie_expired("remember_admin");

    app.get("/admin")
        .with_cookies_from(&login_res)
        .with_cookies_from(&logout_res)
        .await
        .assert_redirect_to("/admin/login");

    // Rate limiting after 5 failed attempts from another IP
    for _ in 0..5 {
        app.post("/admin/login")
            .with_ip([203, 0, 113, 99])
            .from("/admin/login")
            .form([("username", "admin"), ("password", "wrong-password")])
            .await
            .assert_invalid(&["username"]);
    }

    app.post("/admin/login")
        .with_ip([203, 0, 113, 99])
        .from("/admin/login")
        .form([("username", "admin"), ("password", "password")])
        .await
        .assert_invalid(&["username"]);

    Ok(())
}

#[laravel::test]
async fn disabled_admin_cannot_login(app: Application) -> laravel::Result<()> {
    let disabled = create!(AdminUser::factory().disabled() {
        username: "locked_user",
    })
    .await?;

    app.post("/admin/login")
        .from("/admin/login")
        .form([("username", disabled.username.as_str()), ("password", "password")])
        .await
        .assert_invalid(&["username"]);

    Ok(())
}

#[laravel::test]
async fn multi_device_session_kickout_and_password_invalidation(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admin).await;

    let creds = [("username", "admin"), ("password", "password")];

    let laptop = app.post("/admin/login").form(creds).await;
    laptop.assert_redirect_to("/admin");

    let phone = app.post("/admin/login").form(creds).await;
    phone.assert_redirect_to("/admin");

    app.get("/admin").with_cookies_from(&phone).await.assert_ok();

    let sessions = AdminSession::query().order_by(AdminSession::id).get().await?;
    assert_eq!(sessions.len(), 2);
    let phone_session_id = sessions[1].id;

    // Laptop kicks out phone by session ID
    let kick_res = app
        .delete(format!("/admin/profile/sessions/{phone_session_id}"))
        .with_cookies_from(&laptop)
        .from("/admin/profile")
        .await;
    kick_res.assert_redirect_to("/admin/profile");

    // Laptop stays authenticated, phone is immediately kicked out
    app.get("/admin").with_cookies_from(&laptop).await.assert_ok();
    app.get("/admin")
        .with_cookies_from(&phone)
        .await
        .assert_redirect_to("/admin/login");

    // Tablet logs in, then laptop changes password -> tablet is automatically logged out
    let tablet = app.post("/admin/login").form(creds).await;
    tablet.assert_redirect_to("/admin");
    app.get("/admin").with_cookies_from(&tablet).await.assert_ok();

    let pwd_res = app
        .put("/admin/profile/password")
        .with_cookies_from(&laptop)
        .from("/admin/profile")
        .form([
            ("current_password", "password"),
            ("password", "new-secret-123"),
            ("password_confirmation", "new-secret-123"),
        ])
        .await;
    pwd_res.assert_redirect_to("/admin/profile");

    app.get("/admin")
        .with_cookies_from(&laptop)
        .with_cookies_from(&pwd_res)
        .await
        .assert_ok();
    app.get("/admin")
        .with_cookies_from(&tablet)
        .await
        .assert_redirect_to("/admin/login");

    Ok(())
}

#[laravel::test]
async fn profile_avatar_upload(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    app.seed(seeders::admin).await;

    let login_res = app
        .post("/admin/login")
        .form([("username", "admin"), ("password", "password")])
        .await;
    login_res.assert_redirect_to("/admin");

    app.post("/admin/profile/avatar")
        .with_cookies_from(&login_res)
        .from("/admin/profile")
        .attach("avatar", Attachment::fake_image("avatar.png", 128, 128))
        .await
        .assert_redirect_to("/admin/profile");

    app.assert_database_missing("admin_users", json!({ "username": "admin", "avatar": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn reset_admin_password_command_revokes_sessions(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admin).await;

    let login_res = app
        .post("/admin/login")
        .form([("username", "admin"), ("password", "password")])
        .await;
    login_res.assert_redirect_to("/admin");

    app.command("admin:reset-password --username=admin --password=reset-pass-888")
        .await
        .assert_successful();

    // Existing browser session is immediately invalidated
    app.get("/admin")
        .with_cookies_from(&login_res)
        .await
        .assert_redirect_to("/admin/login");

    // New password logs in cleanly
    app.post("/admin/login")
        .form([("username", "admin"), ("password", "reset-pass-888")])
        .await
        .assert_redirect_to("/admin");

    Ok(())
}
