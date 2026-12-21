//! Metrika facts for the independently configured Passport page periods.
use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use guru_db::oauth_accounts::Account;
use guru_domain::metrika_landing::MetrikaLandingFact;
use guru_domain::passport_assessment::{self as assessment, Role, metrika_through};
use guru_domain::passport_metrics::{self as domain, Metric, Range, Settings};
use guru_domain::platform::Platform;
use guru_domain::yandex::{ConnectionState, Source};
use guru_integrations::yandex::metrika::{MetrikaStatQuery, PageMetricRead};
use guru_jobs::{BoxFuture, Handler, Job, JobError, Outcome};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use super::direct_import::{db, job_error};
use super::metrika_landing::{self, Page};
use crate::AppState;
use crate::error::ApiResult;
use crate::extract::CurrentUser;
use crate::routes::passport_metrics::settings;
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::{company_site, metrika_fields};
use crate::routes::yandex::{reload_view, with_token};

pub const KIND: &str = "passport_fetch_metrika_page";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payload {
    pub scope: String,
    pub basis: String,
}

pub fn basis(
    scope: &str,
    url: &str,
    counter: &str,
    goal: Option<&str>,
    timing: &domain::Timing,
) -> String {
    guru_domain::evaluation_ledger::digest(&(
        scope,
        url,
        counter,
        goal,
        super::passport_fetch::basis(timing),
    ))
}

pub async fn enqueue(
    pool: &sqlx::PgPool,
    user: Uuid,
    project: Uuid,
    scope: &str,
    basis: &str,
) -> Result<(), sqlx::Error> {
    let mut job = guru_jobs::NewJob::new(
        KIND,
        json!(Payload {
            scope: scope.to_owned(),
            basis: basis.to_owned()
        }),
    );
    job.project_id = Some(project);
    job.requested_by = Some(user);
    job.dedupe_key = Some(format!("{KIND}:{project}:{scope}"));
    guru_jobs::enqueue(pool, &job).await.map(|_| ())
}

pub struct PageFetch {
    pub state: AppState,
}
impl Handler for PageFetch {
    fn kind(&self) -> &'static str {
        KIND
    }
    fn run<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, Result<Outcome, JobError>> {
        Box::pin(run(&self.state, job))
    }
}

async fn page(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    scope: &str,
    counter: &str,
) -> ApiResult<Option<Page>> {
    let site = company_site(&state.pool, user, project).await?;
    let platform = guru_db::marketing::get(&state.pool, user.id, project)
        .await?
        .and_then(|row| serde_json::from_value::<Platform>(row.platform).ok())
        .unwrap_or_default();
    let (categories, products) = tokio::try_join!(
        guru_db::catalog::list_categories(&state.pool, user.id, project),
        guru_db::catalog::list_products(&state.pool, user.id, project),
    )?;
    let canonical = |raw: &String| domain::landing_url(raw, &site);
    let product = scope
        .strip_prefix("product:")
        .and_then(|id| id.parse::<Uuid>().ok());
    let category = scope
        .strip_prefix("category:")
        .and_then(|id| id.parse::<Uuid>().ok());
    let (name, raw) = if let Some(id) = product {
        let Some(row) = products.iter().find(|row| row.id == id) else {
            return Ok(None);
        };
        (row.name.clone(), platform.products.get(&id))
    } else if let Some(id) = category {
        let Some(row) = categories.iter().find(|row| row.id == id) else {
            return Ok(None);
        };
        (row.name.clone(), platform.categories.get(&id))
    } else {
        return Ok(None);
    };
    let Some(url) = raw.and_then(canonical) else {
        return Ok(None);
    };
    let matches = products
        .iter()
        .filter_map(|row| platform.products.get(&row.id))
        .chain(
            categories
                .iter()
                .filter_map(|row| platform.categories.get(&row.id)),
        )
        .filter_map(canonical)
        .filter(|candidate| candidate == &url)
        .count();
    if matches != 1 {
        return Ok(None);
    }
    let goal = if let Some(product_id) = product {
        crate::routes::product_traffic::respond(state, user, project, product_id)
            .await?
            .0
            .confirmed_conversion_goal(counter, &url)
    } else {
        let fields = metrika_fields(&state.pool, user, project).await?;
        guru_domain::metrika_company::confirmed_goal(&fields, Some(counter)).map(str::to_owned)
    };
    Ok(Some(Page {
        key: scope.to_owned(),
        name,
        url,
        product,
        goal,
    }))
}

