use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use laravel::{crypt, db};
use serde::Serialize;

use crate::models::{AdminSetting, SettingType};
use crate::{adminauth, settings};

pub const SECRET_MASK: &str = "••••••••";

#[derive(Serialize)]
pub struct SettingView {
    pub id: i64,
    pub group_key: String,
    pub key: String,
    pub label: String,
    pub label_en: Option<String>,
    #[serde(rename = "type")]
    pub setting_type: SettingType,
    pub value: String,
    pub is_encrypted: bool,
    pub is_builtin: bool,
    pub has_secret: bool,
    pub sort: i32,
}

pub async fn index() -> laravel::Result<Page> {
    let rows = AdminSetting::query()
        .order_by(AdminSetting::sort)
        .order_by(AdminSetting::id)
        .get()
        .await?;

    let items: Vec<SettingView> = rows
        .into_iter()
        .map(|s| {
            let mut val = String::new();
            let mut has_secret = false;
            if let Some(ref raw) = s.value
                && !raw.is_empty()
            {
                if s.is_encrypted {
                    val = SECRET_MASK.to_owned();
                    has_secret = true;
                } else {
                    val = raw.clone();
                }
            }
            SettingView {
                id: s.id,
                group_key: s.group_key,
                key: s.key,
                label: s.label,
                label_en: s.label_en,
                setting_type: s.setting_type,
                value: val,
                is_encrypted: s.is_encrypted,
                is_builtin: s.is_builtin,
                has_secret,
                sort: s.sort,
            }
        })
        .collect();

    Ok(inertia::render(
        "Admin/Settings/Index",
        props! {
            settings => items,
        },
    ))
}

#[laravel::input]
pub struct UpdateBatchForm {
    #[serde(default)]
    pub values: HashMap<String, Option<String>>,
}

impl ValidatesRequest for UpdateBatchForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.settings.update").await?;
        Ok(true)
    }
}

pub async fn update(Valid(form): Valid<UpdateBatchForm>) -> laravel::Result<Redirect> {
    let rows = AdminSetting::all().await?;

    db::transaction(async |_| {
        for mut row in rows {
            let Some(incoming_opt) = form.values.get(&row.key) else {
                continue;
            };
            let incoming = incoming_opt.as_deref().unwrap_or("");

            if row.is_encrypted {
                if incoming == SECRET_MASK {
                    continue;
                }
                if incoming.is_empty() {
                    update!(row { value: None }).await?;
                    continue;
                }
                let enc = crypt::encrypt_string(incoming)?;
                update!(row { value: Some(enc) }).await?;
                continue;
            }

            update!(row {
                value: Some(incoming.to_owned()),
            })
            .await?;
        }
        Ok(())
    })
    .await?;

    settings::invalidate().await;
    inertia::flash("toast", "系统配置已保存并即时生效。")?;
    Ok(Redirect::back())
}

#[laravel::input]
pub struct StoreSettingForm {
    #[validate(required, one_of("basic", "security", "upload", "custom"))]
    pub group_key: String,
    #[transform(lowercase)]
    #[validate(bail, required, max_length(120), unique(AdminSetting::key))]
    pub key: String,
    #[validate(required, max_length(120))]
    pub label: String,
    #[validate(max_length(120))]
    pub label_en: Option<String>,
    #[serde(rename = "type")]
    #[validate(required, one_of("text", "textarea", "number", "boolean", "secret"))]
    pub setting_type: String,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    #[validate(between(0, 9999))]
    pub sort: i32,
}

impl ValidatesRequest for StoreSettingForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.settings.update").await?;
        Ok(true)
    }
}

fn parse_setting_type(raw: &str) -> SettingType {
    match raw {
        "textarea" => SettingType::Textarea,
        "number" => SettingType::Number,
        "boolean" => SettingType::Boolean,
        "secret" => SettingType::Secret,
        _ => SettingType::Text,
    }
}

pub async fn store(Valid(form): Valid<StoreSettingForm>) -> laravel::Result<Redirect> {
    let setting_type = parse_setting_type(&form.setting_type);
    let is_encrypted = setting_type == SettingType::Secret;

    let raw_val = form.value.unwrap_or_default();
    let stored_val = if raw_val.is_empty() {
        None
    } else if is_encrypted {
        Some(crypt::encrypt_string(&raw_val)?)
    } else {
        Some(raw_val)
    };

    create!(AdminSetting {
        group_key: &form.group_key,
        key: &form.key,
        label: &form.label,
        label_en: form.label_en,
        setting_type,
        value: stored_val,
        is_encrypted,
        is_builtin: false,
        sort: form.sort,
    })
    .await?;

    settings::invalidate().await;
    inertia::flash("toast", "自定义配置项已创建。")?;
    Ok(Redirect::back())
}

pub async fn destroy(Params(setting_id): Params<i64>) -> laravel::Result<Redirect> {
    adminauth::authorize("admin.settings.update").await?;

    let target = AdminSetting::find_or_fail(setting_id).await?;
    target.delete().await?;

    settings::invalidate().await;
    inertia::flash("toast", "配置项已删除。")?;
    Ok(Redirect::back())
}
