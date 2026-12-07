//! Gate 0 «Фундамент ключевых слов · Компания» and «· Продукт/Услуга».
//! Rules: docs/domain/01-gates-0-2.md «Фундамент ключевых слов · Компания», «Продукт, сегмент и задача клиента».

use std::collections::{HashMap, HashSet};

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use guru_db::keywords::{KeywordRow, NewKeyword, UpdateOutcome};
use guru_domain::keyword::{
    self, ImportEntry, OverlapKind, ProductPhrase, Snapshot, Source, SourceField,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::{conflict, require_project, text_error};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/keywords",
            get(get_keywords).post(add_keyword),
        )
        .route("/projects/{id}/keywords/generate", post(generate_keywords))
        .route("/projects/{id}/keywords/import", post(import_keywords))
        .route(
            "/projects/{id}/keywords/{keyword_id}",
            patch(update_keyword).delete(delete_keyword),
        )
        .route(
            "/projects/{id}/keywords/{keyword_id}/confirm",
            post(confirm_keyword),
        )
        .route(
            "/projects/{id}/products/{product_id}/keywords",
            get(get_product_keywords).post(add_product_keyword),
        )
        .route(
            "/projects/{id}/products/{product_id}/keywords/generate",
            post(generate_product_keywords),
        )
        .route(
            "/projects/{id}/products/{product_id}/keywords/import",
            post(import_product_keywords),
        )
        .route(
            "/projects/{id}/products/{product_id}/keywords/{keyword_id}/owner",
            post(set_keyword_owner),
        )
}

