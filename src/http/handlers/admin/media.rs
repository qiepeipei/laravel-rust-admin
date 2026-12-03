use std::collections::HashMap;

use laravel::http::UploadedFile;
use laravel::inertia::{self, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, ValidatesRequest, invalid};
use serde::Serialize;
use serde_json::json;

use crate::models::AdminAttachment;
use crate::{adminauth, queryutil, settings};

#[laravel::query]
pub struct MediaFilters {
    #[default]
    pub search: String,
    #[default]
    pub category: String,
    #[default]
    pub kind: String,
    pub per_page: Option<u64>,
    #[default]
    pub json: String,
}

#[derive(Serialize)]
pub struct AttachmentView {
    pub id: i64,
    pub category: String,
    pub original_name: String,
    pub path: String,
    pub url: String,
    pub mime_type: String,
    pub extension: String,
    pub size_bytes: i64,
    pub is_image: bool,
    pub uploader_name: String,
    pub created_at: Timestamp,
}

async fn resolve_attachment_url(disk_name: &str, path: &str) -> String {
    let Ok(disk) = storage::disk(disk_name) else {
        return String::new();
    };
    disk.url(path).await.unwrap_or_default()
}

pub async fn index(Query(filters): Query<MediaFilters>) -> laravel::Result<Response> {
    let per_page = queryutil::clamp_per_page(filters.per_page, 18, 60);

    let mut q = AdminAttachment::query().with(AdminAttachment::admin_user);

    if !filters.search.is_empty() {
        q = q.filter(AdminAttachment::original_name.contains(&filters.search));
    }
    if !filters.category.is_empty() {
        q = q.filter(AdminAttachment::category.eq(&filters.category));
    }
    match filters.kind.as_str() {
        "image" => q = q.filter(AdminAttachment::mime_type.starts_with("image/")),
        "document" => q = q.filter(!AdminAttachment::mime_type.starts_with("image/")),
        _ => {}
    }

    let paginator = q.order_by(AdminAttachment::id.desc()).paginate(per_page).await?;

    let mut urls_by_id: HashMap<i64, String> = HashMap::with_capacity(paginator.items().len());
    for a in paginator.items() {
        urls_by_id.insert(a.id, resolve_attachment_url(&a.disk, &a.path).await);
    }

    let mapped = paginator
        .map(|a| {
            let uploader_name = a
                .admin_user
                .try_loaded()
                .and_then(|opt| opt.as_ref().map(|u| u.name.clone()))
                .unwrap_or_else(|| "System".to_owned());
            let is_image = a.is_image();
            let url = urls_by_id.remove(&a.id).unwrap_or_default();

            AttachmentView {
                id: a.id,
                category: a.category,
                original_name: a.original_name,
                path: a.path,
                url,
                mime_type: a.mime_type,
                extension: a.extension,
                size_bytes: a.size_bytes,
                is_image,
                uploader_name,
                created_at: a.created_at,
            }
        })
        .with_query_string();

    if filters.json == "1" {
        return Ok(Json(mapped).into_response());
    }

    let max_upload_kb = settings::int("upload.max_size_kb", 5120).await;

    Ok(inertia::render(
        "Admin/Media/Index",
        props! {
            attachments => mapped,
            maxUploadKB => max_upload_kb,
            filters => json!({
                "search": filters.search,
                "category": filters.category,
                "kind": filters.kind,
            }),
        },
    )
    .into_response())
}

#[laravel::query]
pub struct StoreMediaQuery {
    #[default]
    pub picker: String,
}

#[laravel::input]
pub struct UploadMediaForm {
    #[validate(required, file)]
    pub file: UploadedFile,
    #[validate(one_of("default", "avatar", "banner", "document"))]
    pub category: Option<String>,
}

impl ValidatesRequest for UploadMediaForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.media.upload").await?;
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let max_kb = settings::int("upload.max_size_kb", 5120).await;
        let limit_kb = usize::try_from(max_kb).ok().filter(|&v| v > 0).unwrap_or(5120);
        Ok(rules.field("file", [Rule::max_kilobytes(limit_kb)]))
    }
}

pub async fn store(
    Query(query): Query<StoreMediaQuery>,
    Valid(form): Valid<UploadMediaForm>,
) -> laravel::Result<Response> {
    let category = form
        .category
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "default".to_owned());

    let client_ext = form
        .file
        .client_extension()
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    let ext = if client_ext == "svg" {
        "svg".to_owned()
    } else {
        form.file
            .extension()
            .map(str::to_ascii_lowercase)
            .filter(|e| !e.is_empty())
            .unwrap_or(client_ext)
    };

    let allowed_raw = settings::string(
        "upload.allowed_extensions",
        "png,jpg,jpeg,webp,gif,ico,pdf,csv,txt,zip,doc,docx,xls,xlsx",
    )
    .await;

    let ext_allowed = !ext.is_empty()
        && allowed_raw
            .split(',')
            .any(|item| item.trim().eq_ignore_ascii_case(&ext));

    if !ext_allowed {
        let msg = format!("不支持上传该格式文件（当前允许后缀：{allowed_raw}）。");
        invalid!(file => msg);
    }

    let dir = format!("uploads/{category}");
    let stored_path = if form.file.extension().is_some() {
        form.file.store(&dir).disk("public").await?
    } else {
        let random_name = format!("{}.{ext}", adminauth::random_hex(16));
        form.file.store_as(&dir, random_name).disk("public").await?
    };

    let curr_admin = adminauth::current().await;
    let admin_id = curr_admin.as_ref().map(|u| u.id);

    let mime_type = form
        .file
        .content_type()
        .or_else(|| form.file.client_content_type())
        .unwrap_or("application/octet-stream")
        .to_owned();

    let client_name = {
        let raw = form.file.client_name();
        if raw.is_empty() {
            format!("upload.{ext}")
        } else {
            raw.to_owned()
        }
    };
    let size_bytes = form.file.size() as i64;

    let created = create!(AdminAttachment {
        admin_user_id: admin_id,
        disk: "public",
        category: &category,
        original_name: &client_name,
        path: &stored_path,
        mime_type: &mime_type,
        extension: &ext,
        size_bytes,
    })
    .await;

    let att = match created {
        Ok(att) => att,
        Err(err) => {
            if let Ok(disk) = storage::disk("public") {
                let _ = disk.delete(&stored_path).await;
            }
            return Err(err);
        }
    };

    if query.picker == "1" {
        let url = resolve_attachment_url(&att.disk, &att.path).await;
        let uploader_name = curr_admin.map(|u| u.name).unwrap_or_else(|| "System".to_owned());
        let is_image = att.is_image();

        let view = AttachmentView {
            id: att.id,
            category: att.category,
            original_name: att.original_name,
            path: att.path,
            url,
            mime_type: att.mime_type,
            extension: att.extension,
            size_bytes: att.size_bytes,
            is_image,
            uploader_name,
            created_at: att.created_at,
        };
        return Ok(Json(view).into_response());
    }

    inertia::flash("toast", "文件上传成功。")?;
    Ok(Redirect::back().into_response())
}

pub async fn destroy(Params(attachment_id): Params<i64>) -> laravel::Result<Redirect> {
    adminauth::authorize("admin.media.delete").await?;

    let att = AdminAttachment::find_or_fail(attachment_id).await?;
    let disk_name = att.disk.clone();
    let path = att.path.clone();

    att.delete().await?;
    if let Ok(disk) = storage::disk(&disk_name) {
        let _ = disk.delete(&path).await;
    }

    inertia::flash("toast", "文件已删除。")?;
    Ok(Redirect::back())
}
