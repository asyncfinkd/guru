//! Explicit batch actions for the eligible company URLs shown in Gate 2 step 3.4.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::{Json, http::StatusCode};
use guru_db::webmaster_recrawls as db;
use guru_domain::product_yandex::RecrawlStatus;
use guru_domain::traffic_services::ServiceStatus;
use guru_domain::webmaster_company::SitePage;
use guru_domain::yandex::Source;
use guru_integrations::yandex::{YandexError, YandexResult};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::build;
use crate::routes::yandex::{SourceView, account, with_token, yerr};

// The client sends bounded batches from one foreground action. Keep the queue lookup
// and all submissions within the HTTP request budget, even if the provider is slow.
const BATCH_SIZE: usize = 3;
const PROVIDER_BUDGET: Duration = Duration::from_secs(12);

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyRecrawlView {
    pub pages: Vec<CompanyRecrawlPage>,
    /// Published company URLs without a verified technical result.
    pub unchecked: usize,
    pub batch_size: usize,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyRecrawlPage {
    pub url: String,
    pub name: String,
    pub task: Option<CompanyRecrawlTask>,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct CompanyRecrawlTask {
    pub task_id: Uuid,
    pub status: RecrawlStatus,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyRecrawlResult {
    pub url: String,
    pub task: Option<CompanyRecrawlTask>,
    pub error: Option<String>,
    /// A send returned a task already in the queue.
    pub reused: bool,
}

impl CompanyRecrawlResult {
    fn new(url: &str, result: Result<CompanyRecrawlTask, &'static str>, reused: bool) -> Self {
        let (task, error) = match result {
            Ok(task) => (Some(task), None),
            Err(error) => (None, Some(error.to_owned())),
        };
        Self {
            url: url.to_owned(),
            task,
            error,
            reused: reused && task.is_some(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyRecrawlBatch {
    pub results: Vec<CompanyRecrawlResult>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompanyRecrawlAction {
    Send,
    Refresh,
}

#[derive(Deserialize, ToSchema)]
pub struct CompanyRecrawlInput {
    pub action: CompanyRecrawlAction,
    pub urls: Vec<String>,
}

struct Binding<'a> {
    user_id: &'a str,
    host_id: &'a str,
    target: &'a str,
}

fn binding(connection: &SourceView) -> Option<Binding<'_>> {
    let account = connection.account.as_ref()?;
    let resource = connection.resource.as_ref()?;
    Some(Binding {
        user_id: &account.id,
        host_id: &resource.id,
        target: &resource.site,
    })
}

pub(super) async fn view(
    pool: &PgPool,
    project_id: Uuid,
    connection: &SourceView,
    pages: Vec<SitePage>,
    unchecked: usize,
) -> ApiResult<CompanyRecrawlView> {
    let urls = pages.iter().map(|p| p.url.as_str()).collect::<Vec<_>>();
    let mut tasks = BTreeMap::new();
    if let Some(b) = binding(connection).filter(|_| !urls.is_empty()) {
        for saved in db::list(pool, project_id, b.user_id, b.host_id, &urls).await? {
            if let Some(status) = RecrawlStatus::from_key(&saved.status) {
                tasks.insert(
                    saved.url,
                    CompanyRecrawlTask {
                        task_id: saved.task_id,
                        status,
                    },
                );
            }
        }
    }
    Ok(CompanyRecrawlView {
        pages: pages
            .into_iter()
            .map(|p| CompanyRecrawlPage {
                task: tasks.remove(&p.url),
                url: p.url,
                name: p.name,
            })
            .collect(),
        unchecked,
        batch_size: BATCH_SIZE,
    })
}

struct BatchContext<'a> {
    state: &'a AppState,
    user: &'a CurrentUser,
    project: Uuid,
    binding: Binding<'a>,
}

impl BatchContext<'_> {
    /// Re-read the grant before each call because the previous call may have rotated it.
    async fn call<T, F, Fut>(&self, f: F) -> ApiResult<T>
    where
        F: Fn(String) -> Fut,
        Fut: std::future::Future<Output = YandexResult<T>> + Send,
    {
        let acc = account(self.state, self.user, self.project, Source::Webmaster).await?;
        if acc.account_id != self.binding.user_id
            || acc.resource_id.as_deref() != Some(self.binding.host_id)
            || acc.resource_target.as_deref() != Some(self.binding.target)
        {
            return Err(yerr(YandexError::ResourceMismatch));
        }
        tokio::time::timeout(PROVIDER_BUDGET, with_token(self.state, &acc, f))
            .await
            .map_err(|_| yerr(YandexError::NetworkUnavailable))?
    }

    async fn accept(&self, url: &str, task_id: Uuid) -> Result<CompanyRecrawlTask, &'static str> {
        db::accept(
            &self.state.pool,
            self.project,
            self.binding.user_id,
            self.binding.host_id,
            url,
            task_id,
        )
        .await
        .map_err(storage_error)?;
        Ok(CompanyRecrawlTask {
            task_id,
            status: RecrawlStatus::Queued,
        })
    }
}

fn storage_error(error: sqlx::Error) -> &'static str {
    tracing::error!(%error, "company Webmaster recrawl storage failed");
    "recrawl_storage_error"
}

fn provider_error(error: ApiError) -> &'static str {
    match error {
        ApiError::Yandex { code, .. } => code,
        ApiError::Database(error) => storage_error(error),
        _ => "api_unavailable",
    }
}

/// Submit or refresh specific eligible Gate 0 company URLs. Every URL has its own outcome.
#[utoipa::path(post, path = "/api/projects/{id}/traffic-readiness/webmaster/recrawl", tag = "traffic-readiness",
    params(("id" = Uuid, Path)), request_body = CompanyRecrawlInput,
    responses((status = 200, body = CompanyRecrawlBatch), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn act_on_company_webmaster_recrawl(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(input): Json<CompanyRecrawlInput>,
) -> ApiResult<Json<CompanyRecrawlBatch>> {
    require_project(&state, &user, project_id).await?;
    if input.urls.is_empty() || input.urls.len() > BATCH_SIZE {
        return Err(ApiError::validation("urls", "recrawl_batch_size"));
    }
    let wm = build(&state, &user, project_id).await?.webmaster;
    if wm.status == ServiceStatus::NotNeeded {
        return Err(ApiError::validation("webmaster", "recrawl_not_applicable"));
    }
    let b = binding(&wm.connection).ok_or_else(|| {
        if wm.connection.account.is_none() {
            ApiError::Yandex {
                status: StatusCode::CONFLICT,
                code: "authorization_required",
                retry_after: None,
            }
        } else {
            yerr(YandexError::HostNotFound)
        }
    })?;
    let ctx = BatchContext {
        state: &state,
        user: &user,
        project: project_id,
        binding: b,
    };
    let found: BTreeMap<_, _> = wm
        .recrawl
        .pages
        .iter()
        .map(|p| (p.url.as_str(), p.task))
        .collect();
    let mut seen = BTreeSet::new();
    let urls: Vec<_> = input
        .urls
        .iter()
        .map(String::as_str)
        .filter(|url| seen.insert(*url))
        .collect();
    let results = match input.action {
        CompanyRecrawlAction::Send => send(&ctx, &urls, &found).await,
        CompanyRecrawlAction::Refresh => refresh(&ctx, &urls, &found).await,
    };
    Ok(Json(CompanyRecrawlBatch { results }))
}

async fn send(
    ctx: &BatchContext<'_>,
    urls: &[&str],
    found: &BTreeMap<&str, Option<CompanyRecrawlTask>>,
) -> Vec<CompanyRecrawlResult> {
    let pending = urls
        .iter()
        .copied()
        .filter(|u| {
            found
                .get(u)
                .is_some_and(|task| !task.is_some_and(|t| t.status == RecrawlStatus::Queued))
        })
        .collect::<Vec<_>>();
    let y = &ctx.state.integrations.yandex;
    let (uid, host) = (ctx.binding.user_id, ctx.binding.host_id);
    let mut stop = None;
    let mut queued = BTreeMap::new();
    if !pending.is_empty() {
        let pending = &pending;
        match ctx
            .call(|token| async move {
                y.webmaster_queued_recrawls(&token, uid, host, pending)
                    .await
            })
            .await
        {
            Ok(tasks) => queued = tasks,
            Err(error) => stop = Some(provider_error(error)),
        }
    }
    let mut results = Vec::new();
    for &url in urls {
        let (task, reused) = match (found.get(url), queued.get(url), stop) {
            (None, _, _) => (Err("recrawl_check_required"), false),
            (Some(Some(task)), _, _) if task.status == RecrawlStatus::Queued => (Ok(*task), true),
            (_, Some(task_id), _) => (ctx.accept(url, *task_id).await, true),
            (_, _, Some(code)) => (Err(code), false),
            _ => match ctx
                .call(
                    |token| async move { y.webmaster_submit_recrawl(&token, uid, host, url).await },
                )
                .await
            {
                Ok(sent) => (ctx.accept(url, sent.task_id).await, sent.reused),
                Err(error) => {
                    let code = provider_error(error);
                    if matches!(
                        code,
                        "recrawl_quota_exceeded"
                            | "permission_missing"
                            | "authorization_revoked"
                            | "host_not_verified"
                            | "resource_mismatch"
                    ) {
                        stop = Some(code);
                    }
                    (Err(code), false)
                }
            },
        };
        results.push(CompanyRecrawlResult::new(url, task, reused));
    }
    results
}

async fn refresh(
    ctx: &BatchContext<'_>,
    urls: &[&str],
    found: &BTreeMap<&str, Option<CompanyRecrawlTask>>,
) -> Vec<CompanyRecrawlResult> {
    let y = &ctx.state.integrations.yandex;
    let (uid, host) = (ctx.binding.user_id, ctx.binding.host_id);
    let mut results = Vec::new();
    for &url in urls {
        let task = match found.get(url).copied().flatten() {
            None => Err("recrawl_task_not_bound"),
            Some(task) if task.status != RecrawlStatus::Queued => Ok(task),
            Some(task) => match ctx
                .call(|token| async move {
                    y.webmaster_recrawl_status(&token, uid, host, task.task_id, url)
                        .await
                })
                .await
            {
                Ok(status) => {
                    let row = db::Task {
                        url: url.to_owned(),
                        task_id: task.task_id,
                        status: status.key().into(),
                    };
                    db::refresh(&ctx.state.pool, ctx.project, uid, host, &row)
                        .await
                        .map(|()| CompanyRecrawlTask { status, ..task })
                        .map_err(storage_error)
                }
                Err(error) => Err(provider_error(error)),
            },
        };
        results.push(CompanyRecrawlResult::new(url, task, false));
    }
    results
}
