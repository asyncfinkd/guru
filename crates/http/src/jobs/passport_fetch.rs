//! The jobs «passport fetch» (docs/integrations/yandex.md «Passport fetch», docs/domain/01-gates-0-2.md «Project
//! passport · Показатели проекта» → «Facts and dynamics»; legacy `passport-fetch` with `assessmentOnly`).
//!
//! For the company scope with confirmed periods whose evaluation has started, the source's totals are read for the
//! whole baseline, the available evaluation days and the comparable pair (the last N baseline days, the first N
//! evaluation days, N = the days the source has complete), and stored in `passport_metric_facts`:
//!
//! - Metrika (`passport_fetch_metrika`): visits and users of the sessions that started on the site
//!   (`stat/v1/data`, last-significant attribution, full accuracy) of the bound counter, in the counter's zone. The
//!   evaluation is complete through `data_lag`; a sampled slice is not stored.
//! - Direct (`passport_fetch_direct`): impressions, clicks, cost and CTR of the proven project campaigns
//!   (`CAMPAIGN_PERFORMANCE_REPORT`, without VAT) of the bound advertiser (`Client-Login` for a managed one), Moscow
//!   days. A report Direct is still building queues the job again; a recent period with a missing campaign is
//!   `direct_statistics_settling`.
//! - Webmaster (`passport_fetch_webmaster`): organic shows, clicks, CTR and average position of all search queries
//!   (`search-queries/all/history`, all devices) of the bound host, Moscow days. The evaluation side is read as far
//!   as the data runs unbroken from its start (Webmaster lags a few days); a slice covers the days the answer has
//!   (not complete when shorter than asked); a host without statistics stores nothing.
//!
//! Every token read goes through `routes::yandex::with_token`. Tokens, counter and campaign ids are never logged.

use std::collections::BTreeMap;
use std::time::Duration;

use chrono::{DateTime, NaiveDate, Utc};
use guru_db::oauth_accounts::Account;
use guru_domain::metrika_company;
use guru_domain::passport_assessment::{
    self as assessment, FetchPlan, Role, direct_campaign_totals, direct_mature, direct_oldest,
    direct_report_name, metrika_metrics, metrika_through, webmaster_days, webmaster_prefix,
    webmaster_totals,
};
use guru_domain::passport_metrics::{
    self as passport, Metric, PeriodLength, Range, Settings, Timing,
};
use guru_domain::yandex::{self as domain, Source};
use guru_integrations::yandex::direct::{ReportOutcome, ReportRequest};
use guru_integrations::yandex::metrika::{MetrikaStat, MetrikaStatQuery};
use guru_jobs::{BoxFuture, Handler, Job, JobError, Outcome};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::AppState;
use crate::extract::CurrentUser;
use crate::jobs::direct_import::{PENDING_LIMIT, db, job_error};
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::{company_site, metrika_fields};
use crate::routes::yandex::with_token;

pub const METRIKA: &str = "passport_fetch_metrika";
pub const DIRECT: &str = "passport_fetch_direct";
pub const WEBMASTER: &str = "passport_fetch_webmaster";
/// The scope the fetch fills (category and product pages are not fetched yet).
pub const SCOPE: &str = "company";

/// The job kind of a source; `None` for a source the passport does not fetch.
pub fn kind(source: Source) -> Option<&'static str> {
    match source {
        Source::Metrika => Some(METRIKA),
        Source::Direct => Some(DIRECT),
        Source::Webmaster => Some(WEBMASTER),
        _ => None,
    }
}

/// One unfinished fetch per project and source.
pub fn dedupe_key(kind: &str, project: Uuid) -> String {
    format!("{kind}:{project}")
}

/// The periods the job was asked for: a later change of the periods asks again.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PassportFetchPayload {
    /// `change/before.start/before.end/after.start/after.end` of the company periods.
    pub basis: String,
}

/// The signature of confirmed periods.
pub fn basis(t: &Timing) -> String {
    match (&t.before, &t.after) {
        (Some(b), Some(a)) if t.planned => {
            format!("{}/{}/{}/{}", b.start, b.end, a.start, a.end)
        }
        _ => String::new(),
    }
}

/// The basis a source is fetched for: the periods, and for Metrika the confirmed goal (a new goal fetches again).
pub fn source_basis(source: Source, t: &Timing, goal: Option<&str>) -> String {
    match (source, goal) {
        (Source::Metrika, Some(g)) => format!("{}/goal:{g}", basis(t)),
        _ => basis(t),
    }
}

