//! «Страница услуги · Продукт/Услуга» of Gate 1 (docs/domain/01-gates-0-2.md «Страница услуги»): one page per
//! service on the common page model, plus the card-level decision of «Карточка товара» and «Страница услуги».

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::routing::{patch, post, put};
use axum::{Json, Router};
use guru_domain::site_audit::PageNeeded;
use guru_domain::site_audit_generic as generic;
use guru_domain::site_product_page::{self as page, CardKind};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    GenericSectionState, Loaded, SiteAudit, SiteAuditDecisionInput, SiteAuditFieldInput,
    SiteAuditNeededInput, build, field_too_long,
};
use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/site-audit/service-pages/{product}",
            post(add_service_page),
        )
        .route(
            "/projects/{id}/site-audit/service-pages/{product}/page-needed",
            put(set_service_page_needed),
        )
        .route(
            "/projects/{id}/site-audit/service-pages/{product}/fields",
            patch(set_service_page_field),
        )
        .route(
            "/projects/{id}/site-audit/product-cards/{kind}/decision",
            put(set_product_card_decision),
        )
}

/// A service's «Страница услуги» (only services whose page was added).
#[derive(Debug, Serialize, ToSchema)]
pub struct ServicePageAudit {
    pub product_id: Uuid,
    /// The catalog name («из Платформы», read-only).
    pub name: String,
    /// The product URL from «Платформа».
    pub url: String,
    pub page_needed: PageNeeded,
    pub page_status: BlockStatus,
    /// The page status after the card-level decision.
    pub status: BlockStatus,
    /// Texts, flags (`<key>__flag`) and notes (`<key>__flagNote`).
    pub fields: BTreeMap<String, String>,
    /// The nine template sections, then «page_heading» and «seo».
    pub sections: Vec<GenericSectionState>,
}

impl Loaded {
    /// Products that get «Страница услуги».
    pub(super) fn service_page_products(&self) -> Vec<Uuid> {
        self.products
            .iter()
            .filter(|p| {
                page::has_service_page(
                    p.continuum
                        .as_deref()
                        .and_then(guru_domain::catalog::Continuum::from_key),
                )
            })
            .map(|p| p.id)
            .collect()
    }

    pub(super) fn service_pages_view(&self) -> Vec<ServicePageAudit> {
        let shown = self.service_page_products();
        let decision = self.decisions.get(CardKind::ServicePage.key()).copied();
        self.service_pages
            .iter()
            .filter(|row| shown.contains(&row.product_id))
            .filter_map(|row| {
                let product = self.products.iter().find(|x| x.id == row.product_id)?;
                let fields: BTreeMap<String, String> =
                    serde_json::from_value(row.fields.clone()).unwrap_or_default();
                let needed = PageNeeded::from_key(&row.page_needed);
                let url = self
                    .platform
                    .products
                    .get(&product.id)
                    .cloned()
                    .unwrap_or_default();
                let page_status = guru_domain::site_audit::page_status(needed, &url, &fields);
                let sections = generic::SERVICE
                    .iter()
                    .chain(generic::SETTINGS_SECTIONS.iter())
                    .map(|s| GenericSectionState {
                        key: s.key.to_owned(),
                        fields: s.fields.iter().map(|f| (*f).to_owned()).collect(),
                        status: generic::section_status(s, &fields).into(),
                        off: false,
                    })
                    .collect();
                Some(ServicePageAudit {
                    product_id: product.id,
                    name: product.name.clone(),
                    url,
                    page_needed: needed,
                    page_status: page_status.into(),
                    status: guru_domain::site_audit::card_status(page_status, decision).into(),
                    fields,
                    sections,
                })
            })
            .collect()
    }
}

/// The service's stored fields; not found when the page was not added.
async fn stored(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product: Uuid,
) -> ApiResult<BTreeMap<String, String>> {
    let row = Loaded::load(state, user, pid)
        .await?
        .service_pages
        .into_iter()
        .find(|r| r.product_id == product)
        .ok_or(ApiError::NotFound)?;
    Ok(serde_json::from_value(row.fields).unwrap_or_default())
}

#[utoipa::path(post, path = "/api/projects/{id}/site-audit/service-pages/{product}", tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path)),
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn add_service_page(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if !Loaded::load(&state, &user, id)
        .await?
        .service_page_products()
        .contains(&product)
    {
        return Err(ApiError::NotFound);
    }
    guru_db::site_service_pages::add(&state.pool, id, product).await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(put, path = "/api/projects/{id}/site-audit/service-pages/{product}/page-needed", tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path)), request_body = SiteAuditNeededInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_service_page_needed(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<SiteAuditNeededInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if !guru_db::site_service_pages::set_needed(&state.pool, id, product, input.page_needed.key())
        .await?
    {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(patch, path = "/api/projects/{id}/site-audit/service-pages/{product}/fields", tag = "analytics",
    params(("id" = Uuid, Path), ("product" = Uuid, Path)), request_body = SiteAuditFieldInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_service_page_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<SiteAuditFieldInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    if !generic::valid_service_key(&input.key) {
        return Err(ApiError::validation("key", "Неизвестное поле страницы."));
    }
    field_too_long(&input.key, &input.value)?;
    generic::check_value(&input.key, &input.value).map_err(|m| ApiError::validation("value", m))?;
    let fields = stored(&state, &user, id, product).await?;
    let edits = match input.key.strip_suffix(generic::FLAG) {
        Some(field) => generic::flag_change(&fields, field, &input.value),
        None => vec![(input.key, input.value)],
    };
    for (key, value) in edits {
        guru_db::site_service_pages::set_field(&state.pool, id, product, &key, &value).await?;
    }
    Ok(Json(build(&state, &user, id).await?))
}

/// «Реализовано» / «Не учитывать» at the end of «Карточка товара» or «Страница услуги»: one per card.
#[utoipa::path(put, path = "/api/projects/{id}/site-audit/product-cards/{kind}/decision", tag = "analytics",
    params(("id" = Uuid, Path), ("kind" = CardKind, Path)), request_body = SiteAuditDecisionInput,
    responses((status = 200, body = SiteAudit), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_product_card_decision(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, kind)): Path<(Uuid, CardKind)>,
    Json(input): Json<SiteAuditDecisionInput>,
) -> ApiResult<Json<SiteAudit>> {
    require_project(&state, &user, id).await?;
    let decision = input.decision.map(guru_domain::site_audit::Decision::key);
    if !guru_db::site_audit::set_decision(&state.pool, user.id, id, kind.key(), decision).await? {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}
