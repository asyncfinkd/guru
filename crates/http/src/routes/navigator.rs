//! «Навигатор» (docs/domain/05-navigator.md): the goal catalog with every step's readiness read from the sidebar's
//! unit statuses, and the quick routes «Компания целиком» / «Продукт или услуга целиком».

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use guru_domain::GateSlug;
use guru_domain::navigator::missing::{Item, Missing, Note, Source};
use guru_domain::navigator::{self, Level, PathStep, Sources, StepState};
use guru_domain::sidebar::{Owner, Unit};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::gates::collect;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new().route("/projects/{id}/navigator", get(get_navigator))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct NavigatorQuery {
    /// The product of the Продукт/Услуга routes; omitted → product routes and the product path are `null`.
    pub product_id: Option<Uuid>,
}

/// How a step counts.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = NavigatorStepState)]
pub enum NavigatorStepState {
    /// «Выполнено»: every source unit is «Готово» / «Не требуется».
    Done,
    /// A required step not done yet.
    Open,
    /// Shown and linked; no source status, so it neither counts nor blocks.
    NoSource,
    /// The destination is not in this build (`reason`).
    Unavailable,
}

impl From<StepState> for NavigatorStepState {
    fn from(s: StepState) -> Self {
        match s {
            StepState::Done => NavigatorStepState::Done,
            StepState::Open => NavigatorStepState::Open,
            StepState::NoSource => NavigatorStepState::NoSource,
            StepState::Unavailable => NavigatorStepState::Unavailable,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorRouteStep)]
pub struct NavigatorRouteStep {
    /// The action («Заполнить базовые сведения»).
    pub title: String,
    /// `null`: «Gate 0–3, исходный блок» (the user picks «Исходный гейт»).
    pub gate: Option<GateSlug>,
    /// The block address as the catalog writes it.
    pub block: String,
    /// «Проверка».
    pub check: Option<String>,
    /// «Внешний шаг».
    pub external: bool,
    pub state: NavigatorStepState,
    /// The source status shown with the step.
    pub status: Option<BlockStatus>,
    /// What the deep link opens: a sidebar unit key of `gate` or a navigator block key (`plan`, `tool:vk_ads`, …).
    pub open: Option<String>,
    /// Why the step is unavailable or has no status.
    pub reason: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorRoute)]
pub struct NavigatorRoute {
    pub outcome: String,
    /// «Что требует доработки».
    pub gaps: Vec<String>,
    pub steps: Vec<NavigatorRouteStep>,
    /// «Выполнено X из Y» over the steps with a source status.
    pub done: u32,
    pub total: u32,
    /// The current required step (index); `null` when none is open.
    pub current: Option<u32>,
    /// The progress bar, 0–100.
    pub percent: u8,
    /// «Маршрут завершён».
    pub complete: bool,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorGoal)]
pub struct NavigatorGoal {
    pub key: String,
    pub title: String,
    /// The subgroup inside «Практическая реализация».
    pub group: Option<String>,
    pub company: NavigatorRoute,
    /// `null` without `product_id`.
    pub product: Option<NavigatorRoute>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorDirection)]
pub struct NavigatorDirection {
    pub key: String,
    pub title: String,
    pub goals: Vec<NavigatorGoal>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorPathStep)]
pub struct NavigatorPathStep {
    pub gate: GateSlug,
    /// The sidebar unit key.
    pub key: String,
    pub status: BlockStatus,
    /// A journal task's «Название» (other steps are titled by key).
    pub title: Option<String>,
}

/// A quick route over one scope.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorPath)]
pub struct NavigatorPath {
    pub steps: Vec<NavigatorPathStep>,
    pub done: u32,
    pub total: u32,
    pub percent: u8,
    /// «Следующее действие» (index).
    pub next: Option<u32>,
    /// «Взвешенная готовность к запуску по предполётным шагам этой области», 0–100.
    pub launch_readiness: u8,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorUnitRef)]
pub struct NavigatorUnitRef {
    pub gate: GateSlug,
    pub key: String,
}

