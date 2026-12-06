//! Gate 2 «Готовность к трафику»: the step-by-step company services and their «Готово» marks.
//! Rules: docs/domain/01-gates-0-2.md «Gate 2 · Готовность к трафику»; catalogue: `guru_domain::traffic_services`.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::Utc;
use guru_domain::marketing::{channel_rows, infra_rows};
use guru_domain::site_check::{self as site_check, Observation, Verdict};
use guru_domain::traffic_services::{self as domain, ServiceStatus, StepResult, StepState, Target};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::marketing::entries;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/traffic-readiness",
            get(get_traffic_readiness),
        )
        .route(
            "/projects/{id}/traffic-readiness/services/{service_id}/steps/{step_id}",
            put(set_service_step),
        )
        .route(
            "/projects/{id}/traffic-readiness/site-check",
            post(run_site_check),
        )
}

/// A link of «Как сделать». Exactly one of `href`, `step` (with `service` for another service) or `passport`.
#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceLink {
    pub label: String,
    pub href: Option<String>,
    pub service: Option<String>,
    pub step: Option<String>,
    /// The «Сайт» field of the project passport.
    pub passport: bool,
    /// Gate 0 «Текущее состояние маркетинговой системы» (the «CRM» row).
    pub gate0_marketing: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceGuidePart {
    pub text: String,
    pub links: Vec<ServiceLink>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceStep {
    pub id: String,
    /// Empty: titled by `what`.
    pub title: String,
    pub what: String,
    /// «Где нажать».
    #[serde(rename = "where")]
    pub place: String,
    /// «Как проверить».
    pub check: String,
    pub source_url: String,
    pub troubleshooting: String,
    pub reconciliation: String,
    pub guide: Vec<ServiceGuidePart>,
    /// Shows «Адрес сайта из Gate 0».
    pub site_context: bool,
    /// Ready counts as done; «Требует проверки» keeps a saved mark that does not count yet.
    pub state: StepState,
    pub result: Option<StepResult>,
    /// A result step: «Заявка получена» / «Не получена» instead of «Готово» (both empty otherwise).
    pub ok_label: String,
    pub fail_label: String,
    /// Relies on the receiving system named in Gate 0 («CRM из Gate 0»).
    pub needs_crm: bool,
    /// «Как сделать» as Markdown; a line «[[project]] note» is the «Данные выбранного проекта» box.
    pub markdown: String,
    /// «Готово» / «Требует проверки» / «Проблема» buttons.
    pub review: bool,
}

/// A numbered section of a service; a service without sections has one untitled.
#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceSection {
    pub title: String,
    pub steps: Vec<ServiceStep>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TrafficService {
    pub id: String,
    pub title: String,
    pub service_url: String,
    pub notice: String,
    pub status: ServiceStatus,
    /// The «Не требуется» label when Gate 0 says so.
    pub not_needed_reason: String,
    pub done: usize,
    pub total: usize,
    /// «Проверено N из M шагов»: the service has checked steps (a Gate 0 input or a result).
    pub verified: bool,
    /// Numbered sections («1. …», steps «1.1») rather than one list.
    pub sectioned: bool,
    pub sections: Vec<ServiceSection>,
}

/// «Google»: «Готово N из M сервисов».
#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceGroup {
    pub status: ServiceStatus,
    pub ready: usize,
    pub applicable: usize,
    pub total: usize,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TrafficReadiness {
    /// «Адрес сайта из Gate 0» (the passport website); empty → «URL не указан».
    pub website: String,
    /// «CRM из Gate 0»: the receiving system (empty → «Не указана в Gate 0»).
    pub crm: String,
    /// Company services (`guru_domain::traffic_services::COMPANY` order).
    pub services: Vec<TrafficService>,
    pub google: ServiceGroup,
    /// «Домен и HTTPS · Компания».
    pub domain: DomainService,
}

/// One stored check («История»).
#[derive(Debug, Serialize, ToSchema)]
pub struct SiteCheckEntry {
    pub id: Uuid,
    pub observation: Observation,
}

/// «Домен и HTTPS · Компания»: the automatic check of the passport website.
#[derive(Debug, Serialize, ToSchema)]
pub struct DomainService {
    pub status: ServiceStatus,
    /// «Адрес»: the host checked; empty → «Не указан в Паспорте проекта» and no check.
    pub address: String,
    /// The latest check («Общий результат»).
    pub latest: Option<Observation>,
    /// The latest check still describes the site (same address, under 24 hours, no certificate expired since).
    pub current: bool,
    /// «История: N».
    pub history_count: usize,
    /// The newest checks first, at most [`HISTORY`].
    pub history: Vec<SiteCheckEntry>,
}

/// How many checks the history shows.
pub const HISTORY: usize = 50;

#[derive(Debug, Deserialize, ToSchema)]
pub struct ServiceStepInput {
    /// `done` («Готово», «Заявка получена»), `failed` («Не получена» of a result step, «Проблема» of a review step),
    /// `review` («Требует проверки», review steps only) or null to clear.
    pub result: Option<StepResult>,
}

fn link(l: &domain::Link) -> ServiceLink {
    let (href, service, step) = match l.target {
        Target::Href(u) => (Some(u.to_owned()), None, None),
        Target::Step(s) => (None, None, Some(s.to_owned())),
        Target::ServiceStep(sv, s) => (None, Some(sv.to_owned()), Some(s.to_owned())),
        Target::Passport | Target::Gate0Marketing => (None, None, None),
    };
    ServiceLink {
        label: l.label.to_owned(),
        href,
        service,
        step,
        passport: l.target == Target::Passport,
        gate0_marketing: l.target == Target::Gate0Marketing,
    }
}

fn step_view(s: &domain::Step, state: StepState, result: Option<StepResult>) -> ServiceStep {
    ServiceStep {
        id: s.id.to_owned(),
        title: s.title.to_owned(),
        what: s.what.to_owned(),
        place: s.place.to_owned(),
        check: s.check.to_owned(),
        source_url: s.source_url.to_owned(),
        troubleshooting: s.troubleshooting.to_owned(),
        reconciliation: s.reconciliation.to_owned(),
        guide: s
            .guide
            .iter()
            .map(|p| ServiceGuidePart {
                text: p.text.to_owned(),
                links: p.links.iter().map(link).collect(),
            })
            .collect(),
        site_context: s.site_context,
        state,
        result,
        ok_label: s.result.map(|r| r.0).unwrap_or_default().to_owned(),
        fail_label: s.result.map(|r| r.1).unwrap_or_default().to_owned(),
        needs_crm: s.needs_crm,
        markdown: s.markdown.to_owned(),
        review: s.review,
    }
}

async fn build(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<TrafficReadiness> {
    let pool = &state.pool;
    let marketing = guru_db::marketing::get(pool, user.id, pid).await?;
    let (infra, channels, _) = entries(marketing.as_ref());
    let (infra, channels) = (infra_rows(&infra), channel_rows(&channels));
    let saved = guru_db::traffic_services::list(pool, user.id, pid).await?;
    let crm = domain::crm_name(&infra);
    let website = guru_db::profiles::get(pool, user.id, pid)
        .await?
        .and_then(|p| p.website)
        .map(|w| w.trim().to_owned())
        .unwrap_or_default();

    let services: Vec<TrafficService> = domain::COMPANY
        .iter()
        .map(|s| {
            let result = |step: &str| {
                saved
                    .iter()
                    .find(|m| m.service_id == s.id && m.step_id == step)
                    .and_then(|m| StepResult::from_key(&m.result))
            };
            let needed = domain::needed(s, &infra, &channels);
            // A service that is not needed shows its steps as not started.
            let state = |st: &domain::Step| {
                if needed {
                    domain::step_state(st, result(st.id), &crm)
                } else {
                    StepState::NotStarted
                }
            };
            let states: Vec<StepState> = s.steps.iter().map(state).collect();
            let done = states.iter().filter(|x| **x == StepState::Ready).count();
            let view = |id: &str| {
                let st = s
                    .steps
                    .iter()
                    .find(|x| x.id == id)
                    .expect("grouped step exists");
                step_view(st, state(st), result(st.id))
            };
            let sections = if s.groups.is_empty() {
                vec![ServiceSection {
                    title: String::new(),
                    steps: s.steps.iter().map(|st| view(st.id)).collect(),
                }]
            } else {
                s.groups
                    .iter()
                    .map(|(title, ids)| ServiceSection {
                        title: (*title).to_owned(),
                        steps: ids.iter().map(|id| view(id)).collect(),
                    })
                    .collect()
            };
            TrafficService {
                id: s.id.to_owned(),
                title: s.title.to_owned(),
                service_url: s.service_url.to_owned(),
                notice: s.notice.to_owned(),
                status: domain::status(needed, &states),
                not_needed_reason: s.not_needed_reason.to_owned(),
                done,
                total: s.steps.len(),
                verified: s.steps.iter().any(|x| x.needs_crm || x.result.is_some()),
                sectioned: s.sectioned,
                sections,
            }
        })
        .collect();
    let google: Vec<ServiceStatus> = services
        .iter()
        .filter(|s| domain::GOOGLE_GROUP.contains(&s.id.as_str()))
        .map(|s| s.status)
        .collect();
    let g = domain::group(&google);
    let domain = domain_service(state, user, pid, &website).await?;
    Ok(TrafficReadiness {
        website,
        crm,
        services,
        google: ServiceGroup {
            status: g.status,
            ready: g.ready,
            applicable: g.applicable,
            total: g.total,
        },
        domain,
    })
}

async fn domain_service(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    website: &str,
) -> ApiResult<DomainService> {
    let rows = guru_db::site_checks::list(&state.pool, user.id, pid).await?;
    let history: Vec<SiteCheckEntry> = rows
        .iter()
        .take(HISTORY)
        .filter_map(|r| {
            serde_json::from_value(r.observation.0.clone())
                .ok()
                .map(|observation| SiteCheckEntry {
                    id: r.id,
                    observation,
                })
        })
        .collect();
    let latest = history.first().map(|h| h.observation.clone());
    let target = site_check::passport_target(website);
    let now = Utc::now();
    Ok(DomainService {
        status: site_check::status(latest.as_ref(), &target, now),
        address: site_check::target(website)
            .map(|t| t.host)
            .unwrap_or_default(),
        current: latest
            .as_ref()
            .is_some_and(|o| site_check::current(o, &target, now)),
        latest,
        history_count: rows.len(),
        history,
    })
}

/// One check at a time per project, and not more often than every 1.5 s (legacy budget).
fn checks() -> &'static Mutex<HashMap<Uuid, (bool, Instant)>> {
    static CHECKS: OnceLock<Mutex<HashMap<Uuid, (bool, Instant)>>> = OnceLock::new();
    CHECKS.get_or_init(Default::default)
}

/// Holds the project's check slot; frees it even when the request is dropped.
struct Slot(Uuid);

impl Slot {
    fn take(project: Uuid) -> ApiResult<Slot> {
        let mut map = checks().lock().unwrap_or_else(|p| p.into_inner());
        let busy = map
            .get(&project)
            .is_some_and(|(busy, last)| *busy || last.elapsed() < Duration::from_millis(1500));
        if busy {
            return Err(ApiError::Busy(
                "Проверка уже выполняется. Подождите и повторите.",
            ));
        }
        map.insert(project, (true, Instant::now()));
        Ok(Slot(project))
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut map = checks().lock().unwrap_or_else(|p| p.into_inner());
        if let Some(entry) = map.get_mut(&self.0) {
            entry.0 = false;
        }
    }
}

/// «Проверить сайт»: checks the passport website over the network (up to 20 s) and keeps the result in the
/// history, an inconclusive one included; answers the whole Gate 2 company state.
#[utoipa::path(post, path = "/api/projects/{id}/traffic-readiness/site-check", tag = "traffic-readiness",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn run_site_check(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    let website = guru_db::profiles::get(&state.pool, user.id, project_id)
        .await?
        .and_then(|p| p.website)
        .map(|w| w.trim().to_owned())
        .unwrap_or_default();
    if website.is_empty() {
        return Err(ApiError::validation(
            "website",
            "Укажите сайт в Паспорте проекта.",
        ));
    }
    let slot = Slot::take(project_id)?;
    let observation = match guru_integrations::site_check::probe(&website).await {
        Ok(o) => o,
        Err(code) => {
            let target: String = website.chars().take(300).collect();
            site_check::inconclusive(&target, code, Utc::now())
        }
    };
    drop(slot);
    let result = match observation.result {
        Verdict::Passed => "passed",
        Verdict::Failed => "failed",
        Verdict::Unknown => "unknown",
    };
    let json = serde_json::to_value(&observation).map_err(|e| ApiError::Internal(e.to_string()))?;
    guru_db::site_checks::insert(
        &state.pool,
        project_id,
        &observation.target,
        result,
        observation.checked_at,
        &json,
    )
    .await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

#[utoipa::path(get, path = "/api/projects/{id}/traffic-readiness", tag = "traffic-readiness", params(("id" = Uuid, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_traffic_readiness(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

/// Saves a step's result («Готово», «Заявка получена» / «Не получена») or clears it; answers the whole Gate 2 company state.
#[utoipa::path(put, path = "/api/projects/{id}/traffic-readiness/services/{service_id}/steps/{step_id}", tag = "traffic-readiness",
    request_body = ServiceStepInput,
    params(("id" = Uuid, Path), ("service_id" = String, Path), ("step_id" = String, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_service_step(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, service_id, step_id)): Path<(Uuid, String, String)>,
    Json(input): Json<ServiceStepInput>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    let service = domain::service(&service_id).ok_or(ApiError::NotFound)?;
    let step = service
        .steps
        .iter()
        .find(|s| s.id == step_id)
        .ok_or(ApiError::NotFound)?;
    match input.result {
        Some(StepResult::Failed) if step.result.is_none() && !step.review => {
            return Err(ApiError::validation(
                "result",
                "only a result or review step can fail",
            ));
        }
        Some(StepResult::Review) if !step.review => {
            return Err(ApiError::validation(
                "result",
                "only a review step can need a check",
            ));
        }
        _ => {}
    }
    guru_db::traffic_services::set(
        &state.pool,
        project_id,
        service.id,
        &step_id,
        input.result.map(StepResult::key),
    )
    .await?;
    Ok(Json(build(&state, &user, project_id).await?))
}
