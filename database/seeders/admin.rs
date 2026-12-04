use laravel::db::seeder;
use laravel::hash;
use laravel::model::create;

use crate::models::{
    AdminDictItem, AdminDictType, AdminMenu, AdminRole, AdminSetting, AdminStatus, AdminUser, MenuType,
    SUPER_ADMIN_ROLE_SLUG, SettingType,
};

#[seeder(without_events)]
pub async fn admin() -> laravel::Result<()> {
    let super_role = AdminRole::first_or_create(
        AdminRole::slug.eq(SUPER_ADMIN_ROLE_SLUG),
        create!(AdminRole {
            name: "超级管理员",
            slug: SUPER_ADMIN_ROLE_SLUG,
            description: Some("拥有后台全部系统与业务权限的内置超级管理员角色".to_owned()),
            status: AdminStatus::Active,
            sort: 1,
        }),
    )
    .await?;

    let operator_role = AdminRole::first_or_create(
        AdminRole::slug.eq("operator"),
        create!(AdminRole {
            name: "系统运营",
            slug: "operator",
            description: Some("日常运营管理员，可管理内容、字典、媒体及查看审计日志，无高危删除权限".to_owned()),
            status: AdminStatus::Active,
            sort: 10,
        }),
    )
    .await?;

    let auditor_role = AdminRole::first_or_create(
        AdminRole::slug.eq("auditor"),
        create!(AdminRole {
            name: "只读审计员",
            slug: "auditor",
            description: Some("只读安全审计角色，可浏览全部后台配置与安全审计记录".to_owned()),
            status: AdminStatus::Active,
            sort: 20,
        }),
    )
    .await?;

    let mut all_menu_ids: Vec<i64> = Vec::new();
    let mut operator_menu_ids: Vec<i64> = Vec::new();
    let mut auditor_menu_ids: Vec<i64> = Vec::new();

    macro_rules! seed_menu {
        ($parent:expr, $mtype:expr, $title:expr, $title_en:expr, $icon:expr, $path:expr, $perm:expr, $sort:expr, $op:expr, $aud:expr) => {{
            let parent_id: Option<i64> = $parent;
            let menu_type: MenuType = $mtype;
            let title: &str = $title;
            let title_en: &str = $title_en;
            let icon: Option<&str> = $icon;
            let path: Option<&str> = $path;
            let perm: Option<&str> = $perm;
            let sort: i32 = $sort;

            let cond = if let Some(p) = perm {
                AdminMenu::permission.eq(p)
            } else if let Some(p) = path {
                AdminMenu::path.eq(p)
            } else {
                AdminMenu::title.eq(title) & AdminMenu::menu_type.eq(menu_type)
            };

            let menu = AdminMenu::update_or_create(
                cond,
                create!(AdminMenu {
                    parent_id,
                    menu_type,
                    title,
                    title_en: Some(title_en.to_owned()),
                    icon: icon.map(str::to_owned),
                    path: path.map(str::to_owned),
                    permission: perm.map(str::to_owned),
                    sort,
                    visible: menu_type != MenuType::Button,
                    status: AdminStatus::Active,
                }),
            )
            .await?;

            all_menu_ids.push(menu.id);
            if $op {
                operator_menu_ids.push(menu.id);
            }
            if $aud {
                auditor_menu_ids.push(menu.id);
            }
            menu
        }};
    }

    // 1. Dashboard
    seed_menu!(
        None,
        MenuType::Menu,
        "工作台",
        "Dashboard",
        Some("LayoutDashboard"),
        Some("/admin"),
        Some("admin.dashboard.view"),
        1,
        true,
        true
    );

    // 2. Access Control Directory
    let sys_dir = seed_menu!(
        None,
        MenuType::Directory,
        "系统权限",
        "Access Control",
        Some("ShieldCheck"),
        None,
        None,
        10,
        true,
        true
    );

    let users_menu = seed_menu!(
        Some(sys_dir.id),
        MenuType::Menu,
        "管理员管理",
        "Admin Users",
        Some("Users"),
        Some("/admin/users"),
        Some("admin.users.view"),
        1,
        true,
        true
    );
    seed_menu!(
        Some(users_menu.id),
        MenuType::Button,
        "新增管理员",
        "Create Admin",
        None,
        None,
        Some("admin.users.create"),
        1,
        true,
        false
    );
    seed_menu!(
        Some(users_menu.id),
        MenuType::Button,
        "编辑管理员",
        "Edit Admin",
        None,
        None,
        Some("admin.users.update"),
        2,
        true,
        false
    );
    seed_menu!(
        Some(users_menu.id),
        MenuType::Button,
        "删除管理员",
        "Delete Admin",
        None,
        None,
        Some("admin.users.delete"),
        3,
        false,
        false
    );
    seed_menu!(
        Some(users_menu.id),
        MenuType::Button,
        "强制下线会话",
        "Kick Sessions",
        None,
        None,
        Some("admin.users.kick"),
        4,
        false,
        false
    );

    let roles_menu = seed_menu!(
        Some(sys_dir.id),
        MenuType::Menu,
        "角色管理",
        "Roles",
        Some("KeyRound"),
        Some("/admin/roles"),
        Some("admin.roles.view"),
        2,
        true,
        true
    );
    seed_menu!(
        Some(roles_menu.id),
        MenuType::Button,
        "新增角色",
        "Create Role",
        None,
        None,
        Some("admin.roles.create"),
        1,
        false,
        false
    );
    seed_menu!(
        Some(roles_menu.id),
        MenuType::Button,
        "编辑与授权",
        "Edit Role",
        None,
        None,
        Some("admin.roles.update"),
        2,
        false,
        false
    );
    seed_menu!(
        Some(roles_menu.id),
        MenuType::Button,
        "删除角色",
        "Delete Role",
        None,
        None,
        Some("admin.roles.delete"),
        3,
        false,
        false
    );

    let menus_menu = seed_menu!(
        Some(sys_dir.id),
        MenuType::Menu,
        "菜单与权限",
        "Menus & Permissions",
        Some("Menu"),
        Some("/admin/menus"),
        Some("admin.menus.view"),
        3,
        true,
        true
    );
    seed_menu!(
        Some(menus_menu.id),
        MenuType::Button,
        "新增菜单",
        "Create Menu",
        None,
        None,
        Some("admin.menus.create"),
        1,
        false,
        false
    );
    seed_menu!(
        Some(menus_menu.id),
        MenuType::Button,
        "编辑菜单",
        "Edit Menu",
        None,
        None,
        Some("admin.menus.update"),
        2,
        false,
        false
    );
    seed_menu!(
        Some(menus_menu.id),
        MenuType::Button,
        "删除菜单",
        "Delete Menu",
        None,
        None,
        Some("admin.menus.delete"),
        3,
        false,
        false
    );

    // 3. System Management Directory
    let cfg_dir = seed_menu!(
        None,
        MenuType::Directory,
        "系统管理",
        "System",
        Some("Sliders"),
        None,
        None,
        20,
        true,
        true
    );

    let settings_menu = seed_menu!(
        Some(cfg_dir.id),
        MenuType::Menu,
        "系统配置",
        "System Settings",
        Some("Settings"),
        Some("/admin/settings"),
        Some("admin.settings.view"),
        1,
        true,
        true
    );
    seed_menu!(
        Some(settings_menu.id),
        MenuType::Button,
        "修改系统配置",
        "Update Settings",
        None,
        None,
        Some("admin.settings.update"),
        1,
        false,
        false
    );

    let dict_menu = seed_menu!(
        Some(cfg_dir.id),
        MenuType::Menu,
        "数据字典",
        "Dictionaries",
        Some("BookOpen"),
        Some("/admin/dictionaries"),
        Some("admin.dicts.view"),
        2,
        true,
        true
    );
    seed_menu!(
        Some(dict_menu.id),
        MenuType::Button,
        "新增字典",
        "Create Dictionary",
        None,
        None,
        Some("admin.dicts.create"),
        1,
        true,
        false
    );
    seed_menu!(
        Some(dict_menu.id),
        MenuType::Button,
        "编辑字典",
        "Edit Dictionary",
        None,
        None,
        Some("admin.dicts.update"),
        2,
        true,
        false
    );
    seed_menu!(
        Some(dict_menu.id),
        MenuType::Button,
        "删除字典",
        "Delete Dictionary",
        None,
        None,
        Some("admin.dicts.delete"),
        3,
        false,
        false
    );

    let media_menu = seed_menu!(
        Some(cfg_dir.id),
        MenuType::Menu,
        "媒体文件库",
        "Media Library",
        Some("Image"),
        Some("/admin/media"),
        Some("admin.media.view"),
        3,
        true,
        true
    );
    seed_menu!(
        Some(media_menu.id),
        MenuType::Button,
        "上传媒体文件",
        "Upload Media",
        None,
        None,
        Some("admin.media.upload"),
        1,
        true,
        false
    );
    seed_menu!(
        Some(media_menu.id),
        MenuType::Button,
        "删除媒体文件",
        "Delete Media",
        None,
        None,
        Some("admin.media.delete"),
        2,
        false,
        false
    );

    // 4. Security Audit Directory
    let audit_dir = seed_menu!(
        None,
        MenuType::Directory,
        "安全审计",
        "Security Audit",
        Some("ScrollText"),
        None,
        None,
        30,
        true,
        true
    );

    let op_log_menu = seed_menu!(
        Some(audit_dir.id),
        MenuType::Menu,
        "操作审计",
        "Operation Logs",
        Some("Activity"),
        Some("/admin/audit-logs"),
        Some("admin.audits.view"),
        1,
        true,
        true
    );
    seed_menu!(
        Some(op_log_menu.id),
        MenuType::Button,
        "清理操作日志",
        "Prune Operation Logs",
        None,
        None,
        Some("admin.audits.prune"),
        1,
        false,
        false
    );

    let login_log_menu = seed_menu!(
        Some(audit_dir.id),
        MenuType::Menu,
        "登录日志",
        "Login Logs",
        Some("History"),
        Some("/admin/login-logs"),
        Some("admin.login_logs.view"),
        2,
        true,
        true
    );
    seed_menu!(
        Some(login_log_menu.id),
        MenuType::Button,
        "清理登录日志",
        "Prune Login Logs",
        None,
        None,
        Some("admin.login_logs.prune"),
        1,
        false,
        false
    );

    super_role.menus().sync(&all_menu_ids).await?;
    operator_role.menus().sync(&operator_menu_ids).await?;
    auditor_role.menus().sync(&auditor_menu_ids).await?;

    seed_default_settings().await?;
    seed_default_dictionaries().await?;

    let hashed = hash::make("password").await?;

    let super_admin = AdminUser::first_or_create(
        AdminUser::username.eq("admin"),
        create!(AdminUser {
            username: "admin",
            name: "超级管理员",
            email: "admin@example.com",
            password: hashed.clone(),
            status: AdminStatus::Active,
        }),
    )
    .await?;
    super_admin.roles().sync([super_role.id]).await?;

    let operator_user = AdminUser::first_or_create(
        AdminUser::username.eq("operator"),
        create!(AdminUser {
            username: "operator",
            name: "运营专员",
            email: "operator@example.com",
            password: hashed,
            status: AdminStatus::Active,
        }),
    )
    .await?;
    operator_user.roles().sync([operator_role.id]).await?;

    Ok(())
}