/// Queues the fetch of a source (a repeat returns the unfinished one).
pub async fn enqueue(
    pool: &sqlx::PgPool,
    user: Uuid,
    project: Uuid,
    kind: &str,
    basis: &str,
) -> Result<(), sqlx::Error> {
    let mut job = guru_jobs::NewJob::new(
        kind,
        serde_json::to_value(PassportFetchPayload {
            basis: basis.to_owned(),
        })
        .unwrap_or_default(),
    );
    job.project_id = Some(project);
    job.requested_by = Some(user);
    job.dedupe_key = Some(dedupe_key(kind, project));
    guru_jobs::enqueue(pool, &job).await.map(|_| ())
}

pub struct PassportFetch {
    pub state: AppState,
    pub source: Source,
}

impl Handler for PassportFetch {
    fn kind(&self) -> &'static str {
        kind(self.source).unwrap_or(METRIKA)
    }

    fn run<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, Result<Outcome, JobError>> {
        Box::pin(run(&self.state, self.source, job))
    }
}

async fn grant(
    state: &AppState,
    user: Uuid,
    project: Uuid,
    source: Source,
) -> Result<Account, JobError> {
    guru_db::oauth_accounts::get(&state.pool, user, project, source.key())
        .await
        .map_err(db)?
        .ok_or_else(|| JobError::fatal("authorization_required"))
}

/// The company periods as stored now.
async fn company_timing(
    state: &AppState,
    user: Uuid,
    project: Uuid,
    today: NaiveDate,
) -> Result<Timing, JobError> {
    let settings = guru_db::passport_periods::list(&state.pool, user, project)
        .await
        .map_err(db)?
        .into_iter()
        .find(|r| r.scope == SCOPE)
        .map(|r| Settings {
            change: r.change,
            duration: PeriodLength::parse(&r.duration).unwrap_or(PeriodLength::D28),
            custom: r.custom,
            from: r.from_date,
            after: r.after_date,
        })
        .unwrap_or_default();
    Ok(passport::plan(&settings, today))
}

fn parse(r: &Range) -> Result<(NaiveDate, NaiveDate), JobError> {
    match (passport::date(&r.start), passport::date(&r.end)) {
        (Some(s), Some(e)) => Ok((s, e)),
        _ => Err(JobError::fatal("invalid_period")),
    }
}

async fn save(
    state: &AppState,
    project: Uuid,
    (source, role): (Source, Role),
    (resource, goal): (&str, &str),
    (period, complete): (&Range, bool),
    currency: &str,
    metrics: &[(Metric, f64)],
) -> Result<(), JobError> {
    let (start, end) = parse(period)?;
    let named: Vec<(String, f64)> = metrics
        .iter()
        .map(|(m, v)| {
            (
                serde_json::to_value(m)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_default(),
                *v,
            )
        })
        .collect();
    guru_db::passport_facts::save(
        &state.pool,
        project,
        &guru_db::passport_facts::NewSlice {
            scope: SCOPE,
            source: source.key(),
            role: role.key(),
            resource_id: resource,
            page_url: None,
            goal_id: goal,
            period_start: start,
            period_end: end,
            complete,
            currency,
            metrics: &named,
        },
    )
    .await
    .map_err(db)
}

async fn run(state: &AppState, source: Source, job: &Job) -> Result<Outcome, JobError> {
    let (Some(project), Some(user_id)) = (job.project_id, job.requested_by) else {
        return Err(JobError::fatal("authorization_required"));
    };
    let user = CurrentUser {
        id: user_id,
        email: String::new(),
        name: String::new(),
        role: String::new(),
    };
    require_project(state, &user, project)
        .await
        .map_err(job_error)?;
    let acc = grant(state, user_id, project, source).await?;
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
    let target = target.unwrap_or_default();
    match source {
        Source::Metrika => metrika(state, project, &user, &acc, &bound, &target).await,
        Source::Direct => direct(state, job, project, user_id, &acc, &bound).await,
        Source::Webmaster => webmaster(state, project, user_id, &acc, &bound, &target).await,
        _ => Err(JobError::fatal("invalid_source")),
    }
}

fn idle(note: &str) -> Outcome {
    Outcome::Done(json!({ "note": note }))
}