/// Another product's phrase that overlaps this one.
#[derive(Debug, Serialize, ToSchema)]
pub struct KeywordOverlap {
    pub product_id: Uuid,
    pub product_name: String,
    pub phrase: String,
    /// `exact` («Точное совпадение») | `meaning` («Возможное смысловое пересечение»).
    pub kind: String,
    pub confirmed: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Keyword {
    pub id: Uuid,
    pub value: String,
    /// `manual` | `generated` | `imported`.
    pub source: String,
    /// `draft` | `confirmed`.
    pub status: String,
    /// A generated draft made from an older strategy («Стратегия изменилась с момента генерации»).
    pub stale: bool,
    pub version: i64,
    /// Product lists only: the product this phrase is pinned to («Закрепить»), if the decision is active.
    pub owner_product_id: Option<Uuid>,
    /// Product lists only: the same or similar phrases of other products.
    pub overlaps: Vec<KeywordOverlap>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct KeywordFoundation {
    pub keywords: Vec<Keyword>,
    /// Non-empty phrases («N предложено»).
    pub total: usize,
    /// Confirmed non-empty phrases («M подтверждено»).
    pub confirmed: usize,
    /// Some strategy source has a unified text («Сгенерировать кандидатов» is enabled).
    pub can_generate: bool,
    /// «Последний запуск: добавлено N».
    pub last_generation_added: Option<i32>,
}

pub(crate) fn keyword_of(r: KeywordRow, fingerprint: &str) -> Keyword {
    let stale = r.source == "generated"
        && r.status == "draft"
        && r.strategy_fingerprint
            .as_deref()
            .is_some_and(|f| !f.is_empty() && f != fingerprint);
    Keyword {
        id: r.id,
        value: r.value,
        source: r.source,
        status: r.status,
        stale,
        version: r.version,
        owner_product_id: None,
        overlaps: Vec::new(),
    }
}

/// The strategy sources of the company (`owner` = `None`) or of a product.
pub(crate) async fn snapshot(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
    owner: Option<Uuid>,
) -> ApiResult<Snapshot> {
    match owner {
        None => company_snapshot(state, user_id, project_id).await,
        Some(product_id) => product_snapshot(state, user_id, project_id, product_id).await,
    }
}

/// A product's sources, resolved as shown in the block: JTBD sentences, the chosen company segments (primary
/// first), positioning (own, else the company's), its УТП and its offers.
async fn product_snapshot(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> ApiResult<Snapshot> {
    let pool = &state.pool;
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
    let own_positioning =
        guru_db::product_strategy::positioning(pool, user_id, project_id, product_id).await?;
    let positioning = match own_positioning {
        Some(p) => p.unified,
        None => guru_db::positioning::get(pool, user_id, project_id)
            .await?
            .and_then(|p| p.unified),
    };
    let usp = guru_db::product_strategy::usp(pool, user_id, project_id, product_id).await?;
    let offers = guru_db::product_offers::list_for_project(pool, user_id, project_id).await?;
    Ok(Snapshot::new([
        (
            SourceField::Jtbd,
            jtbd.iter()
                .map(|j| Some(crate::routes::jtbd::domain_of(j).sentence(false)))
                .collect(),
        ),
        (
            SourceField::Segments,
            segments.into_iter().map(|s| s.unified).collect(),
        ),
        (SourceField::Positioning, vec![positioning]),
        (SourceField::Usp, vec![usp.and_then(|u| u.unified)]),
        (
            SourceField::Offers,
            offers
                .into_iter()
                .filter(|o| o.product_id == product_id)
                .map(|o| o.unified)
                .collect(),
        ),
    ]))
}

/// The four company sources: active segments (primary first), positioning, brand purpose, offers.
async fn company_snapshot(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
) -> ApiResult<Snapshot> {
    let mut segments: Vec<guru_db::segments::SegmentRow> =
        guru_db::segments::list(&state.pool, user_id, project_id)
            .await?
            .into_iter()
            .filter(|s| s.archived_at.is_none())
            .collect();
    segments.sort_by_key(|s| !s.is_primary);
    let positioning = guru_db::positioning::get(&state.pool, user_id, project_id).await?;
    let brand = guru_db::brand::get(&state.pool, user_id, project_id).await?;
    let offers = guru_db::offers::list(&state.pool, user_id, project_id).await?;
    Ok(Snapshot::new([
        (
            SourceField::Segments,
            segments.into_iter().map(|s| s.unified).collect(),
        ),
        (
            SourceField::Positioning,
            vec![positioning.and_then(|p| p.unified)],
        ),
        (
            SourceField::BrandPurpose,
            vec![brand.and_then(|b| b.unified)],
        ),
        (
            SourceField::CompanyOffer,
            offers.into_iter().map(|o| o.unified).collect(),
        ),
    ]))
}

/// Domain view of the stored phrases.
pub(crate) fn phrases_of(rows: &[KeywordRow]) -> Vec<keyword::Phrase> {
    rows.iter()
        .map(|r| keyword::Phrase {
            value: r.value.clone(),
            confirmed: r.status == "confirmed",
        })
        .collect()
}

/// The pinned product of each phrase key, for decisions that are active (the product still has the phrase).
fn active_owners(
    product_rows: &[KeywordRow],
    decisions: &[guru_db::keywords::OwnershipRow],
) -> HashMap<String, Uuid> {
    let present: HashSet<(Uuid, String)> = product_rows
        .iter()
        .filter_map(|r| r.product_id.map(|p| (p, keyword::normalize(&r.value))))
        .collect();
    decisions
        .iter()
        .filter(|d| present.contains(&(d.product_id, d.key.clone())))
        .map(|d| (d.key.clone(), d.product_id))
        .collect()
}

/// Product phrases as the status rule sees them.
pub(crate) fn product_phrases(
    product_id: Uuid,
    product_rows: &[KeywordRow],
    owners: &HashMap<String, Uuid>,
) -> Vec<ProductPhrase> {
    product_rows
        .iter()
        .filter(|r| r.product_id == Some(product_id))
        .map(|r| ProductPhrase {
            value: r.value.clone(),
            confirmed: r.status == "confirmed",
            owned_elsewhere: owners
                .get(&keyword::normalize(&r.value))
                .is_some_and(|o| *o != product_id),
        })
        .collect()
}

/// Every product phrase of the project and the active «Закрепить» owners.
pub(crate) async fn product_keywords(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
) -> ApiResult<(Vec<KeywordRow>, HashMap<String, Uuid>)> {
    let rows = guru_db::keywords::list_products(&state.pool, user_id, project_id).await?;
    let decisions = guru_db::keywords::ownership(&state.pool, user_id, project_id).await?;
    let owners = active_owners(&rows, &decisions);
    Ok((rows, owners))
}

/// Other products' phrases overlapping `phrase`: exact first, then by product name and phrase; one per
/// (product, phrase, kind), confirmed preferred.
fn overlaps_of(
    phrase: &str,
    product_id: Uuid,
    others: &[KeywordRow],
    names: &HashMap<Uuid, String>,
) -> Vec<KeywordOverlap> {
    let mut out: Vec<KeywordOverlap> = Vec::new();
    for r in others {
        let Some(other) = r.product_id.filter(|p| *p != product_id) else {
            continue;
        };
        let Some(name) = names.get(&other) else {
            continue;
        };
        let Some(kind) = keyword::overlap(phrase, &r.value) else {
            continue;
        };
        let kind = match kind {
            OverlapKind::Exact => "exact",
            OverlapKind::Meaning => "meaning",
        };
        let key = keyword::normalize(&r.value);
        let confirmed = r.status == "confirmed";
        if let Some(prev) = out.iter_mut().find(|o| {
            o.product_id == other && o.kind == kind && keyword::normalize(&o.phrase) == key
        }) {
            if confirmed && !prev.confirmed {
                prev.confirmed = true;
                prev.phrase.clone_from(&r.value);
            }
            continue;
        }
        out.push(KeywordOverlap {
            product_id: other,
            product_name: name.clone(),
            phrase: r.value.clone(),
            kind: kind.to_owned(),
            confirmed,
        });
    }
    out.sort_by(|a, b| {
        (a.kind != "exact")
            .cmp(&(b.kind != "exact"))
            .then_with(|| a.product_name.cmp(&b.product_name))
            .then_with(|| a.phrase.cmp(&b.phrase))
    });
    out
}

async fn foundation(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
    owner: Option<Uuid>,
) -> ApiResult<KeywordFoundation> {
    let snap = snapshot(state, user_id, project_id, owner).await?;
    let fingerprint = snap.fingerprint();
    let rows = guru_db::keywords::list(&state.pool, user_id, project_id, owner).await?;
    let last_generation_added =
        guru_db::keywords::last_generation_added(&state.pool, user_id, project_id, owner).await?;
    let Some(product_id) = owner else {
        let filled = || rows.iter().filter(|r| !r.value.trim().is_empty());
        let total = filled().count();
        let confirmed = filled().filter(|r| r.status == "confirmed").count();
        return Ok(KeywordFoundation {
            keywords: rows
                .into_iter()
                .map(|r| keyword_of(r, &fingerprint))
                .collect(),
            total,
            confirmed,
            can_generate: snap.has_text(),
            last_generation_added,
        });
    };
    let (all, owners) = product_keywords(state, user_id, project_id).await?;
    let names: HashMap<Uuid, String> =
        guru_db::catalog::list_products(&state.pool, user_id, project_id)
            .await?
            .into_iter()
            .map(|p| (p.id, p.name))
            .collect();
    let (total, confirmed) = keyword::product_counts(&product_phrases(product_id, &all, &owners));
    Ok(KeywordFoundation {
        keywords: rows
            .into_iter()
            .map(|r| {
                let owner_product_id = owners.get(&keyword::normalize(&r.value)).copied();
                let overlaps = overlaps_of(&r.value, product_id, &all, &names);
                Keyword {
                    owner_product_id,
                    overlaps,
                    ..keyword_of(r, &fingerprint)
                }
            })
            .collect(),
        total,
        confirmed,
        can_generate: snap.has_text(),
        last_generation_added,
    })
}

#[utoipa::path(get, path = "/api/projects/{id}/keywords", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = KeywordFoundation), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_keywords(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<KeywordFoundation>> {
    require_project(&state, &user, project_id).await?;
    Ok(Json(foundation(&state, user.id, project_id, None).await?))
}

/// «Сгенерировать кандидатов»: up to 15 new `generated` drafts. 422 `strategy` when every source is empty.
#[utoipa::path(post, path = "/api/projects/{id}/keywords/generate", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 200, body = KeywordFoundation), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn generate_keywords(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<KeywordFoundation>> {
    require_project(&state, &user, project_id).await?;
    Ok(Json(generate(&state, user.id, project_id, None).await?))
}

async fn generate(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
    owner: Option<Uuid>,
) -> ApiResult<KeywordFoundation> {
    let snap = snapshot(state, user_id, project_id, owner).await?;
    if !snap.has_text() {
        return Err(ApiError::validation(
            "strategy",
            if owner.is_some() {
                "Сначала заполните хотя бы одну единую формулировку стратегии."
            } else {
                "Сначала заполните хотя бы одну единую формулировку стратегии компании."
            },
        ));
    }
    let fingerprint = snap.fingerprint();
    let added = guru_db::keywords::generate(&state.pool, user_id, project_id, owner, |existing| {
        keyword::candidates(&snap, existing, keyword::GENERATE_LIMIT)
            .into_iter()
            .map(|c| NewKeyword {
                value: c.value,
                source: Source::Generated.key(),
                status: "draft",
                strategy_fingerprint: Some(fingerprint.clone()),
                strategy_source_field: Some(c.owner.key()),
                strategy_source_fields: Some(c.fields.iter().map(|f| f.key()).collect()),
            })
            .collect()
    })
    .await?;
    if added.is_none() {
        return Err(ApiError::NotFound);
    }
    foundation(state, user_id, project_id, owner).await
}

/// «+ Добавить вручную»: an empty `manual` / `confirmed` phrase.
#[utoipa::path(post, path = "/api/projects/{id}/keywords", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 201, body = Keyword), (status = 404, body = ErrorBody)))]
pub async fn add_keyword(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<(StatusCode, Json<Keyword>)> {
    add(&state, user.id, project_id, None).await
}

async fn add(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
    owner: Option<Uuid>,
) -> ApiResult<(StatusCode, Json<Keyword>)> {
    let new = NewKeyword {
        value: String::new(),
        source: Source::Manual.key(),
        status: "confirmed",
        strategy_fingerprint: None,
        strategy_source_field: None,
        strategy_source_fields: None,
    };
    match guru_db::keywords::create(&state.pool, user_id, project_id, owner, new).await? {
        Some(row) => Ok((StatusCode::CREATED, Json(keyword_of(row, "")))),
        None => Err(ApiError::NotFound),
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct KeywordRequest {
    pub value: String,
}

/// Edit a phrase. Requires `If-Match`.
#[utoipa::path(patch, path = "/api/projects/{id}/keywords/{keyword_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("keyword_id" = Uuid, Path), ("If-Match" = String, Header, description = "Current phrase version")),
    request_body = KeywordRequest,
    responses((status = 200, body = Keyword), (status = 404, body = ErrorBody), (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 428, body = ErrorBody)))]
pub async fn update_keyword(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, keyword_id)): Path<(Uuid, Uuid)>,
    headers: HeaderMap,
    Json(req): Json<KeywordRequest>,
) -> ApiResult<Json<Keyword>> {
    let expected = if_match_version(&headers)?;
    let value = keyword::validate_phrase(&req.value).map_err(|e| text_error("value", e))?;
    let outcome = guru_db::keywords::update_value(
        &state.pool,
        user.id,
        project_id,
        keyword_id,
        expected,
        &value,
    )
    .await?;
    let fingerprint_of = |owner: Option<Uuid>| {
        let state = &state;
        async move {
            Ok::<_, ApiError>(
                snapshot(state, user.id, project_id, owner)
                    .await?
                    .fingerprint(),
            )
        }
    };
    match outcome {
        UpdateOutcome::Updated(row) => {
            let fingerprint = fingerprint_of(row.product_id).await?;
            Ok(Json(keyword_of(row, &fingerprint)))
        }
        UpdateOutcome::VersionMismatch(row) => {
            let fingerprint = fingerprint_of(row.product_id).await?;
            Err(conflict(keyword_of(row, &fingerprint)))
        }
        UpdateOutcome::NotFound => Err(ApiError::NotFound),
    }
}

