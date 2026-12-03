use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("admin_menus", |table| {
            table.string("title_en").length(100).nullable();
        })
        .await?;

    tx.schema()
        .create("admin_login_logs", |table| {
            table.id();
            table
                .foreign_id("admin_user_id")
                .nullable()
                .references("admin_users")
                .null_on_delete();
            table.string("username").length(120).index();
            table.string("status").length(20).index();
            table.string("reason").nullable();
            table.string("ip_address").length(64).nullable();
            table.string("device_name").length(120).default("Unknown Device");
            table.text("user_agent").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("admin_audit_logs", |table| {
            table.id();
            table
                .foreign_id("admin_user_id")
                .nullable()
                .references("admin_users")
                .null_on_delete();
            table.string("username").length(120).index();
            table.string("module").length(64).index();
            table.string("action").length(120).index();
            table.string("method").length(16);
            table.string("path");
            table.string("ip_address").length(64).nullable();
            table.text("user_agent").nullable();
            table.integer("status_code").default(200);
            table.big_integer("duration_ms").default(0);
            table.text("request_payload").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("admin_settings", |table| {
            table.id();
            table.string("group_key").length(64).index();
            table.string("key").length(120).unique();
            table.string("label").length(120);
            table.string("label_en").length(120).nullable();
            table.string("type").length(20).default("text");
            table.text("value").nullable();
            table.boolean("is_encrypted").default(false);
            table.boolean("is_builtin").default(false);
            table.integer("sort").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("admin_dict_types", |table| {
            table.id();
            table.string("name").length(100);
            table.string("name_en").length(100).nullable();
            table.string("code").length(100).unique();
            table.string("description").nullable();
            table.string("status").length(20).default("active").index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("admin_dict_items", |table| {
            table.id();
            table
                .foreign_id("dict_type_id")
                .references("admin_dict_types")
                .cascade_on_delete();
            table.string("label").length(100);
            table.string("label_en").length(100).nullable();
            table.string("value").length(100);
            table.string("color").length(32).default("secondary");
            table.integer("sort").default(0);
            table.string("status").length(20).default("active");
            table.timestamps();
            table.unique(["dict_type_id", "value"]);
        })
        .await?;

    tx.schema()
        .create("admin_attachments", |table| {
            table.id();
            table
                .foreign_id("admin_user_id")
                .nullable()
                .references("admin_users")
                .null_on_delete();
            table.string("disk").length(32).default("public");
            table.string("category").length(64).default("default").index();
            table.string("original_name");
            table.string("path").unique();
            table.string("mime_type").length(120);
            table.string("extension").length(24);
            table.big_integer("size_bytes").default(0);
            table.timestamps();
        })
        .await
}
