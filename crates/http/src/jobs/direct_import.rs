//! The job «direct report import» (docs/integrations/yandex.md «Direct report import», docs/domain/02-gates-3-5.md
//! «Import pipeline» → «API import»).
//!
//! 1. The grant of the project (`oauth_accounts`, source `direct`) must still be bound to the project site; the
//!    report source must match the bound advertiser, including for representatives and agency sub-clients.
//! 2. Both reports of the window are requested (`direct_report`): 200 gives the TSV; 201/202 means Direct is still
//!    building it, so the job is queued again after `retryIn` ([`Outcome::Again`], note `report_pending`) — the job
//!    is the poller, no request waits. After [`PENDING_LIMIT`] of waiting it fails with `report_pending`.
//! 3. The TSVs are validated and become the reports of a Direct export
//!    (`guru_domain::evaluation_api::direct_reports`), each committed through the same Gate 4 path as a file
//!    upload ([`commit_report`], `source = 'api'`, «Повторный период» = update with history; same rows =
//!    «Импорт выполнен, изменений нет»).
//!
//! Every token read goes through `routes::yandex::with_token` (refresh before expiry, one retry on 401, a refused
//! refresh marks the grant «Авторизовать заново»). Tokens are never logged.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use super::direct_auxiliary::{
    self as auxiliary, AuxiliaryKind, AuxiliaryReport, AuxiliaryState, Read,
};
use chrono::Utc;
use guru_db::oauth_accounts::Account;
use guru_domain::direct_gallery::{
    DirectGalleryFact, DirectGalleryMetrics, REPORT_FIELDS as GALLERY_FIELDS,
    parse_report_detailed as parse_gallery,
};
use guru_domain::direct_goal_report::{ATTRIBUTION, DirectGoalResult};
use guru_domain::evaluation_api::{
    DirectApiError, DirectApiReport, DirectApiSource, DirectImportWindow, DirectRow,
    attribute_registered, direct_reports, direct_tsv,
};
use guru_domain::evaluation_import::{MetaScope, Record, Report, ReportType};
use guru_domain::evaluation_ledger::{self as ledger, Entry, Mode};
use guru_domain::evaluation_tools::Tool;
use guru_domain::yandex::{self as domain, Source};
use guru_integrations::yandex::direct::{ReportOutcome, ReportRequest};
use guru_jobs::{BoxFuture, Handler, Job, JobError, Outcome};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiError;
use crate::extract::CurrentUser;
use crate::routes::evaluation_import::{
    CommitOptions, commit_report, ledger_of, name_of, stored_meta,
};
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::company_site;
use crate::routes::yandex::with_token;

pub const KIND: &str = "direct_report_import";
/// How long the job keeps asking for a report Direct is building.
pub const PENDING_LIMIT: chrono::Duration = chrono::Duration::hours(2);
/// Failures a retry may cure (legacy `GURU_PASSPORT_RETRYABLE`); the rest fail at once.
pub const RETRYABLE: [&str; 6] = [
    "network_unavailable",
    "api_unavailable",
    "rate_limit",
    "report_pending",
    "api_schema",
    "database",
];

/// One unfinished import per project.
pub fn dedupe_key(project: Uuid) -> String {
    format!("{KIND}:{project}")
}

/// The window is fixed when the import is requested, so retries read the same days.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectImportPayload {
    #[serde(flatten)]
    pub window: DirectImportWindow,
    #[serde(default)]
    pub windows: Vec<DirectImportWindow>,
    #[serde(default)]
    pub account_id: Option<String>,
}

pub struct DirectImport {
    pub state: AppState,
}

impl Handler for DirectImport {
    fn kind(&self) -> &'static str {
        KIND
    }

    fn run<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, Result<Outcome, JobError>> {
        Box::pin(run(&self.state, job))
    }
}

