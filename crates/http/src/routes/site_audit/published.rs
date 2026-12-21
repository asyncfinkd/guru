//! Gate 1's explicit page version and the published page result in Gate 2.
use std::collections::BTreeMap;

use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use chrono::Utc;
use guru_domain::{
    published_content::{
        self as domain, ContentComparison, ContentObservation, Sections, Snapshot,
    },
    site_audit::{AuditCard, Decision},
    site_product_page::{self as product_page, Section},
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Loaded, page_fields};
use crate::{
    AppState,
    error::{ApiError, ApiResult, ErrorBody},
    extract::CurrentUser,
    routes::starting_point::require_project,
};

pub(super) fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/traffic-readiness/page-content/{page}",
        get(get_comparison).post(check_comparison),
    )
}

struct Current {
    scope: String,
    home: String,
    url: String,
    sections: Sections,
    decisions: BTreeMap<String, Decision>,
}

fn resolve(home: &str, value: &str) -> String {
    if value.trim().is_empty() {
        return String::new();
    }
    let Some(url) = product_page::breadcrumb_href(value, home) else {
        return String::new();
    };
    guru_domain::metrika_landing::page_identity(&url).unwrap_or_default()
}

fn home(loaded: &Loaded) -> String {
    guru_domain::metrika_company::site(
        loaded.platform.fixed.get("home").map_or("", String::as_str),
        &loaded.website,
    )
    .to_owned()
}

fn current(loaded: &Loaded, page: &str) -> ApiResult<Current> {
    let home = home(loaded);
    if page == "catalog" {
        let fields = page_fields(loaded.page(AuditCard::CatalogHub));
        let url = resolve(
            &home,
            loaded
                .platform
                .fixed
                .get("catalog")
                .map_or("", String::as_str),
        );
        let decisions = loaded
            .decisions
            .get(AuditCard::CatalogHub.key())
            .copied()
            .map(|decision| BTreeMap::from([("catalog-hub".into(), decision)]))
            .unwrap_or_default();
        return Ok(Current {
            scope: "catalog".into(),
            home,
            url,
            sections: domain::hub_sections(&fields),
            decisions,
        });
    }
    let product = page.parse::<Uuid>().map_err(|_| ApiError::NotFound)?;
    let row = loaded
        .products
        .iter()
        .find(|row| row.id == product)
        .ok_or(ApiError::NotFound)?;
    let url = resolve(
        &home,
        loaded
            .platform
            .products
            .get(&product)
            .map_or("", String::as_str),
    );
    let saved = loaded
        .product_pages
        .iter()
        .find(|row| row.product_id == product);
    let decisions = saved
        .and_then(|row| serde_json::from_value(row.decisions.clone()).ok())
        .unwrap_or_default();
    let stored = saved
        .and_then(|row| serde_json::from_value(row.fields.clone()).ok())
        .unwrap_or_default();
    let conditions = saved
        .and_then(|row| {
            serde_json::from_value::<Vec<product_page::Condition>>(row.conditions.clone()).ok()
        })
        .unwrap_or_default();
    let mut fields = product_page::resolve_fields(
        &stored,
        &row.name,
        loaded.approved.get(&product).map(String::as_str),
    );
    if let Some(approved) = loaded.approved.get(&product) {
        fields.insert("short_description".into(), approved.clone());
    }
    let sections = if loaded.product_card_products().contains(&product) {
        domain::product_sections(&fields, &conditions)
    } else {
        Sections::new()
    };
    Ok(Current {
        scope: format!("product:{product}"),
        home,
        url,
        sections,
        decisions,
    })
}

fn filled(fields: Option<&domain::Fields>) -> Value {
    json!(
        fields
            .into_iter()
            .flatten()
            .filter(|(_, value)| !value.trim().is_empty())
            .collect::<BTreeMap<_, _>>()
    )
}

pub(super) async fn confirm_catalog(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
) -> ApiResult<bool> {
    let loaded = Loaded::load(state, user, project).await?;
    let current = current(&loaded, "catalog")?;
    let original = loaded
        .page(AuditCard::CatalogHub)
        .map(|p| p.fields.clone())
        .unwrap_or_else(|| json!({}));
    Ok(guru_db::published_content::confirm_catalog(
        &state.pool,
        user.id,
        project,
        &original,
        &current.url,
        &filled(current.sections.get("catalog-hub")),
    )
    .await?)
}

