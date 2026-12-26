use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use guru_domain::gate0;
use guru_domain::journal;
use guru_domain::sidebar::{self, AnalyticsProduct, GateList, ProductPage};
use guru_domain::site_audit::Decision;
use guru_domain::traffic_services::ServiceStatus;
use guru_domain::{GateDefinition, GateSlug, gate::all_gates};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/gates", get(list_gates))
        .route("/projects/{id}/sidebar", get(get_sidebar))
        .route(
            "/projects/{id}/gates/{gate}/product-readiness",
            get(get_gate_product_readiness),
        )
}

/// Static gate definitions in navigation order.
#[utoipa::path(get, path = "/api/gates", tag = "gates", responses((status = 200, body = [GateDefinition])))]
pub async fn list_gates() -> Json<Vec<GateDefinition>> {
    Json(all_gates())
}

/// A step under a gate's disclosure in the sidebar (the navigator's Компания path).
#[derive(Debug, Serialize, ToSchema)]
pub struct SidebarStep {
    /// Block key within the gate (e.g. `basic-info`, `site-audit:home`, `company-domain`, `aware`).
    pub key: String,
    pub status: BlockStatus,
    /// The step's own title when it has one (a journal task's «Название»; empty → «Задача»); `None`: the title is
    /// the block's, by key.
    pub title: Option<String>,
}

/// One gate of the sidebar list: «N. Название · K блоков, прогресс X%» and its block list.
#[derive(Debug, Serialize, ToSchema)]
pub struct SidebarGate {
    pub slug: GateSlug,
    /// K: counted units of both scopes (the selected product's included). `None`: the gate is not ported yet.
    pub blocks: Option<u32>,
    /// X, 0–100. `None` with `blocks`.
    pub progress: Option<u8>,
    /// The company-scope steps in order; empty → no disclosure.
    pub steps: Vec<SidebarStep>,
}

impl From<GateList> for SidebarGate {
    fn from(g: GateList) -> Self {
        SidebarGate {
            slug: g.slug,
            blocks: g.summary.map(|s| s.blocks as u32),
            progress: g.summary.map(|s| s.progress),
            steps: g
                .steps
                .into_iter()
                .map(|s| SidebarStep {
                    key: s.key,
                    status: s.status.into(),
                    title: None,
                })
                .collect(),
        }
    }
}

pub(crate) fn domain_status(s: BlockStatus) -> gate0::BlockStatus {
    match s {
        BlockStatus::NotStarted => gate0::BlockStatus::NotStarted,
        BlockStatus::InProgress => gate0::BlockStatus::InProgress,
        BlockStatus::Ready => gate0::BlockStatus::Ready,
        BlockStatus::Problem => gate0::BlockStatus::Problem,
        BlockStatus::NotRequired => gate0::BlockStatus::NotRequired,
    }
}

fn unit_status(s: guru_domain::unit_economics::Status) -> gate0::BlockStatus {
    use guru_domain::unit_economics::Status;
    match s {
        Status::NotStarted => gate0::BlockStatus::NotStarted,
        Status::InProgress => gate0::BlockStatus::InProgress,
        Status::Ready => gate0::BlockStatus::Ready,
    }
}

fn yandex_status(s: guru_domain::product_yandex::Status) -> ServiceStatus {
    use guru_domain::product_yandex::Status;
    match s {
        Status::NotStarted => ServiceStatus::NotStarted,
        Status::InProgress => ServiceStatus::InProgress,
        Status::Ready => ServiceStatus::Ready,
        Status::Problem => ServiceStatus::Problem,
        Status::NotNeeded => ServiceStatus::NotNeeded,
        Status::Recheck => ServiceStatus::Recheck,
    }
}

/// A card without a page for this product: «Не учитывать» on the card → not required, else not started.
fn card_level(decision: Option<Decision>) -> gate0::BlockStatus {
    if decision == Some(Decision::Excluded) {
        gate0::BlockStatus::NotRequired
    } else {
        gate0::BlockStatus::NotStarted
    }
}

