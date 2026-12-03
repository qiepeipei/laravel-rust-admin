use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};

use serde::Serialize;

use crate::models::{AdminMenu, AdminMenuNode, AdminRole, AdminSession, AdminStatus, AdminUser, build_menu_tree};

#[derive(Default)]
struct AdminRequestState {
    user: Option<AdminUser>,
    session: Option<AdminSession>,
}

#[laravel::once]
async fn request_state() -> Arc<RwLock<AdminRequestState>> {
    Arc::new(RwLock::new(AdminRequestState::default()))
}

pub async fn set_current(user: Option<AdminUser>, session: Option<AdminSession>) {
    let state = request_state().await;
    if let Ok(mut guard) = state.write() {
        guard.user = user;
        guard.session = session;
    }
}

pub async fn current() -> Option<AdminUser> {
    let state = request_state().await;
    state.read().ok().and_then(|guard| guard.user.clone())
}

pub async fn current_session() -> Option<AdminSession> {
    let state = request_state().await;
    state.read().ok().and_then(|guard| guard.session.clone())
}

pub async fn check() -> bool {
    current().await.is_some()
}

pub async fn require_current() -> laravel::Result<AdminUser> {
    current().await.ok_or_else(|| laravel::abort(401))
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ResolvedAccess {
    pub permissions: Vec<String>,
    pub menus: Vec<AdminMenuNode>,
}

#[laravel::once]
pub async fn access() -> laravel::Result<ResolvedAccess> {
    let Some(admin) = current().await else {
        return Ok(ResolvedAccess::default());
    };

    let all_active_menus = AdminMenu::query()
        .filter(AdminMenu::status.eq(AdminStatus::Active))
        .order_by(AdminMenu::sort)
        .order_by(AdminMenu::id)
        .get()
        .await?;

    if admin.is_super_admin() {
        let mut perms = vec!["*".to_owned()];
        for m in &all_active_menus {
            if let Some(code) = m.permission.as_deref().filter(|s| !s.is_empty())
                && !perms.iter().any(|existing| existing == code)
            {
                perms.push(code.to_owned());
            }
        }
        return Ok(ResolvedAccess {
            permissions: perms,
            menus: build_menu_tree(&all_active_menus, true),
        });
    }

    let loaded_roles = if let Some(roles) = admin.roles.try_loaded() {
        roles.to_vec()
    } else {
        admin.roles().get().await?
    };

    let active_role_ids: Vec<i64> = loaded_roles
        .into_iter()
        .filter(|r| r.status == AdminStatus::Active)
        .map(|r| r.id)
        .collect();

    if active_role_ids.is_empty() {
        return Ok(ResolvedAccess::default());
    }

    let roles_with_menus = AdminRole::query()
        .filter(AdminRole::id.is_in(active_role_ids))
        .with(AdminRole::menus)
        .get()
        .await?;

    let mut allowed_menu_ids: HashSet<i64> = HashSet::new();
    for role in &roles_with_menus {
        for m in &role.menus {
            if m.status == AdminStatus::Active {
                allowed_menu_ids.insert(m.id);
            }
        }
    }

    let menu_by_id: HashMap<i64, &AdminMenu> = all_active_menus.iter().map(|m| (m.id, m)).collect();

    let initial_ids: Vec<i64> = allowed_menu_ids.iter().copied().collect();
    for id in initial_ids {
        let mut curr = menu_by_id.get(&id).copied();
        while let Some(node) = curr {
            if let Some(pid) = node.parent_id {
                allowed_menu_ids.insert(pid);
                curr = menu_by_id.get(&pid).copied();
            } else {
                break;
            }
        }
    }

    let mut perms: Vec<String> = Vec::new();
    let mut allowed_menus: Vec<AdminMenu> = Vec::with_capacity(allowed_menu_ids.len());
    for m in &all_active_menus {
        if !allowed_menu_ids.contains(&m.id) {
            continue;
        }
        allowed_menus.push(m.clone());
        if let Some(code) = m.permission.as_deref().filter(|s| !s.is_empty())
            && !perms.iter().any(|existing| existing == code)
        {
            perms.push(code.to_owned());
        }
    }

    Ok(ResolvedAccess {
        permissions: perms,
        menus: build_menu_tree(&allowed_menus, true),
    })
}

pub async fn can(permission: &str) -> laravel::Result<bool> {
    let Some(admin) = current().await else {
        return Ok(false);
    };
    if permission.is_empty() || admin.is_super_admin() {
        return Ok(true);
    }
    let resolved = access().await?;
    Ok(resolved.permissions.iter().any(|p| p == "*" || p == permission))
}

pub async fn authorize(permission: &str) -> laravel::Result<()> {
    if current().await.is_none() {
        laravel::abort!(401);
    }
    if !can(permission).await? {
        laravel::abort!(403, "您没有执行该操作的权限（缺少权限码：{permission}）。");
    }
    Ok(())
}
