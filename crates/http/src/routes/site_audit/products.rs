//! «Карточка товара · Продукт/Услуга» of Gate 1 (docs/domain/01-gates-0-2.md «Карточка товара»): one page per
//! product in the site audit, so «Семантика страницы» and the Tilda codes work as on the company pages.

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::routing::{patch, post, put};
use axum::{Json, Router};
use guru_domain::site_audit::Decision;
use guru_domain::site_product_page::{self as page, Condition, CopyBlock, Section};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    Loaded, SiteAudit, SiteAuditDecisionInput, SiteAuditFieldInput, build, field_too_long, too_long,
};
use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/site-audit/product-pages/{product}",
            post(add_product_page),
        )
        .route(
            "/projects/{id}/site-audit/product-pages/{product}/fields",
            patch(set_product_page_field),
        )
        .route(
            "/projects/{id}/site-audit/product-pages/{product}/sections/{section}/decision",
            put(set_product_page_decision),
        )
        .route(
            "/projects/{id}/site-audit/product-pages/{product}/photos",
            post(add_product_page_photos),
        )
        .route(
            "/projects/{id}/site-audit/product-pages/{product}/photos/remove",
            post(remove_product_page_photo),
        )
        .route(
            "/projects/{id}/site-audit/product-pages/{product}/photos/main",
            put(set_product_page_main_photo),
        )
        .route(
            "/projects/{id}/site-audit/product-pages/{product}/conditions",
            post(add_product_page_condition),
        )
        .route(
            "/projects/{id}/site-audit/product-pages/{product}/conditions/{condition}",
            patch(set_product_page_condition),
        )
        .route(
            "/projects/{id}/site-audit/product-pages/{product}/conditions/{condition}/remove",
            post(remove_product_page_condition),
        )
        .route(
            "/projects/{id}/site-audit/product-pages/{product}/copy",
            post(copy_product_page_block),
        )
}