/// A route error as a job failure: provider outages, limits and schema surprises are retried, denials are final.
pub(crate) fn job_error(e: ApiError) -> JobError {
    match e {
        ApiError::Yandex {
            code, retry_after, ..
        } if RETRYABLE.contains(&code) => JobError::Retry {
            code: code.into(),
            after: retry_after.map(Duration::from_secs),
        },
        ApiError::Yandex { code, .. } => JobError::fatal(code),
        ApiError::Database(_) => JobError::retry("database"),
        // A file upload committed while the job planned this slice: plan again from the new ledger.
        ApiError::Busy(crate::routes::evaluation_import::STALE_IMPORT) => {
            JobError::retry("stale_ledger")
        }
        ApiError::NotFound => JobError::fatal("not_found"),
        _ => JobError::fatal("internal"),
    }
}

pub(crate) fn db(_: sqlx::Error) -> JobError {
    JobError::retry("database")
}

/// The grant as stored now (a refresh by an earlier read re-seals the tokens).
async fn grant(state: &AppState, user: Uuid, project: Uuid) -> Result<Account, JobError> {
    guru_db::oauth_accounts::get(&state.pool, user, project, Source::Direct.key())
        .await
        .map_err(db)?
        .ok_or_else(|| JobError::fatal("authorization_required"))
}

/// Keep the provider's 1 MiB per-response budget. Oversized reports are retrieved in
/// ordered pages; a complete report has at most 60,000 rows and 24 MiB of checkpoint data.
const PAGE_ROWS: usize = 4_000;
const MIN_PAGE_ROWS: usize = 125;
const MAX_REPORT_ROWS: usize = 60_000;
const MAX_CHECKPOINT_BYTES: usize = 24 * 1024 * 1024;

enum ReportRead {
    Ready(Vec<DirectRow>),
    Pending(u64),
}

pub(super) async fn save_progress(
    state: &AppState,
    job: &Job,
    acc: &Account,
    progress: &BTreeMap<String, String>,
) -> Result<(), JobError> {
    if progress.values().map(String::len).sum::<usize>() > MAX_CHECKPOINT_BYTES {
        return Err(JobError::fatal("response_too_large"));
    }
    let saved = guru_jobs::checkpoint(
        &state.pool,
        job,
        &checkpoint_value(job, json!({"grant_id": acc.id, "ready_reports": progress})),
    )
    .await
    .map_err(db)?;
    if !saved {
        return Err(JobError::fatal("stale_job"));
    }
    Ok(())
}

fn too_large(error: &ApiError) -> bool {
    matches!(
        error,
        ApiError::Yandex {
            code: "response_too_large",
            ..
        }
    )
}

async fn current_grant(state: &AppState, job: &Job, acc: &Account) -> Result<Account, JobError> {
    let user = job
        .requested_by
        .ok_or_else(|| JobError::fatal("authorization_required"))?;
    let current = grant(state, user, acc.project_id).await?;
    if current.id != acc.id
        || current.resource_id != acc.resource_id
        || current.resource_client_login != acc.resource_client_login
        || current.resource_target != acc.resource_target
    {
        return Err(JobError::fatal("binding_mismatch"));
    }
    Ok(current)
}