struct Context<'a> {
    state: &'a AppState,
    user: &'a CurrentUser,
    project: Uuid,
    account: &'a Account,
    page: &'a Page,
    active_goal: Option<&'a str>,
    counter: &'a str,
    host: &'a str,
    now: DateTime<Utc>,
    zone: chrono_tz::Tz,
}

impl Context<'_> {
    async fn grant(&self) -> Result<Account, JobError> {
        guru_db::oauth_accounts::get(
            &self.state.pool,
            self.user.id,
            self.project,
            Source::Metrika.key(),
        )
        .await
        .map_err(db)?
        .filter(|current| {
            current.id == self.account.id
                && current.resource_id == self.account.resource_id
                && current.resource_target == self.account.resource_target
                && current.access.as_deref() == Some("available")
        })
        .ok_or_else(|| JobError::fatal("binding_mismatch"))
    }

    async fn read(&self, range: &Range) -> Result<PageRead, JobError> {
        let query = MetrikaStatQuery {
            counter: self.counter,
            host: self.host,
            date1: &range.start,
            date2: &range.end,
            goal: self.active_goal,
        };
        let y = &self.state.integrations.yandex;
        let mut read = PageRead::default();
        for hits in [false, true] {
            let account = self.grant().await?;
            let result = with_token(self.state, &account, |token| async move {
                y.metrika_page_metrics(&token, &query, &self.page.url, hits)
                    .await
            })
            .await;
            match result {
                Ok(result) => read.parts.push(result),
                Err(error) => read.issue = Some(job_error(error)),
            }
        }
        if read.parts.is_empty() {
            return Err(read
                .issue
                .unwrap_or_else(|| JobError::retry("api_unavailable")));
        }
        Ok(read)
    }

    async fn save(&self, role: Role, range: &Range, read: &PageRead) -> Result<bool, JobError> {
        let start = domain::date(&range.start).ok_or_else(|| JobError::fatal("invalid_period"))?;
        let end = domain::date(&range.end).ok_or_else(|| JobError::fatal("invalid_period"))?;
        let metrics: HashMap<_, _> = read
            .parts
            .iter()
            .filter(|part| self.through(part).is_some_and(|through| through >= end))
            .flat_map(|part| part.metrics.iter().copied())
            .collect();
        if metrics.is_empty() {
            return Ok(false);
        }
        self.grant().await?;
        let named = metrics
            .iter()
            .filter_map(|(metric, value)| {
                Some((
                    serde_json::to_value(metric).ok()?.as_str()?.to_owned(),
                    *value,
                ))
            })
            .collect::<Vec<_>>();
        guru_db::passport_facts::save(
            &self.state.pool,
            self.project,
            &guru_db::passport_facts::NewSlice {
                scope: &self.page.key,
                source: Source::Metrika.key(),
                role: role.key(),
                resource_id: self.counter,
                page_url: Some(&self.page.url),
                goal_id: self.page.goal.as_deref().unwrap_or_default(),
                period_start: start,
                period_end: end,
                complete: true,
                currency: "",
                metrics: &named,
            },
        )
        .await
        .map_err(db)?;
        if let (Some(visits), Some(visitors)) = (
            metrics.get(&Metric::Traffic),
            metrics.get(&Metric::Visitors),
        ) {
            let fact = MetrikaLandingFact {
                page_key: self.page.key.clone(),
                url: self.page.url.clone(),
                counter_id: self.counter.to_owned(),
                goal_id: self
                    .page
                    .goal
                    .clone()
                    .filter(|_| metrics.contains_key(&Metric::TargetVisits)),
                start,
                end,
                complete_through: end,
                checked_at: self.now,
                visits: *visits as u64,
                visitors: *visitors as u64,
                target_visits: metrics
                    .get(&Metric::TargetVisits)
                    .map(|value| *value as u64),
            };
            let report = metrika_landing::report(self.page, self.zone.name(), fact);
            metrika_landing::save(self.state, self.user, self.project, self.page, &report).await?;
        }
        Ok(true)
    }

    fn through(&self, part: &PageMetricRead) -> Option<NaiveDate> {
        part.data_lag
            .and_then(|lag| metrika_through(lag, self.now, self.zone))
    }
}

#[derive(Default)]
struct PageRead {
    parts: Vec<PageMetricRead>,
    issue: Option<JobError>,
}
impl PageRead {
    fn incomplete(&self) -> bool {
        self.issue.is_some() || self.parts.iter().any(|part| part.incomplete)
    }
}

