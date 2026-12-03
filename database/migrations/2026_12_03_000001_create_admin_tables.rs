use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("admin_users", |table| {
            table.id();
            table.string("username").length(64).unique();
            table.string("name").length(100);
            table.string("email").unique();
            table.string("avatar").nullable();
            table.string("password");
            table.remember_token();
            table.string("status").length(20).default("active").index();
            table.timestamp("last_login_at").nullable();
            table.string("last_login_ip").length(64).nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("admin_roles", |table| {
            table.id();
            table.string("name").length(100);
            table.string("slug").length(100).unique();
            table.string("description").nullable();
            table.string("status").length(20).default("active").index();
            table.integer("sort").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("admin_menus", |table| {
            table.id();
            table
                .foreign_id("parent_id")
                .nullable()
                .references("admin_menus")
                .null_on_delete();
            table.string("type").length(20).default("menu");
            table.string("title").length(100);
            table.string("icon").length(64).nullable();
            table.string("path").nullable();
            table.string("permission").length(120).nullable().index();
            table.integer("sort").default(0);
            table.boolean("visible").default(true);
            table.string("status").length(20).default("active").index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("admin_role_user", |table| {
            table.foreign_id("admin_user_id").constrained().cascade_on_delete();
            table.foreign_id("admin_role_id").constrained().cascade_on_delete();
            table.unique(["admin_user_id", "admin_role_id"]);
        })
        .await?;

    tx.schema()
        .create("admin_menu_role", |table| {
            table.foreign_id("admin_role_id").constrained().cascade_on_delete();
            table.foreign_id("admin_menu_id").constrained().cascade_on_delete();
            table.unique(["admin_role_id", "admin_menu_id"]);
        })
        .await?;

    tx.schema()
        .create("admin_sessions", |table| {
            table.id();
            table.foreign_id("admin_user_id").constrained().cascade_on_delete();
            table.string("token_hash").length(64).unique();
            table.string("device_name").length(120).default("Unknown Device");
            table.string("ip_address").length(64).nullable();
            table.text("user_agent").nullable();
            table.timestamp("last_active_at");
            table.timestamp("expires_at").index();
            table.timestamps();
        })
        .await
}