async fn read_main_report(
    state: &AppState,
    job: &Job,
    acc: &Account,
    request: &ReportRequest,
    kind: DirectApiReport,
    progress: &mut BTreeMap<String, String>,
) -> Result<ReportRead, JobError> {
    let y = &state.integrations.yandex;
    let mode_key = format!("{}:paged", request.name);
    if !progress.contains_key(&mode_key) {
        let current = current_grant(state, job, acc).await?;
        if let Some(text) = progress.get(&request.name)
            && let Ok(rows) = direct_tsv(text, kind)
        {
            return Ok(ReportRead::Ready(rows));
        }
        let outcome = with_token(state, &current, |token| async move {
            y.direct_report(&token, request).await
        })
        .await;
        match outcome {
            Ok(ReportOutcome::Ready(text)) => match direct_tsv(&text, kind) {
                Ok(rows) => {
                    progress.insert(request.name.clone(), text);
                    save_progress(state, job, acc, progress).await?;
                    return Ok(ReportRead::Ready(rows));
                }
                Err(DirectApiError::TooManyRows) => {}
                Err(error) => return Err(JobError::retry(error.code())),
            },
            Ok(ReportOutcome::Pending { retry_after }) => {
                return Ok(ReportRead::Pending(retry_after));
            }
            Err(ref error) if too_large(error) => {}
            Err(error) => return Err(job_error(error)),
        }
        progress.remove(&request.name);
        progress.insert(mode_key.clone(), PAGE_ROWS.to_string());
        save_progress(state, job, acc, progress).await?;
    }
    let mut limit = progress[&mode_key]
        .parse::<usize>()
        .map_err(|_| JobError::fatal("api_schema"))?;
    if !(MIN_PAGE_ROWS..=PAGE_ROWS).contains(&limit) {
        return Err(JobError::fatal("api_schema"));
    }
    let mut rows = Vec::new();
    loop {
        let offset = rows.len();
        let mut page = request.clone();
        page.name = format!("{}_{}_{}", request.name, offset, limit);
        let text = if let Some(text) = progress.get(&page.name) {
            text.clone()
        } else {
            let current = current_grant(state, job, acc).await?;
            let outcome = with_token(state, &current, |token| {
                let page = &page;
                async move {
                    y.direct_report_page(&token, page, kind, offset, limit)
                        .await
                }
            })
            .await;
            match outcome {
                Ok(ReportOutcome::Ready(text)) => text,
                Ok(ReportOutcome::Pending { retry_after }) => {
                    return Ok(ReportRead::Pending(retry_after));
                }
                Err(ref error) if too_large(error) && limit > MIN_PAGE_ROWS => {
                    // Restart with smaller pages; offsets must refer to the same ordered report.
                    let prefix = format!("{}_", request.name);
                    progress.retain(|name, _| !name.starts_with(&prefix));
                    limit /= 2;
                    progress.insert(mode_key.clone(), limit.to_string());
                    save_progress(state, job, acc, progress).await?;
                    rows.clear();
                    continue;
                }
                Err(error) => return Err(job_error(error)),
            }
        };
        let page_rows = direct_tsv(&text, kind).map_err(|error| JobError::retry(error.code()))?;
        if page_rows.len() > limit {
            return Err(JobError::fatal("api_schema"));
        }
        if offset + page_rows.len() > MAX_REPORT_ROWS {
            return Err(JobError::fatal("response_too_large"));
        }
        let complete = page_rows.len() < limit;
        rows.extend(page_rows);
        if let std::collections::btree_map::Entry::Vacant(entry) = progress.entry(page.name) {
            entry.insert(text);
            save_progress(state, job, acc, progress).await?;
        }
        if complete {
            return Ok(ReportRead::Ready(rows));
        }
    }
}

fn checkpoint_value(job: &Job, mut value: Value) -> Value {
    if let Some(result) = job.result.as_ref() {
        for field in ["completed_windows", "window_started_at"] {
            if let Some(saved) = result.0.get(field) {
                value[field] = saved.clone();
            }
        }
    }
    value
}

async fn run(state: &AppState, job: &Job) -> Result<Outcome, JobError> {
    let payload: DirectImportPayload = serde_json::from_value(job.payload.0.clone())
        .map_err(|_| JobError::fatal("invalid_payload"))?;
    if payload.windows.is_empty() {
        return run_window(state, job, &payload, payload.window).await;
    }
    let mut completed: Vec<Value> = job
        .result
        .as_ref()
        .and_then(|r| serde_json::from_value(r.0["completed_windows"].clone()).ok())
        .unwrap_or_default();
    let mut windows = std::iter::once(payload.window).chain(payload.windows.iter().copied());
    if let Some(window) = windows.nth(completed.len()) {
        // Each window receives a full job lease and its own provider polling deadline. A
        // completed window is checkpointed before an immediate, attempt-resetting requeue.
        let mut current = job.clone();
        if let Some(started) = job
            .result
            .as_ref()
            .and_then(|r| serde_json::from_value(r.0["window_started_at"].clone()).ok())
        {
            current.created_at = started;
        }
        match run_window(state, &current, &payload, window).await? {
            Outcome::Again { after, note } => return Ok(Outcome::Again { after, note }),
            Outcome::Done(result) => {
                completed.push(result);
                let progress =
                    json!({"completed_windows": completed, "window_started_at": Utc::now()});
                if !guru_jobs::checkpoint(&state.pool, job, &progress)
                    .await
                    .map_err(db)?
                {
                    return Err(JobError::fatal("stale_job"));
                }
                if completed.len() <= payload.windows.len() {
                    return Ok(Outcome::Again {
                        after: Duration::ZERO,
                        note: None,
                    });
                }
            }
        }
    }
    let mut result = completed.first().cloned().unwrap_or_default();
    if completed.iter().skip(1).any(|r| {
        matches!(
            r["note"].as_str(),
            Some("partial_auxiliary" | "no_statistics")
        ) || r["imports"]
            .as_array()
            .is_some_and(|items| items.iter().any(|i| !i["failure"].is_null()))
    }) {
        result["note"] = json!("partial_auxiliary");
    }
    if result["note"] == "reused"
        && completed
            .iter()
            .skip(1)
            .any(|r| r["note"] != "reused" && !imports_empty(r))
    {
        result["note"] = Value::Null;
    }
    result["completed_windows"] = json!(completed);
    Ok(Outcome::Done(result))
}

