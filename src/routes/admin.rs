use laravel::head::{Head, Robots};
use laravel::prelude::*;

use crate::adminauth;
use crate::http::handlers::admin::{
    audits, dashboard, dictionaries, media, menus, profile, roles, sessions, settings, users,
};

pub fn routes(route: &mut Router) {
    route
        .prefix("/admin")
        .with_head(Head::new().robots(Robots::None))
        .group(|admin| {
            admin.middleware(adminauth::redirect_if_authenticated).group(|guest| {
                guest
                    .get("/login", sessions::create)
                    .with_head(Head::new().title("Sign In"));
                guest.post("/login", sessions::store);
            });

            admin
                .middleware((adminauth::authenticate, adminauth::audit_logger))
                .group(|authed| {
                    authed.post("/logout", sessions::destroy);
                    authed
                        .get("/", dashboard::show)
                        .with_head(Head::new().title("Dashboard"));

                    // Profile & Multi-Device Session Management
                    authed
                        .get("/profile", profile::edit)
                        .with_head(Head::new().title("Profile"));
                    authed.put("/profile", profile::update);
                    authed.post("/profile/avatar", profile::update_avatar);
                    authed.put("/profile/password", profile::update_password);
                    authed.delete("/profile/sessions/{session}", profile::destroy_session);
                    authed.post("/profile/sessions/logout-others", profile::destroy_other_sessions);

                    // Admin Users RBAC CRUD
                    authed
                        .get("/users", users::index)
                        .middleware(adminauth::require_permission("admin.users.view"))
                        .with_head(Head::new().title("Admin Users"));
                    authed.post("/users", users::store);
                    authed.put("/users/{user}", users::update);
                    authed.delete("/users/{user}", users::destroy);
                    authed.post("/users/{user}/kick", users::kick);

                    // Admin Roles & Permission Assignment CRUD
                    authed
                        .get("/roles", roles::index)
                        .middleware(adminauth::require_permission("admin.roles.view"))
                        .with_head(Head::new().title("Roles"));
                    authed.post("/roles", roles::store);
                    authed.put("/roles/{role}", roles::update);
                    authed.delete("/roles/{role}", roles::destroy);

                    // Admin Menu & Button Permission Tree CRUD
                    authed
                        .get("/menus", menus::index)
                        .middleware(adminauth::require_permission("admin.menus.view"))
                        .with_head(Head::new().title("Menus & Permissions"));
                    authed.post("/menus", menus::store);
                    authed.put("/menus/{menu}", menus::update);
                    authed.delete("/menus/{menu}", menus::destroy);

                    // System Dynamic Settings
                    authed
                        .get("/settings", settings::index)
                        .middleware(adminauth::require_permission("admin.settings.view"))
                        .with_head(Head::new().title("System Settings"));
                    authed.put("/settings", settings::update);
                    authed.post("/settings/test-s3", settings::test_s3);
                    authed.post("/settings", settings::store);
                    authed.delete("/settings/{setting}", settings::destroy);

                    // Data Dictionaries
                    authed
                        .get("/dictionaries", dictionaries::index)
                        .middleware(adminauth::require_permission("admin.dicts.view"))
                        .with_head(Head::new().title("Dictionaries"));
                    authed.post("/dictionaries/types", dictionaries::store_type);
                    authed.put("/dictionaries/types/{type}", dictionaries::update_type);
                    authed.delete("/dictionaries/types/{type}", dictionaries::destroy_type);
                    authed.post("/dictionaries/items", dictionaries::store_item);
                    authed.put("/dictionaries/items/{item}", dictionaries::update_item);
                    authed.delete("/dictionaries/items/{item}", dictionaries::destroy_item);

                    // Media / Attachment Library
                    authed
                        .get("/media", media::index)
                        .middleware(adminauth::require_permission("admin.media.view"))
                        .with_head(Head::new().title("Media Library"));
                    authed.post("/media", media::store);
                    authed.delete("/media/{attachment}", media::destroy);

                    // Security Audit Center (Operation Logs & Login Logs)
                    authed
                        .get("/audit-logs", audits::operation_index)
                        .middleware(adminauth::require_permission("admin.audits.view"))
                        .with_head(Head::new().title("Operation Logs"));
                    authed.post("/audit-logs/prune", audits::prune_operations);

                    authed
                        .get("/login-logs", audits::login_index)
                        .middleware(adminauth::require_permission("admin.login_logs.view"))
                        .with_head(Head::new().title("Login Logs"));
                    authed.post("/login-logs/prune", audits::prune_logins);
                });
        });
}
