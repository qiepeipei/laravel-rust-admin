use std::collections::{HashMap, HashSet};

use laravel::prelude::*;
use laravel::{cache, crypt};

use crate::models::AdminSetting;

pub const CACHE_KEY_ALL: &str = "admin:settings:all";
pub const CACHE_KEY_ENCRYPTED: &str = "admin:settings:encrypted_keys";

pub async fn all() -> laravel::Result<HashMap<String, String>> {
    cache::remember(CACHE_KEY_ALL, 30.minutes(), async || {
        let rows = AdminSetting::all().await?;
        let mut out = HashMap::with_capacity(rows.len());

        for row in rows {
            let Some(raw) = row.value.filter(|v| !v.is_empty()) else {
                out.insert(row.key, String::new());
                continue;
            };

            if row.is_encrypted {
                if let Ok(plain) = crypt::decrypt_string(&raw) {
                    out.insert(row.key, plain);
                }
                continue;
            }

            out.insert(row.key, raw);
        }

        Ok(out)
    })
    .await
}

pub async fn encrypted_keys() -> HashSet<String> {
    cache::remember(CACHE_KEY_ENCRYPTED, 30.minutes(), async || {
        let rows = AdminSetting::query()
            .filter(AdminSetting::is_encrypted.eq(true))
            .get()
            .await?;

        Ok(rows
            .into_iter()
            .map(|row| row.key.to_lowercase())
            .collect::<HashSet<String>>())
    })
    .await
    .unwrap_or_default()
}

pub async fn invalidate() {
    let _ = cache::forget(CACHE_KEY_ALL).await;
    let _ = cache::forget(CACHE_KEY_ENCRYPTED).await;
}

pub async fn string(key: &str, fallback: &str) -> String {
    let Ok(map) = all().await else {
        return fallback.to_owned();
    };
    match map.get(key) {
        Some(v) if !v.trim().is_empty() => v.clone(),
        _ => fallback.to_owned(),
    }
}

pub async fn int(key: &str, fallback: i64) -> i64 {
    let raw = string(key, "").await;
    if raw.is_empty() {
        return fallback;
    }
    raw.trim().parse::<i64>().unwrap_or(fallback)
}

pub async fn boolean(key: &str, fallback: bool) -> bool {
    let raw = string(key, "").await.trim().to_ascii_lowercase();
    match raw.as_str() {
        "true" | "1" | "yes" | "on" => true,
        "false" | "0" | "no" | "off" => false,
        _ => fallback,
    }
}