async fn run_window(
    state: &AppState,
    job: &Job,
    payload: &DirectImportPayload,
    window: DirectImportWindow,
) -> Result<Outcome, JobError> {
    let (Some(project), Some(user_id)) = (job.project_id, job.requested_by) else {
        return Err(JobError::fatal("authorization_required"));
    };
    // The job acts for the member who asked; access is checked again at run time.
    let user = CurrentUser {
        id: user_id,
        email: String::new(),
        name: String::new(),
        role: String::new(),
    };
    require_project(state, &user, project)
        .await
        .map_err(job_error)?;
    let acc = grant(state, user_id, project).await?;
    let target = domain::target(
        &company_site(&state.pool, &user, project)
            .await
            .map_err(job_error)?,
    );
    let bound = acc
        .resource_id
        .clone()
        .filter(|_| target.is_some() && acc.resource_target == target)
        .ok_or_else(|| JobError::fatal("binding_required"))?;
    if acc.status == "reauthorize" {
        return Err(JobError::fatal("authorization_revoked"));
    }
    if payload.account_id.as_ref().is_some_and(|id| id != &bound) {
        return Err(JobError::fatal("binding_mismatch"));
    }
    let (from, to) = (window.from, window.to);
    if to < from {
        return Ok(Outcome::Done(json!({ "note": "awaiting_period" })));
    }
    let primary = window.from == payload.window.from && to == payload.window.to;
    let cache_complete = window.requested_to == Some(to)
        && (primary
            || guru_domain::passport_assessment::direct_mature(
                to,
                guru_domain::passport_metrics::control_day(Utc::now()),
            ));
    let mut campaigns = acc.resource_campaigns.clone();
    campaigns.sort_unstable();
    campaigns.dedup();
    let campaign_basis = ledger::digest(&campaigns);
    let expected_login = acc
        .resource_client_login
        .as_deref()
        .or(acc.resource_owner.as_deref())
        .unwrap_or(&acc.login);
    let selections = if acc.resource_campaigns.is_empty() {
        super::direct_goal_report::Selections::new()
    } else {
        let data = guru_db::evaluation::load(&state.pool, user_id, project)
            .await
            .map_err(db)?;
        super::direct_goal_report::selections_for_window(
            state,
            &user,
            project,
            &acc,
            &data.campaigns,
            (from, to),
        )
        .await
        .map_err(job_error)?
    };
    let goal_basis = super::direct_goal_report::basis(&selections);
    if cache_complete
        && let Some(mut receipt) = guru_db::evaluation::direct_import_receipt(
            &state.pool,
            project,
            &bound,
            (from, to),
            expected_login,
        )
        .await
        .map_err(db)?
        && receipt.0["goal_basis"].as_str() == goal_basis.as_deref()
        && receipt.0["gallery_basis"] == 2
        && receipt.0["campaign_basis"].as_str() == Some(campaign_basis.as_str())
    {
        if receipt.0["note"].is_null() {
            receipt.0["note"] = json!("reused");
        }
        return Ok(Outcome::Done(receipt.0));
    }

    let y = &state.integrations.yandex;
    let me = with_token(state, &acc, |t| {
        let y = y.clone();
        async move { y.direct_principal(&t).await }
    })
    .await
    .map_err(job_error)?;
    let client_login = acc.resource_client_login.clone();
    let advertiser = if let Some(login) = client_login.as_deref() {
        with_token(state, &acc, |t| {
            let y = y.clone();
            let me = &me;
            async move {
                if me.role == "AGENCY" {
                    y.direct_agency_client(&t, login)
                        .await?
                        .ok_or(guru_integrations::yandex::YandexError::AdvertiserNotDelegated)
                } else {
                    y.direct_managed_client(&t, &me.client_id, login).await
                }
            }
        })
        .await
        .map_err(job_error)?
    } else {
        if me.role == "AGENCY" {
            return Err(JobError::fatal("confirm_direct_binding"));
        }
        me.clone()
    };
    if advertiser.client_id != bound || advertiser.login != expected_login {
        return Err(JobError::fatal("binding_mismatch"));
    }

    // A report downloaded while another report is pending must not be requested
    // again. The checkpoint belongs to this job and this exact OAuth grant.
    let mut progress: BTreeMap<String, String> = job
        .result
        .as_ref()
        .filter(|result| result.0["grant_id"] == json!(acc.id))
        .and_then(|result| serde_json::from_value(result.0["ready_reports"].clone()).ok())
        .unwrap_or_default();
    let mut perf = Vec::new();
    let mut queries = Vec::new();
    let mut pending = 0u64;
    for kind in DirectApiReport::ALL {
        let request = ReportRequest {
            name: format!("{}_{}", kind.name(&bound, from, to), job.id.simple()),
            report_type: kind.report_type().into(),
            fields: kind.fields().iter().map(|f| (*f).to_owned()).collect(),
            date_from: from.to_string(),
            date_to: to.to_string(),
            client_login: client_login.clone(),
            campaigns: Vec::new(),
        };
        match read_main_report(state, job, &acc, &request, kind, &mut progress).await? {
            ReportRead::Ready(rows) => match kind {
                DirectApiReport::Perf => perf = rows,
                DirectApiReport::Queries => queries = rows,
            },
            ReportRead::Pending(delay) => pending = pending.max(delay),
        }
    }
    if pending > 0 {
        if Utc::now() - job.created_at > PENDING_LIMIT {
            return Err(JobError::fatal("report_pending"));
        }
        return Ok(Outcome::Again {
            after: Duration::from_secs(pending),
            note: Some("report_pending".into()),
        });
    }

    // The usual import validation records a missing currency as a failed core import. Optional
    // report retries cannot make that advertiser metadata valid.
    let can_import = !advertiser.currency.trim().is_empty();
    let expected_goals = selections
        .into_iter()
        .filter(|_| can_import)
        .filter(|((campaign, tool), _)| {
            let network = if *tool == guru_domain::evaluation_tools::Tool::YandexSearch {
                "SEARCH"
            } else {
                "AD_NETWORK"
            };
            perf.iter()
                .any(|row| row.campaign_id == *campaign && row.network == network)
        })
        .collect();
    let mut goal_reports = super::direct_goal_report::read(
        state,
        &acc,
        &expected_goals,
        (from, to),
        job,
        &mut progress,
    )
    .await?;
    let mut diagnostics = std::mem::take(&mut goal_reports.diagnostics);
    let placements: BTreeSet<_> = perf
        .iter()
        .filter(|row| can_import && acc.resource_campaigns.contains(&row.campaign_id))
        .filter_map(|row| {
            Some((
                row.campaign_id.clone(),
                match row.network.as_str() {
                    "SEARCH" => Tool::YandexSearch,
                    "AD_NETWORK" => Tool::YandexRsya,
                    _ => return None,
                },
            ))
        })
        .collect();
    for (campaign, placement) in &placements {
        if !expected_goals.contains_key(&(campaign.clone(), *placement)) {
            diagnostics.push(AuxiliaryReport {
                kind: AuxiliaryKind::Goal,
                campaign_id: campaign.clone(),
                placement: *placement,
                goal_id: None,
                from,
                to,
                status: AuxiliaryState::NotApplicable,
                reason: Some("goal_scope_unconfirmed".into()),
                http_status: None,
                retained: false,
            });
        }
        if *placement == Tool::YandexRsya {
            diagnostics.push(AuxiliaryReport {
                kind: AuxiliaryKind::Gallery,
                campaign_id: campaign.clone(),
                placement: *placement,
                goal_id: None,
                from,
                to,
                status: AuxiliaryState::NotApplicable,
                reason: Some("search_only".into()),
                http_status: None,
                retained: false,
            });
        }
    }
    let mut gallery_campaigns: Vec<_> = perf
        .iter()
        .filter(|row| {
            can_import
                && row.network == "SEARCH"
                && acc.resource_campaigns.contains(&row.campaign_id)
        })
        .map(|row| row.campaign_id.clone())
        .collect();
    gallery_campaigns.sort_unstable();
    gallery_campaigns.dedup();
    let mut gallery_pending = 0;
    let gallery = if gallery_campaigns.is_empty() {
        Vec::new()
    } else {
        let request = ReportRequest {
            name: format!(
                "guru_gallery_{}",
                ledger::digest(&(&bound, from, to, &gallery_campaigns, job.id))
            ),
            report_type: "CAMPAIGN_PERFORMANCE_REPORT".into(),
            fields: GALLERY_FIELDS
                .iter()
                .map(|field| (*field).to_owned())
                .collect(),
            date_from: from.to_string(),
            date_to: to.to_string(),
            client_login: client_login.clone(),
            campaigns: gallery_campaigns.clone(),
        };
        let current = grant(state, user_id, project).await?;
        if current.id != acc.id
            || current.resource_id != acc.resource_id
            || current.resource_target != acc.resource_target
            || current.resource_client_login != client_login
            || current.resource_campaigns != acc.resource_campaigns
        {
            return Err(JobError::fatal("binding_mismatch"));
        }
        let outcome = auxiliary::read(state, job, &current, &request, None, &mut progress).await?;
        gallery_pending = outcome.delay();
        let parsed = match &outcome {
            Read::Ready(text) => parse_gallery(text).filter(|report| {
                report
                    .totals
                    .keys()
                    .chain(report.issues.keys())
                    .all(|campaign| gallery_campaigns.contains(campaign))
            }),
            _ => None,
        };
        let mut gallery = Vec::new();
        for campaign in &gallery_campaigns {
            let (mut status, mut reason, http_status) = outcome.status();
            if matches!(outcome, Read::Ready(_)) {
                let (fact, problem) = match &parsed {
                    None => (None, Some("invalid_gallery_report")),
                    Some(parsed) => gallery_fact(parsed, campaign, &perf),
                };
                if let Some(fact) = fact {
                    gallery.push(fact);
                }
                if let Some(problem) = problem {
                    status = AuxiliaryState::Incomplete;
                    reason = Some(problem.to_owned());
                }
            }
            diagnostics.push(AuxiliaryReport {
                kind: AuxiliaryKind::Gallery,
                campaign_id: campaign.clone(),
                placement: Tool::YandexSearch,
                goal_id: None,
                from,
                to,
                status,
                reason,
                http_status,
                retained: false,
            });
        }
        gallery
    };
    let auxiliary_pending = gallery_pending.max(goal_reports.pending);
    if auxiliary_pending > 0 {
        let saved = guru_jobs::checkpoint(&state.pool, job, &checkpoint_value(job, json!({"grant_id": acc.id, "ready_reports": progress, "main_reports_ready": true, "auxiliary": diagnostics}))).await.map_err(db)?;
        if !saved {
            return Err(JobError::fatal("stale_job"));
        }
        return Ok(Outcome::Again {
            after: Duration::from_secs(auxiliary_pending),
            note: Some("report_pending".into()),
        });
    }
    let complete_auxiliary = diagnostics.iter().all(AuxiliaryReport::complete);
    let source = DirectApiSource {
        login: advertiser.login,
        currency: advertiser.currency,
        from,
        to,
    };
    let reports =
        direct_reports(&perf, &queries, &source).map_err(|e| JobError::retry(e.code()))?;
    // Diagnostics: counts only (no logins, ids or tokens).
    tracing::info!(
        perf = perf.len(),
        queries = queries.len(),
        reports = reports.len(),
        "direct report import"
    );
    let mut imports = Vec::new();
    let mut active_ids = Vec::new();
    for (slice, mut report) in reports {
        // Each commit sees the registry the previous one extended.
        let data = guru_db::evaluation::load(&state.pool, user_id, project)
            .await
            .map_err(db)?;
        let ledger = ledger_of(&data);
        attribute_registered(&mut report, &ledger);
        report.evidence.direct_requested_end = window.partial_end();
        if let Some(end) = window.partial_end() {
            report.file_name = format!("{} · Предварительно до {end}", report.file_name);
        }
        let Some(tool) = report.meta.tool else {
            return Err(JobError::retry("api_schema"));
        };
        if report.report_type == ReportType::Perf {
            if tool == Tool::YandexSearch {
                let campaigns = report.entity_ids();
                report.evidence.direct_gallery = gallery
                    .iter()
                    .filter(|row| {
                        campaigns.contains(&row.campaign_id)
                            && acc.resource_campaigns.contains(&row.campaign_id)
                    })
                    .cloned()
                    .collect();
            }
            report.evidence.direct_goals = expected_goals
                .iter()
                .filter(|((_, placement), _)| *placement == tool)
                .map(|(key, selection)| {
                    goal_reports
                        .results
                        .remove(key)
                        .unwrap_or_else(|| DirectGoalResult {
                            selection: selection.clone(),
                            attribution: ATTRIBUTION.into(),
                            conversions: None,
                        })
                })
                .collect();
        }
        if report.report_type == ReportType::Perf {
            retain_confirmed_auxiliary(&mut report, &data, &ledger, tool, &mut diagnostics);
        }
        let entry = Entry {
            tool,
            scope: MetaScope::Company,
            product_id: String::new(),
        };
        let options = CommitOptions {
            source: "api",
            entry: Some(&entry),
            entry_product: None,
            entry_tool: Some(name_of(&tool)),
            search_kind: None,
            mode: Mode::Update,
            revision_confirmed: false,
            placement_confirmed: false,
        };
        let previous = ledger::duplicates(&report, &ledger, false)
            .into_iter()
            .map(|d| d.id.clone())
            .collect::<Vec<_>>();
        let result = commit_report(state, user_id, project, ledger, &report, None, &options)
            .await
            .map_err(job_error)?;
        let active = match result.outcome.as_ref() {
            Some(ledger::Outcome::Unchanged) => previous.first().and_then(|id| id.parse().ok()),
            Some(ledger::Outcome::Imported | ledger::Outcome::Updated { .. }) => result.import_id,
            _ => None,
        };
        active_ids.extend(active);
        imports.push(json!({
            "slice": slice,
            "import_id": result.import_id,
            "outcome": result.outcome,
            "failure": result.failure,
        }));
    }
    let mut result = json!({ "from": from, "to": to, "imports": imports, "gallery_basis": 2, "campaign_basis": campaign_basis, "main_reports_ready": true, "auxiliary": diagnostics });
    if let Some(basis) = goal_basis {
        result["goal_basis"] = json!(basis);
    }
    if client_login.is_some()
        && guru_db::evaluation::has_direct_account_overlap(
            &state.pool,
            project,
            &me.login,
            &source.login,
        )
        .await
        .map_err(db)?
    {
        result["note"] = json!("legacy_account_overlap");
    }
    if !imports_empty(&result) && !complete_auxiliary {
        result["note"] = json!("partial_auxiliary");
    }
    if imports_empty(&result) {
        if result["note"].is_null() {
            result["note"] = Value::from("no_statistics");
        }
    } else if cache_complete
        && complete_auxiliary
        && result["imports"]
            .as_array()
            .is_some_and(|items| items.len() == active_ids.len())
    {
        guru_db::evaluation::save_direct_import_receipt(
            &state.pool,
            project,
            &bound,
            (from, to),
            &active_ids,
            &result,
        )
        .await
        .map_err(db)?;
    }
    Ok(Outcome::Done(result))
}

