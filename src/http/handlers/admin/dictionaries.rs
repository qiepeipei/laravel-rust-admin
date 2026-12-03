use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, ValidRequest, ValidatesRequest};
use serde::Serialize;

use crate::adminauth;
use crate::models::{AdminDictItem, AdminDictType, AdminStatus};

#[derive(Serialize)]
pub struct DictItemView {
    pub id: i64,
    pub dict_type_id: i64,
    pub label: String,
    pub label_en: Option<String>,
    pub value: String,
    pub color: String,
    pub sort: i32,
    pub status: AdminStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Serialize)]
pub struct DictTypeView {
    pub id: i64,
    pub name: String,
    pub name_en: Option<String>,
    pub code: String,
    pub description: Option<String>,
    pub status: AdminStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub items: Vec<DictItemView>,
}

pub async fn index() -> laravel::Result<Page> {
    let types = AdminDictType::query()
        .with(AdminDictType::items)
        .order_by(AdminDictType::id)
        .get()
        .await?;

    let views: Vec<DictTypeView> = types
        .into_iter()
        .map(|dt| {
            let mut items: Vec<DictItemView> = dt
                .items
                .try_loaded()
                .map(|rows| {
                    rows.iter()
                        .map(|item| DictItemView {
                            id: item.id,
                            dict_type_id: item.dict_type_id,
                            label: item.label.clone(),
                            label_en: item.label_en.clone(),
                            value: item.value.clone(),
                            color: item.color.clone(),
                            sort: item.sort,
                            status: item.status,
                            created_at: item.created_at,
                            updated_at: item.updated_at,
                        })
                        .collect()
                })
                .unwrap_or_default();

            items.sort_by(|a, b| a.sort.cmp(&b.sort).then_with(|| a.id.cmp(&b.id)));

            DictTypeView {
                id: dt.id,
                name: dt.name,
                name_en: dt.name_en,
                code: dt.code,
                description: dt.description,
                status: dt.status,
                created_at: dt.created_at,
                updated_at: dt.updated_at,
                items,
            }
        })
        .collect();

    Ok(inertia::render(
        "Admin/Dictionaries/Index",
        props! {
            dictTypes => views,
        },
    ))
}

#[laravel::input]
pub struct StoreDictTypeForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(100))]
    pub name_en: Option<String>,
    #[transform(lowercase)]
    #[validate(bail, required, max_length(100), alpha_dash, unique(AdminDictType::code))]
    pub code: String,
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[validate(required, one_of("active", "disabled"))]
    pub status: String,
}

impl ValidatesRequest for StoreDictTypeForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.dicts.create").await?;
        Ok(true)
    }
}

pub async fn store_type(Valid(form): Valid<StoreDictTypeForm>) -> laravel::Result<Redirect> {
    let status = if form.status == "disabled" {
        AdminStatus::Disabled
    } else {
        AdminStatus::Active
    };

    create!(AdminDictType {
        name: &form.name,
        name_en: form.name_en,
        code: &form.code,
        description: form.description,
        status,
    })
    .await?;

    inertia::flash("toast", "字典类型创建成功。")?;
    Ok(Redirect::back())
}

#[laravel::input]
pub struct UpdateDictTypeForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(100))]
    pub name_en: Option<String>,
    #[transform(lowercase)]
    #[validate(bail, required, max_length(100), alpha_dash)]
    pub code: String,
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[validate(required, one_of("active", "disabled"))]
    pub status: String,
}

impl ValidatesRequest for UpdateDictTypeForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.dicts.update").await?;
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let type_id: i64 = request.route_as("type")?;
        Ok(rules.field("code", [Rule::unique(AdminDictType::code).ignore(type_id)]))
    }
}

pub async fn update_type(
    Params(type_id): Params<i64>,
    input: ValidRequest<UpdateDictTypeForm>,
) -> laravel::Result<Redirect> {
    let (form, _request) = input.into_parts();
    let mut dt = AdminDictType::find_or_fail(type_id).await?;

    let status = if form.status == "disabled" {
        AdminStatus::Disabled
    } else {
        AdminStatus::Active
    };

    update!(dt {
        name: form.name,
        name_en: form.name_en,
        code: form.code,
        description: form.description,
        status,
    })
    .await?;

    inertia::flash("toast", "字典类型已更新。")?;
    Ok(Redirect::back())
}