pub(super) async fn confirm_product(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Uuid,
    section: Section,
) -> ApiResult<bool> {
    let loaded = Loaded::load(state, user, project).await?;
    let current = current(&loaded, &product.to_string())?;
    let row = loaded
        .product_pages
        .iter()
        .find(|row| row.product_id == product)
        .ok_or(ApiError::NotFound)?;
    Ok(guru_db::published_content::confirm_product(
        &state.pool,
        project,
        product,
        section.key(),
        row,
        &current.url,
        &filled(current.sections.get(section.key())),
    )
    .await?)
}

async fn snapshots(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    current: &Current,
) -> ApiResult<Vec<Snapshot>> {
    Ok(
        guru_db::published_content::snapshots(&state.pool, user.id, project, &current.scope)
            .await?
            .into_iter()
            .filter(|row| current.decisions.get(&row.section) == Some(&Decision::Implemented))
            .map(|row| Snapshot {
                section: row.section,
                url: row.url,
                fields: serde_json::from_value(row.fields).unwrap_or_default(),
                confirmed_at: row.confirmed_at,
            })
            .collect(),
    )
}

pub(crate) async fn response(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    page: &str,
) -> ApiResult<ContentComparison> {
    let loaded = Loaded::load(state, user, project).await?;
    let current = current(&loaded, page)?;
    let snapshots = snapshots(state, user, project, &current).await?;
    let latest = guru_db::published_content::latest(&state.pool, user.id, project, &current.scope)
        .await?
        .and_then(|v| serde_json::from_value::<ContentObservation>(v).ok());
    Ok(domain::view(
        &current.url,
        &current.sections,
        &snapshots,
        latest,
    ))
}

#[utoipa::path(get,path="/api/projects/{id}/traffic-readiness/page-content/{page}",tag="traffic-readiness",
    params(("id"=Uuid,Path),("page"=String,Path)),responses((status=200,body=ContentComparison),(status=401,body=ErrorBody),(status=404,body=ErrorBody)))]
pub async fn get_comparison(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, page)): Path<(Uuid, String)>,
) -> ApiResult<Json<ContentComparison>> {
    require_project(&state, &user, id).await?;
    Ok(Json(response(&state, &user, id, &page).await?))
}

#[utoipa::path(post,path="/api/projects/{id}/traffic-readiness/page-content/{page}",tag="traffic-readiness",
    params(("id"=Uuid,Path),("page"=String,Path)),responses((status=200,body=ContentComparison),(status=401,body=ErrorBody),(status=404,body=ErrorBody),(status=422,body=ErrorBody)))]
pub async fn check_comparison(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, page)): Path<(Uuid, String)>,
) -> ApiResult<Json<ContentComparison>> {
    require_project(&state, &user, id).await?;
    let loaded = Loaded::load(&state, &user, id).await?;
    let current = current(&loaded, &page)?;
    if current.url.is_empty() {
        return Err(ApiError::validation(
            "url",
            "Укажите URL страницы в Gate 0.",
        ));
    }
    let snapshots = snapshots(&state, &user, id, &current).await?;
    if snapshots
        .iter()
        .all(|s| s.fields.is_empty() || !domain::same_page(&s.url, &current.url))
    {
        return Ok(Json(response(&state, &user, id, &page).await?));
    }
    let at = Utc::now();
    let fetched = guru_integrations::legal_pages::read_public_page(&current.home, &current.url)
        .await
        .unwrap_or_else(|error| guru_domain::legal_check::Response {
            url: current.url.clone(),
            error: Some(error),
            ..Default::default()
        });
    let observation = domain::compare(&current.url, &fetched, &snapshots, at);
    guru_db::published_content::save(
        &state.pool,
        user.id,
        id,
        &current.scope,
        at,
        &serde_json::to_value(observation)
            .map_err(|_| ApiError::Internal("content comparison encoding".into()))?,
    )
    .await?;
    Ok(Json(response(&state, &user, id, &page).await?))
}