/// (service id, status) of every ported Gate 2 company service, the input of `sidebar::traffic`; also read by the
/// report «Точка отсчёта».
pub(crate) async fn traffic_company(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
) -> ApiResult<Vec<(String, ServiceStatus)>> {
    let traffic = crate::routes::traffic_readiness::build(state, user, project_id).await?;
    Ok(traffic_units(&traffic))
}

/// (service id, status) of every Gate 2 service of one product, the product input of `sidebar::traffic`; also read
/// by the product report «Точка отсчёта».
pub(crate) async fn traffic_product(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    product: Uuid,
) -> ApiResult<Vec<(String, ServiceStatus)>> {
    let p = crate::routes::product_traffic::respond(state, user, project_id, product)
        .await?
        .0;
    Ok(p.services
        .iter()
        .map(|s| (s.id.clone(), s.status))
        .chain(
            p.yandex
                .services
                .iter()
                .map(|s| (s.id.clone(), yandex_status(s.status))),
        )
        .collect())
}

/// The Gate 2 company units of a built «Готовность к трафику» page.
pub(crate) fn traffic_units(
    traffic: &crate::routes::traffic_readiness::TrafficReadiness,
) -> Vec<(String, ServiceStatus)> {
    let mut company: Vec<(String, ServiceStatus)> = traffic
        .services
        .iter()
        .map(|s| (s.id.clone(), s.status))
        .collect();
    // «Яндекс Метрика · Компания» counts as the live units «счётчик» and «конверсионная цель».
    if let Some(m) = traffic
        .services
        .iter()
        .find(|s| s.id == guru_domain::metrika_company::SERVICE_ID)
    {
        let state = |id: &str| {
            m.sections
                .iter()
                .flat_map(|x| &x.steps)
                .find(|x| x.id == id)
                .map_or(guru_domain::traffic_services::StepState::NotStarted, |x| {
                    x.state
                })
        };
        let (counter, goal) = guru_domain::metrika_company::unit_statuses(state);
        company.push((guru_domain::metrika_company::COUNTER_UNIT.into(), counter));
        company.push((guru_domain::metrika_company::GOAL_UNIT.into(), goal));
    }
    company.push(("company-domain".into(), traffic.domain.status));
    company.push(("company-safety".into(), traffic.legal.status));
    company.push(("company-webmaster".into(), traffic.webmaster.status));
    company
}