async fn seed_default_settings() -> laravel::Result<()> {
    let defaults = [
        (
            "basic",
            "site.name",
            "后台系统名称",
            "Console Name",
            SettingType::Text,
            Some("Laravel Rust Admin"),
            false,
            1,
        ),
        (
            "basic",
            "site.copyright",
            "页脚版权声明",
            "Footer Copyright",
            SettingType::Text,
            Some("© 2026 Laravel Rust Admin"),
            false,
            2,
        ),
        (
            "security",
            "security.login_rate_limit",
            "每分钟最大登录尝试次数",
            "Max Login Attempts / Min",
            SettingType::Number,
            Some("5"),
            false,
            1,
        ),
        (
            "security",
            "security.webhook_secret",
            "安全告警 Webhook 密钥",
            "Alert Webhook Secret",
            SettingType::Secret,
            None,
            true,
            2,
        ),
        (
            "upload",
            "upload.driver",
            "默认存储引擎 (local / s3)",
            "Storage Driver (local / s3)",
            SettingType::Text,
            Some("local"),
            false,
            0,
        ),
        (
            "upload",
            "upload.max_size_kb",
            "单文件最大上传限制 (KB)",
            "Max Upload File Size (KB)",
            SettingType::Number,
            Some("5120"),
            false,
            1,
        ),
        (
            "upload",
            "upload.allowed_extensions",
            "允许上传的文件后缀 (逗号分隔)",
            "Allowed File Extensions",
            SettingType::Text,
            Some("png,jpg,jpeg,webp,gif,ico,pdf,csv,txt,zip,doc,docx,xls,xlsx"),
            false,
            2,
        ),
        (
            "upload",
            "upload.s3_endpoint",
            "S3 API 服务端点 (Endpoint)",
            "S3 API Endpoint",
            SettingType::Text,
            None,
            false,
            10,
        ),
        (
            "upload",
            "upload.s3_bucket",
            "S3 存储桶名称 (Bucket)",
            "Bucket Name",
            SettingType::Text,
            None,
            false,
            11,
        ),
        (
            "upload",
            "upload.s3_region",
            "S3 区域标识 (Region)",
            "S3 Region",
            SettingType::Text,
            Some("auto"),
            false,
            12,
        ),
        (
            "upload",
            "upload.s3_access_key",
            "S3 Access Key ID",
            "Access Key ID",
            SettingType::Text,
            None,
            false,
            13,
        ),
        (
            "upload",
            "upload.s3_secret_key",
            "S3 Secret Access Key",
            "Secret Access Key",
            SettingType::Secret,
            None,
            true,
            14,
        ),
        (
            "upload",
            "upload.s3_public_url",
            "公开访问域名 / CDN 域名",
            "Public Base / CDN URL",
            SettingType::Text,
            None,
            false,
            15,
        ),
        (
            "upload",
            "upload.s3_path_style",
            "寻址风格 (auto / true / false)",
            "Path-Style Mode",
            SettingType::Text,
            Some("auto"),
            false,
            16,
        ),
        (
            "upload",
            "upload.s3_prefix",
            "存储目录前缀 (可选)",
            "Object Key Prefix",
            SettingType::Text,
            None,
            false,
            17,
        ),
    ];

    for (group_key, key, label, label_en, setting_type, value, is_encrypted, sort) in defaults {
        AdminSetting::first_or_create(
            AdminSetting::key.eq(key),
            create!(AdminSetting {
                group_key,
                key,
                label,
                label_en: Some(label_en.to_owned()),
                setting_type,
                value: value.map(str::to_owned),
                is_encrypted,
                is_builtin: true,
                sort,
            }),
        )
        .await?;
    }

    Ok(())
}