/// Keep known auxiliary values if the underlying core rows and the exact selected goal are unchanged.
/// The latest request still reports incomplete coverage, even when Gate 4 can display the previous fact.
fn retain_confirmed_auxiliary(
    report: &mut Report,
    data: &guru_db::evaluation::EvaluationData,
    ledger: &ledger::Ledger,
    tool: Tool,
    diagnostics: &mut [AuxiliaryReport],
) {
    let mut incoming = report
        .records
        .iter()
        .map(|row| serde_json::to_string(row).unwrap_or_default())
        .collect::<Vec<_>>();
    incoming.sort_unstable();
    for previous in ledger::duplicates(report, ledger, false) {
        let Ok(id) = previous.id.parse::<Uuid>() else {
            continue;
        };
        let Some(import) = data
            .imports
            .iter()
            .find(|row| row.id == id && row.source == "api")
        else {
            continue;
        };
        let mut stored = data
            .records
            .iter()
            .filter(|row| row.import_id == id)
            .filter_map(|row| serde_json::from_value::<Record>(row.record.0.clone()).ok())
            .map(|row| serde_json::to_string(&row).unwrap_or_default())
            .collect::<Vec<_>>();
        stored.sort_unstable();
        if stored != incoming {
            continue;
        }
        let (_, evidence) = stored_meta(&import.meta.0);
        for goal in report
            .evidence
            .direct_goals
            .iter_mut()
            .filter(|goal| goal.conversions.is_none())
        {
            if let Some(previous) = evidence.direct_goals.iter().find(|previous| {
                previous.selection == goal.selection
                    && previous.attribution == goal.attribution
                    && previous.conversions.is_some()
            }) {
                goal.conversions = previous.conversions;
                if let Some(status) = diagnostics.iter_mut().find(|status| {
                    matches!(status.kind, AuxiliaryKind::Goal)
                        && status.campaign_id == goal.selection.campaign
                        && status.placement == tool
                }) {
                    status.retained = true;
                }
            }
        }
        if tool == Tool::YandexSearch {
            for previous in evidence.direct_gallery {
                if report
                    .evidence
                    .direct_gallery
                    .iter()
                    .any(|row| row.campaign_id == previous.campaign_id)
                {
                    continue;
                }
                if let Some(status) = diagnostics.iter_mut().find(|status| {
                    matches!(status.kind, AuxiliaryKind::Gallery)
                        && status.campaign_id == previous.campaign_id
                        && status.placement == tool
                        && status.status != AuxiliaryState::Received
                }) {
                    status.retained = true;
                    report.evidence.direct_gallery.push(previous);
                }
            }
            report
                .evidence
                .direct_gallery
                .sort_by(|left, right| left.campaign_id.cmp(&right.campaign_id));
        }
    }
}