async fn analytics_product(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    product_id: Uuid,
    audit: &crate::routes::site_audit::SiteAudit,
) -> ApiResult<AnalyticsProduct> {
    let page = if audit.product_card_products.contains(&product_id) {
        match audit.products.iter().find(|p| p.product_id == product_id) {
            Some(product) => ProductPage::CardSections(
                product
                    .sections
                    .iter()
                    .filter(|section| section.decision != Some(Decision::Excluded))
                    .map(|section| (section.section.key(), domain_status(section.status)))
                    .collect(),
            ),
            None => ProductPage::Card(card_level(audit.product_card_decision)),
        }
    } else {
        ProductPage::ServicePage(
            audit
                .services
                .iter()
                .find(|service| service.product_id == product_id)
                .map_or(card_level(audit.service_page_decision), |service| {
                    domain_status(service.status)
                }),
        )
    };
    let (demand, Json(comparison), economics) = tokio::try_join!(
        super::product_demand::build(state, user, project_id, product_id),
        super::product_comparison::build(state, user, project_id, product_id),
        super::unit_economics::view(state, user, project_id, product_id),
    )?;
    Ok(AnalyticsProduct {
        page,
        demand: domain_status(demand.status),
        comparison: domain_status(comparison.status),
        unit_economics: unit_status(economics.status),
    })
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GateProductReadiness {
    pub product_id: Uuid,
    /// Absent when the gate could not compute readiness for this product.
    pub status: Option<BlockStatus>,
}

/// A gate's product readiness for the project catalog, independent of the current selection.
#[utoipa::path(get, path = "/api/projects/{id}/gates/{gate}/product-readiness", tag = "gates",
    params(("id" = Uuid, Path), ("gate" = GateSlug, Path)),
    responses((status = 200, body = [GateProductReadiness]), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_gate_product_readiness(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, gate)): Path<(Uuid, GateSlug)>,
) -> ApiResult<Json<Vec<GateProductReadiness>>> {
    require_project(&state, &user, project_id).await?;
    if !matches!(
        gate,
        GateSlug::Analytics | GateSlug::TrafficReadiness | GateSlug::Implementation
    ) {
        return Err(ApiError::NotFound);
    }
    let products = guru_db::catalog::list_products(&state.pool, user.id, project_id).await?;
    if products.is_empty() {
        return Ok(Json(Vec::new()));
    }
    let audit = if gate == GateSlug::Analytics {
        Some(std::sync::Arc::new(
            super::site_audit::build(&state, &user, project_id).await?,
        ))
    } else {
        None
    };
    let mut rows = Vec::with_capacity(products.len());
    // Bound the concurrent reads from the canonical gate builders.
    let mut jobs = tokio::task::JoinSet::new();
    for product in products {
        if jobs.len() == 4
            && let Some(result) = jobs.join_next().await
        {
            rows.push(result.map_err(|error| {
                tracing::error!(%error, "product readiness task failed");
                ApiError::Internal(error.to_string())
            })?);
        }
        let state = state.clone();
        let user = user.clone();
        let audit = audit.clone();
        jobs.spawn(async move {
            let status = gate_product_readiness(
                &state,
                &user,
                project_id,
                product.id,
                gate,
                audit.as_deref(),
            )
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(%error, product_id = %product.id, "product readiness unavailable");
                None
            });
            GateProductReadiness {
                product_id: product.id,
                status,
            }
        });
    }
    while let Some(result) = jobs.join_next().await {
        rows.push(result.map_err(|error| {
            tracing::error!(%error, "product readiness task failed");
            ApiError::Internal(error.to_string())
        })?);
    }
    rows.sort_unstable_by_key(|row| row.product_id);
    Ok(Json(rows))
}

async fn gate_product_readiness(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    product_id: Uuid,
    gate: GateSlug,
    audit: Option<&super::site_audit::SiteAudit>,
) -> ApiResult<Option<BlockStatus>> {
    let units = match gate {
        GateSlug::Analytics => {
            let Some(audit) = audit else {
                return Ok(None);
            };
            sidebar::analytics_product_units(
                &analytics_product(state, user, project_id, product_id, audit).await?,
            )
        }
        GateSlug::TrafficReadiness => {
            let services = traffic_product(state, user, project_id, product_id).await?;
            let mut units = sidebar::traffic(&[], &services);
            units.retain(|unit| unit.status != gate0::BlockStatus::NotRequired);
            if units.is_empty() && !services.is_empty() {
                return Ok(Some(BlockStatus::NotRequired));
            }
            units
        }
        GateSlug::Implementation => sidebar::implementation_product_units(
            &implementation_product(state, user, project_id, product_id).await?,
        ),
        _ => return Ok(None),
    };
    Ok(sidebar::product_readiness(&units).map(BlockStatus::from))
}

