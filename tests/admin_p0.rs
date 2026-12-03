use app::models::{AdminAttachment, AdminAuditLog, AdminDictType, AdminMenu, AdminSetting, AdminUser, MenuType};
use app::{seeders, settings};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn login_logs_and_automatic_redacted_audit_logs(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admin).await;

    // Failed login creates a failed login log
    app.post("/admin/login")
        .from("/admin/login")
        .form([("username", "admin"), ("password", "wrong-pass")])
        .await
        .assert_invalid(&["username"]);

    app.assert_database_has(
        "admin_login_logs",
        json!({
            "username": "admin",
            "status": "failed",
        }),
    )
    .await;

    // Successful login creates a success login log
    let login_res = app
        .post("/admin/login")
        .form([("username", "admin"), ("password", "password")])
        .await;
    login_res.assert_redirect_to("/admin");

    app.assert_database_has(
        "admin_login_logs",
        json!({
            "username": "admin",
            "status": "success",
        }),
    )
    .await;

    // Mutating request triggers audit_logger and redacts password
    app.post("/admin/users")
        .with_cookies_from(&login_res)
        .from("/admin/users")
        .json(json!({
            "username": "audit_target",
            "name": "Audit Target",
            "email": "audit@example.com",
            "password": "super-secret-password",
            "status": "active",
            "role_ids": [],
        }))
        .await
        .assert_redirect_to("/admin/users");

    let audit_log = AdminAuditLog::query()
        .filter(AdminAuditLog::action.eq("admin.users.store"))
        .order_by(AdminAuditLog::id.desc())
        .first_or_fail()
        .await?;

    let payload = audit_log
        .request_payload
        .expect("expected request_payload to be recorded");
    assert!(
        !payload.contains("super-secret-password"),
        "expected password to be redacted in audit payload, got: {payload}"
    );
    assert!(
        payload.contains("[REDACTED]"),
        "expected [REDACTED] marker in audit payload, got: {payload}"
    );

    app.get("/admin/audit-logs")
        .with_cookies_from(&login_res)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Audits/Operations");

    app.get("/admin/login-logs")
        .with_cookies_from(&login_res)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Audits/Logins");

    Ok(())
}