async fn run(state: &AppState, job: &Job) -> Result<Outcome, JobError> {
    let (Some(project), Some(user_id)) = (job.project_id, job.requested_by) else {
        return Err(JobError::fatal("authorization_required"));
    };
    let payload: Payload = serde_json::from_value(job.payload.0.clone())
        .map_err(|_| JobError::fatal("invalid_payload"))?;
    let user = CurrentUser {
        id: user_id,
        email: String::new(),
        name: String::new(),
        role: String::new(),
    };
    require_project(state, &user, project)
        .await
        .map_err(job_error)?;
    let source = reload_view(state, &user, project, Source::Metrika)
        .await
        .map_err(job_error)?;
    let resource = source
        .resource
        .filter(|_| source.state == ConnectionState::Connected)
        .ok_or_else(|| JobError::fatal("binding_required"))?;
    let counter = resource.id;
    let host =
        assessment::site_host(&resource.site).ok_or_else(|| JobError::fatal("binding_required"))?;
    let account =
        guru_db::oauth_accounts::get(&state.pool, user.id, project, Source::Metrika.key())
            .await
            .map_err(db)?
            .ok_or_else(|| JobError::fatal("authorization_required"))?;
    if account.resource_id.as_deref() != Some(&counter)
        || account.resource_target.as_deref() != Some(&resource.site)
    {
        return Err(JobError::fatal("binding_mismatch"));
    }
    let Some(page) = page(state, &user, project, &payload.scope, &counter)
        .await
        .map_err(job_error)?
    else {
        return Ok(Outcome::Done(json!({"note":"page_scope_unavailable"})));
    };
    let y = &state.integrations.yandex;
    let zone = with_token(state, &account, |token| {
        let host = &resource.site;
        let c = &counter;
        async move { y.metrika_zone(&token, c, host).await }
    })
    .await
    .map_err(job_error)?;
    let zone = assessment::zone(&zone).ok_or_else(|| JobError::retry("api_schema"))?;
    let now = Utc::now();
    let today = now.with_timezone(&zone).date_naive();
    let setting: Settings = guru_db::passport_periods::list(&state.pool, user.id, project)
        .await
        .map_err(db)?
        .iter()
        .find(|row| row.scope == payload.scope)
        .map(settings)
        .unwrap_or_default();
    let Some(plan) = assessment::fetch_plan(&domain::plan(&setting, today), today) else {
        return Ok(Outcome::Done(json!({"note":"awaiting_start"})));
    };
    let mut goal_unavailable = false;
    if let Some(goal) = &page.goal {
        let response = with_token(state, &account, |token| {
            let c = &counter;
            async move { y.metrika_goals(&token, c).await }
        })
        .await;
        if !response.is_ok_and(|goals| goals.iter().any(|value| &value.id == goal)) {
            goal_unavailable = true;
        }
    }
    let ctx = Context {
        state,
        user: &user,
        project,
        account: &account,
        page: &page,
        active_goal: page.goal.as_deref().filter(|_| !goal_unavailable),
        counter: &counter,
        host: &host,
        now,
        zone,
    };
    let baseline = ctx.read(&plan.baseline).await?;
    let mut issue = baseline.issue.clone();
    let mut partial = goal_unavailable || baseline.incomplete();
    let mut saved = ctx.save(Role::Baseline, &plan.baseline, &baseline).await?;
    let current = ctx.read(&plan.current).await?;
    partial |= current.incomplete();
    issue = issue.or_else(|| current.issue.clone());
    let cutoff = current
        .parts
        .iter()
        .filter_map(|part| ctx.through(part))
        .min();
    if let Some((before, after)) = cutoff.and_then(|day| plan.pair(day)) {
        let left = if before == plan.baseline {
            baseline
        } else {
            ctx.read(&before).await?
        };
        let right = if after == plan.current {
            current
        } else {
            ctx.read(&after).await?
        };
        partial |= left.incomplete() || right.incomplete();
        issue = issue
            .or_else(|| left.issue.clone())
            .or_else(|| right.issue.clone());
        saved |= ctx.save(Role::Before, &before, &left).await?;
        saved |= ctx.save(Role::After, &after, &right).await?;
    }
    if let Some(error) = issue {
        return Err(error);
    }
    Ok(Outcome::Done(
        json!({"note": if !saved {Some("page_statistics_unavailable")} else if partial {Some("page_statistics_partial")} else {None}}),
    ))
}