/// Every unit status of one project context, gate by gate (the chosen product's units included): the input of the
/// sidebar and of the navigator (docs/domain/00 «Gate progress in the sidebar», 05 «Readiness of a step»).
pub(crate) struct Collected {
    pub disabled: std::collections::BTreeSet<String>,
    pub gate0: Vec<sidebar::Unit>,
    pub gate1: Vec<sidebar::Unit>,
    pub gate2: Vec<sidebar::Unit>,
    /// Gate 3: the company message, tools and blog, the selected product's message and campaigns.
    pub gate3: Vec<sidebar::Unit>,
    /// Gate 4: the six counted blocks over every campaign (the company card of the Gate 4 page).
    pub gate4: [gate0::BlockStatus; 6],
    /// The same six blocks over the selected product's campaigns.
    pub gate4_product: Option<[gate0::BlockStatus; 6]>,
    /// The built «Готовность к трафику» page (the navigator lists its steps not done).
    pub traffic: crate::routes::traffic_readiness::TrafficReadiness,
    /// The company 5A tools (the navigator reads their «Сервис»).
    pub tools: crate::routes::implementation_tools::CompanyTools,
    /// The company «Маркетинговая воронка 5A» stages, complete or not.
    pub company_complete: [bool; 5],
    pub tasks: Vec<guru_domain::journal::Task>,
    /// Statuses that exist but are not counted (the Gate 0 USP block; «Сравнение проектов · Компания» without
    /// answers).
    pub extra: Vec<(GateSlug, sidebar::Unit)>,
}

/// Reads the unit statuses with `selected` as the product whose units are included (`None`: company only).
pub(crate) async fn collect(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    selected: Option<Uuid>,
) -> ApiResult<Collected> {
    // Gate 0.
    let sp = crate::routes::starting_point::status(state, user, project_id).await?;
    let gate0_statuses: Vec<(gate0::Block, gate0::BlockStatus)> = gate0::Block::ALL
        .into_iter()
        .map(|b| {
            let status = if b == gate0::Block::Product {
                selected
                    .and_then(|id| sp.products.iter().find(|p| p.product_id == id))
                    .map_or(gate0::BlockStatus::NotStarted, |p| domain_status(p.status))
            } else {
                sp.blocks
                    .iter()
                    .find(|x| x.key == b.key())
                    .map_or(gate0::BlockStatus::NotStarted, |x| domain_status(x.status))
            };
            (b, status)
        })
        .collect();
    let gate0_units = sidebar::starting_point(&gate0_statuses);
    let mut extra: Vec<(GateSlug, sidebar::Unit)> = gate0_statuses
        .iter()
        .filter(|(b, _)| !b.counted())
        .map(|(b, s)| {
            let unit = sidebar::Unit::new(b.key(), sidebar::Owner::Company, *s);
            (GateSlug::StartingPoint, unit)
        })
        .collect();

    // Gate 1.
    // Independent builders: read them concurrently (the sidebar is refetched after every save).
    let (demand, comparison, audience, audit) = tokio::try_join!(
        crate::routes::demand::build(state, user, project_id),
        crate::routes::comparison::build(state, user, project_id),
        crate::routes::audience::build(state, user, project_id),
        crate::routes::site_audit::build(state, user, project_id),
    )?;
    let product = match selected {
        Some(id) => Some(analytics_product(state, user, project_id, id, &audit).await?),
        None => None,
    };
    if comparison.total == 0 {
        let status = domain_status(comparison.status);
        let unit = sidebar::Unit::new("company-comparison", sidebar::Owner::Company, status);
        extra.push((GateSlug::Analytics, unit));
    }
    let gate1_units = sidebar::analytics(&sidebar::Analytics {
        demand: domain_status(demand.status),
        comparison: (comparison.total > 0).then(|| domain_status(comparison.status)),
        audience: domain_status(audience.status),
        audit: audit
            .cards
            .iter()
            .map(|c| (c.card, domain_status(c.status)))
            .collect(),
        product,
    });

    // Load Gate 4 progress alongside Gate 2 readiness.
    let (traffic, evaluation) = tokio::try_join!(
        crate::routes::traffic_readiness::build(state, user, project_id),
        async {
            guru_db::evaluation::load_progress(&state.pool, user.id, project_id)
                .await
                .map_err(ApiError::from)
        },
    )?;
    let company = traffic_units(&traffic);
    let company: Vec<(&str, ServiceStatus)> =
        company.iter().map(|(k, s)| (k.as_str(), *s)).collect();
    let product_services: Vec<(String, ServiceStatus)> = match selected {
        Some(pid) => traffic_product(state, user, project_id, pid).await?,
        None => Vec::new(),
    };
    let mut gate2_units = sidebar::traffic(&company, &product_services);
    gate2_units.retain(|unit| unit.status != gate0::BlockStatus::NotRequired);

    // Gate 3.
    let tools = crate::routes::implementation_tools::view(state, user, project_id).await?;
    let gate3_units = implementation_units(state, user, project_id, selected, &tools).await?;

    // Gate 4: use the same readiness rules as the evaluation page.
    let disabled = super::marketing::disabled_for_project(state, user, project_id).await?;
    let evaluation_statuses = |product: Option<Uuid>| {
        let facts = super::evaluation_data::progress_facts(&evaluation, product, &disabled);
        evaluation_counted(&facts)
    };
    let gate4 = evaluation_statuses(None);
    let gate4_product = selected.map(|p| evaluation_statuses(Some(p)));

    // Gate 5: the company steps are the «Маркетинговая воронка 5A» stages.
    let funnel = crate::routes::forecasting::company_funnel(
        state,
        user,
        project_id,
        &sp,
        domain_status(comparison.status),
        &traffic,
    )
    .await?;
    let mut company_complete = [false; 5];
    for (slot, stage) in company_complete.iter_mut().zip(&funnel) {
        *slot = stage.complete;
    }

    // Reports: one unit per journal task.
    let tasks = crate::routes::journal::load(state, user, project_id).await?;
    Ok(Collected {
        disabled,
        gate0: gate0_units,
        gate1: gate1_units,
        gate2: gate2_units,
        gate3: gate3_units,
        gate4,
        gate4_product,
        traffic,
        tools,
        company_complete,
        tasks,
        extra,
    })
}

