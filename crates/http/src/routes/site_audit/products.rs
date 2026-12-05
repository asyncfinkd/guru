//! «Карточка товара · Продукт/Услуга» of Gate 1 (docs/domain/01-gates-0-2.md «Карточка товара»): one page per
//! product in the site audit, so «Семантика страницы» and the Tilda codes work as on the company pages.

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::routing::{patch, post, put};
use axum::{Json, Router};
use guru_domain::site_audit::Decision;
use guru_domain::site_product_page::{self as page, Section};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{Loaded, SiteAudit, SiteAuditDecisionInput, SiteAuditFieldInput, build, too_long};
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
                Some(ProductPageAudit {
                    product_id: product.id,
                    name: product.name.clone(),
                    status: page::card_status(Some(&decisions)).into(),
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

fn decisions(value: &serde_json::Value) -> BTreeMap<Section, Decision> {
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
    guru_db::site_product_pages::add(&state.pool, id, product, fields.into()).await?;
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
    too_long("value", &input.value)?;
    if !page::valid_value(&input.key, &input.value) {
        return Err(ApiError::validation("value", "Недопустимое значение."));
    }
    if !guru_db::site_product_pages::set_field(&state.pool, id, product, &input.key, &input.value)
        .await?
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
    if !guru_db::site_product_pages::set_decision(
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