/// A missing gallery slot means zero only when all known slots reconcile with the main campaign total.
fn gallery_fact(
    parsed: &guru_domain::direct_gallery::GalleryReport,
    campaign: &str,
    perf: &[DirectRow],
) -> (Option<DirectGalleryFact>, Option<&'static str>) {
    if let Some(problem) = parsed.issues.get(campaign) {
        return (None, Some(problem));
    }
    let Some(total) = parsed.totals.get(campaign) else {
        return (None, Some("missing_gallery_row"));
    };
    let expected = perf
        .iter()
        .filter(|row| row.campaign_id == campaign && row.network == "SEARCH")
        .try_fold(
            DirectGalleryMetrics {
                impressions: 0,
                clicks: 0,
                spend: Decimal::ZERO,
            },
            |mut total, row| {
                total.impressions = total
                    .impressions
                    .checked_add(row.impressions.parse().ok()?)?;
                total.clicks = total.clicks.checked_add(row.clicks.parse().ok()?)?;
                total.spend = total.spend.checked_add(row.cost.parse().ok()?)?;
                Some(total)
            },
        );
    if expected.as_ref() != Some(total) {
        return (None, Some("gallery_totals_mismatch"));
    }
    (
        parsed
            .rows
            .iter()
            .find(|row| row.campaign_id == campaign)
            .cloned(),
        None,
    )
}

fn imports_empty(result: &Value) -> bool {
    result["imports"].as_array().is_none_or(Vec::is_empty)
}