/// A note shown instead of «Не хватает:».
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = NavigatorMissingNote)]
pub enum NavigatorMissingNote {
    /// «Всё заполнено».
    AllFilled,
    /// «Не требуется».
    NotRequired,
    /// «Нет поля для заполнения: нужно решение».
    NeedsDecision,
    /// «Отмечено «Реализовано»».
    FooterImplemented,
    /// «Отмечено «Не учитывать»».
    FooterExcluded,
    /// «Решение по футеру не выбрано.» + «Выберите «Реализовано» или «Не учитывать»».
    FooterUndecided,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = NavigatorMissingKind)]
pub enum NavigatorMissingKind {
    /// «Заполните поле …» / «Проверьте поле …» (or the field's own label): `field`, `filled`.
    Field,
    /// «Шаг NN: <title>»: `step`, `number`, `title`.
    Step,
    /// «Проверить сайт: получить актуальный результат автоматически».
    SiteCheck,
    /// «Заполните блок».
    Block,
}

/// One line of «Не хватает:»; the web opens the block and focuses the field or step.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorMissingItem)]
pub struct NavigatorMissingItem {
    pub kind: NavigatorMissingKind,
    /// The field key (`functional`, `service`, …): the page marks it `data-field`.
    pub field: Option<String>,
    /// The field already has a value («Проверьте поле»).
    pub filled: bool,
    /// The step id (its element id on the gate page derives from it).
    pub step: Option<String>,
    pub number: Option<u32>,
    pub title: Option<String>,
}

/// «Что мешает готовности · Не хватает:» / «Что заполнить» of one quick-route step (05 «What blocks readiness»).
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = NavigatorMissing)]
pub struct NavigatorMissing {
    pub gate: GateSlug,
    /// The unit key.
    pub key: String,
    /// A step of «Продукт или услуга целиком» (else «Компания целиком»).
    pub product: bool,
    pub note: Option<NavigatorMissingNote>,
    /// Every line; the panel shows the first three and «и ещё N групп».
    pub items: Vec<NavigatorMissingItem>,
    /// «Что мешает готовности» (shown open) rather than «Что заполнить».
    pub blocking: bool,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = Navigator)]
pub struct Navigator {
    pub directions: Vec<NavigatorDirection>,
    /// «Компания целиком».
    pub company_path: NavigatorPath,
    /// «Продукт или услуга целиком»; `null` without `product_id`.
    pub product_path: Option<NavigatorPath>,
    /// «Вне расчёта»: units of mixed ownership.
    pub out_of_scope: Vec<NavigatorUnitRef>,
    /// What keeps each quick-route step of Gates 0–3 from «Готово» (company and product steps).
    pub missing: Vec<NavigatorMissing>,
}

fn route(
    r: &navigator::Route,
    sources: &Sources,
    disabled: &std::collections::BTreeSet<String>,
) -> NavigatorRoute {
    use navigator::Target::Units;
    let active_pair = |both, first, second, first_tool, second_tool| match (
        disabled.contains(first_tool),
        disabled.contains(second_tool),
    ) {
        (false, false) => Some(Units(both)),
        (false, true) => Some(Units(first)),
        (true, false) => Some(Units(second)),
        (true, true) => None,
    };
    let steps: Vec<_> = r
        .steps
        .iter()
        .filter_map(|s| {
            let target = match s.target {
                Units(both @ ["company-ga4", "company-google-ads"]) => active_pair(
                    both,
                    &["company-ga4"],
                    &["company-google-ads"],
                    "google_analytics",
                    "google_ads",
                )?,
                Units(both @ ["company-vk-ads", "company-meta-ads"]) => active_pair(
                    both,
                    &["company-vk-ads"],
                    &["company-meta-ads"],
                    "vk_ads",
                    "meta_ads",
                )?,
                navigator::Target::Missing(_)
                    if s.block == "Общий счётчик или пиксель"
                        && disabled.contains("google_analytics")
                        && disabled.contains("meta_ads") =>
                {
                    return None;
                }
                target => target,
            };
            Some(navigator::Step { target, ..*s })
        })
        .collect();
    let resolved: Vec<navigator::Resolved> = steps
        .iter()
        .map(|s| navigator::resolve(s, sources))
        .collect();
    let states: Vec<StepState> = resolved.iter().map(|x| x.state).collect();
    let p = navigator::progress(&states);
    NavigatorRoute {
        outcome: r.outcome.to_owned(),
        gaps: r.gaps.iter().map(|g| (*g).to_owned()).collect(),
        steps: steps
            .into_iter()
            .zip(resolved)
            .map(|(s, x)| NavigatorRouteStep {
                title: s.title.to_owned(),
                gate: s.gate,
                block: s.block.to_owned(),
                check: s.check.map(str::to_owned),
                external: s.external,
                state: x.state.into(),
                status: x.status.map(Into::into),
                open: x.open,
                reason: x.reason.map(str::to_owned),
            })
            .collect(),
        done: p.done as u32,
        total: p.total as u32,
        current: p.current.map(|c| c as u32),
        percent: p.percent,
        complete: p.complete,
    }
}

