//! «Навигатор» (docs/domain/05-navigator.md; canonical catalog: docs/domain/navigator-spec.md §5).
//!
//! Two parts, both pure:
//! - the **goal catalog**: 3 directions → 38 goals → a Компания and a Продукт/Услуга route each (76 routes, 230
//!   steps), every step resolved to a source in this build ([`Target`]) and its readiness read from the same unit
//!   statuses the sidebar counts ([`Sources`]);
//! - the **quick routes** («Быстрые маршруты»): «Компания целиком» and «Продукт или услуга целиком» are the sidebar's
//!   units of one scope in gate order (legacy `nowGuideScopeModel`), with «Выполнено N из M · X%», «Следующее
//!   действие» and «Вне расчёта» (units of mixed ownership).
//!
//! Readiness never comes from the navigator itself: opening or viewing a step confirms nothing.

mod catalog;
pub mod missing;

use crate::gate::GateSlug;
use crate::gate0::{self, BlockStatus};
use crate::sidebar::{GateList, Owner, Unit};

// ---------- Catalog model ----------

/// Where a catalog step leads in this build and what makes it done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// Source units of the step's gate (sidebar unit keys); the step is done when every one is «Готово» or «Не
    /// требуется». A key ending in `*` is a prefix (`site-audit:*`); `product-page` is the selected product's
    /// «Карточка товара» sections or «Страница услуги».
    Units(&'static [&'static str]),
    /// A native block with no readiness status of its own (the key names it for the deep link). Shown and linked;
    /// it does not count and does not block («Без статуса источника»).
    Block(&'static str),
    /// The hypothesis' source block in Gate 0–3: the user picks «Исходный гейт» in the navigator. No status.
    SourceGate,
    /// The destination does not exist in this build; the reason is shown. Never counted, never done.
    Missing(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// The action, a verb («Заполнить базовые сведения»).
    pub title: &'static str,
    /// `None`: «Gate 0–3, исходный блок».
    pub gate: Option<GateSlug>,
    /// The block address as the catalog writes it («Базовые сведения → Платформа»).
    pub block: &'static str,
    /// «Проверка».
    pub check: Option<&'static str>,
    /// «Внешний шаг»: done in an external service and checked against an existing source.
    pub external: bool,
    pub target: Target,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    /// The level's result description.
    pub outcome: &'static str,
    pub steps: &'static [Step],
    /// «Что требует доработки»: known gaps, informational, never steps.
    pub gaps: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Goal {
    /// Stable key (`business`, `market`, …).
    pub key: &'static str,
    pub title: &'static str,
    /// The subgroup inside «Практическая реализация».
    pub group: Option<&'static str>,
    pub company: Route,
    pub product: Route,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Direction {
    pub key: &'static str,
    pub title: &'static str,
    pub goals: &'static [Goal],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Company,
    Product,
}

impl Goal {
    pub fn route(&self, level: Level) -> &Route {
        match level {
            Level::Company => &self.company,
            Level::Product => &self.product,
        }
    }
}

/// The three directions in order.
pub fn directions() -> &'static [Direction] {
    &catalog::DIRECTIONS
}

pub fn goal(key: &str) -> Option<&'static Goal> {
    catalog::DIRECTIONS
        .iter()
        .flat_map(|d| d.goals)
        .find(|g| g.key == key)
}

/// Every unit key a catalog step may name, per gate (the sidebar's units of both scopes, plus the Gate 0 USP block
/// and «Сравнение проектов · Компания», which have statuses but are not always counted).
pub fn known_unit(gate: GateSlug, key: &str) -> bool {
    use crate::site_audit::AuditCard;
    match gate {
        GateSlug::StartingPoint => gate0::Block::ALL.iter().any(|b| b.key() == key),
        GateSlug::Analytics => {
            [
                "company-demand",
                "company-comparison",
                "target-audience",
                "product-page",
                "product-demand",
                "product-comparison",
                "unit-economics",
                "site-audit:*",
            ]
            .contains(&key)
                || key
                    .strip_prefix("site-audit:")
                    .is_some_and(|k| AuditCard::ALL.iter().any(|c| c.key() == k))
        }
        GateSlug::TrafficReadiness => {
            crate::sidebar::TRAFFIC_COMPANY_ORDER.contains(&key)
                || [
                    crate::vk_company::ADS_ID,
                    crate::product_traffic::LANDING_ID,
                    crate::product_traffic::LEAD_ID,
                    crate::product_traffic::VK_ID,
                    crate::product_yandex::METRIKA_ID,
                    crate::product_yandex::WEBMASTER_ID,
                    crate::product_yandex::DIRECT_ID,
                ]
                .contains(&key)
        }
        GateSlug::Implementation => {
            ["message", "blog", "product-message"].contains(&key)
                || crate::sidebar::IMPLEMENTATION_CAMPAIGNS.contains(&key)
                || crate::sidebar::IMPLEMENTATION_TOOL_ORDER
                    .iter()
                    .any(|t| crate::sidebar::tool_unit(*t) == key)
        }
        GateSlug::Evaluation => crate::sidebar::EVALUATION_BLOCKS.contains(&key),
        GateSlug::Forecasting => crate::sidebar::STAGES.contains(&key) || key == "forecast",
        _ => false,
    }
}

// ---------- Readiness of catalog steps ----------

/// The unit statuses of one project context (the selected product's units included), gate by gate.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sources {
    pub units: Vec<(GateSlug, Unit)>,
}

