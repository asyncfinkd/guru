//! Gate 0 «Фундамент ключевых слов · Компания».
//! Rules: docs/domain/01-gates-0-2.md «Фундамент ключевых слов · Компания».

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use guru_db::keywords::{KeywordRow, NewKeyword, UpdateOutcome};
use guru_domain::keyword::{self, ImportEntry, Snapshot, Source, SourceField};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::{CurrentUser, if_match_version};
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

fn keyword_of(r: KeywordRow, fingerprint: &str) -> Keyword {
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
    }
}

/// The four strategy sources: active segments (primary first), positioning, brand purpose, offers.
pub(crate) async fn snapshot(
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

async fn foundation(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
) -> ApiResult<KeywordFoundation> {
    let snap = snapshot(state, user_id, project_id).await?;
    let fingerprint = snap.fingerprint();
    let rows = guru_db::keywords::list(&state.pool, user_id, project_id).await?;
    let filled = || rows.iter().filter(|r| !r.value.trim().is_empty());
    let total = filled().count();
    let confirmed = filled().filter(|r| r.status == "confirmed").count();
    let last_generation_added =
        guru_db::keywords::last_generation_added(&state.pool, user_id, project_id).await?;
    Ok(KeywordFoundation {
        keywords: rows
            .into_iter()
            .map(|r| keyword_of(r, &fingerprint))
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
    Ok(Json(foundation(&state, user.id, project_id).await?))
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
    let snap = snapshot(&state, user.id, project_id).await?;
    if !snap.has_text() {
        return Err(ApiError::validation(
            "strategy",
            "Сначала заполните хотя бы одну единую формулировку стратегии компании.",
        ));
    }
    let fingerprint = snap.fingerprint();
    let added = guru_db::keywords::generate(&state.pool, user.id, project_id, |existing| {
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
    Ok(Json(foundation(&state, user.id, project_id).await?))
}

/// «+ Добавить вручную»: an empty `manual` / `confirmed` phrase.
#[utoipa::path(post, path = "/api/projects/{id}/keywords", tag = "starting-point", params(("id" = Uuid, Path)),
    responses((status = 201, body = Keyword), (status = 404, body = ErrorBody)))]
pub async fn add_keyword(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<(StatusCode, Json<Keyword>)> {
    let new = NewKeyword {
        value: String::new(),
        source: Source::Manual.key(),
        status: "confirmed",
        strategy_fingerprint: None,
        strategy_source_field: None,
        strategy_source_fields: None,
    };
    match guru_db::keywords::create(&state.pool, user.id, project_id, new).await? {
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
    let fingerprint = snapshot(&state, user.id, project_id).await?.fingerprint();
    match guru_db::keywords::update_value(
        &state.pool,
        user.id,
        project_id,
        keyword_id,
        expected,
        &value,
    )
    .await?
    {
        UpdateOutcome::Updated(row) => Ok(Json(keyword_of(row, &fingerprint))),
        UpdateOutcome::VersionMismatch(row) => Err(conflict(keyword_of(row, &fingerprint))),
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

/// «×»: remove a phrase.
#[utoipa::path(delete, path = "/api/projects/{id}/keywords/{keyword_id}", tag = "starting-point",
    params(("id" = Uuid, Path), ("keyword_id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)))]
pub async fn delete_keyword(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, keyword_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    if guru_db::keywords::delete(&state.pool, user.id, project_id, keyword_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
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
    let added = guru_db::keywords::import(&state.pool, user.id, project_id, replace, |existing| {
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
    })
    .await?;
    let Some(added) = added else {
        return Err(ApiError::NotFound);
    };
    Ok(Json(ImportResult {
        added,
        foundation: foundation(&state, user.id, project_id).await?,
    }))
}
