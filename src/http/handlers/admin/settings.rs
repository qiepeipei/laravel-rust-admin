use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use laravel::{crypt, db};
use serde::Serialize;
use serde_json::json;

use crate::filestore::{self, RawS3Input};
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

struct BuiltinUploadSpec {
    key: &'static str,
    label: &'static str,
    label_en: &'static str,
    setting_type: SettingType,
    value: Option<&'static str>,
    is_encrypted: bool,
    sort: i32,
}

async fn ensure_builtin_upload_settings() -> laravel::Result<()> {
    let builtins = [
        BuiltinUploadSpec {
            key: "upload.driver",
            label: "默认存储引擎 (local / s3)",
            label_en: "Storage Driver (local / s3)",
            setting_type: SettingType::Text,
            value: Some("local"),
            is_encrypted: false,
            sort: 0,
        },
        BuiltinUploadSpec {
            key: "upload.max_size_kb",
            label: "单文件最大上传限制 (KB)",
            label_en: "Max Upload File Size (KB)",
            setting_type: SettingType::Number,
            value: Some("5120"),
            is_encrypted: false,
            sort: 1,
        },
        BuiltinUploadSpec {
            key: "upload.allowed_extensions",
            label: "允许上传的文件后缀 (逗号分隔)",
            label_en: "Allowed File Extensions",
            setting_type: SettingType::Text,
            value: Some("png,jpg,jpeg,webp,gif,ico,pdf,csv,txt,zip,doc,docx,xls,xlsx"),
            is_encrypted: false,
            sort: 2,
        },
        BuiltinUploadSpec {
            key: "upload.s3_endpoint",
            label: "S3 API 服务端点 (Endpoint)",
            label_en: "S3 API Endpoint",
            setting_type: SettingType::Text,
            value: None,
            is_encrypted: false,
            sort: 10,
        },
        BuiltinUploadSpec {
            key: "upload.s3_bucket",
            label: "S3 存储桶名称 (Bucket)",
            label_en: "Bucket Name",
            setting_type: SettingType::Text,
            value: None,
            is_encrypted: false,
            sort: 11,
        },
        BuiltinUploadSpec {
            key: "upload.s3_region",
            label: "S3 区域标识 (Region)",
            label_en: "S3 Region",
            setting_type: SettingType::Text,
            value: Some("auto"),
            is_encrypted: false,
            sort: 12,
        },
        BuiltinUploadSpec {
            key: "upload.s3_access_key",
            label: "S3 Access Key ID",
            label_en: "Access Key ID",
            setting_type: SettingType::Text,
            value: None,
            is_encrypted: false,
            sort: 13,
        },
        BuiltinUploadSpec {
            key: "upload.s3_secret_key",
            label: "S3 Secret Access Key",
            label_en: "Secret Access Key",
            setting_type: SettingType::Secret,
            value: None,
            is_encrypted: true,
            sort: 14,
        },
        BuiltinUploadSpec {
            key: "upload.s3_public_url",
            label: "公开访问域名 / CDN 域名",
            label_en: "Public Base / CDN URL",
            setting_type: SettingType::Text,
            value: None,
            is_encrypted: false,
            sort: 15,
        },
        BuiltinUploadSpec {
            key: "upload.s3_path_style",
            label: "寻址风格 (auto / true / false)",
            label_en: "Path-Style Mode",
            setting_type: SettingType::Text,
            value: Some("auto"),
            is_encrypted: false,
            sort: 16,
        },
        BuiltinUploadSpec {
            key: "upload.s3_prefix",
            label: "存储目录前缀 (可选)",
            label_en: "Object Key Prefix",
            setting_type: SettingType::Text,
            value: None,
            is_encrypted: false,
            sort: 17,
        },
    ];

    let existing_count = AdminSetting::query()
        .filter(AdminSetting::group_key.eq("upload"))
        .count()
        .await?;

    let builtin_count = builtins.len() as u64;
    for item in builtins {
        AdminSetting::first_or_create(
            AdminSetting::key.eq(item.key),
            create!(AdminSetting {
                group_key: "upload",
                key: item.key,
                label: item.label,
                label_en: Some(item.label_en.to_owned()),
                setting_type: item.setting_type,
                value: item.value.map(str::to_owned),
                is_encrypted: item.is_encrypted,
                is_builtin: true,
                sort: item.sort,
            }),
        )
        .await?;
    }

    if existing_count < builtin_count {
        settings::invalidate().await;
    }

    Ok(())
}