impl Sources {
    fn matching(&self, gate: GateSlug, pattern: &str) -> Vec<&Unit> {
        self.units
            .iter()
            .filter(|(g, _)| *g == gate)
            .map(|(_, u)| u)
            .filter(|u| matches(pattern, &u.key))
            .collect()
    }
}

fn matches(pattern: &str, key: &str) -> bool {
    if pattern == "product-page" {
        return key == "product-card" || key.starts_with("product-card:") || key == "service-page";
    }
    match pattern.strip_suffix('*') {
        Some(prefix) => key.starts_with(prefix),
        None => key == pattern,
    }
}

fn done(s: BlockStatus) -> bool {
    matches!(s, BlockStatus::Ready | BlockStatus::NotRequired)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    /// Every source unit is «Готово» / «Не требуется».
    Done,
    /// Has a source status and is not done yet: a required step.
    Open,
    /// A native block without a status, the hypothesis' source gate, or a source unit absent in this context.
    NoSource,
    /// The destination is not in this build.
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub state: StepState,
    /// The source status shown with the step (the first unit not done; «Готово» when all are).
    pub status: Option<BlockStatus>,
    /// The unit (or block) the deep link opens: the first source unit not done, else the first.
    pub open: Option<String>,
    pub reason: Option<&'static str>,
}

/// Navigator «Readiness of a step»: a step is done only by its source units; viewing or opening confirms nothing.
pub fn resolve(step: &Step, sources: &Sources) -> Resolved {
    let none = |state, open: Option<&str>, reason| Resolved {
        state,
        status: None,
        open: open.map(str::to_owned),
        reason,
    };
    match (step.target, step.gate) {
        (Target::Missing(reason), _) => none(StepState::Unavailable, None, Some(reason)),
        (Target::Block(key), _) => none(StepState::NoSource, Some(key), None),
        (Target::SourceGate, _) | (Target::Units(_), None) => none(StepState::NoSource, None, None),
        (Target::Units(patterns), Some(gate)) => {
            let mut units: Vec<&Unit> = Vec::new();
            for p in patterns {
                let found = sources.matching(gate, p);
                if found.is_empty() {
                    return none(
                        StepState::NoSource,
                        Some(patterns[0].trim_end_matches('*').trim_end_matches(':')),
                        Some(NO_UNIT),
                    );
                }
                units.extend(found);
            }
            match units.iter().find(|u| !done(u.status)) {
                Some(u) => Resolved {
                    state: StepState::Open,
                    status: Some(u.status),
                    open: Some(u.key.clone()),
                    reason: None,
                },
                None => Resolved {
                    state: StepState::Done,
                    status: Some(BlockStatus::Ready),
                    open: Some(units[0].key.clone()),
                    reason: None,
                },
            }
        }
    }
}

