//! Passport «Яндекс Директ» · «Обновить» (docs/integrations/yandex.md «Direct report import»): enqueues the job
//! that reads Direct statistics for the confirmed passport period or the last 30 completed Moscow days and commits them into
//! Gate 4 like a file upload (`source = 'api'`), and reports its progress and «Последнее обновление». The request
//! never waits for Direct: the report polling is the job ([`crate::jobs::direct_import`]).

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_domain::evaluation_api::DirectImportWindow;
use guru_domain::passport_metrics;
use guru_domain::yandex::{self as domain, Source};
use guru_integrations::yandex::YandexError;
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::jobs::direct_auxiliary::AuxiliaryReport;
use crate::jobs::direct_import::{DirectImportPayload, KIND, RETRYABLE, dedupe_key};
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::company_site;
use crate::routes::yandex::yerr;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/yandex/direct/import",
        get(get_direct_import).post(start_direct_import),
    )
}

/// One report of a finished import.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = DirectImportItem)]
pub struct DirectImportItem {
    /// `search_perf`, `rsya_perf` or `search_queries`.
    pub slice: String,
    /// The Gate 4 import written (a refused report is written as «Ошибка импорта»).
    pub import_id: Option<Uuid>,
    /// `imported`, `updated`, `unchanged`; null for a refused report.
    pub outcome: Option<String>,
    pub failed: bool,
}

/// The newest import job of the project.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = DirectImportJob)]
pub struct DirectImportJob {
    pub id: Uuid,
    /// `queued`, `running`, `done` or `failed`.
    pub status: String,
    /// Why a queued job waits: `report_pending` («Директ формирует отчёт, повтор запланирован.»).
    pub note: Option<String>,
    /// The last failure code (`passportSources.actions.<code>`); for a queued job a retry is planned.
    pub error: Option<String>,
    /// When a queued job runs next.
    pub run_at: DateTime<Utc>,
    /// Failed after the automatic retries («автоматические повторы исчерпаны»).
    pub exhausted: bool,
    pub requested_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub window: Option<DirectImportWindow>,
    /// Done: the reports imported; empty with `no_statistics` when Direct had no rows.
    pub imports: Vec<DirectImportItem>,
    /// Both core TSV reports were received and validated; imports are committed once auxiliary polling ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub main_reports_ready: Option<bool>,
    /// Independent goal and product gallery results, also available while the job is queued.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auxiliary: Option<Vec<AuxiliaryReport>>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = DirectImportStatus)]
pub struct DirectImportStatus {
    /// Null when no import was ever started.
    pub job: Option<DirectImportJob>,
    /// «Последнее обновление»: the newest API import of the project; null = «Не выполнялось».
    pub updated_at: Option<DateTime<Utc>>,
    /// «данные по <дата>»: the last day of that import.
    pub data_through: Option<NaiveDate>,
}

fn item(v: &Value) -> DirectImportItem {
    DirectImportItem {
        slice: v["slice"].as_str().unwrap_or_default().to_owned(),
        import_id: v["import_id"].as_str().and_then(|s| s.parse().ok()),
        outcome: v["outcome"]["kind"].as_str().map(str::to_owned),
        failed: !v["failure"].is_null(),
    }
}

async fn status(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
) -> ApiResult<DirectImportStatus> {
    let job = guru_db::jobs::latest(&state.pool, user.id, project, KIND)
        .await?
        .map(|j| {
            let result = j.result.as_ref().map(|r| r.0.clone()).unwrap_or_default();
            // The import card describes its company window, including while another scope polls.
            let core = if j.status == "done" {
                &result
            } else {
                result["completed_windows"]
                    .as_array()
                    .and_then(|windows| windows.first())
                    .unwrap_or(&result)
            };
            DirectImportJob {
                exhausted: j.status == "failed"
                    && j.last_error
                        .as_deref()
                        .is_some_and(|e| RETRYABLE.contains(&e)),
                imports: core["imports"]
                    .as_array()
                    .map(|a| a.iter().map(item).collect())
                    .unwrap_or_default(),
                main_reports_ready: core["main_reports_ready"].as_bool(),
                auxiliary: serde_json::from_value(core["auxiliary"].clone()).ok(),
                note: j
                    .note
                    .or_else(|| result["note"].as_str().map(str::to_owned)),
                id: j.id,
                status: j.status,
                error: j.last_error,
                run_at: j.run_at,
                requested_at: j.created_at,
                finished_at: j.finished_at,
                window: serde_json::from_value(j.payload.0).ok(),
            }
        });
    let last = guru_db::evaluation::last_api_import(&state.pool, user.id, project).await?;
    Ok(DirectImportStatus {
        job,
        updated_at: last.as_ref().map(|l| l.0),
        data_through: last
            .and_then(|l| l.1)
            .and_then(|d| d.parse::<NaiveDate>().ok()),
    })
}

fn refused(code: &'static str) -> ApiError {
    ApiError::Yandex {
        status: StatusCode::CONFLICT,
        code,
        retry_after: None,
    }
}

/// The Direct import of the passport card: the newest job and «Последнее обновление».
#[utoipa::path(get, path = "/api/projects/{id}/yandex/direct/import", tag = "starting-point",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = DirectImportStatus), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_direct_import(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<DirectImportStatus>> {
    require_project(&state, &user, id).await?;
    Ok(Json(status(&state, &user, id).await?))
}