/// A product's «Карточка товара» (only products whose page was added).
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductPageAudit {
    pub product_id: Uuid,
    pub name: String,
    pub status: BlockStatus,
    /// Texts; an empty H1 and «Краткое описание» show the catalog name and approved description.
    pub fields: BTreeMap<String, String>,
    /// Shown for an empty text: «Оформить заказ» / «Задать вопрос» and the final CTA form's texts.
    pub defaults: BTreeMap<String, String>,
    /// The eleven counted sections in live order.
    pub sections: Vec<ProductPageSectionState>,
    /// «Текст пути»: Главная → Каталог → Категория → Товар.
    pub path: Vec<ProductPageCrumb>,
    /// «Согласие на обработку ПД» URL from «Платформа» (empty → «URL согласия не указан в Платформе»).
    pub consent_url: String,
    /// The product's own offer CTAs (`Стратегическая основа · Продукт/Услуга`).
    pub cta_choices: Vec<guru_domain::site_audit::CtaChoice>,
    /// «Галерея изделия» (at most four uploaded images); the hero shows `main_photo` and the rest as thumbnails.
    pub photos: Vec<String>,
    pub main_photo: Option<String>,
    /// «Доставка / оплата / гарантия» conditions.
    pub conditions: Vec<Condition>,
    /// «Скопировать из карточки»: other products whose block has content.
    pub delivery_sources: Vec<ProductPageSource>,
    pub meaning_sources: Vec<ProductPageSource>,
    /// This page's block has content: copying asks «Заменить содержимое блока …?» first.
    pub delivery_filled: bool,
    pub meaning_filled: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductPageSource {
    pub product_id: Uuid,
    pub name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductPhotosInput {
    /// Uploaded image values (`POST …/site-images`), in the order picked.
    pub values: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductPhotoInput {
    pub value: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductPageCopyInput {
    pub block: CopyBlock,
    /// The product whose block is copied.
    pub from: Uuid,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductPageSectionState {
    pub section: Section,
    pub status: BlockStatus,
    pub decision: Option<Decision>,
    /// The template's Tilda codes (empty for «не блок Tilda»).
    pub tilda: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductPageCrumb {
    /// `None` → the missing-category or missing-product text.
    pub name: Option<String>,
    pub href: Option<String>,
}

impl Loaded {
    /// Products that get «Карточка товара» (services get «Страница услуги»).
    pub(super) fn product_card_products(&self) -> Vec<Uuid> {
        self.products
            .iter()
            .filter(|p| {
                page::has_product_card(
                    p.continuum
                        .as_deref()
                        .and_then(guru_domain::catalog::Continuum::from_key),
                )
            })
            .map(|p| p.id)
            .collect()
    }

    pub(super) fn product_pages_view(&self) -> Vec<ProductPageAudit> {
        let p = &self.platform;
        let home = p.fixed.get("home").cloned().unwrap_or_default();
        let crumb = |name: Option<String>, url: &str| ProductPageCrumb {
            name,
            href: page::breadcrumb_href(url, &home),
        };
        let shown = self.product_card_products();
        self.product_pages
            .iter()
            .filter(|row| shown.contains(&row.product_id))
            .filter_map(|row| {
                let product = self.products.iter().find(|x| x.id == row.product_id)?;
                let stored: BTreeMap<String, String> =
                    serde_json::from_value(row.fields.clone()).unwrap_or_default();
                let decisions = decisions(&row.decisions);
                let category = product
                    .primary_category_id
                    .or_else(|| product.additional_category_ids.first().copied())
                    .and_then(|id| self.categories.iter().find(|c| c.id == id));
                let photos: Vec<String> =
                    serde_json::from_value(row.photos.clone()).unwrap_or_default();
                let sources = |block: CopyBlock| {
                    self.product_pages
                        .iter()
                        .filter(|r| r.product_id != row.product_id && shown.contains(&r.product_id))
                        .filter(|r| {
                            let (fields, conditions) = stored_lists(r);
                            block.has_content(&fields, &conditions)
                        })
                        .filter_map(|r| {
                            let p = self.products.iter().find(|x| x.id == r.product_id)?;
                            Some(ProductPageSource {
                                product_id: p.id,
                                name: p.name.clone(),
                            })
                        })
                        .collect()
                };
                let (own_fields, own_conditions) = stored_lists(row);
                Some(ProductPageAudit {
                    delivery_filled: CopyBlock::Delivery.has_content(&own_fields, &own_conditions),
                    meaning_filled: CopyBlock::Meaning.has_content(&own_fields, &own_conditions),
                    main_photo: page::main_photo(&photos, &row.main_photo).cloned(),
                    photos,
                    conditions: own_conditions.clone(),
                    delivery_sources: sources(CopyBlock::Delivery),
                    meaning_sources: sources(CopyBlock::Meaning),
                    product_id: product.id,
                    name: product.name.clone(),
                    status: guru_domain::site_audit::card_status(
                        page::card_status(Some(&decisions)),
                        self.decisions
                            .get(page::CardKind::ProductCard.key())
                            .copied(),
                    )
                    .into(),
                    fields: page::resolve_fields(
                        &stored,
                        &product.name,
                        self.approved.get(&product.id).map(String::as_str),
                    ),
                    defaults: page::defaults(),
                    sections: Section::ALL
                        .into_iter()
                        .map(|s| ProductPageSectionState {
                            section: s,
                            status: page::section_status(decisions.get(&s).copied()).into(),
                            decision: decisions.get(&s).copied(),
                            tilda: s.tilda().to_owned(),
                        })
                        .collect(),
                    path: vec![
                        crumb(Some("Главная".to_owned()), &home),
                        crumb(
                            Some(self.hub_name()),
                            p.fixed.get("catalog").map_or("", String::as_str),
                        ),
                        crumb(
                            category.map(|c| c.name.clone()),
                            category
                                .and_then(|c| p.categories.get(&c.id))
                                .map_or("", String::as_str),
                        ),
                        ProductPageCrumb {
                            name: Some(product.name.clone()),
                            href: None,
                        },
                    ],
                    consent_url: p.fixed.get("data_consent").cloned().unwrap_or_default(),
                    cta_choices: guru_domain::site_audit::cta_choices(
                        self.product_offers
                            .iter()
                            .filter(|o| o.product_id == product.id)
                            .map(|o| {
                                [
                                    o.cta_primary.as_deref(),
                                    o.cta_secondary.as_deref(),
                                    o.cta_alternative.as_deref(),
                                ]
                            }),
                    ),
                })
            })
            .collect()
    }
}

fn stored_lists(
    row: &guru_db::site_product_pages::ProductPageRow,
) -> (BTreeMap<String, String>, Vec<Condition>) {
    (
        serde_json::from_value(row.fields.clone()).unwrap_or_default(),
        serde_json::from_value(row.conditions.clone()).unwrap_or_default(),
    )
}

fn json<T: Serialize>(value: &T) -> ApiResult<serde_json::Value> {
    serde_json::to_value(value).map_err(|e| ApiError::Internal(e.to_string()))
}

/// The product's stored page and name.
async fn stored(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Uuid,
) -> ApiResult<(guru_db::site_product_pages::ProductPageRow, String)> {
    let loaded = Loaded::load(state, user, pid).await?;
    let name = loaded
        .products
        .iter()
        .find(|p| p.id == product)
        .map(|p| p.name.clone())
        .ok_or(ApiError::NotFound)?;
    let row = loaded
        .product_pages
        .into_iter()
        .find(|r| r.product_id == product)
        .ok_or(ApiError::NotFound)?;
    Ok((row, name))
}

/// An uploaded image of this project, its file name as docs «Галерея · photo names» give it.
fn photo_value(pid: Uuid, value: &str, product: &str, used: &[String]) -> ApiResult<String> {
    let project = pid.to_string();
    let (image, name) = guru_domain::site_image::parse_value(&project, value.trim())
        .ok_or_else(|| ApiError::validation("value", "Загрузите изображение."))?;
    let name = page::photo_name(&name, product, used);
    Ok(guru_domain::site_image::field_value(
        &project,
        &image.to_string(),
        &name,
    ))
}

fn photo_names(pid: Uuid, photos: &[String]) -> Vec<String> {
    let project = pid.to_string();
    photos
        .iter()
        .filter_map(|v| guru_domain::site_image::parse_value(&project, v).map(|(_, n)| n))
        .collect()
}

pub(crate) fn decisions(value: &serde_json::Value) -> BTreeMap<Section, Decision> {
    value
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(k, v)| Some((Section::from_key(k)?, Decision::from_key(v.as_str()?)?)))
        .collect()
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/product-pages/{product}", tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn add_product_page(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if !Loaded::load(&state, &user, id)
        .await?
        .product_card_products()
        .contains(&product)
    {
        return Err(ApiError::NotFound);
    }
    let fields: serde_json::Map<String, serde_json::Value> = page::NEW_PAGE
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).into()))
        .collect();
    let conditions = json(&page::new_conditions(guru_db::new_id))?;
    guru_db::site_product_pages::add(&state.pool, id, product, fields.into(), conditions).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(patch, path = "/api/projects/{id}/site-audit/product-pages/{product}/fields", tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path)), request_body = SiteAuditFieldInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_product_page_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<SiteAuditFieldInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if !page::valid_key(&input.key) {
        return Err(ApiError::validation("key", "Неизвестное поле страницы."));
    }
    field_too_long(&input.key, &input.value)?;
    if !page::valid_value(&input.key, &input.value) {
        return Err(ApiError::validation("value", "Недопустимое значение."));
    }
    let mut value = input.value;
    if page::is_photo_key(&input.key) && !value.trim().is_empty() {
        let name = stored(&state, &user, id, product).await?.1;
        // The «Смысл товара» photo is named like a gallery photo; review photos keep their names.
        value = if input.key == page::MEANING_PHOTO {
            photo_value(id, &value, &name, &[])?
        } else {
            photo_value(id, &value, &name, &[])?;
            value.trim().to_owned()
        };
    }
    if !guru_db::site_product_pages::set_field(&state.pool, id, product, &input.key, &value).await?
    {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/product-pages/{product}/sections/{section}/decision",
    tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path), ("section" = Section, Path)),
    request_body = SiteAuditDecisionInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_product_page_decision(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product, section)): Path<(Uuid, Uuid, Section)>,
    Json(input): Json<SiteAuditDecisionInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if input.decision == Some(Decision::Implemented) {
        if !super::published::confirm_product(&state, &user, id, product, section).await? {
            return Err(ApiError::Busy(
                "Страница изменилась. Обновите её и подтвердите заново.",
            ));
        }
    } else if !guru_db::site_product_pages::set_decision(
        &state.pool,
        id,
        product,
        section.key(),
        input.decision.map(Decision::key),
    )
    .await?
    {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/product-pages/{product}/photos", tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path)), request_body = ProductPhotosInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn add_product_page_photos(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<ProductPhotosInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let (row, name) = stored(&state, &user, id, product).await?;
    let mut photos: Vec<String> = serde_json::from_value(row.photos).unwrap_or_default();
    if photos.len() + input.values.len() > page::MAX_PHOTOS {
        return Err(ApiError::validation(
            "values",
            format!(
                "В карточке можно хранить не более {} фотографий.",
                page::MAX_PHOTOS
            ),
        ));
    }
    for value in &input.values {
        let next = photo_value(id, value, &name, &photo_names(id, &photos))?;
        photos.push(next);
    }
    let main = page::main_photo(&photos, &row.main_photo)
        .cloned()
        .unwrap_or_default();
    guru_db::site_product_pages::set_photos(&state.pool, id, product, json(&photos)?, &main)
        .await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/product-pages/{product}/photos/remove", tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path)), request_body = ProductPhotoInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn remove_product_page_photo(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<ProductPhotoInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let (row, _) = stored(&state, &user, id, product).await?;
    let mut photos: Vec<String> = serde_json::from_value(row.photos).unwrap_or_default();
    let before = photos.len();
    photos.retain(|p| *p != input.value);
    if photos.len() == before {
        return Err(ApiError::NotFound);
    }
    // The main photo falls back to the first one (`v22ProductGalleryPhotos`).
    let main = page::main_photo(&photos, &row.main_photo)
        .cloned()
        .unwrap_or_default();
    guru_db::site_product_pages::set_photos(&state.pool, id, product, json(&photos)?, &main)
        .await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/product-pages/{product}/photos/main", tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path)), request_body = ProductPhotoInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_product_page_main_photo(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<ProductPhotoInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let (row, _) = stored(&state, &user, id, product).await?;
    if !row
        .photos
        .as_array()
        .is_some_and(|a| a.iter().any(|p| p.as_str() == Some(&input.value)))
    {
        return Err(ApiError::NotFound);
    }
    guru_db::site_product_pages::set_photos(&state.pool, id, product, row.photos, &input.value)
        .await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/product-pages/{product}/conditions", tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn add_product_page_condition(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let (row, _) = stored(&state, &user, id, product).await?;
    let mut conditions = stored_lists(&row).1;
    if conditions.len() >= page::MAX_CONDITIONS {
        return Err(ApiError::validation(
            "conditions",
            format!("Не больше {} условий.", page::MAX_CONDITIONS),
        ));
    }
    conditions.push(Condition {
        id: guru_db::new_id(),
        title: String::new(),
        description: String::new(),
    });
    guru_db::site_product_pages::set_conditions(&state.pool, id, product, json(&conditions)?)
        .await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(patch, path = "/api/projects/{id}/site-audit/product-pages/{product}/conditions/{condition}",
    tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path), ("condition" = Uuid, Path)), request_body = SiteAuditFieldInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_product_page_condition(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product, condition)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<SiteAuditFieldInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    too_long("value", &input.value)?;
    let (row, _) = stored(&state, &user, id, product).await?;
    let mut conditions = stored_lists(&row).1;
    let item = conditions
        .iter_mut()
        .find(|c| c.id == condition)
        .ok_or(ApiError::NotFound)?;
    match input.key.as_str() {
        "title" => item.title = input.value,
        "description" => item.description = input.value,
        _ => return Err(ApiError::validation("key", "Неизвестное поле условия.")),
    }
    guru_db::site_product_pages::set_conditions(&state.pool, id, product, json(&conditions)?)
        .await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/product-pages/{product}/conditions/{condition}/remove",
    tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path), ("condition" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn remove_product_page_condition(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product, condition)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let (row, _) = stored(&state, &user, id, product).await?;
    let mut conditions = stored_lists(&row).1;
    let before = conditions.len();
    conditions.retain(|c| c.id != condition);
    if conditions.len() == before {
        return Err(ApiError::NotFound);
    }
    guru_db::site_product_pages::set_conditions(&state.pool, id, product, json(&conditions)?)
        .await?;
    Ok(Json(build(&state, &user, id).await?))
}

