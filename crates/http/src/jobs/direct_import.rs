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

use std::collections::BTreeMap;
use std::time::Duration;

use chrono::Utc;
use guru_db::oauth_accounts::Account;
use guru_domain::direct_gallery::{REPORT_FIELDS as GALLERY_FIELDS, parse_report as parse_gallery};
use guru_domain::direct_goal_report::{ATTRIBUTION, DirectGoalResult};
use guru_domain::evaluation_api::{
    DirectApiReport, DirectApiSource, DirectImportWindow, attribute_registered, direct_reports,
    direct_tsv,
};
use guru_domain::evaluation_import::{MetaScope, ReportType};
use guru_domain::evaluation_ledger::{self as ledger, Entry, Mode};
use guru_domain::evaluation_tools::Tool;
use guru_domain::yandex::{self as domain, Source};
use guru_integrations::yandex::direct::{ReportOutcome, ReportRequest};
use guru_jobs::{BoxFuture, Handler, Job, JobError, Outcome};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiError;
use crate::extract::CurrentUser;
use crate::routes::evaluation_import::{CommitOptions, commit_report, ledger_of, name_of};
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

async fn run(state: &AppState, job: &Job) -> Result<Outcome, JobError> {
    let (Some(project), Some(user_id)) = (job.project_id, job.requested_by) else {
        return Err(JobError::fatal("authorization_required"));
    };
    let payload: DirectImportPayload = serde_json::from_value(job.payload.0.clone())
        .map_err(|_| JobError::fatal("invalid_payload"))?;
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
    let window = payload.window;
    let (from, to) = (window.from, window.to);
    if to < from {
        return Ok(Outcome::Done(json!({ "note": "awaiting_period" })));
    }
    let cache_complete = window.requested_to == Some(to);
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
        super::direct_goal_report::selections(state, &user, project, &acc, &data.campaigns)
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
        && receipt.0["gallery_basis"] == 1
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
    let mut ready = Vec::new();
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
        let current = grant(state, user_id, project).await?;
        if current.id != acc.id
            || current.resource_id != acc.resource_id
            || current.resource_client_login != client_login
            || current.resource_target != acc.resource_target
        {
            return Err(JobError::fatal("binding_mismatch"));
        }
        if let Some(text) = progress
            .get(&request.name)
            .filter(|text| direct_tsv(text, kind).is_ok())
        {
            ready.push((kind, text.clone()));
            continue;
        }
        let outcome = with_token(state, &current, |t| {
            let (y, r) = (y.clone(), request.clone());
            async move { y.direct_report(&t, &r).await }
        })
        .await
        .map_err(job_error)?;
        match outcome {
            ReportOutcome::Ready(text) => {
                direct_tsv(&text, kind).map_err(|error| JobError::retry(error.code()))?;
                progress.insert(request.name, text.clone());
                let saved = guru_jobs::checkpoint(
                    &state.pool,
                    job,
                    &json!({
                        "grant_id": acc.id,
                        "ready_reports": progress
                    }),
                )
                .await
                .map_err(db)?;
                if !saved {
                    return Err(JobError::fatal("stale_job"));
                }
                ready.push((kind, text));
            }
            ReportOutcome::Pending { retry_after } => pending = pending.max(retry_after),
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

    let rows = |k: DirectApiReport| -> Result<_, JobError> {
        let text = ready
            .iter()
            .find(|(kind, _)| *kind == k)
            .map(|(_, t)| t.as_str())
            .unwrap_or_default();
        direct_tsv(text, k).map_err(|e| JobError::retry(e.code()))
    };
    let (perf, queries) = (
        rows(DirectApiReport::Perf)?,
        rows(DirectApiReport::Queries)?,
    );
    let expected_goals = selections
        .into_iter()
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
        project,
        user_id,
        &expected_goals,
        (from, to),
        job.id,
    )
    .await?;
    if goal_reports.pending > 0 && Utc::now() - job.created_at <= PENDING_LIMIT {
        return Ok(Outcome::Again {
            after: Duration::from_secs(goal_reports.pending),
            note: Some("report_pending".into()),
        });
    }
    let complete_goals = !goal_reports.unavailable
        && expected_goals.keys().all(|key| {
            goal_reports
                .results
                .get(key)
                .is_some_and(|result| result.conversions.is_some())
        });
    let mut gallery_campaigns: Vec<_> = perf
        .iter()
        .filter(|row| row.network == "SEARCH" && acc.resource_campaigns.contains(&row.campaign_id))
        .map(|row| row.campaign_id.clone())
        .collect();
    gallery_campaigns.sort_unstable();
    gallery_campaigns.dedup();
    let mut gallery_pending = 0;
    let mut gallery_complete = true;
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
            campaigns: gallery_campaigns,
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
        let outcome = with_token(state, &current, |token| {
            let request = &request;
            async move { y.direct_report(&token, request).await }
        })
        .await;
        match outcome {
            Ok(ReportOutcome::Ready(text)) => match parse_gallery(&text) {
                Some(rows) => rows,
                None => {
                    gallery_complete = false;
                    Vec::new()
                }
            },
            Ok(ReportOutcome::Pending { retry_after }) => {
                gallery_pending = retry_after;
                gallery_complete = false;
                Vec::new()
            }
            Err(_) => {
                gallery_complete = false;
                Vec::new()
            }
        }
    };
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
    if gallery_pending > 0 && Utc::now() - job.created_at <= PENDING_LIMIT {
        return Ok(Outcome::Again {
            after: Duration::from_secs(gallery_pending),
            note: Some("report_pending".into()),
        });
    }
    let mut result = json!({ "from": from, "to": to, "imports": imports, "gallery_basis": 1, "campaign_basis": campaign_basis });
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
    if !imports_empty(&result) && (!complete_goals || !gallery_complete) {
        result["note"] = json!("partial_auxiliary");
    }
    if imports_empty(&result) {
        if result["note"].is_null() {
            result["note"] = Value::from("no_statistics");
        }
    } else if cache_complete
        && complete_goals
        && gallery_complete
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

fn imports_empty(result: &Value) -> bool {
    result["imports"].as_array().is_none_or(Vec::is_empty)
}
