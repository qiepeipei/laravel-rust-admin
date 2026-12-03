use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;
use serde_json::json;

use crate::adminauth;
use crate::models::{AdminMenu, AdminMenuNode, AdminStatus, MenuType, build_menu_tree};

#[derive(Serialize)]
pub struct ParentOption {
    pub id: i64,
    pub title: String,
    pub title_en: Option<String>,
    #[serde(rename = "type")]
    pub menu_type: MenuType,
    pub depth: usize,
}

fn flatten_parent_options(nodes: &[AdminMenuNode], depth: usize) -> Vec<ParentOption> {
    let mut out = Vec::new();
    for n in nodes {
        if n.menu_type == MenuType::Button {
            continue;
        }
        out.push(ParentOption {
            id: n.id,
            title: n.title.clone(),
            title_en: n.title_en.clone(),
            menu_type: n.menu_type,
            depth,
        });
        if !n.children.is_empty() {
            out.extend(flatten_parent_options(&n.children, depth + 1));
        }
    }
    out
}

pub async fn index() -> laravel::Result<Page> {
    let all_menus = AdminMenu::query()
        .order_by(AdminMenu::sort)
        .order_by(AdminMenu::id)
        .get()
        .await?;

    let tree = build_menu_tree(&all_menus, false);
    let parent_options = flatten_parent_options(&tree, 0);

    Ok(inertia::render(
        "Admin/Menus/Index",
        props! {
            menuTree => tree,
            parentOptions => parent_options,
        },
    ))
}

#[laravel::input]
pub struct StoreMenuForm {
    #[validate(exists(AdminMenu::id))]
    pub parent_id: Option<i64>,
    #[serde(rename = "type")]
    #[validate(required, one_of("directory", "menu", "button"))]
    pub menu_type: String,
    #[validate(required, max_length(100))]
    pub title: String,
    #[validate(max_length(100))]
    pub title_en: Option<String>,
    #[validate(max_length(64))]
    pub icon: Option<String>,
    #[validate(max_length(255))]
    pub path: Option<String>,
    #[validate(max_length(120))]
    pub permission: Option<String>,
    #[serde(default)]
    #[validate(between(0, 9999))]
    pub sort: i32,
    #[serde(default)]
    pub visible: bool,
    #[validate(required, one_of("active", "disabled"))]
    pub status: String,
}

impl ValidatesRequest for StoreMenuForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.menus.create").await?;
        Ok(true)
    }
}

fn parse_menu_type(raw: &str) -> MenuType {
    match raw {
        "menu" => MenuType::Menu,
        "button" => MenuType::Button,
        _ => MenuType::Directory,
    }
}

pub async fn store(Valid(form): Valid<StoreMenuForm>) -> laravel::Result<Redirect> {
    if let Some(pid) = form.parent_id {
        let parent = AdminMenu::find_or_fail(pid).await?;
        if parent.menu_type == MenuType::Button {
            invalid!(parent_id => "按钮权限节点不能作为上级父节点。");
        }
    }

    let menu_type = parse_menu_type(&form.menu_type);
    if menu_type == MenuType::Menu && form.path.as_deref().unwrap_or("").is_empty() {
        invalid!(path => "页面菜单必须填写前端访问路径（如 /admin/users）。");
    }
    if menu_type == MenuType::Button && form.permission.as_deref().unwrap_or("").is_empty() {
        invalid!(permission => "按钮权限节点必须填写权限标识码。");
    }

    let visible = if menu_type == MenuType::Button {
        false
    } else {
        form.visible
    };
    let status = if form.status == "disabled" {
        AdminStatus::Disabled
    } else {
        AdminStatus::Active
    };

    create!(AdminMenu {
        parent_id: form.parent_id,
        menu_type,
        title: &form.title,
        title_en: form.title_en,
        icon: form.icon,
        path: form.path,
        permission: form.permission,
        sort: form.sort,
        visible,
        status,
    })
    .await?;

    inertia::flash("toast", "菜单节点创建成功。")?;
    Ok(Redirect::back())
}