fn path(steps: Vec<PathStep>, tasks: &[guru_domain::journal::Task]) -> NavigatorPath {
    let c = navigator::completion(&steps);
    NavigatorPath {
        done: c.done as u32,
        total: c.total as u32,
        percent: c.percent,
        next: navigator::next(&steps).map(|i| i as u32),
        launch_readiness: navigator::launch_readiness(&steps),
        steps: steps
            .into_iter()
            .map(|s| {
                let title = (s.gate == GateSlug::Reports)
                    .then(|| {
                        let id = s.key.split_once(':').map(|(_, id)| id);
                        tasks
                            .iter()
                            .find(|t| Some(t.id.to_string().as_str()) == id)
                            .map(|t| t.task.clone())
                    })
                    .flatten();
                NavigatorPathStep {
                    gate: s.gate,
                    key: s.key,
                    status: s.status.into(),
                    title,
                }
            })
            .collect(),
    }
}

/// The navigator for one project context: the catalog routes with each step's readiness from the same unit statuses
/// as the sidebar (docs/domain/05-navigator.md), the quick routes and «Вне расчёта». Reading it changes nothing.
#[utoipa::path(get, path = "/api/projects/{id}/navigator", tag = "gates", params(("id" = Uuid, Path), NavigatorQuery),
    responses((status = 200, body = Navigator), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn get_navigator(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Query(q): Query<NavigatorQuery>,
) -> ApiResult<Json<Navigator>> {
    require_project(&state, &user, project_id).await?;
    if let Some(pid) = q.product_id {
        let products = guru_db::catalog::list_products(&state.pool, user.id, project_id).await?;
        if !products.iter().any(|p| p.id == pid) {
            return Err(ApiError::validation("product_id", "Продукт не найден."));
        }
    }
    let product = q.product_id.is_some();
    let c = collect(&state, &user, project_id, q.product_id).await?;
    let lists = c.lists(product);

    // Every unit with its gate, in navigation order; Gate 5 adds the company steps (stages + «Прогноз»).
    let mut units: Vec<(GateSlug, Unit)> = Vec::new();
    for (gate, list) in [
        (GateSlug::StartingPoint, &c.gate0),
        (GateSlug::Analytics, &c.gate1),
        (GateSlug::TrafficReadiness, &c.gate2),
    ] {
        units.extend(list.iter().map(|u| (gate, u.clone())));
    }
    units.extend(
        c.gate3
            .iter()
            .map(|u| (GateSlug::Implementation, u.clone())),
    );
    // Gate 4: the six blocks over the company card's data; a product reads its own campaigns.
    let evaluation = |owner, statuses: [guru_domain::gate0::BlockStatus; 6]| {
        guru_domain::sidebar::EVALUATION_BLOCKS
            .into_iter()
            .zip(statuses)
            .map(move |(k, s)| (GateSlug::Evaluation, Unit::new(k, owner, s)))
    };
    units.extend(evaluation(Owner::Company, c.gate4));
    if let Some(statuses) = c.gate4_product {
        units.extend(evaluation(Owner::Product, statuses));
    }
    let forecasting = &lists[5];
    units.extend(forecasting.steps.iter().map(|s| {
        let unit = Unit::new(s.key.clone(), Owner::Company, s.status);
        (GateSlug::Forecasting, unit)
    }));
    if product {
        // The product journey's stages (as the sidebar counts them) and its «Прогноз».
        units.extend(
            guru_domain::sidebar::STAGES
                .iter()
                .map(|k| (*k, guru_domain::gate0::BlockStatus::Problem))
                .chain([("forecast", guru_domain::gate0::BlockStatus::NotStarted)])
                .map(|(k, s)| (GateSlug::Forecasting, Unit::new(k, Owner::Product, s))),
        );
    }

    let vk_ads = c
        .traffic
        .services
        .iter()
        .find(|s| {
            s.id == "company-vk-ads"
                && s.status != guru_domain::traffic_services::ServiceStatus::NotNeeded
        })
        .map(|s| {
            (
                GateSlug::TrafficReadiness,
                Unit::new(
                    &s.id,
                    Owner::Company,
                    guru_domain::sidebar::service_status(s.status),
                ),
            )
        });
    let company_sources = Sources {
        units: units
            .iter()
            .filter(|(_, u)| u.owner != Owner::Product)
            .cloned()
            .chain(c.extra.iter().cloned())
            .chain(vk_ads.iter().cloned())
            .collect(),
    };
    // Product routes may name company blocks (e.g. «Google Ads · конверсии»); Gate 4 blocks and Gate 5 stages are the
    // product's own.
    let product_sources = Sources {
        units: units
            .iter()
            .filter(|(g, u)| {
                !(matches!(g, GateSlug::Evaluation | GateSlug::Forecasting)
                    && u.owner == Owner::Company)
            })
            .cloned()
            .chain(c.extra.iter().cloned())
            .chain(vk_ads.iter().cloned())
            .collect(),
    };

    let active_goal = |key| {
        let tool = match key {
            "webmaster" => "yandex_organic",
            "gsc" => "google_organic",
            "ybusiness" => "yandex_business",
            "gbp" => "google_business",
            "direct" => "yandex_search",
            "rsya" => "yandex_rsya",
            "gsearch" => "google_search",
            "display" => "google_display",
            "gyoutube" => "youtube_video",
            "vkads" => "vk_ads",
            "tgads" => "telegram_ads",
            "seeds" => "telegram_seeding",
            "meta" => "meta_ads",
            "vksmm" => "vk_content",
            "tgsmm" => "telegram_content",
            "instagram" => "instagram_content",
            "facebook" => "facebook_content",
            _ => return true,
        };
        !c.disabled.contains(tool)
    };
    let directions = navigator::directions()
        .iter()
        .map(|d| NavigatorDirection {
            key: d.key.to_owned(),
            title: d.title.to_owned(),
            goals: d
                .goals
                .iter()
                .filter(|goal| active_goal(goal.key))
                .map(|g| NavigatorGoal {
                    key: g.key.to_owned(),
                    title: g.title.to_owned(),
                    group: g.group.map(str::to_owned),
                    company: route(g.route(Level::Company), &company_sources, &c.disabled),
                    product: product
                        .then(|| route(g.route(Level::Product), &product_sources, &c.disabled)),
                })
                .collect(),
        })
        .collect();

    let product_units: Vec<(GateSlug, Unit)> = units
        .iter()
        .filter(|(_, u)| u.owner == Owner::Product)
        .cloned()
        .collect();
    let company_path = navigator::company_path(&lists);
    let product_path = navigator::product_path(&product_units);
    let sources = MissingSources::load(&state, &user, project_id, q.product_id, &c).await?;
    let mut missing = Vec::new();
    for (steps, is_product) in [(&company_path, false), (&product_path, true)] {
        if is_product && !product {
            continue;
        }
        for s in steps.iter().filter(|s| {
            matches!(
                s.gate,
                GateSlug::StartingPoint
                    | GateSlug::Analytics
                    | GateSlug::TrafficReadiness
                    | GateSlug::Implementation
            )
        }) {
            let m = navigator::missing::missing(s.status, sources.source(s.gate, &s.key));
            missing.push(missing_view(s, is_product, &m));
        }
    }
    Ok(Json(Navigator {
        directions,
        company_path: path(company_path, &c.tasks),
        product_path: product.then(|| path(product_path, &c.tasks)),
        out_of_scope: navigator::out_of_scope(&units)
            .into_iter()
            .map(|(gate, key)| NavigatorUnitRef { gate, key })
            .collect(),
        missing,
    }))
}

fn missing_view(s: &PathStep, product: bool, m: &Missing) -> NavigatorMissing {
    let note = m.note.map(|n| match n {
        Note::AllFilled => NavigatorMissingNote::AllFilled,
        Note::NotRequired => NavigatorMissingNote::NotRequired,
        Note::NeedsDecision => NavigatorMissingNote::NeedsDecision,
        Note::FooterImplemented => NavigatorMissingNote::FooterImplemented,
        Note::FooterExcluded => NavigatorMissingNote::FooterExcluded,
        Note::FooterUndecided => NavigatorMissingNote::FooterUndecided,
    });
    let empty = |kind| NavigatorMissingItem {
        kind,
        field: None,
        filled: false,
        step: None,
        number: None,
        title: None,
    };
    NavigatorMissing {
        gate: s.gate,
        key: s.key.clone(),
        product,
        note,
        blocking: m.blocking(s.status),
        items: m
            .items
            .iter()
            .map(|i| match i {
                Item::Field { field, filled } => NavigatorMissingItem {
                    field: Some((*field).to_owned()),
                    filled: *filled,
                    ..empty(NavigatorMissingKind::Field)
                },
                Item::Step { id, number, title } => NavigatorMissingItem {
                    step: Some(id.clone()),
                    number: Some(*number as u32),
                    title: Some(title.clone()),
                    ..empty(NavigatorMissingKind::Step)
                },
                Item::SiteCheck => empty(NavigatorMissingKind::SiteCheck),
                Item::Block => empty(NavigatorMissingKind::Block),
            })
            .collect(),
    }
}

/// (step id, title, done) of a service's steps in page order.
type ServiceSteps = Vec<(String, String, bool)>;

/// What the gaps of the Gate 0–3 steps are read from (05 «What blocks readiness»).
struct MissingSources {
    goal: Vec<(&'static str, bool)>,
    brand: Vec<(&'static str, bool)>,
    positioning: Vec<(&'static str, bool)>,
    /// Company Gate 2 services with their steps.
    services: Vec<(String, ServiceSteps)>,
    /// The selected product's Gate 2 services with their steps.
    product_services: Vec<(String, ServiceSteps)>,
    /// Company tools with a «Сервис» field: unit key → filled.
    service_fields: Vec<(String, bool)>,
}

fn filled(v: &Option<String>) -> bool {
    v.as_deref().is_some_and(|s| !s.trim().is_empty())
}

const GOAL_FIELDS: [&str; 6] = [
    "description",
    "metric",
    "target_value",
    "deadline",
    "budget",
    "allowed_cost",
];

impl MissingSources {
    async fn load(
        state: &AppState,
        user: &CurrentUser,
        project_id: Uuid,
        product: Option<Uuid>,
        c: &crate::routes::gates::Collected,
    ) -> ApiResult<Self> {
        use guru_domain::traffic_services::StepState;
        let pool = &state.pool;
        // «Цель проекта и ограничения»: the primary goal's six fields (a project without goals shows an empty one).
        let goals = guru_db::goals::list(pool, user.id, project_id).await?;
        let active: Vec<_> = goals.iter().filter(|g| g.archived_at.is_none()).collect();
        let goal = match active.iter().find(|g| g.is_primary) {
            Some(g) => {
                let f = crate::routes::goals::fields_of(g);
                GOAL_FIELDS
                    .into_iter()
                    .zip([
                        f.description.is_some(),
                        f.metric.is_some(),
                        f.target_value.is_some(),
                        f.deadline.is_some(),
                        f.budget.is_some(),
                        f.allowed_cost.is_some(),
                    ])
                    .collect()
            }
            None if active.is_empty() => GOAL_FIELDS.map(|f| (f, false)).to_vec(),
            None => Vec::new(),
        };
        let b = guru_db::brand::get(pool, user.id, project_id).await?;
        let brand = vec![
            (
                "functional",
                b.as_ref().is_some_and(|x| filled(&x.functional)),
            ),
            ("higher", b.as_ref().is_some_and(|x| filled(&x.higher))),
            ("unified", b.as_ref().is_some_and(|x| filled(&x.unified))),
        ];
        let p = guru_db::positioning::get(pool, user.id, project_id).await?;
        let positioning = vec![
            ("category", p.as_ref().is_some_and(|x| filled(&x.category))),
            (
                "key_difference",
                p.as_ref().is_some_and(|x| filled(&x.key_difference)),
            ),
            ("basis", p.as_ref().is_some_and(|x| filled(&x.basis))),
            ("unified", p.as_ref().is_some_and(|x| filled(&x.unified))),
        ];
        let done = |s: StepState| matches!(s, StepState::Ready | StepState::NotNeeded);
        let titled = |title: &String, what: &String| {
            if title.is_empty() {
                what.clone()
            } else {
                title.clone()
            }
        };
        let t = &c.traffic;
        let mut services: Vec<(String, ServiceSteps)> = t
            .services
            .iter()
            .filter(|svc| svc.status != guru_domain::traffic_services::ServiceStatus::NotNeeded)
            .map(|svc| {
                let steps = svc
                    .sections
                    .iter()
                    .flat_map(|x| &x.steps)
                    .map(|st| (st.id.clone(), titled(&st.title, &st.what), done(st.state)))
                    .collect();
                (svc.id.clone(), steps)
            })
            .collect();
        services.push((
            "company-safety".into(),
            t.legal
                .sections
                .iter()
                .flat_map(|x| &x.steps)
                .map(|st| (st.id.clone(), st.what.clone(), done(st.state)))
                .collect(),
        ));
        let product_services = match product {
            Some(pid) => crate::routes::product_traffic::respond(state, user, project_id, pid)
                .await?
                .0
                .services
                .iter()
                .filter(|svc| svc.status != guru_domain::traffic_services::ServiceStatus::NotNeeded)
                .map(|svc| {
                    let steps = svc
                        .sections
                        .iter()
                        .flat_map(|x| &x.steps)
                        .map(|st| (st.id.clone(), titled(&st.title, &st.what), st.ready))
                        .collect();
                    (svc.id.clone(), steps)
                })
                .collect(),
            None => Vec::new(),
        };
        let service_fields = c
            .tools
            .groups
            .iter()
            .flat_map(|g| &g.tools)
            .filter(|t| t.choose_service)
            .map(|t| (guru_domain::sidebar::tool_unit(t.tool), filled(&t.service)))
            .collect();
        Ok(MissingSources {
            goal,
            brand,
            positioning,
            services,
            product_services,
            service_fields,
        })
    }

    /// The source of one step's gaps. Blocks without a field-level list in this build say «Заполните блок», as live
    /// does for Базовые сведения, Сегментация, Оффер, the Метрика / Вебмастер / Директ / VK services and most pages.
    fn source(&self, gate: GateSlug, key: &str) -> Source {
        let steps = |list: &[(String, ServiceSteps)]| {
            list.iter()
                .find(|(id, _)| id == key)
                .map_or(Source::Block, |(_, s)| Source::Steps(s.clone()))
        };
        match (gate, key) {
            (GateSlug::StartingPoint, "project-goal") if !self.goal.is_empty() => {
                Source::Fields(self.goal.clone())
            }
            (GateSlug::StartingPoint, "brand-purpose") => Source::Fields(self.brand.clone()),
            (GateSlug::StartingPoint, "positioning") => Source::Fields(self.positioning.clone()),
            (GateSlug::Analytics, "site-audit:footer") => Source::Footer,
            (GateSlug::TrafficReadiness, "company-domain") => Source::SiteCheck,
            (
                GateSlug::TrafficReadiness,
                "company-counter"
                | "company-goal"
                | "company-webmaster"
                | "company-yandex-direct"
                | "company-vk",
            ) => Source::Block,
            (GateSlug::TrafficReadiness, k) if k.starts_with("product-") => {
                steps(&self.product_services)
            }
            (GateSlug::TrafficReadiness, _) => steps(&self.services),
            (GateSlug::Implementation, "message" | "product-message" | "vk-retargeting") => {
                Source::Decision
            }
            (GateSlug::Implementation, k) if k.starts_with("tool:") => {
                match self.service_fields.iter().find(|(u, _)| u == k) {
                    Some((_, filled)) => Source::Control {
                        field: "service",
                        filled: *filled,
                    },
                    None => Source::Decision,
                }
            }
            _ => Source::Block,
        }
    }
}