const NO_UNIT: &str = "У блока нет статуса в этом контексте.";

/// «Выполнено X из Y» over the steps that have a source status; the current step is the first required step not
/// done (later steps are visible but «Далее» does not pass it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub done: usize,
    pub total: usize,
    pub current: Option<usize>,
    /// The bar: round(100 · done / total), 0 without steps.
    pub percent: u8,
    /// «Маршрут завершён»: every applicable required step is confirmed (and there is at least one).
    pub complete: bool,
}

pub fn progress(states: &[StepState]) -> Progress {
    let total = states
        .iter()
        .filter(|s| matches!(s, StepState::Done | StepState::Open))
        .count();
    let done = states.iter().filter(|s| **s == StepState::Done).count();
    let current = states.iter().position(|s| *s == StepState::Open);
    Progress {
        done,
        total,
        current,
        percent: round_percent(done, total),
        complete: total > 0 && current.is_none(),
    }
}

/// Whether the route may show step `index`: anything up to the current required step (all when none is open).
pub fn reachable(p: &Progress, index: usize) -> bool {
    p.current.is_none_or(|c| index <= c)
}

// ---------- Quick routes («Компания целиком», «Продукт или услуга целиком») ----------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathStep {
    pub gate: GateSlug,
    pub key: String,
    pub status: BlockStatus,
}

/// «Компания целиком»: the sidebar's company steps, gate by gate in navigation order.
pub fn company_path(lists: &[GateList]) -> Vec<PathStep> {
    lists
        .iter()
        .flat_map(|l| {
            l.steps.iter().map(|s| PathStep {
                gate: l.slug,
                key: s.key.clone(),
                status: s.status,
            })
        })
        .collect()
}

/// «Продукт или услуга целиком»: the selected product's units, gate by gate.
pub fn product_path(units: &[(GateSlug, Unit)]) -> Vec<PathStep> {
    units
        .iter()
        .filter(|(_, u)| u.owner == Owner::Product)
        .map(|(g, u)| PathStep {
            gate: *g,
            key: u.key.clone(),
            status: u.status,
        })
        .collect()
}

/// «Вне расчёта»: units of mixed ownership, listed in no scope.
pub fn out_of_scope(units: &[(GateSlug, Unit)]) -> Vec<(GateSlug, String)> {
    units
        .iter()
        .filter(|(_, u)| u.owner == Owner::Mixed)
        .map(|(g, u)| (*g, u.key.clone()))
        .collect()
}

/// «Выполнено N из M · X%»: «Готово» and «Не требуется» count; X = round(100 · N / M), 0 without steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completion {
    pub done: usize,
    pub total: usize,
    pub percent: u8,
}

pub fn completion(path: &[PathStep]) -> Completion {
    let total = path.len();
    let done = path.iter().filter(|s| done(s.status)).count();
    Completion {
        done,
        total,
        percent: round_percent(done, total),
    }
}

/// round(100 · done / total), half up; 0 without steps.
fn round_percent(done: usize, total: usize) -> u8 {
    if total == 0 {
        0
    } else {
        ((200 * done + total) / (2 * total)) as u8
    }
}

/// «Следующее действие»: the first step not done.
pub fn next(path: &[PathStep]) -> Option<usize> {
    path.iter().position(|s| !done(s.status))
}

/// «Взвешенная готовность к запуску по предполётным шагам этой области»: the sidebar formula over the steps of the
/// gates before «Реализация» (in-between statuses count half).
pub fn launch_readiness(path: &[PathStep]) -> u8 {
    let preflight: Vec<BlockStatus> = path
        .iter()
        .filter(|s| {
            matches!(
                s.gate,
                GateSlug::StartingPoint | GateSlug::Analytics | GateSlug::TrafficReadiness
            )
        })
        .map(|s| s.status)
        .collect();
    gate0::percent(&preflight)
}

#[cfg(test)]
mod tests;