/// «Скопировать из карточки» (`goatProductDeliveryCopyV550`, `goatProductMeaningCopyV560`): the block's texts (and
/// the conditions, or the «Смысл товара» photo) of another product replace this page's.
#[utoipa::path(post, path = "/api/projects/{id}/site-audit/product-pages/{product}/copy", tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path)), request_body = ProductPageCopyInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn copy_product_page_block(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<ProductPageCopyInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if input.from == product {
        return Err(ApiError::validation("from", "Выберите другой товар."));
    }
    stored(&state, &user, id, product).await?;
    let (source, _) = stored(&state, &user, id, input.from).await?;
    let (fields, conditions) = stored_lists(&source);
    if !input.block.has_content(&fields, &conditions) {
        return Err(ApiError::validation(
            "from",
            "В этом блоке товара нет содержимого.",
        ));
    }
    let copied: serde_json::Map<String, serde_json::Value> = input
        .block
        .keys()
        .iter()
        .map(|k| {
            (
                (*k).to_owned(),
                fields.get(*k).cloned().unwrap_or_default().into(),
            )
        })
        .collect();
    let pool = &state.pool;
    guru_db::site_product_pages::merge_fields(pool, id, product, copied.into()).await?;
    if input.block == CopyBlock::Delivery {
        let next = page::copied_conditions(&conditions, guru_db::new_id);
        guru_db::site_product_pages::set_conditions(pool, id, product, json(&next)?).await?;
    }
    Ok(Json(build(&state, &user, id).await?))
}