#[laravel::input]
pub struct UpdateMenuForm {
    #[validate(exists(AdminMenu::id))]
    pub parent_id: Option<i64>,
    #[serde(rename = "type")]
    #[validate(required, one_of("directory", "menu", "button"))]
    pub menu_type: String,
    #[validate(required, max_length(100))]
    pub title: String,
    #[validate(max_length(100))]
    pub title_en: Option<String>,
    #[validate(max_length(64))]
    pub icon: Option<String>,
    #[validate(max_length(255))]
    pub path: Option<String>,
    #[validate(max_length(120))]
    pub permission: Option<String>,
    #[serde(default)]
    #[validate(between(0, 9999))]
    pub sort: i32,
    #[serde(default)]
    pub visible: bool,
    #[validate(required, one_of("active", "disabled"))]
    pub status: String,
}

impl ValidatesRequest for UpdateMenuForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.menus.update").await?;
        Ok(true)
    }
}

pub async fn update(Params(menu_id): Params<i64>, Valid(form): Valid<UpdateMenuForm>) -> laravel::Result<Redirect> {
    let mut target = AdminMenu::find_or_fail(menu_id).await?;

    if let Some(pid) = form.parent_id {
        if pid == target.id {
            invalid!(parent_id => "不能将当前节点自身设为上级节点。");
        }
        let all_menus = AdminMenu::all().await?;
        let menu_map: HashMap<i64, AdminMenu> = all_menus.into_iter().map(|m| (m.id, m)).collect();

        if let Some(parent) = menu_map.get(&pid)
            && parent.menu_type == MenuType::Button
        {
            invalid!(parent_id => "按钮权限节点不能作为上级父节点。");
        }

        let mut curr = Some(pid);
        while let Some(cid) = curr {
            if cid == target.id {
                invalid!(parent_id => "不能将当前节点的子孙节点设为上级节点。");
            }
            curr = menu_map.get(&cid).and_then(|node| node.parent_id);
        }
    }

    let menu_type = parse_menu_type(&form.menu_type);
    if menu_type == MenuType::Menu && form.path.as_deref().unwrap_or("").is_empty() {
        invalid!(path => "页面菜单必须填写前端访问路径（如 /admin/users）。");
    }
    if menu_type == MenuType::Button && form.permission.as_deref().unwrap_or("").is_empty() {
        invalid!(permission => "按钮权限节点必须填写权限标识码。");
    }

    let visible = if menu_type == MenuType::Button {
        false
    } else {
        form.visible
    };
    let status = if form.status == "disabled" {
        AdminStatus::Disabled
    } else {
        AdminStatus::Active
    };

    update!(target {
        parent_id: form.parent_id,
        menu_type,
        title: form.title,
        title_en: form.title_en,
        icon: form.icon,
        path: form.path,
        permission: form.permission,
        sort: form.sort,
        visible,
        status,
    })
    .await?;

    inertia::flash("toast", "菜单节点已更新。")?;
    Ok(Redirect::back())
}

pub async fn destroy(Params(menu_id): Params<i64>, request: Request) -> laravel::Result<Response> {
    adminauth::authorize("admin.menus.delete").await?;

    let target = AdminMenu::find_or_fail(menu_id).await?;

    let has_children = AdminMenu::query()
        .filter(AdminMenu::parent_id.eq(target.id))
        .exists()
        .await?;

    if has_children {
        let msg = "请先删除该节点下的子菜单或按钮权限。";
        if request.wants_json() {
            return Ok((StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "message": msg }))).into_response());
        }
        inertia::flash("error", msg)?;
        return Ok(Redirect::back().into_response());
    }

    target.delete().await?;
    inertia::flash("toast", "菜单节点已删除。")?;
    Ok(Redirect::back().into_response())
}