/// «✓ Подтвердить».
#[utoipa::path(post, path = "/api/projects/{id}/keywords/{keyword_id}/confirm", tag = "starting-point",
    params(("id" = Uuid, Path), ("keyword_id" = Uuid, Path)),
    responses((status = 200, body = Keyword), (status = 404, body = ErrorBody)))]
pub async fn confirm_keyword(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, keyword_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Keyword>> {
    match guru_db::keywords::confirm(&state.pool, user.id, project_id, keyword_id).await? {
        Some(row) => Ok(Json(keyword_of(row, ""))),
        None => Err(ApiError::NotFound),
    }
}

/// «×»: remove a phrase. A «Кандидаты из карточки» phrase takes the data «×» in the analysis parked with it.
#[utoipa::path(delete, path = "/api/projects/{id}/keywords/{keyword_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("keyword_id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
pub async fn delete_keyword(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, keyword_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    let row = guru_db::keywords::get(&state.pool, user.id, project_id, keyword_id).await?;
    if !guru_db::keywords::delete(&state.pool, user.id, project_id, keyword_id).await? {
        return Err(ApiError::NotFound);
    }
    if let Some(r) = row.filter(|r| r.card)
        && let Some(product) = r.product_id
    {
        let key = guru_domain::keyword::normalize(&r.value);
        guru_db::product_demand::remove_parked(&state.pool, project_id, product, &key).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ImportRow {
    pub value: String,
    /// Kept only for our own `phrase,source,status` format; otherwise `imported`.
    pub source: Option<String>,
    /// Kept only for our own format; otherwise `draft`.
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ImportMode {
    /// «Добавить к существующим».
    Add,
    /// «Заменить полностью».
    Replace,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ImportRequest {
    pub mode: ImportMode,
    /// Rows parsed from the file, in order.
    pub entries: Vec<ImportRow>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ImportResult {
    pub added: usize,
    pub foundation: KeywordFoundation,
}

/// Import parsed rows. Empty rows and repeats are dropped; phrases over 200 chars are cut.
#[utoipa::path(post, path = "/api/projects/{id}/keywords/import", tag = "starting-point", params(("id" = Uuid, Path)),
    request_body = ImportRequest,
    responses((status = 200, body = ImportResult), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn import_keywords(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(req): Json<ImportRequest>,
) -> ApiResult<Json<ImportResult>> {
    import(&state, user.id, project_id, None, req).await
}

async fn import(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
    owner: Option<Uuid>,
    req: ImportRequest,
) -> ApiResult<Json<ImportResult>> {
    if req.entries.len() > 10_000 {
        return Err(ApiError::validation(
            "entries",
            "Слишком много строк в файле (больше 10 000).",
        ));
    }
    let entries: Vec<ImportEntry> = req
        .entries
        .into_iter()
        .map(|row| {
            let source = row
                .source
                .as_deref()
                .and_then(Source::from_key)
                .unwrap_or(Source::Imported);
            let confirmed = row.status.as_deref() == Some("confirmed");
            let value: String = row
                .value
                .trim()
                .chars()
                .take(keyword::PHRASE_MAX_CHARS)
                .collect();
            ImportEntry {
                value: value.trim().to_string(),
                source,
                confirmed,
            }
        })
        .collect();
    let replace = matches!(req.mode, ImportMode::Replace);
    let added = guru_db::keywords::import(
        &state.pool,
        user_id,
        project_id,
        owner,
        replace,
        |existing| {
            keyword::import_add(existing, entries)
                .into_iter()
                .map(|e| NewKeyword {
                    value: e.value,
                    source: e.source.key(),
                    status: if e.confirmed { "confirmed" } else { "draft" },
                    strategy_fingerprint: None,
                    strategy_source_field: None,
                    strategy_source_fields: None,
                })
                .collect()
        },
    )
    .await?;
    let Some(added) = added else {
        return Err(ApiError::NotFound);
    };
    Ok(Json(ImportResult {
        added,
        foundation: foundation(state, user_id, project_id, owner).await?,
    }))
}

#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/keywords", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = KeywordFoundation), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_keywords(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<KeywordFoundation>> {
    require_product(&state, &user, project_id, product_id).await?;
    Ok(Json(
        foundation(&state, user.id, project_id, Some(product_id)).await?,
    ))
}

/// «Сгенерировать кандидатов» for the product. 422 `strategy` when every source is empty.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/keywords/generate", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = KeywordFoundation), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn generate_product_keywords(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<KeywordFoundation>> {
    require_product(&state, &user, project_id, product_id).await?;
    Ok(Json(
        generate(&state, user.id, project_id, Some(product_id)).await?,
    ))
}

/// «+ Добавить вручную» for the product. Edit, confirm and delete use `/projects/{id}/keywords/{keyword_id}`.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/keywords", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 201, body = Keyword), (status = 404, body = ErrorBody)))]
pub async fn add_product_keyword(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<(StatusCode, Json<Keyword>)> {
    add(&state, user.id, project_id, Some(product_id)).await
}

#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/keywords/import", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    request_body = ImportRequest,
    responses((status = 200, body = ImportResult), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn import_product_keywords(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<ImportRequest>,
) -> ApiResult<Json<ImportResult>> {
    import(&state, user.id, project_id, Some(product_id), req).await
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct KeywordOwnerRequest {
    /// This product or one whose phrase overlaps.
    pub product_id: Uuid,
}

/// «Закрепить» / «Изменить закрепление»: pin the phrase to a product. When that product has no exact phrase yet,
/// it is added there with the same source and status; every source row stays. 422 `product_id` for a product that
/// does not overlap.
#[utoipa::path(post, path = "/api/projects/{id}/products/{product_id}/keywords/{keyword_id}/owner", tag = "starting-point",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("keyword_id" = Uuid, Path)),
    request_body = KeywordOwnerRequest,
    responses((status = 200, body = KeywordFoundation), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_keyword_owner(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id, keyword_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(req): Json<KeywordOwnerRequest>,
) -> ApiResult<Json<KeywordFoundation>> {
    require_product(&state, &user, project_id, product_id).await?;
    let row = guru_db::keywords::get(&state.pool, user.id, project_id, keyword_id)
        .await?
        .filter(|r| r.product_id == Some(product_id) && !r.card)
        .ok_or(ApiError::NotFound)?;
    let key = keyword::normalize(&row.value);
    if key.is_empty() {
        return Err(ApiError::validation("value", "Заполните поле."));
    }
    let (all, _) = product_keywords(&state, user.id, project_id).await?;
    let target = req.product_id;
    if target != product_id
        && !all.iter().any(|r| {
            r.product_id == Some(target) && keyword::overlap(&row.value, &r.value).is_some()
        })
    {
        return Err(ApiError::validation(
            "product_id",
            "Этот продукт не пересекается с запросом.",
        ));
    }
    let has_exact = all
        .iter()
        .any(|r| r.product_id == Some(target) && keyword::normalize(&r.value) == key);
    let copy = (!has_exact).then(|| NewKeyword {
        value: row.value.clone(),
        source: Source::from_key(&row.source)
            .unwrap_or(Source::Manual)
            .key(),
        status: if row.status == "confirmed" {
            "confirmed"
        } else {
            "draft"
        },
        strategy_fingerprint: None,
        strategy_source_field: None,
        strategy_source_fields: None,
    });
    if !guru_db::keywords::set_owner(
        &state.pool,
        user.id,
        project_id,
        &key,
        &row.value,
        target,
        copy,
    )
    .await?
    {
        return Err(ApiError::NotFound);
    }
    Ok(Json(
        foundation(&state, user.id, project_id, Some(product_id)).await?,
    ))
}