/// The six counted Gate 4 blocks in `sidebar::EVALUATION_BLOCKS` order.
fn evaluation_counted(facts: &guru_domain::evaluation_card::Facts) -> [gate0::BlockStatus; 6] {
    use guru_domain::evaluation_card as card;
    let mut out = [gate0::BlockStatus::NotStarted; 6];
    let counted = card::BLOCKS.into_iter().filter(|b| card::counted(*b));
    for (slot, block) in out.iter_mut().zip(counted) {
        *slot = card::status(block, facts);
    }
    out
}

/// Gate 3 units (00 «Gate progress in the sidebar»): the company message, the visible 5A tools and «Блог · Компания»;
/// with a product, its message and the campaigns its Gate 0 channels do not mark «Не требуется».
async fn implementation_units(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    selected: Option<Uuid>,
    tools: &crate::routes::implementation_tools::CompanyTools,
) -> ApiResult<Vec<sidebar::Unit>> {
    use guru_domain::implementation_message::Scope;
    let message =
        crate::routes::implementation::view(state, user, project_id, Scope::Company).await?;
    let blog = crate::routes::implementation_blog::view(state, user, project_id).await?;
    let product = match selected {
        Some(pid) => Some(implementation_product(state, user, project_id, pid).await?),
        None => None,
    };
    Ok(sidebar::implementation_units(&sidebar::Implementation {
        message: domain_status(message.status),
        tools: tools
            .groups
            .iter()
            .flat_map(|g| &g.tools)
            .map(|t| (t.tool, t.status))
            .collect(),
        blog: domain_status(blog.status),
        product,
    }))
}