async fn metrika(
    state: &AppState,
    project: Uuid,
    current: &CurrentUser,
    acc: &Account,
    counter: &str,
    target: &str,
) -> Result<Outcome, JobError> {
    let y = &state.integrations.yandex;
    let host = assessment::site_host(target).ok_or_else(|| JobError::fatal("binding_required"))?;
    let zone_name = with_token(state, acc, |t| {
        let (y, c, s) = (y.clone(), counter.to_owned(), target.to_owned());
        async move { y.metrika_zone(&t, &c, &s).await }
    })
    .await
    .map_err(job_error)?;
    let zone = assessment::zone(&zone_name).ok_or_else(|| JobError::retry("api_schema"))?;
    let now = Utc::now();
    let today = now.with_timezone(&zone).date_naive();
    let user = current.id;
    let timing = company_timing(state, user, project, today).await?;
    let Some(plan) = assessment::fetch_plan(&timing, today) else {
        return Ok(idle(if timing.planned {
            "awaiting_start"
        } else {
            "not_configured"
        }));
    };
    // The confirmed main goal of Gate 2, if Metrika still lists it as active (legacy `metrika` goals check).
    let fields = metrika_fields(&state.pool, current, project)
        .await
        .map_err(job_error)?;
    let mut active_goals = None;
    let goal = match metrika_company::confirmed_goal(&fields, Some(counter)) {
        Some(wanted) => {
            let goals = with_token(state, acc, |t| {
                let (y, c) = (y.clone(), counter.to_owned());
                async move { y.metrika_goals(&t, &c).await }
            })
            .await
            .map_err(job_error)?;
            let ids: std::collections::BTreeSet<_> = goals.into_iter().map(|g| g.id).collect();
            let chosen = ids.contains(wanted).then(|| wanted.to_owned());
            active_goals = Some(ids);
            chosen
        }
        None => None,
    };
    let goal_key = goal.clone().unwrap_or_default();
    let stat = |period: Range| {
        let (y, counter, host, goal) = (y.clone(), counter.to_owned(), host.clone(), goal.clone());
        async move {
            let acc = grant(state, user, project, Source::Metrika).await?;
            with_token(state, &acc, |t| {
                let (y, counter, host, period, goal) = (
                    y.clone(),
                    counter.clone(),
                    host.clone(),
                    period.clone(),
                    goal.clone(),
                );
                async move {
                    y.metrika_site_stat(
                        &t,
                        &MetrikaStatQuery {
                            counter: &counter,
                            host: &host,
                            date1: &period.start,
                            date2: &period.end,
                            goal: goal.as_deref(),
                        },
                    )
                    .await
                }
            })
            .await
            .map_err(job_error)
        }
    };
    let through = |s: &MetrikaStat| s.data_lag.and_then(|lag| metrika_through(lag, now, zone));
    // A slice is kept only when it is unsampled and the counter's data is complete through its end.
    let acceptable = |s: &MetrikaStat, period: &Range| -> bool {
        !s.sampled
            && parse(period)
                .ok()
                .zip(through(s))
                .is_some_and(|((_, end), t)| t >= end)
    };
    let metrics = |s: &MetrikaStat| metrika_metrics(s.visits, s.users, s.goal);
    let mut saved = Vec::new();
    let baseline = stat(plan.baseline.clone()).await?;
    if acceptable(&baseline, &plan.baseline) {
        save(
            state,
            project,
            (Source::Metrika, Role::Baseline),
            (counter, &goal_key),
            (&plan.baseline, true),
            "",
            &metrics(&baseline),
        )
        .await?;
        saved.push("baseline");
    }
    let current_stats = stat(plan.current.clone()).await?;
    let (current_start, _) = parse(&plan.current)?;
    let cutoff = through(&current_stats).filter(|c| *c >= current_start);
    let mut through_text = Value::Null;
    if let Some((before, after)) = cutoff.and_then(|c| plan.pair(c)) {
        through_text = Value::from(after.end.clone());
        let left = if before == plan.baseline {
            baseline
        } else {
            stat(before.clone()).await?
        };
        if acceptable(&left, &before) {
            save(
                state,
                project,
                (Source::Metrika, Role::Before),
                (counter, &goal_key),
                (&before, true),
                "",
                &metrics(&left),
            )
            .await?;
            saved.push("before");
        }
        let right = if after == plan.current {
            current_stats
        } else {
            stat(after.clone()).await?
        };
        if acceptable(&right, &after) {
            save(
                state,
                project,
                (Source::Metrika, Role::After),
                (counter, &goal_key),
                (&after, true),
                "",
                &metrics(&right),
            )
            .await?;
            saved.push("after");
        }
    }
    let (_, end) = parse(&plan.current)?;
    super::metrika_landing::import(
        state,
        current,
        project,
        acc,
        MetrikaStatQuery {
            counter,
            host: &host,
            date1: &plan.current.start,
            date2: &plan.current.end,
            goal: None,
        },
        &plan.current,
        end,
        now,
        zone,
        &fields,
        active_goals.as_ref(),
    )
    .await?;
    // Diagnostics: roles only (no counter, no figures).
    tracing::info!(saved = saved.len(), "passport metrika fetch");
    Ok(Outcome::Done(
        json!({ "saved": saved, "through": through_text, "goal": goal.is_some() }),
    ))
}

