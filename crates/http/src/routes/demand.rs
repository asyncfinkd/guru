//! Gate 1 «Спрос · Компания»: demand metrics of the confirmed company phrases.
//! Rules: docs/domain/01-gates-0-2.md «Спрос · Компания».

use std::collections::HashMap;

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::demand::{ImportedRow, UnmatchedRow};
use guru_db::keywords::NewKeyword;
use guru_domain::comparison::Relevance;
use guru_domain::demand::{self as domain, Metric, SkipReason};
use guru_domain::implementation_message_logic::query_intent;
use guru_domain::intent::Intent;
use guru_domain::keyword::{self, Source, normalize};
use guru_domain::wordstat_semantics::{
    self as semantics, FrequencyClassification, FrequencyObservation,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project, text_error};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/company-demand", get(get_company_demand))
        .route(
            "/projects/{id}/company-demand/wordstat",
            put(set_company_wordstat),
        )
        .route(
            "/projects/{id}/company-demand/metric",
            put(set_company_demand_metric),
        )
        .route(
            "/projects/{id}/company-demand/keywords",
            post(add_company_demand_keyword),
        )
        .route(
            "/projects/{id}/company-demand/keywords/remove",
            post(remove_company_demand_keyword),
        )
        .route(
            "/projects/{id}/company-demand/import",
            post(import_company_demand),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DemandRow {
    /// Normalized phrase; identifies the row.
    pub key: String,
    pub phrase: String,
    /// Metric values in [`Metric`] order: vol, query_count, forecast_clicks, click_price, bid, forecast_budget.
    pub values: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<FrequencyClassification>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intent: Option<Intent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relevance: Option<Relevance>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DemandTotal {
    pub metric: Metric,
    /// «—» when there is no total.
    pub label: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DemandUnmatched {
    pub phrase: String,
    pub row: i32,
    pub reason: SkipReason,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DemandImport {
    pub file_name: String,
    /// «обновлено N».
    pub applied: i32,
    /// Rows that did not update a word (export metadata excluded).
    pub unmatched: Vec<DemandUnmatched>,
    pub imported_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyDemand {
    pub status: BlockStatus,
    /// «Метрики заполнены: N из M слов» / «Добавьте ключевые слова».
    pub progress: String,
    pub rows: Vec<DemandRow>,
    /// Repeated confirmed phrases, not counted.
    pub duplicates: Vec<String>,
    /// One per metric, in table order.
    pub totals: Vec<DemandTotal>,
    pub last_import: Option<DemandImport>,
}

/// Current confirmed company phrases → lines, plus every company phrase (id, key) for removal and confirmation.
pub(super) async fn company_lines(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
) -> ApiResult<(
    Vec<domain::Line>,
    Vec<String>,
    Vec<guru_db::keywords::KeywordRow>,
)> {
    let all = guru_db::keywords::list(&state.pool, user.id, project_id, None).await?;
    let (lines, duplicates) = domain::lines(
        all.iter()
            .filter(|k| k.status == "confirmed")
            .map(|k| k.value.as_str()),
    );
    Ok((lines, duplicates, all))
}

pub(super) fn frequency_by_key<'a>(
    rows: impl IntoIterator<Item = (&'a str, &'a Option<sqlx::types::Json<serde_json::Value>>)>,
) -> std::collections::BTreeMap<String, FrequencyClassification> {
    let observations: Vec<_> = rows
        .into_iter()
        .filter_map(|(key, value)| {
            let observation: FrequencyObservation =
                serde_json::from_value(value.as_ref()?.0.clone()).ok()?;
            Some((key, observation))
        })
        .collect();
    semantics::classify(
        observations
            .iter()
            .map(|(key, observation)| (*key, observation)),
        super::forecasting::today(),
    )
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct WordstatInput {
    pub key: String,
    pub observation: Option<FrequencyObservation>,
}

pub(super) fn validated_observation(
    input: WordstatInput,
    key: &str,
) -> ApiResult<Option<serde_json::Value>> {
    input
        .observation
        .map(|observation| {
            if !observation.valid(key, super::forecasting::today()) {
                return Err(ApiError::validation(
                    "observation",
                    "Проверьте фразу, частоту, регион, период, тип запроса и дату получения.",
                ));
            }
            serde_json::to_value(observation).map_err(|error| ApiError::Internal(error.to_string()))
        })
        .transpose()
}

#[utoipa::path(put, path = "/api/projects/{id}/company-demand/wordstat", tag = "analytics", params(("id" = Uuid, Path)), request_body = WordstatInput, responses((status = 200, body = CompanyDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_company_wordstat(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Json(input): Json<WordstatInput>,
) -> ApiResult<Json<CompanyDemand>> {
    require_project(&state, &user, project).await?;
    let (lines, _, _) = company_lines(&state, &user, project).await?;
    let key = input.key.clone();
    if !lines.iter().any(|line| line.key == key) {
        return Err(ApiError::validation("key", "Этого слова нет в списке."));
    }
    let observation = validated_observation(input, &key)?;
    if !guru_db::demand::set_wordstat(&state.pool, user.id, project, &key, observation).await? {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, project).await?))
}

/// The current company demand phrases with their metric values (used by «Сравнение проектов · Компания»).
pub(crate) async fn lines_with_values(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
) -> ApiResult<Vec<(domain::Line, [String; 6])>> {
    let (lines, _, _) = company_lines(state, user, project_id).await?;
    let mut stored: HashMap<String, [String; 6]> =
        guru_db::demand::list(&state.pool, user.id, project_id)
            .await?
            .into_iter()
            .map(|r| (r.key.clone(), r.values()))
            .collect();
    Ok(lines
        .into_iter()
        .map(|l| {
            let v = stored.remove(&l.key).unwrap_or_default();
            (l, v)
        })
        .collect())
}

pub(crate) async fn build(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
) -> ApiResult<CompanyDemand> {
    let (lines, duplicates, _) = company_lines(state, user, project_id).await?;
    let stored: HashMap<_, _> = guru_db::demand::list(&state.pool, user.id, project_id)
        .await?
        .into_iter()
        .map(|row| (row.key.clone(), row))
        .collect();
    let frequencies = frequency_by_key(lines.iter().filter_map(|line| {
        stored
            .get(&line.key)
            .map(|row| (line.key.as_str(), &row.wordstat))
    }));
    let marks: HashMap<_, _> = guru_db::comparison::phrases(&state.pool, user.id, project_id)
        .await?
        .into_iter()
        .filter_map(|mark| Some((mark.key, Relevance::parse(mark.relevance.as_deref()?)?)))
        .collect();
    let values: Vec<[String; 6]> = lines
        .iter()
        .map(|line| {
            stored
                .get(&line.key)
                .map(|row| row.values())
                .unwrap_or_default()
        })
        .collect();
    let totals = domain::totals(&values);
    let last_import = guru_db::demand::last_import(&state.pool, user.id, project_id)
        .await?
        .map(|i| DemandImport {
            file_name: i.file_name,
            applied: i.applied,
            unmatched: i
                .unmatched
                .0
                .into_iter()
                .filter_map(|u| {
                    let reason =
                        serde_json::from_value::<SkipReason>(serde_json::Value::String(u.reason))
                            .ok()?;
                    (!reason.is_service()).then_some(DemandUnmatched {
                        phrase: u.phrase,
                        row: u.row,
                        reason,
                    })
                })
                .collect(),
            imported_at: i.imported_at,
        });
    Ok(CompanyDemand {
        status: domain::status(&values).into(),
        progress: domain::progress_label(&values),
        totals: Metric::ALL
            .iter()
            .map(|&m| DemandTotal {
                metric: m,
                label: domain::total_label(m, totals[m.index()]),
            })
            .collect(),
        rows: lines
            .into_iter()
            .zip(values)
            .map(|(l, v)| DemandRow {
                frequency: frequencies.get(&l.key).cloned(),
                intent: query_intent(&l.phrase),
                relevance: marks.get(&l.key).copied(),
                key: l.key,
                phrase: l.phrase,
                values: v.to_vec(),
            })
            .collect(),
        duplicates,
        last_import,
    })
}

#[utoipa::path(get, path = "/api/projects/{id}/company-demand", tag = "analytics", params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyDemand), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_demand(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<CompanyDemand>> {
    require_project(&state, &user, project_id).await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DemandMetricInput {
    /// A current row's `key`.
    pub key: String,
    pub metric: Metric,
    pub value: String,
}

/// Set one metric of a current word (last write wins per cell).
#[utoipa::path(put, path = "/api/projects/{id}/company-demand/metric", tag = "analytics", params(("id" = Uuid, Path)),
    request_body = DemandMetricInput,
    responses((status = 200, body = CompanyDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_company_demand_metric(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(req): Json<DemandMetricInput>,
) -> ApiResult<Json<CompanyDemand>> {
    require_project(&state, &user, project_id).await?;
    let value = domain::validate_value(&req.value).map_err(|_| {
        ApiError::validation(
            "value",
            format!("Не длиннее {} символов.", domain::MAX_VALUE),
        )
    })?;
    let (lines, _, _) = company_lines(&state, &user, project_id).await?;
    if !lines.iter().any(|l| l.key == req.key) {
        return Err(ApiError::validation("key", "Этого слова нет в списке."));
    }
    if !guru_db::demand::set(
        &state.pool,
        user.id,
        project_id,
        &req.key,
        req.metric.index(),
        &value,
    )
    .await?
    {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, project_id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DemandKeywordInput {
    pub value: String,
}

/// «+ Добавить слово»: a confirmed company phrase (confirms a draft with the same normalized text).
#[utoipa::path(post, path = "/api/projects/{id}/company-demand/keywords", tag = "analytics", params(("id" = Uuid, Path)),
    request_body = DemandKeywordInput,
    responses((status = 200, body = CompanyDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_company_demand_keyword(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(req): Json<DemandKeywordInput>,
) -> ApiResult<Json<CompanyDemand>> {
    require_project(&state, &user, project_id).await?;
    let value = keyword::validate_phrase(&req.value).map_err(|e| text_error("value", e))?;
    let key = normalize(&value);
    if key.is_empty() {
        return Err(ApiError::validation("value", "Введите ключевое слово"));
    }
    let (lines, _, all) = company_lines(&state, &user, project_id).await?;
    if lines.iter().any(|l| l.key == key) {
        return Err(ApiError::validation("value", "Это слово уже есть в списке"));
    }
    match all.iter().find(|k| normalize(&k.value) == key) {
        Some(draft) => {
            guru_db::keywords::confirm(&state.pool, user.id, project_id, draft.id).await?;
        }
        None => {
            let new = NewKeyword {
                value,
                source: Source::Manual.key(),
                status: "confirmed",
                strategy_fingerprint: None,
                strategy_source_field: None,
                strategy_source_fields: None,
            };
            if guru_db::keywords::create(&state.pool, user.id, project_id, None, new)
                .await?
                .is_none()
            {
                return Err(ApiError::NotFound);
            }
        }
    }
    Ok(Json(build(&state, &user, project_id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DemandRemoveInput {
    /// A row's `key`.
    pub key: String,
}

/// «×»: delete every company phrase with this normalized text. Its metrics stay for a later return.
#[utoipa::path(post, path = "/api/projects/{id}/company-demand/keywords/remove", tag = "analytics",
    params(("id" = Uuid, Path)), request_body = DemandRemoveInput,
    responses((status = 200, body = CompanyDemand), (status = 404, body = ErrorBody)))]
pub async fn remove_company_demand_keyword(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(req): Json<DemandRemoveInput>,
) -> ApiResult<Json<CompanyDemand>> {
    require_project(&state, &user, project_id).await?;
    let (_, _, all) = company_lines(&state, &user, project_id).await?;
    let ids: Vec<Uuid> = all
        .iter()
        .filter(|k| normalize(&k.value) == req.key)
        .map(|k| k.id)
        .collect();
    if ids.is_empty() {
        return Err(ApiError::NotFound);
    }
    guru_db::keywords::delete_company(&state.pool, user.id, project_id, &ids).await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DemandImportInput {
    pub file_name: String,
    /// The file's rows of cells, as read (blank rows may be dropped).
    pub rows: Vec<Vec<String>>,
}

/// Most rows a metrics file may have.
pub(crate) const MAX_IMPORT_ROWS: usize = 20_000;

/// «Импорт … с метриками»: update the metrics of current confirmed phrases from a Wordstat / Директ file.
#[utoipa::path(post, path = "/api/projects/{id}/company-demand/import", tag = "analytics", params(("id" = Uuid, Path)),
    request_body = DemandImportInput,
    responses((status = 200, body = CompanyDemand), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn import_company_demand(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(req): Json<DemandImportInput>,
) -> ApiResult<Json<CompanyDemand>> {
    require_project(&state, &user, project_id).await?;
    if req.rows.len() > MAX_IMPORT_ROWS {
        return Err(ApiError::validation(
            "rows",
            format!("Не больше {MAX_IMPORT_ROWS} строк."),
        ));
    }
    // Postgres text cannot hold NUL; a file may carry it (e.g. a misread spreadsheet).
    let rows: Vec<Vec<String>> = req
        .rows
        .iter()
        .map(|row| row.iter().map(|cell| cell.replace('\0', "")).collect())
        .collect();
    let parsed = domain::parse_file(&rows);
    if parsed.rows.is_empty() && parsed.skipped.is_empty() {
        return Err(ApiError::validation(
            "rows",
            "В файле не найдено ни одной непустой строки.",
        ));
    }
    let (lines, _, _) = company_lines(&state, &user, project_id).await?;
    let mut unmatched: Vec<UnmatchedRow> = parsed
        .skipped
        .iter()
        .map(|s| UnmatchedRow {
            phrase: s.phrase.clone(),
            row: i32::try_from(s.row).unwrap_or(i32::MAX),
            reason: s.reason.key().to_owned(),
        })
        .collect();
    let mut applied = Vec::new();
    for r in parsed.rows {
        if lines.iter().any(|l| l.key == r.key) {
            applied.push(ImportedRow {
                key: r.key,
                values: r
                    .values
                    .map(|v| v.map(|v| v.chars().take(domain::MAX_VALUE).collect())),
            });
        } else {
            unmatched.push(UnmatchedRow {
                phrase: r.phrase,
                row: i32::try_from(r.row).unwrap_or(i32::MAX),
                reason: SkipReason::NotInList.key().to_owned(),
            });
        }
    }
    let file_name: String = req
        .file_name
        .replace('\0', "")
        .trim()
        .chars()
        .take(255)
        .collect();
    if !guru_db::demand::import(
        &state.pool,
        user.id,
        project_id,
        &file_name,
        &applied,
        &unmatched,
    )
    .await?
    {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, project_id).await?))
}