async fn seed_default_dictionaries() -> laravel::Result<()> {
    let status_dict = AdminDictType::first_or_create(
        AdminDictType::code.eq("common_status"),
        create!(AdminDictType {
            name: "通用状态",
            name_en: Some("Common Status".to_owned()),
            code: "common_status",
            description: Some("系统通用的启用/禁用状态枚举".to_owned()),
            status: AdminStatus::Active,
        }),
    )
    .await?;

    for (label, label_en, value, color, sort) in [
        ("正常启用", "Active", "active", "success", 1),
        ("已停用", "Disabled", "disabled", "destructive", 2),
    ] {
        AdminDictItem::first_or_create(
            AdminDictItem::dict_type_id.eq(status_dict.id) & AdminDictItem::value.eq(value),
            create!(AdminDictItem {
                dict_type_id: status_dict.id,
                label,
                label_en: Some(label_en.to_owned()),
                value,
                color,
                sort,
                status: AdminStatus::Active,
            }),
        )
        .await?;
    }

    let priority_dict = AdminDictType::first_or_create(
        AdminDictType::code.eq("notice_priority"),
        create!(AdminDictType {
            name: "通知优先级",
            name_en: Some("Notice Priority".to_owned()),
            code: "notice_priority",
            description: Some("系统工单与公告的重要程度分级".to_owned()),
            status: AdminStatus::Active,
        }),
    )
    .await?;

    for (label, label_en, value, color, sort) in [
        ("普通通知", "Low", "low", "secondary", 1),
        ("重要提醒", "Medium", "medium", "warning", 2),
        ("紧急告警", "Urgent", "urgent", "destructive", 3),
    ] {
        AdminDictItem::first_or_create(
            AdminDictItem::dict_type_id.eq(priority_dict.id) & AdminDictItem::value.eq(value),
            create!(AdminDictItem {
                dict_type_id: priority_dict.id,
                label,
                label_en: Some(label_en.to_owned()),
                value,
                color,
                sort,
                status: AdminStatus::Active,
            }),
        )
        .await?;
    }

    Ok(())
}