async fn direct(
    state: &AppState,
    job: &Job,
    project: Uuid,
    user: Uuid,
    acc: &Account,
    bound: &str,
) -> Result<Outcome, JobError> {
    let campaigns = acc.resource_campaigns.clone();
    if campaigns.is_empty() {
        return Err(JobError::fatal("direct_project_campaigns_not_found"));
    }
    let y = &state.integrations.yandex;
    let me = with_token(state, acc, |t| {
        let y = y.clone();
        async move { y.direct_principal(&t).await }
    })
    .await
    .map_err(job_error)?;
    let client_login = acc.resource_client_login.clone();
    if client_login.is_none() && me.client_id != bound {
        return Err(JobError::fatal("binding_mismatch"));
    }
    if client_login.is_none() && me.role == "AGENCY" {
        return Err(JobError::fatal("confirm_direct_binding"));
    }
    let now: DateTime<Utc> = Utc::now();
    let today = passport::control_day(now);
    let timing = company_timing(state, user, project, today).await?;
    let Some(plan) = assessment::fetch_plan(&timing, today) else {
        return Ok(idle(if timing.planned {
            "awaiting_start"
        } else {
            "not_configured"
        }));
    };
    let (_, current_end) = parse(&plan.current)?;
    let Some((before, after)) = FetchPlan::pair(&plan, current_end) else {
        return Ok(idle("not_configured"));
    };
    let mut wanted = vec![(Role::Baseline, plan.baseline.clone())];
    if before != plan.baseline {
        wanted.push((Role::Before, before));
    }
    wanted.push((Role::After, after));
    let mut fields = vec!["CampaignId", "Impressions", "Clicks", "Cost"];
    if client_login.is_some() {
        fields.push("ClientLogin");
    }
    let mut sorted = campaigns.clone();
    sorted.sort();
    let mut notes: BTreeMap<&'static str, String> = BTreeMap::new();
    let mut ready = Vec::new();
    let mut pending = 0u64;
    for (role, period) in &wanted {
        let (start, end) = parse(period)?;
        if start < direct_oldest(today) {
            notes.insert(role.key(), "partial_statistics".into());
            continue;
        }
        let mut parts = vec![
            bound,
            client_login.as_deref().unwrap_or(""),
            period.start.as_str(),
            period.end.as_str(),
        ];
        parts.extend(sorted.iter().map(String::as_str));
        let request = ReportRequest {
            name: direct_report_name(&parts),
            report_type: "CAMPAIGN_PERFORMANCE_REPORT".into(),
            fields: fields.iter().map(|f| (*f).to_owned()).collect(),
            date_from: period.start.clone(),
            date_to: period.end.clone(),
            client_login: client_login.clone(),
            campaigns: sorted.clone(),
        };
        let acc = grant(state, user, project, Source::Direct).await?;
        let outcome = with_token(state, &acc, |t| {
            let (y, r) = (y.clone(), request.clone());
            async move { y.direct_report(&t, &r).await }
        })
        .await
        .map_err(job_error)?;
        match outcome {
            ReportOutcome::Ready(tsv) => ready.push((*role, period.clone(), end, tsv)),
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
    let mut saved = Vec::new();
    for (role, period, end, tsv) in ready {
        match direct_campaign_totals(
            &tsv,
            &campaigns,
            client_login.as_deref(),
            direct_mature(end, today),
        ) {
            Ok(metrics) => {
                save(
                    state,
                    project,
                    (Source::Direct, role),
                    (bound, ""),
                    (&period, true),
                    &me.currency,
                    &metrics,
                )
                .await?;
                saved.push(role.key());
            }
            Err(code) => {
                notes.insert(role.key(), code.to_owned());
            }
        }
    }
    // Diagnostics: roles and codes only (no logins, ids or figures).
    tracing::info!(
        saved = saved.len(),
        notes = notes.len(),
        "passport direct fetch"
    );
    let note = notes
        .get("after")
        .or_else(|| notes.values().next())
        .cloned();
    Ok(Outcome::Done(
        json!({ "saved": saved, "notes": notes, "note": note }),
    ))
}

/// The Webmaster fetch (legacy `webmasterRead` with `assessmentOnly`): the available evaluation days first (their
/// unbroken run from the start sets the pair), then the whole baseline, then the pair's baseline side when it is not
/// the whole baseline.
async fn webmaster(
    state: &AppState,
    project: Uuid,
    user: Uuid,
    acc: &Account,
    host: &str,
    site: &str,
) -> Result<Outcome, JobError> {
    let today = passport::control_day(Utc::now());
    let site_result = webmaster_site(state, project, user, acc, host, today).await;
    let pages_result =
        super::webmaster_landing::import(state, user, project, acc, host, site, today).await;
    let mut result = site_result?;
    match pages_result {
        Ok((count, diagnostics, issue)) => {
            result["page_imports"] = json!(count);
            result["page_import_diagnostics"] = json!(diagnostics);
            if let Some(issue) = issue {
                result["page_import_issue"] = json!(issue);
            }
        }
        Err(JobError::Retry { code, .. } | JobError::Fatal { code }) => {
            result["page_import_issue"] = json!(code);
        }
    }
    Ok(Outcome::Done(result))
}

async fn webmaster_site(
    state: &AppState,
    project: Uuid,
    user: Uuid,
    acc: &Account,
    host: &str,
    today: NaiveDate,
) -> Result<Value, JobError> {
    let y = &state.integrations.yandex;
    let timing = company_timing(state, user, project, today).await?;
    let Some(plan) = assessment::fetch_plan(&timing, today) else {
        return Ok(json!({ "note": if timing.planned {
            "awaiting_start"
        } else {
            "not_configured"
        } }));
    };
    let uid = acc.account_id.clone();
    // The days of a period; `None` when the host has no statistics.
    let read = |period: Range| {
        let (y, uid, host) = (y.clone(), uid.clone(), host.to_owned());
        async move {
            let acc = grant(state, user, project, Source::Webmaster).await?;
            let raw = with_token(state, &acc, |t| {
                let (y, uid, host, period) = (y.clone(), uid.clone(), host.clone(), period.clone());
                async move {
                    match y
                        .webmaster_query_history(&t, &uid, &host, &period.start, &period.end)
                        .await
                    {
                        Err(guru_integrations::yandex::YandexError::NoStatistics) => Ok(None),
                        other => other.map(Some),
                    }
                }
            })
            .await
            .map_err(job_error)?;
            raw.map(|v| webmaster_days(&v, &period).map_err(JobError::retry))
                .transpose()
        }
    };
    let store = |role: Role, totals: assessment::WebmasterTotals| async move {
        save(
            state,
            project,
            (Source::Webmaster, role),
            (host, ""),
            (&totals.period, totals.complete),
            "",
            &totals.metrics,
        )
        .await
        .map(|()| role.key())
    };
    let mut saved = Vec::new();
    let current = read(plan.current.clone()).await?.unwrap_or_default();
    let through = webmaster_prefix(&current, &plan.current);
    let baseline = read(plan.baseline.clone()).await?.unwrap_or_default();
    if let Some(t) = webmaster_totals(&baseline, &plan.baseline) {
        saved.push(store(Role::Baseline, t).await?);
    }
    let mut through_text = Value::Null;
    if let Some((before, after)) = through.and_then(|c| plan.pair(c)) {
        through_text = Value::from(after.end.clone());
        let left = if before == plan.baseline {
            baseline
        } else {
            read(before.clone()).await?.unwrap_or_default()
        };
        if let Some(t) = webmaster_totals(&left, &before) {
            saved.push(store(Role::Before, t).await?);
        }
        if let Some(t) = webmaster_totals(&current, &after) {
            saved.push(store(Role::After, t).await?);
        }
    }
    // Diagnostics: roles only (no host, no figures).
    tracing::info!(saved = saved.len(), "passport webmaster fetch");
    Ok(json!({ "saved": saved, "through": through_text }))
}