#[laravel::test]
async fn dynamic_settings_encryption_cache_and_protection(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admin).await;

    let login_res = app
        .post("/admin/login")
        .form([("username", "admin"), ("password", "password")])
        .await;
    login_res.assert_redirect_to("/admin");

    app.put("/admin/settings")
        .with_cookies_from(&login_res)
        .from("/admin/settings")
        .json(json!({
            "values": {
                "site.name": "Acme Enterprise Console",
                "security.webhook_secret": "whsec_live_987654321",
            }
        }))
        .await
        .assert_redirect_to("/admin/settings");

    // Transparent decryption via settings module
    assert_eq!(settings::string("site.name", "").await, "Acme Enterprise Console");
    assert_eq!(
        settings::string("security.webhook_secret", "").await,
        "whsec_live_987654321"
    );

    // Stored ciphertext in DB must not match plaintext
    let sec_row = AdminSetting::query()
        .filter(AdminSetting::key.eq("security.webhook_secret"))
        .first_or_fail()
        .await?;
    assert!(
        sec_row.value.as_deref().is_some_and(|v| v != "whsec_live_987654321"),
        "expected webhook_secret to be encrypted at rest in database"
    );

    // Builtin setting cannot be deleted
    app.delete(format!("/admin/settings/{}", sec_row.id))
        .with_cookies_from(&login_res)
        .header("accept", "application/json")
        .await
        .assert_forbidden();

    // Custom setting can be created and deleted
    app.post("/admin/settings")
        .with_cookies_from(&login_res)
        .from("/admin/settings")
        .json(json!({
            "group_key": "custom",
            "key": "custom.banner_text",
            "label": "顶部公告",
            "label_en": "Banner Text",
            "type": "text",
            "value": "Hello Laravel Rust",
            "sort": 10,
        }))
        .await
        .assert_redirect_to("/admin/settings");

    let custom_row = AdminSetting::query()
        .filter(AdminSetting::key.eq("custom.banner_text"))
        .first_or_fail()
        .await?;

    app.delete(format!("/admin/settings/{}", custom_row.id))
        .with_cookies_from(&login_res)
        .from("/admin/settings")
        .await
        .assert_redirect_to("/admin/settings");

    app.assert_database_missing("admin_settings", json!({ "key": "custom.banner_text" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn dictionaries_and_media_library_lifecycle(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    app.seed(seeders::admin).await;

    // Operator can create dictionaries & upload media, but cannot delete them
    let operator = app
        .post("/admin/login")
        .form([("username", "operator"), ("password", "password")])
        .await;
    operator.assert_redirect_to("/admin");

    app.post("/admin/dictionaries/types")
        .with_cookies_from(&operator)
        .from("/admin/dictionaries")
        .json(json!({
            "name": "支付渠道",
            "name_en": "Payment Channel",
            "code": "pay_channel",
            "status": "active",
        }))
        .await
        .assert_redirect_to("/admin/dictionaries");

    let dt = AdminDictType::query()
        .filter(AdminDictType::code.eq("pay_channel"))
        .first_or_fail()
        .await?;

    app.post("/admin/dictionaries/items")
        .with_cookies_from(&operator)
        .from("/admin/dictionaries")
        .json(json!({
            "dict_type_id": dt.id,
            "label": "微信支付",
            "label_en": "WeChat Pay",
            "value": "wechat",
            "color": "success",
            "sort": 1,
            "status": "active",
        }))
        .await
        .assert_redirect_to("/admin/dictionaries");

    // Operator lacks admin.dicts.delete
    app.delete(format!("/admin/dictionaries/types/{}", dt.id))
        .with_cookies_from(&operator)
        .header("accept", "application/json")
        .await
        .assert_forbidden();

    // Operator uploads an image via MediaPicker JSON endpoint
    app.post("/admin/media?picker=1")
        .with_cookies_from(&operator)
        .form([("category", "banner")])
        .attach("file", Attachment::fake_image("hero.png", 320, 180))
        .await
        .assert_ok()
        .assert_json_path("original_name", "hero.png")
        .assert_json_path("is_image", true);

    let att = AdminAttachment::query()
        .filter(AdminAttachment::original_name.eq("hero.png"))
        .first_or_fail()
        .await?;

    // Operator cannot delete media (missing admin.media.delete)
    app.delete(format!("/admin/media/{}", att.id))
        .with_cookies_from(&operator)
        .header("accept", "application/json")
        .await
        .assert_forbidden();

    // Super-admin deletes media cleanly
    let super_client = app
        .post("/admin/login")
        .form([("username", "admin"), ("password", "password")])
        .await;
    super_client.assert_redirect_to("/admin");

    app.delete(format!("/admin/media/{}", att.id))
        .with_cookies_from(&super_client)
        .from("/admin/media")
        .await
        .assert_redirect_to("/admin/media");

    app.assert_database_missing("admin_attachments", json!({ "id": att.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn edge_case_regressions_for_audit_self_edit_and_menu_tree(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    app.seed(seeders::admin).await;

    let browser_a = app
        .post("/admin/login")
        .form([("username", "admin"), ("password", "password")])
        .await;
    browser_a.assert_redirect_to("/admin");

    let browser_b = app
        .post("/admin/login")
        .form([("username", "admin"), ("password", "password")])
        .await;
    browser_b.assert_redirect_to("/admin");

    // 1. Custom secret setting without "secret"/"password" in key name is still redacted in audit logs
    app.post("/admin/settings")
        .with_cookies_from(&browser_a)
        .from("/admin/settings")
        .json(json!({
            "group_key": "custom",
            "key": "payment.cert_blob",
            "label": "支付证书",
            "label_en": "Payment Cert",
            "type": "secret",
            "value": "SUPER_SENSITIVE_CERT_111",
            "sort": 20,
        }))
        .await
        .assert_redirect_to("/admin/settings");

    app.put("/admin/settings")
        .with_cookies_from(&browser_a)
        .from("/admin/settings")
        .json(json!({
            "values": {
                "payment.cert_blob": "SUPER_SENSITIVE_CERT_222",
            }
        }))
        .await
        .assert_redirect_to("/admin/settings");

    let latest_audit = AdminAuditLog::query()
        .filter(AdminAuditLog::action.eq("admin.settings.update"))
        .order_by(AdminAuditLog::id.desc())
        .first_or_fail()
        .await?;

    let audit_payload = latest_audit
        .request_payload
        .expect("expected request_payload to be present");
    assert!(
        !audit_payload.contains("SUPER_SENSITIVE_CERT_222"),
        "expected encrypted custom setting value to be redacted in audit log, got: {audit_payload}"
    );

    // 2. Reject attaching a child menu under a button permission node
    let btn_node = AdminMenu::query()
        .filter(AdminMenu::menu_type.eq(MenuType::Button))
        .first_or_fail()
        .await?;

    app.post("/admin/menus")
        .with_cookies_from(&browser_a)
        .from("/admin/menus")
        .json(json!({
            "parent_id": btn_node.id,
            "type": "menu",
            "title": "非法子菜单",
            "path": "/admin/illegal",
            "sort": 1,
            "visible": true,
            "status": "active",
        }))
        .await
        .assert_invalid(&["parent_id"]);

    // 3. Reject SVG uploads by default to prevent stored XSS
    app.post("/admin/media")
        .with_cookies_from(&browser_a)
        .from("/admin/media")
        .form([("category", "default")])
        .attach("file", Attachment::fake("xss.svg", 2))
        .await
        .assert_invalid(&["file"]);

    // 4. Editing own password via Users CRUD keeps current browser signed in while revoking other browsers
    let super_admin = AdminUser::query()
        .filter(AdminUser::username.eq("admin"))
        .first_or_fail()
        .await?;

    let self_edit_res = app
        .put(format!("/admin/users/{}", super_admin.id))
        .with_cookies_from(&browser_a)
        .from("/admin/users")
        .json(json!({
            "username": "admin",
            "name": "超级管理员",
            "email": "admin@example.com",
            "password": "updated-self-pass-99",
            "status": "active",
            "role_ids": [],
        }))
        .await;
    self_edit_res.assert_redirect_to("/admin/users");

    app.get("/admin")
        .with_cookies_from(&browser_a)
        .with_cookies_from(&self_edit_res)
        .await
        .assert_ok();

    app.get("/admin")
        .with_cookies_from(&browser_b)
        .await
        .assert_redirect_to("/admin/login");

    Ok(())
}
