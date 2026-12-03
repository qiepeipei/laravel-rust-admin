use std::collections::{HashMap, HashSet};

use laravel::model::{BelongsToMany, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{AdminRole, AdminStatus};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum MenuType {
    Directory,
    #[default]
    Menu,
    Button,
}

#[model]
pub struct AdminMenu {
    pub id: i64,
    pub parent_id: Option<i64>,
    #[column("type")]
    #[serde(rename = "type")]
    #[default]
    pub menu_type: MenuType,
    pub title: String,
    pub title_en: Option<String>,
    pub icon: Option<String>,
    pub path: Option<String>,
    pub permission: Option<String>,
    #[default]
    pub sort: i32,
    #[default]
    pub visible: bool,
    #[default]
    pub status: AdminStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(
        table = "admin_menu_role",
        foreign_join_key = "admin_menu_id",
        related_join_key = "admin_role_id"
    )]
    pub roles: BelongsToMany<AdminRole>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AdminMenuNode {
    pub id: i64,
    pub parent_id: Option<i64>,
    #[serde(rename = "type")]
    pub menu_type: MenuType,
    pub title: String,
    pub title_en: Option<String>,
    pub icon: Option<String>,
    pub path: Option<String>,
    pub permission: Option<String>,
    pub sort: i32,
    pub visible: bool,
    pub status: AdminStatus,
    pub children: Vec<AdminMenuNode>,
}

pub fn build_menu_tree(items: &[AdminMenu], sidebar_only: bool) -> Vec<AdminMenuNode> {
    let mut filtered: Vec<AdminMenu> = items
        .iter()
        .filter(|item| {
            if sidebar_only {
                item.status == AdminStatus::Active && item.visible && item.menu_type != MenuType::Button
            } else {
                true
            }
        })
        .cloned()
        .collect();

    filtered.sort_by(|a, b| a.sort.cmp(&b.sort).then_with(|| a.id.cmp(&b.id)));

    let valid_ids: HashSet<i64> = filtered.iter().map(|item| item.id).collect();
    let mut by_parent: HashMap<i64, Vec<AdminMenu>> = HashMap::new();
    let mut roots: Vec<AdminMenu> = Vec::new();

    for item in filtered {
        match item.parent_id {
            Some(pid) if valid_ids.contains(&pid) => {
                by_parent.entry(pid).or_default().push(item);
            }
            _ => roots.push(item),
        }
    }

    fn build_nodes(
        list: &[AdminMenu],
        by_parent: &HashMap<i64, Vec<AdminMenu>>,
        sidebar_only: bool,
    ) -> Vec<AdminMenuNode> {
        let mut nodes = Vec::with_capacity(list.len());
        for m in list {
            let children = by_parent
                .get(&m.id)
                .map(|c| build_nodes(c, by_parent, sidebar_only))
                .unwrap_or_default();

            let empty_path = m.path.as_deref().unwrap_or_default().is_empty();
            if sidebar_only && m.menu_type == MenuType::Directory && children.is_empty() && empty_path {
                continue;
            }

            nodes.push(AdminMenuNode {
                id: m.id,
                parent_id: m.parent_id,
                menu_type: m.menu_type,
                title: m.title.clone(),
                title_en: m.title_en.clone(),
                icon: m.icon.clone(),
                path: m.path.clone(),
                permission: m.permission.clone(),
                sort: m.sort,
                visible: m.visible,
                status: m.status,
                children,
            });
        }
        nodes
    }

    build_nodes(&roots, &by_parent, sidebar_only)
}