pub async fn index() -> laravel::Result<Page> {
    ensure_builtin_upload_settings().await?;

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

fn str_val(map: &HashMap<String, Option<String>>, key: &str) -> (String, bool) {
    match map.get(key) {
        Some(Some(v)) => (v.clone(), true),
        Some(None) => (String::new(), true),
        None => (String::new(), false),
    }
}

fn set_str_val(map: &mut HashMap<String, Option<String>>, key: &str, val: String) {
    map.insert(key.to_owned(), Some(val));
}

pub async fn update(Valid(mut form): Valid<UpdateBatchForm>) -> laravel::Result<Redirect> {
    ensure_builtin_upload_settings().await?;

    let (raw_driver, _) = str_val(&form.values, "upload.driver");
    let incoming_driver = raw_driver.trim().to_ascii_lowercase();
    let (raw_endpoint, has_endpoint) = str_val(&form.values, "upload.s3_endpoint");
    let (raw_bucket, has_bucket) = str_val(&form.values, "upload.s3_bucket");
    let (raw_region, _) = str_val(&form.values, "upload.s3_region");
    let (raw_pub_url, has_pub_url) = str_val(&form.values, "upload.s3_public_url");
    let (raw_path_style, _) = str_val(&form.values, "upload.s3_path_style");
    let (raw_prefix, has_prefix) = str_val(&form.values, "upload.s3_prefix");

    if has_endpoint && !raw_endpoint.trim().is_empty() {
        match filestore::normalize_s3(RawS3Input {
            endpoint: raw_endpoint,
            bucket: raw_bucket.clone(),
            region: raw_region,
            public_url: raw_pub_url,
            path_style: raw_path_style,
            prefix: raw_prefix,
            ..Default::default()
        }) {
            Ok(norm) => {
                set_str_val(&mut form.values, "upload.s3_endpoint", norm.endpoint);
                if has_bucket || raw_bucket.is_empty() {
                    set_str_val(&mut form.values, "upload.s3_bucket", norm.bucket);
                }
                if has_pub_url {
                    set_str_val(&mut form.values, "upload.s3_public_url", norm.public_url);
                }
                if has_prefix {
                    set_str_val(&mut form.values, "upload.s3_prefix", norm.prefix);
                }
            }
            Err(norm_err) if incoming_driver == filestore::DRIVER_S3 => {
                inertia::flash("error", norm_err.to_string())?;
                return Ok(Redirect::back());
            }
            Err(_) => {}
        }
    }

    if incoming_driver == filestore::DRIVER_S3 {
        let (b_val, _) = str_val(&form.values, "upload.s3_bucket");
        let mut eff_bucket = b_val.trim().to_owned();
        if eff_bucket.is_empty() {
            eff_bucket = settings::string("upload.s3_bucket", "").await;
        }

        let (ak_val, _) = str_val(&form.values, "upload.s3_access_key");
        let mut eff_ak = ak_val.trim().to_owned();
        if eff_ak.is_empty() {
            eff_ak = settings::string("upload.s3_access_key", "").await;
        }

        let (sk_val, _) = str_val(&form.values, "upload.s3_secret_key");
        let mut eff_sk = sk_val.trim().to_owned();
        if eff_sk.is_empty() || eff_sk == SECRET_MASK {
            eff_sk = settings::string("upload.s3_secret_key", "").await;
        }

        if eff_bucket.is_empty() || eff_ak.is_empty() || eff_sk.is_empty() {
            inertia::flash(
                "error",
                "启用 S3 / OSS 存储前，请先完整填写 Bucket、Access Key ID 与 Secret Access Key。",
            )?;
            return Ok(Redirect::back());
        }
    }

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
pub struct TestS3Form {
    #[serde(default)]
    pub endpoint: Option<String>,
    #[serde(default)]
    pub bucket: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub access_key: Option<String>,
    #[serde(default)]
    pub secret_key: Option<String>,
    #[serde(default)]
    pub public_url: Option<String>,
    #[serde(default)]
    pub path_style: Option<String>,
    #[serde(default)]
    pub prefix: Option<String>,
}

pub async fn test_s3(mut request: Request) -> laravel::Result<Response> {
    adminauth::authorize("admin.settings.update").await?;

    if request.load_input().await.is_err() {
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "ok": false,
                "message": "请求参数解析失败。",
            })),
        )
            .into_response());
    }

    let Ok(form) = request.parse::<TestS3Form>() else {
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "ok": false,
                "message": "请求参数解析失败。",
            })),
        )
            .into_response());
    };

    let raw_sk = form.secret_key.unwrap_or_default();
    let trimmed_sk = raw_sk.trim();
    let secret_key = if trimmed_sk.is_empty() || trimmed_sk == SECRET_MASK {
        settings::string("upload.s3_secret_key", "").await
    } else {
        trimmed_sk.to_owned()
    };

    let probe_res = filestore::probe_connection(RawS3Input {
        endpoint: form.endpoint.unwrap_or_default(),
        bucket: form.bucket.unwrap_or_default(),
        region: form.region.unwrap_or_else(|| "auto".to_owned()),
        access_key: form.access_key.unwrap_or_default(),
        secret_key,
        public_url: form.public_url.unwrap_or_default(),
        path_style: form.path_style.unwrap_or_else(|| "auto".to_owned()),
        prefix: form.prefix.unwrap_or_default(),
    })
    .await;

    match probe_res {
        Ok(probe) => Ok(Json(json!({
            "ok": true,
            "message": "S3 / OSS 连通性与读写校验通过！",
            "result": probe,
        }))
        .into_response()),
        Err(err) => Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "ok": false,
                "message": err.to_string(),
            })),
        )
            .into_response()),
    }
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