pub async fn destroy_type(Params(type_id): Params<i64>) -> laravel::Result<Redirect> {
    adminauth::authorize("admin.dicts.delete").await?;

    let dt = AdminDictType::find_or_fail(type_id).await?;
    dt.delete().await?;

    inertia::flash("toast", "字典类型及其字典项已删除。")?;
    Ok(Redirect::back())
}

#[laravel::input]
pub struct StoreDictItemForm {
    #[validate(required, exists(AdminDictType::id))]
    pub dict_type_id: i64,
    #[validate(required, max_length(100))]
    pub label: String,
    #[validate(max_length(100))]
    pub label_en: Option<String>,
    #[validate(bail, required, max_length(100))]
    pub value: String,
    #[validate(
        required,
        one_of("default", "secondary", "success", "warning", "destructive", "outline")
    )]
    pub color: String,
    #[serde(default)]
    #[validate(between(0, 9999))]
    pub sort: i32,
    #[validate(required, one_of("active", "disabled"))]
    pub status: String,
}

impl ValidatesRequest for StoreDictItemForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.dicts.create").await?;
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules.field(
            "value",
            [Rule::unique(AdminDictItem::value).filter(AdminDictItem::dict_type_id.eq(self.dict_type_id))],
        ))
    }
}

pub async fn store_item(Valid(form): Valid<StoreDictItemForm>) -> laravel::Result<Redirect> {
    let status = if form.status == "disabled" {
        AdminStatus::Disabled
    } else {
        AdminStatus::Active
    };

    create!(AdminDictItem {
        dict_type_id: form.dict_type_id,
        label: &form.label,
        label_en: form.label_en,
        value: &form.value,
        color: &form.color,
        sort: form.sort,
        status,
    })
    .await?;

    inertia::flash("toast", "字典项创建成功。")?;
    Ok(Redirect::back())
}

#[laravel::input]
pub struct UpdateDictItemForm {
    #[validate(exists(AdminDictType::id))]
    pub dict_type_id: Option<i64>,
    #[validate(required, max_length(100))]
    pub label: String,
    #[validate(max_length(100))]
    pub label_en: Option<String>,
    #[validate(bail, required, max_length(100))]
    pub value: String,
    #[validate(
        required,
        one_of("default", "secondary", "success", "warning", "destructive", "outline")
    )]
    pub color: String,
    #[serde(default)]
    #[validate(between(0, 9999))]
    pub sort: i32,
    #[validate(required, one_of("active", "disabled"))]
    pub status: String,
}

impl ValidatesRequest for UpdateDictItemForm {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        adminauth::authorize("admin.dicts.update").await?;
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let item_id: i64 = request.route_as("item")?;
        let existing = AdminDictItem::find_or_fail(item_id).await?;
        let scoped_type_id = self.dict_type_id.unwrap_or(existing.dict_type_id);

        Ok(rules.field(
            "value",
            [Rule::unique(AdminDictItem::value)
                .filter(AdminDictItem::dict_type_id.eq(scoped_type_id))
                .ignore(item_id)],
        ))
    }
}

pub async fn update_item(
    Params(item_id): Params<i64>,
    input: ValidRequest<UpdateDictItemForm>,
) -> laravel::Result<Redirect> {
    let (form, _request) = input.into_parts();
    let mut item = AdminDictItem::find_or_fail(item_id).await?;

    let status = if form.status == "disabled" {
        AdminStatus::Disabled
    } else {
        AdminStatus::Active
    };

    update!(item {
        label: form.label,
        label_en: form.label_en,
        value: form.value,
        color: form.color,
        sort: form.sort,
        status,
    })
    .await?;

    inertia::flash("toast", "字典项已更新。")?;
    Ok(Redirect::back())
}

pub async fn destroy_item(Params(item_id): Params<i64>) -> laravel::Result<Redirect> {
    adminauth::authorize("admin.dicts.delete").await?;

    let item = AdminDictItem::find_or_fail(item_id).await?;
    item.delete().await?;

    inertia::flash("toast", "字典项已删除。")?;
    Ok(Redirect::back())
}
