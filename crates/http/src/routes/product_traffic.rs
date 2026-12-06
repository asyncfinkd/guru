//! Gate 2 «Готовность к трафику» · Продукт/Услуга: «Посадочная товара» and «Сквозная проверка заявки» of the chosen
//! product. Rules: docs/domain/01-gates-0-2.md «Gate 2 · Product services»; logic: `guru_domain::product_traffic`.

use axum::extract::{Path, State};
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_domain::marketing::{channel_rows, infra_rows};
use guru_domain::platform::Platform;
use guru_domain::product_traffic::{
    self as domain, Evaluation, Extra, Inputs, Outcome, OutcomeError, Route, Saved,
};
use guru_domain::traffic_services::{self as company, ServiceStatus};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::marketing::entries;
use crate::routes::product_strategy::require_product;
use crate::routes::traffic_readiness::build;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness",
            get(get_product_traffic),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/steps/{step_id}",
            put(set_product_step),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/route",
            put(set_product_route),
        )
        .route(
            "/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/outcome",
            put(set_product_outcome),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductLink {
    pub label: String,
    pub href: String,
}

/// «Техническая проверка» guide (legacy `G2_SEO_LANDING_GUIDES`).
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductTechnical {
    pub purpose: String,
    /// «Где нажать / Как проверить» for the product URL, or «Адрес не указан…».
    pub where_text: String,
    pub reconciliation: String,
    pub action: Option<ProductLink>,
    pub reference: ProductLink,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductStep {
    pub id: String,
    pub what: String,
    pub where_: String,
    pub how: String,
    /// «Справка ↗»; empty = none.
    pub source_url: String,
    pub extra: Extra,
    /// Marked for the current context and its inputs are valid: counts.
    pub ready: bool,
    /// The checkbox is ticked (the mark is for the current context).
    pub marked: bool,
    /// A mark was made for another route, address or receiving system.
    pub stale: bool,
    /// The checkbox can be used (technical checks need the product URL).
    pub can_mark: bool,
    pub technical: Option<ProductTechnical>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductSection {
    pub title: String,
    pub steps: Vec<ProductStep>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductOutcome {
    pub outcome: Outcome,
    /// Saved for the current route, address and receiving system.
    pub current: bool,
    pub at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductService {
    pub id: String,
    pub title: String,
    pub status: ServiceStatus,
    pub done: usize,
    pub total: usize,
    pub route: Route,
    pub sections: Vec<ProductSection>,
    /// «Проверка результата» is shown.
    pub has_outcome: bool,
    /// «Работает» can be chosen.
    pub complete: bool,
    pub outcome: Option<ProductOutcome>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductTrafficReadiness {
    /// The product URL from Gate 0 «Платформа»; empty = «URL не указан».
    pub url: String,
    /// The receiving system from Gate 0 (the «CRM» row comment); empty = «Не указан в Gate 0».
    pub crm: String,
    /// «N из 6 готово».
    pub ready: usize,
    pub total: usize,
    pub services: Vec<ProductService>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductStepInput {
    pub done: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductRouteInput {
    pub route: Route,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductOutcomeInput {
    pub outcome: Outcome,
}

/// Everything the product's services depend on.
struct Context {
    url: String,
    crm: String,
    lead_needed: bool,
    lead_upstream_problem: bool,
    marks: Vec<guru_db::product_services::Mark>,
    states: Vec<guru_db::product_services::ServiceState>,
}

impl Context {
    /// The route lives on the landing; the lead test follows it (legacy `g2wRoute`).
    fn route(&self) -> (Route, bool) {
        let saved = self
            .states
            .iter()
            .find(|s| s.service_id == domain::LANDING_ID)
            .and_then(|s| s.route.as_deref())
            .and_then(Route::from_key);
        (saved.unwrap_or_default(), saved.is_some())
    }

    fn inputs(&self) -> Inputs<'_> {
        Inputs {
            route: self.route().0,
            url: &self.url,
            crm: &self.crm,
        }
    }

    fn evaluate(&self, s: &domain::Service) -> Evaluation {
        let marks: Vec<(&str, &str)> = self
            .marks
            .iter()
            .filter(|m| m.service_id == s.id)
            .map(|m| (m.step_id.as_str(), m.context.as_str()))
            .collect();
        let state = self.states.iter().find(|x| x.service_id == s.id);
        let outcome = state.and_then(|x| {
            x.outcome
                .as_deref()
                .and_then(Outcome::from_key)
                .map(|o| (o, x.outcome_context.as_str()))
        });
        let saved = Saved {
            route_saved: s.id == domain::LANDING_ID && self.route().1,
            marks: &marks,
            outcome,
        };
        let lead = s.id == domain::LEAD_ID;
        domain::evaluate(
            s,
            &self.inputs(),
            &saved,
            !lead || self.lead_needed,
            lead && self.lead_upstream_problem,
        )
    }
}

async fn load(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product_id: Uuid,
) -> ApiResult<Context> {
    let pool = &state.pool;
    let marketing = guru_db::marketing::get(pool, user.id, pid).await?;
    let (infra, channels, _) = entries(marketing.as_ref());
    let (infra, channels) = (infra_rows(&infra), channel_rows(&channels));
    let platform: Platform = marketing
        .as_ref()
        .and_then(|m| serde_json::from_value(m.platform.clone()).ok())
        .unwrap_or_default();
    let company_state = build(state, user, pid).await?;
    let leads_problem = company_state
        .services
        .iter()
        .any(|s| s.id == company::LEADS.id && s.status == ServiceStatus::Problem);
    let crm_bad = infra
        .iter()
        .find(|r| r.name == "CRM")
        .and_then(|r| r.status)
        .is_some_and(|s| s.is_bad());
    Ok(Context {
        url: platform
            .products
            .get(&product_id)
            .map(|u| u.trim().to_owned())
            .unwrap_or_default(),
        crm: company::crm_name(&infra),
        lead_needed: company::needed(&company::LEADS, &infra, &channels),
        lead_upstream_problem: leads_problem || crm_bad,
        marks: guru_db::product_services::marks(pool, user.id, pid, product_id).await?,
        states: guru_db::product_services::states(pool, user.id, pid, product_id).await?,
    })
}

fn link(l: domain::StepLink, url: &str) -> Option<ProductLink> {
    let href = if l.href.is_empty() { url } else { l.href };
    (!href.is_empty()).then(|| ProductLink {
        label: l.label.to_owned(),
        href: href.to_owned(),
    })
}

fn service_view(c: &Context, s: &domain::Service) -> ProductService {
    let e = c.evaluate(s);
    let inputs = c.inputs();
    let step = |st: &domain::Step| {
        let i = s
            .steps
            .iter()
            .position(|x| x.id == st.id)
            .expect("step of its service");
        let saved = c
            .marks
            .iter()
            .find(|m| m.service_id == s.id && m.step_id == st.id)
            .map(|m| m.context.as_str());
        let marked = domain::step_done(s, st, saved, &inputs);
        ProductStep {
            id: st.id.to_owned(),
            what: st.what.to_owned(),
            where_: st.where_.to_owned(),
            how: st.how.to_owned(),
            source_url: st.source_url.to_owned(),
            extra: st.extra,
            ready: e.ready[i],
            marked,
            stale: saved.is_some() && !marked,
            can_mark: domain::can_mark(s, st, &inputs),
            technical: st.technical.map(|t| ProductTechnical {
                purpose: t.purpose.to_owned(),
                where_text: if c.url.is_empty() {
                    domain::MISSING_URL.to_owned()
                } else {
                    t.where_url.replace("{url}", &c.url)
                },
                reconciliation: t.reconciliation.to_owned(),
                action: t.action.and_then(|a| link(a, &c.url)),
                reference: link(t.reference, "").expect("reference has a link"),
            }),
        }
    };
    let state = c.states.iter().find(|x| x.service_id == s.id);
    ProductService {
        id: s.id.to_owned(),
        title: s.title.to_owned(),
        status: e.status,
        done: e.ready.iter().filter(|r| **r).count(),
        total: s.steps.len(),
        route: c.route().0,
        sections: s
            .groups
            .iter()
            .map(|(title, ids)| ProductSection {
                title: (*title).to_owned(),
                steps: ids
                    .iter()
                    .map(|id| {
                        step(
                            s.steps
                                .iter()
                                .find(|x| x.id == *id)
                                .expect("grouped step exists"),
                        )
                    })
                    .collect(),
            })
            .collect(),
        has_outcome: s.outcome,
        complete: e.complete,
        outcome: state.and_then(|x| {
            x.outcome
                .as_deref()
                .and_then(Outcome::from_key)
                .map(|o| ProductOutcome {
                    outcome: o,
                    current: e.outcome_current,
                    at: x.outcome_at,
                })
        }),
    }
}

fn view(c: &Context) -> ProductTrafficReadiness {
    let services: Vec<ProductService> = domain::SERVICES
        .iter()
        .map(|s| service_view(c, s))
        .collect();
    ProductTrafficReadiness {
        url: c.url.clone(),
        crm: c.crm.clone(),
        ready: services
            .iter()
            .filter(|s| s.status == ServiceStatus::Ready)
            .count(),
        total: domain::READINESS_UNITS,
        services,
    }
}

async fn respond(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product_id: Uuid,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    Ok(Json(view(&load(state, user, pid, product_id).await?)))
}

/// The chosen product's Gate 2 services.
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/traffic-readiness", tag = "traffic-readiness",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_traffic(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    respond(&state, &user, project_id, product_id).await
}

/// Ticks a step for the current context, or clears it. 422 when the step cannot be marked (no product URL).
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/steps/{step_id}", tag = "traffic-readiness",
    request_body = ProductStepInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("service_id" = String, Path), ("step_id" = String, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_step(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id, service_id, step_id)): Path<(Uuid, Uuid, String, String)>,
    Json(input): Json<ProductStepInput>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    let service = domain::service(&service_id).ok_or(ApiError::NotFound)?;
    let step = service
        .steps
        .iter()
        .find(|s| s.id == step_id)
        .ok_or(ApiError::NotFound)?;
    let context = if input.done {
        let c = load(&state, &user, project_id, product_id).await?;
        let ctx = domain::context(service, step, &c.inputs());
        if ctx.is_empty() {
            return Err(ApiError::validation("done", "the product URL is not set"));
        }
        Some(ctx)
    } else {
        None
    };
    guru_db::product_services::set_mark(
        &state.pool,
        project_id,
        product_id,
        service.id,
        step.id,
        context.as_deref(),
    )
    .await?;
    respond(&state, &user, project_id, product_id).await
}

/// «Куда ведёт трафик» of «Посадочная товара».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/route", tag = "traffic-readiness",
    request_body = ProductRouteInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("service_id" = String, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_product_route(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id, service_id)): Path<(Uuid, Uuid, String)>,
    Json(input): Json<ProductRouteInput>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    if service_id != domain::LANDING_ID {
        return Err(ApiError::NotFound);
    }
    guru_db::product_services::set_route(
        &state.pool,
        project_id,
        product_id,
        domain::LANDING_ID,
        input.route.key(),
    )
    .await?;
    respond(&state, &user, project_id, product_id).await
}

/// «Работает» (only once every step counts) / «Не работает» of «Проверка результата».
#[utoipa::path(put, path = "/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/outcome", tag = "traffic-readiness",
    request_body = ProductOutcomeInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("service_id" = String, Path)),
    responses((status = 200, body = ProductTrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_product_outcome(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, product_id, service_id)): Path<(Uuid, Uuid, String)>,
    Json(input): Json<ProductOutcomeInput>,
) -> ApiResult<Json<ProductTrafficReadiness>> {
    require_product(&state, &user, project_id, product_id).await?;
    let service = domain::service(&service_id).ok_or(ApiError::NotFound)?;
    let c = load(&state, &user, project_id, product_id).await?;
    match domain::check_outcome(service, input.outcome, &c.evaluate(service)) {
        Err(OutcomeError::NoOutcome) => return Err(ApiError::NotFound),
        Err(OutcomeError::Incomplete) => {
            return Err(ApiError::validation("outcome", "finish every step first"));
        }
        Ok(()) => {}
    }
    let context = domain::context(service, &service.steps[0], &c.inputs());
    guru_db::product_services::set_outcome(
        &state.pool,
        project_id,
        product_id,
        service.id,
        input.outcome.key(),
        &context,
    )
    .await?;
    respond(&state, &user, project_id, product_id).await
}
