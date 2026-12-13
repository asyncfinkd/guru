//! One job per project refresh reads the bound site's search presence for Gate 0 product URLs.

use std::collections::BTreeSet;
use std::time::Duration;

use chrono::Utc;
use guru_domain::platform::Platform;
use guru_domain::webmaster_product_index::{Snapshot, confirmed, exact_url};
use guru_domain::yandex::{self as domain, Source};
use guru_integrations::yandex::webmaster::WebmasterHost;
use guru_jobs::{BoxFuture, Handler, Job, JobError, NewJob, Outcome};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::AppState;
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::company_site;
use crate::routes::yandex;

pub const KIND: &str = "webmaster_product_index";

pub async fn enqueue(
    pool: &PgPool,
    project: Uuid,
    user: Uuid,
    host_id: &str,
) -> Result<(), sqlx::Error> {
    let mut job = NewJob::new(KIND, json!({"host_id":host_id}));
    job.project_id = Some(project);
    job.requested_by = Some(user);
    job.dedupe_key = Some(format!("{KIND}:{project}"));
    guru_jobs::enqueue(pool, &job).await.map(|_| ())
}

pub struct WebmasterProductIndex {
    pub state: AppState,
}

impl Handler for WebmasterProductIndex {
    fn kind(&self) -> &'static str {
        KIND
    }

    fn run<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, Result<Outcome, JobError>> {
        Box::pin(run(&self.state, job))
    }
}

async fn run(state: &AppState, job: &Job) -> Result<Outcome, JobError> {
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
        .map_err(|_| JobError::fatal("authorization_required"))?;
    let account = yandex::account(state, &user, project, Source::Webmaster)
        .await
        .map_err(|_| JobError::fatal("authorization_required"))?;
    let site = company_site(&state.pool, &user, project)
        .await
        .map_err(|_| JobError::retry("database"))?;
    let site = domain::target(&site).ok_or_else(|| JobError::fatal("binding_required"))?;
    let host_id = account
        .resource_id
        .clone()
        .filter(|id| {
            job.payload.0["host_id"].as_str() == Some(id.as_str())
                && account.resource_target.as_deref() == Some(site.as_str())
                && account.access.as_deref() == Some("available")
                && account.status != "reauthorize"
        })
        .ok_or_else(|| JobError::fatal("binding_required"))?;
    let host = WebmasterHost {
        host_id,
        user_id: account.account_id.clone(),
        site,
    };
    let platform: Platform = guru_db::marketing::get(&state.pool, user_id, project)
        .await
        .map_err(storage)?
        .and_then(|row| serde_json::from_value(row.platform).ok())
        .unwrap_or_default();
    let wanted: BTreeSet<_> = platform
        .products
        .values()
        .filter_map(|url| exact_url(&host.site, url))
        .collect();
    if wanted.is_empty() {
        return Ok(Outcome::Done(json!({"confirmed":0})));
    }
    let api = &state.integrations.yandex;
    let monitored = yandex::with_token(state, &account, |token| {
        let (host, wanted) = (&host, &wanted);
        async move { api.webmaster_monitored_index(&token, host, wanted).await }
    })
    .await;
    // Stay inside the worker lease even for the provider's 50,000-sample ceiling.
    let samples = if matches!(
        &monitored,
        Err(crate::error::ApiError::Yandex {
            code: "rate_limit",
            ..
        })
    ) {
        None
    } else {
        tokio::time::timeout(
            Duration::from_secs(235),
            yandex::with_token(state, &account, |token| {
                let (host, wanted) = (&host, &wanted);
                async move { api.webmaster_index_samples(&token, host, wanted).await }
            }),
        )
        .await
        .ok()
        .and_then(Result::ok)
    };
    let active =
        guru_db::oauth_accounts::get(&state.pool, user_id, project, Source::Webmaster.key())
            .await
            .map_err(storage)?;
    if !active.is_some_and(|active| {
        active.id == account.id
            && active.resource_id == account.resource_id
            && active.resource_target == account.resource_target
    }) {
        return Err(JobError::fatal("binding_required"));
    }
    let previous = guru_db::webmaster_checks::product_index(&state.pool, user_id, project)
        .await
        .map_err(storage)?;
    let mut snapshot = previous
        .and_then(|row| serde_json::from_value::<Snapshot>(row.result.0).ok())
        .filter(|row| row.site == host.site && row.host_id == host.host_id)
        .unwrap_or_default();
    snapshot.site = host.site;
    snapshot.host_id = host.host_id;
    snapshot.confirmed.retain(|url, _| wanted.contains(url));
    let checked_at = Utc::now();
    let monitored = monitored.ok().unwrap_or_default();
    snapshot.verified.clear();
    for url in &wanted {
        if let Some(evidence) = confirmed(
            checked_at,
            samples.as_ref().map(|samples| samples.contains(url)),
            monitored.get(url).map(Vec::as_slice).unwrap_or_default(),
        ) {
            snapshot.confirmed.insert(url.clone(), evidence);
            snapshot.verified.insert(url.clone());
        }
    }
    snapshot.attempted = wanted;
    let count = snapshot.verified.len();
    let result = serde_json::to_value(snapshot).map_err(|_| JobError::fatal("serialization"))?;
    guru_db::webmaster_checks::upsert(&state.pool, project, "product_index", checked_at, &result)
        .await
        .map_err(storage)?;
    Ok(Outcome::Done(json!({"confirmed":count})))
}

fn storage(error: sqlx::Error) -> JobError {
    tracing::error!(?error, "webmaster product index storage failed");
    JobError::retry("database")
}