async fn implementation_product(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
    pid: Uuid,
) -> ApiResult<sidebar::ImplementationProduct> {
    use guru_domain::implementation_message::Scope;
    use guru_domain::marketing::ToolStatus;
    use guru_domain::search_build::CampaignStatus;

    let (message, Json(paid), Json(vk)) = tokio::try_join!(
        super::implementation::view(state, user, project_id, Scope::Product(pid)),
        super::product_search::respond(state, user, project_id, pid),
        super::product_vk::respond(state, user, project_id, pid),
    )?;
    let shown = |key: &str| {
        paid.channels
            .iter()
            .find(|channel| channel.key == key)
            .is_none_or(|channel| channel.status != Some(ToolStatus::NotNeeded))
    };
    let search = match paid.search.status {
        CampaignStatus::NotStarted => gate0::BlockStatus::NotStarted,
        CampaignStatus::InProgress => gate0::BlockStatus::InProgress,
        CampaignStatus::ReadyToLaunch => gate0::BlockStatus::Ready,
    };
    let campaigns = [
        ("direct-rsya", domain_status(paid.rsya.status)),
        ("direct-master", domain_status(paid.master.status)),
        ("vk-target", domain_status(vk.target.status)),
        ("direct-search", search),
    ]
    .into_iter()
    .filter(|(key, _)| shown(key))
    // «Ретаргетинг · VK Реклама» is a static card: «Нет реализации».
    .chain(shown("vk-target").then_some(("vk-retargeting", gate0::BlockStatus::NotStarted)))
    .collect();
    Ok(sidebar::ImplementationProduct {
        message: domain_status(message.status),
        campaigns,
    })
}

impl Collected {
    /// The sidebar lists in navigation order.
    pub(crate) fn lists(&self, product_selected: bool) -> [GateList; 7] {
        [
            sidebar::from_units(GateSlug::StartingPoint, &self.gate0),
            sidebar::from_units(GateSlug::Analytics, &self.gate1),
            sidebar::from_units(GateSlug::TrafficReadiness, &self.gate2),
            sidebar::implementation(&self.gate3),
            sidebar::evaluation(self.gate4_product),
            sidebar::forecasting(product_selected, self.company_complete),
            sidebar::reports(&journal::sidebar_units(&self.tasks)),
        ]
    }
}

/// The sidebar gate list: per visible gate, K and X% over its counted units and the company-scope block list
/// (docs/domain/00-gates-overview.md «Gate progress in the sidebar», «Sidebar block lists»).
#[utoipa::path(get, path = "/api/projects/{id}/sidebar", tag = "gates", params(("id" = Uuid, Path)),
    responses((status = 200, body = [SidebarGate]), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_sidebar(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<Vec<SidebarGate>>> {
    require_project(&state, &user, project_id).await?;
    Ok(Json(sidebar_gates(&state, &user, project_id).await?))
}

/// The sidebar gate list of a project the caller can open (also the `structure` of the gate header exports).
pub(crate) async fn sidebar_gates(
    state: &AppState,
    user: &CurrentUser,
    project_id: Uuid,
) -> ApiResult<Vec<SidebarGate>> {
    // «Product» units are always the product chosen in the shared selector.
    let products = guru_db::catalog::list_products(&state.pool, user.id, project_id).await?;
    let selected = guru_db::product_selection::get(&state.pool, user.id, project_id)
        .await?
        .and_then(|r| r.product_id)
        .filter(|id| products.iter().any(|p| p.id == *id));
    let collected = collect(state, user, project_id, selected).await?;
    let tasks = &collected.tasks;
    let mut gates: Vec<SidebarGate> = collected
        .lists(selected.is_some())
        .into_iter()
        .map(SidebarGate::from)
        .collect();
    if let Some(reports) = gates.iter_mut().find(|g| g.slug == GateSlug::Reports) {
        for step in &mut reports.steps {
            let id = step.key.split_once(':').map(|(_, id)| id);
            step.title = tasks
                .iter()
                .find(|t| Some(t.id.to_string().as_str()) == id)
                .map(|t| t.task.clone());
        }
    }
    Ok(gates)
}