/// «Обновить» of a connected Direct card: enqueues an import for the passport period or the last 30 completed Moscow days (one unfinished
/// import per project: a second click returns the running one). Needs the grant and the advertiser bound to the
/// project site.
#[utoipa::path(post, path = "/api/projects/{id}/yandex/direct/import", tag = "starting-point",
    params(("id" = Uuid, Path)),
    responses((status = 202, body = DirectImportStatus), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 503, body = ErrorBody)))]
pub async fn start_direct_import(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<(StatusCode, Json<DirectImportStatus>)> {
    require_project(&state, &user, id).await?;
    if !state
        .integrations
        .yandex
        .config()
        .configured(Source::Direct)
        || state.integrations.token_cipher.is_none()
    {
        return Err(yerr(YandexError::NotConfigured));
    }
    let acc = guru_db::oauth_accounts::get(&state.pool, user.id, id, Source::Direct.key())
        .await?
        .ok_or_else(|| refused("authorization_required"))?;
    if acc.status == "reauthorize" {
        return Err(refused("authorization_revoked"));
    }
    let target = domain::target(&company_site(&state.pool, &user, id).await?);
    if target.is_none() || acc.resource_id.is_none() || acc.resource_target != target {
        return Err(refused("binding_required"));
    }
    let periods = guru_db::passport_periods::list(&state.pool, user.id, id).await?;
    let settings = periods
        .iter()
        .find(|r| r.scope == "company")
        .map(crate::routes::passport_metrics::settings)
        .unwrap_or_default();
    let now = Utc::now();
    let today = passport_metrics::control_day(now);
    let period = passport_metrics::plan(&settings, today);
    let window = DirectImportWindow::new(now, &period);
    let windows =
        crate::routes::passport_metrics::direct_scope_windows(&state, &user, id, now, window)
            .await?;
    let mut job = guru_jobs::NewJob::new(
        KIND,
        serde_json::to_value(DirectImportPayload {
            window,
            windows,
            account_id: acc.resource_id,
        })
        .map_err(|e| ApiError::Internal(e.to_string()))?,
    );
    job.project_id = Some(id);
    job.requested_by = Some(user.id);
    job.dedupe_key = Some(dedupe_key(id));
    guru_jobs::enqueue(&state.pool, &job).await?;
    Ok((StatusCode::ACCEPTED, Json(status(&state, &user, id).await?)))
}
