//! Gate 0 product block → «Описание продукта/услуги». Rules: docs/domain/01-gates-0-2.md
//! «Продукт, сегмент и задача клиента · Продукт/Услуга».

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::{get, post};
use axum::{Json, Router};
use guru_db::product_description::{DescriptionRow, DescriptionValues};
use guru_db::product_strategy::SaveOutcome;
use guru_domain::description::{self as domain, Note, Sources};
use guru_domain::text::{self, TextError};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::{BlockStatus, conflict, text_error};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/products/{product_id}/description",
            get(get_product_description).put(save_product_description),
        )
        .route(
            "/projects/{id}/products/{product_id}/description/approve",
            post(approve_product_description),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductDescription {
    /// «Итоговая формулировка»: the own draft, else the approved text, else the synthesis.
    pub draft: String,
    /// The approved text («Утверждено для всех каналов»), if any.
    pub approved: Option<String>,
    /// The current synthesis («Обновить из анализа»); empty without sources.
    pub proposal: String,
    /// «Из: …» source names, in order.
    pub sources: Vec<String>,
    pub status: BlockStatus,
    /// `sources_changed` | `edited` | `approved` | `draft`.
    pub note: String,
    pub needs_approval: bool,
    /// 0 = nothing saved.
    pub version: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductDescriptionRequest {
    /// The editor text (kept as typed; may be empty).
    pub text: String,
}

fn record_of(row: Option<&DescriptionRow>) -> domain::Record {
    row.map(|r| domain::Record {
        draft: r.draft.clone(),
        approved: r.approved.clone(),
        approved_signature: r.approved_signature.clone(),
    })
    .unwrap_or_default()
}

fn body_of(row: Option<&DescriptionRow>, name: &str, sources: &Sources) -> ProductDescription {
    let proposal = domain::synthesize(name, sources);
    let v = domain::view(&record_of(row), &proposal, &sources.signature());
    ProductDescription {
        draft: v.draft,
        approved: v.approved,
        proposal,
        sources: sources.names().into_iter().map(str::to_owned).collect(),
        status: v.status.into(),
        note: match v.note {
            Note::SourcesChanged => "sources_changed",
            Note::Edited => "edited",
            Note::Approved => "approved",
            Note::Draft => "draft",
        }
        .to_owned(),
        needs_approval: v.needs_approval,
        version: row.map_or(0, |r| r.version),
    }
}

fn own(v: Option<String>) -> String {
    v.map(|s| s.trim().to_owned()).unwrap_or_default()
}

/// The product name and its analysis: catalog description, chosen company segments (primary first),
/// filled JTBD, the resolved positioning, own USP and offers with a unified wording, and the product's own
/// confirmed phrases not pinned to another product.
async fn sources(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> ApiResult<(String, Sources)> {
    let pool = &state.pool;
    let product = guru_db::catalog::list_products(pool, user_id, project_id)
        .await?
        .into_iter()
        .find(|p| p.id == product_id)
        .ok_or(ApiError::NotFound)?;
    let jtbd = guru_db::jtbd::list(pool, user_id, project_id, product_id)
        .await?
        .unwrap_or_default();
    let mut segments: Vec<guru_db::segments::SegmentRow> =
        guru_db::segments::list(pool, user_id, project_id)
            .await?
            .into_iter()
            .filter(|s| s.archived_at.is_none())
            .collect();
    let active: Vec<Uuid> = segments.iter().map(|s| s.id).collect();
    let selection =
        guru_db::product_strategy::selection(pool, user_id, project_id, product_id).await?;
    let used = guru_domain::product::resolve_segments(
        &active,
        selection.as_ref().and_then(|r| r.segment_ids.as_deref()),
    );
    segments.retain(|s| used.contains(&s.id));
    segments.sort_by_key(|s| !s.is_primary);
    let positioning = match guru_db::product_strategy::positioning(
        pool, user_id, project_id, product_id,
    )
    .await?
    {
        Some(p) => Some(p.as_positioning()),
        None => guru_db::positioning::get(pool, user_id, project_id).await?,
    };
    let usp = guru_db::product_strategy::usp(pool, user_id, project_id, product_id).await?;
    let offers = guru_db::product_offers::list_for_project(pool, user_id, project_id).await?;
    let (rows, owners) =
        crate::routes::keywords::product_keywords(state, user_id, project_id).await?;
    let keywords = crate::routes::keywords::product_phrases(product_id, &rows, &owners)
        .into_iter()
        .filter(|p| p.confirmed && !p.owned_elsewhere && !p.value.trim().is_empty())
        .map(|p| p.value.trim().to_owned())
        .collect();
    let filled = |v: &Option<String>| v.as_deref().is_some_and(|s| !s.trim().is_empty());
    let sources = Sources {
        catalog: own(product.description),
        audience: segments
            .into_iter()
            .map(|s| domain::AudienceSource {
                unified: own(s.unified),
                need_response: own(s.need_response),
            })
            .collect(),
        jtbd: jtbd
            .iter()
            .map(|j| {
                let d = crate::routes::jtbd::domain_of(j);
                domain::JtbdSource {
                    sentence: d.sentence(false),
                    result: own(d.result.clone()),
                }
            })
            .filter(|j| !j.sentence.trim().is_empty())
            .collect(),
        positioning: positioning
            .filter(|p| filled(&p.unified))
            .map(|p| domain::PositioningSource {
                unified: own(p.unified),
                category: own(p.category),
                key_difference: own(p.key_difference),
                basis: own(p.basis),
            })
            .into_iter()
            .collect(),
        usp: usp
            .filter(|u| filled(&u.unified))
            .map(|u| domain::UspSource {
                unified: own(u.unified),
                client_gets: own(u.client_gets),
                client_change: own(u.client_change),
                uniqueness: own(u.uniqueness),
                strength: own(u.strength),
            })
            .into_iter()
            .collect(),
        offers: offers
            .into_iter()
            .filter(|o| o.product_id == product_id && filled(&o.unified))
            .map(|o| domain::OfferSource {
                unified: own(o.unified),
                rational: own(o.rational),
                irrational: own(o.irrational),
                social: own(o.social),
                cta: [
                    own(o.cta_primary),
                    own(o.cta_secondary),
                    own(o.cta_alternative),
                ],
            })
            .collect(),
        keywords,
    };
    Ok((product.name, sources))
}

/// The description as the editor shows it (for «Стратегическая основа · Продукт/Услуга»).
pub(crate) async fn current(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> ApiResult<ProductDescription> {
    let (name, sources) = sources(state, user_id, project_id, product_id).await?;
    let row =
        guru_db::product_description::get(&state.pool, user_id, project_id, product_id).await?;
    Ok(body_of(row.as_ref(), &name, &sources))
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/description", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductDescription), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_description(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductDescription>> {
    require_product(&state, &user, project_id, product_id).await?;
    let (name, sources) = sources(&state, user.id, project_id, product_id).await?;
    let row =
        guru_db::product_description::get(&state.pool, user.id, project_id, product_id).await?;
    Ok(Json(body_of(row.as_ref(), &name, &sources)))
}

fn validate(raw: &str) -> ApiResult<&str> {
    if raw.chars().count() > domain::MAX_CHARS {
        return Err(text_error("text", TextError::TooLong(domain::MAX_CHARS)));
    }
    Ok(raw)
}

async fn store(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    product_id: Uuid,
    expected: i64,
    values: DescriptionValues<'_>,
    (name, sources): &(String, Sources),
) -> ApiResult<Json<ProductDescription>> {
    match guru_db::product_description::save(
        &state.pool,
        user.id,
        project_id,
        product_id,
        expected,
        values,
    )
    .await?
    {
        SaveOutcome::Saved(row) => Ok(Json(body_of(Some(&row), name, sources))),
        SaveOutcome::VersionMismatch(current) => {
            Err(conflict(body_of(current.as_ref(), name, sources)))
        }
    }
}

/// Save the editor text as the product's draft («Обновить из анализа» saves the proposal the same way).
/// Requires `If-Match` (0 for the first save).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/description", tag = "starting-point",
    request_body = ProductDescriptionRequest,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version (0 if never saved)")),
    responses((status = 200, body = ProductDescription), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn save_product_description(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<ProductDescriptionRequest>,
) -> ApiResult<Json<ProductDescription>> {
    let expected = if_match_version(&headers)?;
    let draft = validate(&req.text)?;
    require_product(&state, &user, project_id, product_id).await?;
    let analysis = sources(&state, user.id, project_id, product_id).await?;
    let row =
        guru_db::product_description::get(&state.pool, user.id, project_id, product_id).await?;
    let values = DescriptionValues {
        draft: Some(draft),
        approved: row.as_ref().and_then(|r| r.approved.as_deref()),
        approved_signature: row.as_ref().and_then(|r| r.approved_signature.as_deref()),
    };
    store(
        &state, &user, project_id, product_id, expected, values, &analysis,
    )
    .await
}

/// «Утвердить описание»: the trimmed text becomes the approved one, the draft is dropped and the current sources
/// are remembered. Requires `If-Match`. 422 `text` when empty.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/description/approve", tag = "starting-point",
    request_body = ProductDescriptionRequest,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current version (0 if never saved)")),
    responses((status = 200, body = ProductDescription), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn approve_product_description(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<ProductDescriptionRequest>,
) -> ApiResult<Json<ProductDescription>> {
    let expected = if_match_version(&headers)?;
    let approved = text::optional_text(Some(&req.text), domain::MAX_CHARS)
        .map_err(|e| text_error("text", e))?
        .ok_or_else(|| ApiError::validation("text", "Введите описание."))?;
    require_product(&state, &user, project_id, product_id).await?;
    let analysis = sources(&state, user.id, project_id, product_id).await?;
    let signature = analysis.1.signature();
    let values = DescriptionValues {
        draft: None,
        approved: Some(&approved),
        approved_signature: Some(&signature),
    };
    store(
        &state, &user, project_id, product_id, expected, values, &analysis,
    )
    .await
}
