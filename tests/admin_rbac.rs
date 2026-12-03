use app::models::{AdminRole, AdminUser, SUPER_ADMIN_ROLE_SLUG};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn rbac_permissions_and_super_admin_protection(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admin).await;

    // Login as operator (has admin.users.view, admin.users.create, admin.users.update; lacks delete & role write)
    let operator = app
        .post("/admin/login")
        .form([("username", "operator"), ("password", "password")])
        .await;
    operator.assert_redirect_to("/admin");

    app.get("/admin/users")
        .with_cookies_from(&operator)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Users/Index");

    // Operator can create a new admin user
    app.post("/admin/users")
        .with_cookies_from(&operator)
        .from("/admin/users")
        .json(json!({
            "username": "newstaff",
            "name": "New Staff",
            "email": "newstaff@example.com",
            "password": "password123",
            "status": "active",
            "role_ids": [],
        }))
        .await
        .assert_redirect_to("/admin/users");

    let created = AdminUser::query()
        .filter(AdminUser::username.eq("newstaff"))
        .first_or_fail()
        .await?;

    // Operator is forbidden from deleting admin users (missing admin.users.delete)
    app.delete(format!("/admin/users/{}", created.id))
        .with_cookies_from(&operator)
        .header("accept", "application/json")
        .await
        .assert_forbidden();

    // Operator is forbidden from creating roles (missing admin.roles.create)
    app.post("/admin/roles")
        .with_cookies_from(&operator)
        .json(json!({
            "name": "Unauthorized Role",
            "slug": "unauth-role",
            "status": "active",
            "sort": 10,
            "menu_ids": [],
        }))
        .await
        .assert_forbidden();

    // Super-admin can create roles, menus, and delete ordinary admin users,
    // but CANNOT delete initial super-admin or built-in super-admin role
    let super_client = app
        .post("/admin/login")
        .form([("username", "admin"), ("password", "password")])
        .await;
    super_client.assert_redirect_to("/admin");

    let super_admin = AdminUser::query()
        .filter(AdminUser::username.eq("admin"))
        .first_or_fail()
        .await?;

    app.delete(format!("/admin/users/{}", super_admin.id))
        .with_cookies_from(&super_client)
        .header("accept", "application/json")
        .await
        .assert_forbidden();

    let super_role = AdminRole::query()
        .filter(AdminRole::slug.eq(SUPER_ADMIN_ROLE_SLUG))
        .first_or_fail()
        .await?;

    app.delete(format!("/admin/roles/{}", super_role.id))
        .with_cookies_from(&super_client)
        .header("accept", "application/json")
        .await
        .assert_forbidden();

    // Super-admin can create a new menu node and delete the ordinary admin user
    app.post("/admin/menus")
        .with_cookies_from(&super_client)
        .from("/admin/menus")
        .json(json!({
            "parent_id": null,
            "type": "menu",
            "title": "工单管理",
            "icon": "Activity",
            "path": "/admin/tickets",
            "permission": "admin.tickets.view",
            "sort": 50,
            "visible": true,
            "status": "active",
        }))
        .await
        .assert_redirect_to("/admin/menus");

    app.assert_database_has("admin_menus", json!({ "permission": "admin.tickets.view" }))
        .await;

    app.delete(format!("/admin/users/{}", created.id))
        .with_cookies_from(&super_client)
        .from("/admin/users")
        .await
        .assert_redirect_to("/admin/users");

    app.assert_database_missing("admin_users", json!({ "username": "newstaff" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn unknown_sort_column_falls_back_safely_without_panic(app: Application) -> laravel::Result<()> {
    app.seed(seeders::admin).await;

    let login_res = app
        .post("/admin/login")
        .form([("username", "admin"), ("password", "password")])
        .await;
    login_res.assert_redirect_to("/admin");

    app.get("/admin/users?sort=non_existent_column&direction=desc")
        .with_cookies_from(&login_res)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Users/Index");

    Ok(())
}
