//! Step addresses and labels of the navigator. See docs/domain/05-navigator.md.

use guru_contracts::{
    BlockStatus, GateSlug, NavigatorMissingItem, NavigatorMissingKind, NavigatorPath,
    NavigatorPathStep, NavigatorRoute, NavigatorRouteStep, NavigatorStepState, Uuid,
};

use super::Level;
use crate::{
    i18n::{Options, exists, t, translate},
    routes::sidebar_anchors::{step_anchor, step_title, step_title_key},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetPage {
    Gate(GateSlug),
    Passport,
}

/// Where a navigator step leads: a gate page (or the passport) and the element
/// to open there (CSS selectors).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavTarget {
    pub page: TargetPage,
    /// The element to open, scroll to and focus.
    pub selector: String,
    /// Optional route fragment for a source link.
    pub hash: Option<String>,
    /// A lazily mounted ancestor to open first.
    pub parent: Option<String>,
    /// The product the page must show, selected before opening it.
    pub product: Option<Uuid>,
}

pub const FORECAST_PRODUCT_QUERY: &str = "product";

impl NavTarget {
    pub fn href(&self, project: Uuid, validated_product: Option<Uuid>) -> String {
        match self.page {
            TargetPage::Passport => format!("/projects/{project}/passport"),
            TargetPage::Gate(gate) => {
                let mut path = format!("/projects/{project}/gates/{}", gate.as_str());
                if gate == GateSlug::Forecasting
                    && let Some(product) = validated_product
                {
                    path.push_str(&format!("?{FORECAST_PRODUCT_QUERY}={product}"));
                }
                if let Some(hash) = &self.hash {
                    path.push('#');
                    path.push_str(hash);
                }
                path
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn escape(id: &str) -> String {
    web_sys::css::escape(id)
}
/// Enough of `CSS.escape` for the ids that native tests use.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn escape(id: &str) -> String {
    id.chars().fold(String::new(), |mut out, c| {
        if c.is_ascii() && !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_') {
            out.push('\\');
        }
        out.push(c);
        out
    })
}

/// `#id` with the id escaped for a CSS selector.
pub fn id_selector(id: &str) -> String {
    format!("#{}", escape(id))
}

/// Gate 3 product campaign cards (sidebar unit keys).
const IMPLEMENTATION_CAMPAIGNS: [&str; 5] = [
    "direct-rsya",
    "direct-master",
    "vk-target",
    "direct-search",
    "vk-retargeting",
];
/// Gate 4 blocks (sidebar unit keys).
const EVALUATION_BLOCKS: [&str; 6] = ["setup", "input", "ad", "bridge", "finance", "journal"];

/// The deep link of a step: `key` is a sidebar unit key of `gate` or a navigator
/// block key (docs/domain/05 «Step addresses»). `None`: there is no element to open.
pub fn nav_target(
    gate: GateSlug,
    key: &str,
    level: Level,
    product: Option<Uuid>,
) -> Option<NavTarget> {
    let on = |selector: String| NavTarget {
        page: TargetPage::Gate(gate),
        selector,
        hash: None,
        parent: None,
        product: None,
    };
    let with_product = |selector: String| NavTarget {
        product,
        ..on(selector)
    };
    let inside = |target: NavTarget, parent: &str| NavTarget {
        parent: Some(id_selector(parent)),
        ..target
    };
    let company_step = || {
        let anchor = step_anchor(gate, key)?;
        Some(NavTarget {
            parent: anchor.parent.as_deref().map(id_selector),
            ..on(id_selector(&anchor.id))
        })
    };
    // Blocks of both scopes: the product is selected only on the product level.
    let scoped = |selector: String| match level {
        Level::Product => with_product(selector),
        Level::Company => on(selector),
    };
    let scope = match level {
        Level::Company => "company",
        Level::Product => "product",
    };
    let passport = |id: String| NavTarget {
        page: TargetPage::Passport,
        ..on(id_selector(&id))
    };
    match gate {
        GateSlug::StartingPoint => Some(match key {
            "passport-metrics" => passport("passport-metrics-company".into()),
            "product-catalog" => passport(format!("passport-product-{}", product?)),
            "product-goal" => with_product(id_selector("gate0-block-product-goal")),
            "product-foundation" => with_product(id_selector("gate0-product-foundation")),
            "product" => with_product(id_selector("gate0-block-product")),
            _ => on(id_selector(&format!("gate0-block-{key}"))),
        }),
        GateSlug::Analytics => {
            let block = match key {
                _ if key.starts_with("product-card") => "product-card-block",
                "product-demand" => "product-demand-block",
                "product-comparison" => "product-comparison-block",
                "unit-economics" => "unit-economics-block",
                "service-page" => "service-page-block",
                _ => return company_step(),
            };
            Some(with_product(id_selector(block)))
        }
        GateSlug::TrafficReadiness if key.starts_with("product-") => {
            Some(with_product(id_selector(&format!("g2-{key}"))))
        }
        GateSlug::TrafficReadiness => company_step(),
        GateSlug::Implementation => {
            if key == "calendar" {
                return Some(on(id_selector("marketing-calendar")));
            }
            if key == "product-message" {
                return Some(with_product(id_selector("g4-product-message")));
            }
            if IMPLEMENTATION_CAMPAIGNS.contains(&key) {
                return Some(inside(
                    with_product(id_selector(&format!("g4-product-{key}"))),
                    "g4-product-paid-tools",
                ));
            }
            if let Some(target) = company_step() {
                return Some(target);
            }
            let plan = format!("g4-{scope}-plan");
            match key {
                "tools" => Some(inside(
                    on(id_selector("g4-company-tools")),
                    "g4-company-plan",
                )),
                "visualization" => Some(scoped(id_selector(&format!("g4-{scope}-visualization")))),
                "plan" => Some(scoped(id_selector(&plan))),
                _ => key.strip_prefix("plan:").map(|row| {
                    inside(
                        scoped(format!("{} [data-plan-row=\"{row}\"]", id_selector(&plan))),
                        &plan,
                    )
                }),
            }
        }
        GateSlug::Evaluation => {
            let section = format!("section[data-gate-scope=\"{scope}\"]");
            if let Some(tool) = key.strip_prefix("tool:") {
                return Some(scoped(format!(
                    "{section} [data-evaluation-tool=\"{tool}\"]"
                )));
            }
            // «Оценка» and its blocks («Настройка отчётности», …): the scope's section.
            (key == "evaluation" || EVALUATION_BLOCKS.contains(&key)).then(|| scoped(section))
        }
        // The product scope is chosen in «Объект анализа» (handed over by `use_open_target`).
        GateSlug::Forecasting => Some(scoped(id_selector(&match key {
            "recommendations" => "command-recommendations".into(),
            "forecast" => "summary".into(),
            _ => format!("stage-{key}"),
        }))),
        GateSlug::Reports => match key.strip_prefix("report:") {
            Some(report) => Some(scoped(id_selector(&format!("report-{scope}-{report}")))),
            None => company_step(),
        },
        GateSlug::Calendar => None,
    }
}

/// The deep link of one «Не хватает:» line: the block's own target narrowed to
/// the field or the step (docs/domain/05 «What blocks readiness»).
pub fn missing_target(
    base: &NavTarget,
    gate: GateSlug,
    key: &str,
    item: &NavigatorMissingItem,
) -> NavTarget {
    let selector = match item.kind {
        NavigatorMissingKind::Field => item.field.as_ref().map(|field| {
            let goal = if key == "project-goal" {
                " [data-goal-primary]"
            } else {
                ""
            };
            format!("{}{goal} [data-field=\"{field}\"]", base.selector)
        }),
        NavigatorMissingKind::Step if gate == GateSlug::TrafficReadiness => {
            item.step.as_ref().map(|step| {
                let own = id_selector(&format!("g2-{key}-{step}"));
                if key.starts_with("product-") {
                    format!(
                        "{}, {own}",
                        id_selector(&format!("product-step-{key}-{step}"))
                    )
                } else {
                    own
                }
            })
        }
        _ => None,
    };
    // Treat empty labels as unnamed.
    let named = match item.kind {
        NavigatorMissingKind::Field => item.field.as_deref(),
        _ => item.step.as_deref(),
    };
    match selector.filter(|_| named.is_some_and(|name| !name.is_empty())) {
        Some(selector) => NavTarget {
            selector,
            parent: base.parent.clone().or_else(|| Some(base.selector.clone())),
            ..base.clone()
        },
        None => base.clone(),
    }
}

fn missing(key: &str, args: &[(&str, &str)]) -> String {
    translate(
        &format!("navigator.missing.{key}"),
        Options {
            args,
            ..Default::default()
        },
    )
}

/// The text of one «Не хватает:» line.
pub fn missing_label(key: &str, item: &NavigatorMissingItem) -> String {
    match item.kind {
        NavigatorMissingKind::Field => {
            let field = item.field.as_deref().unwrap_or_default();
            if key.starts_with("tool:") {
                let line = if item.filled {
                    "checkField"
                } else {
                    "fillField"
                };
                let label = t(&format!("implementation.tools.{field}"));
                return missing(line, &[("label", &label)]);
            }
            // Where the field labels of a Gate 0 block live.
            let block = match key {
                "project-goal" => "goal",
                "brand-purpose" => "brand",
                "positioning" => "positioning",
                _ => return missing("fillField", &[("label", field)]),
            };
            t(&format!("startingPoint.{block}.fields.{field}"))
        }
        NavigatorMissingKind::Step => missing(
            "step",
            &[
                ("n", &format!("{:02}", item.number.unwrap_or(0))),
                ("title", item.title.as_deref().unwrap_or_default()),
            ],
        ),
        NavigatorMissingKind::SiteCheck => missing("siteCheck", &[]),
        NavigatorMissingKind::Block => missing("block", &[]),
    }
}

/// The viewed step of a goal route: the remembered one, never past the current
/// required step (docs/domain/05 «Progress and passing»); by default the current step.
pub fn viewed_index(route: &NavigatorRoute, remembered: Option<u32>) -> usize {
    let last = (route.steps.len() as u32).saturating_sub(1);
    let index = remembered.or(route.current).unwrap_or(0);
    index.min(route.current.unwrap_or(last)).min(last) as usize
}

/// The list label of a step: «Выполнено», «Текущий», «Осталось» (plus the two
/// kinds that do not count).
pub fn list_label(step: &NavigatorRouteStep, index: usize, current: Option<u32>) -> &'static str {
    match step.state {
        NavigatorStepState::Done => "done",
        NavigatorStepState::Unavailable => "unavailable",
        NavigatorStepState::NoSource => "noSource",
        NavigatorStepState::Open if current == Some(index as u32) => "current",
        NavigatorStepState::Open => "left",
    }
}

/// `gate:key`, the remembered position of a quick route.
pub fn step_id(step: &NavigatorPathStep) -> String {
    format!("{}:{}", step.gate.as_str(), step.key)
}

/// The viewed step of a quick route: the remembered step (a sidebar click or
/// ◀ / ▶) while it is on the path, else the first step not done, else the first.
pub fn quick_index(path: &NavigatorPath, remembered: Option<&str>) -> usize {
    remembered
        .filter(|remembered| !remembered.is_empty())
        .and_then(|remembered| path.steps.iter().position(|s| step_id(s) == remembered))
        .unwrap_or(path.next.unwrap_or(0) as usize)
}

/// A sidebar unit's title in the navigator: the sidebar's own titles for company
/// steps, the navigator's for product and mixed units (and for every unit of the
/// product route) (docs/domain/05 «Quick routes»).
pub fn unit_title(gate: GateSlug, key: &str, title: Option<&str>, product: bool) -> String {
    if title.is_some() || gate == GateSlug::Reports {
        return step_title(t, gate, key, title);
    }
    let own = format!(
        "navigator.units.{}.{}",
        gate.as_str(),
        key.replacen(':', ".", 1)
    );
    // A product step shares its key with the company unit of Gate 4 / Gate 5.
    if product && exists(&own) {
        return t(&own);
    }
    let sidebar = step_title_key(gate, key);
    if exists(&sidebar) {
        return t(&sidebar);
    }
    if gate == GateSlug::Analytics
        && let Some(section) = key.strip_prefix("product-card:")
    {
        let section = t(&format!("analytics.siteAudit.product.sections.{section}"));
        return translate(
            "navigator.units.analytics.product-card-section",
            Options {
                args: &[("section", &section)],
                ..Default::default()
            },
        );
    }
    if exists(&own) {
        t(&own)
    } else {
        key.to_owned()
    }
}

/// The sidebar lists of «Продукт или услуга целиком»: each gate shows the
/// product's steps instead of the company blocks.
#[derive(Clone, Debug, PartialEq)]
pub struct ProductSidebar {
    pub product: String,
    pub steps: Vec<NavigatorPathStep>,
}

impl ProductSidebar {
    /// Key, title and status of the product's steps in one gate.
    pub fn items(&self, gate: GateSlug) -> Vec<(String, String, BlockStatus)> {
        self.steps
            .iter()
            .filter(|step| step.gate == gate)
            .map(|step| {
                let title = unit_title(gate, &step.key, step.title.as_deref(), true);
                (step.key.clone(), title, step.status)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use GateSlug::*;
    use Level::{Company, Product};

    const P1: Uuid = Uuid::from_u128(1);

    fn target(gate: GateSlug, key: &str, level: Level) -> NavTarget {
        nav_target(gate, key, level, Some(P1)).unwrap_or_else(|| panic!("{gate:?} {key}"))
    }

    #[test]
    fn only_a_validated_forecast_product_is_preserved_in_the_route() {
        let project = Uuid::from_u128(3);
        let mut link = target(Forecasting, "forecast", Product);
        link.hash = Some("summary".into());
        assert_eq!(
            link.href(project, Some(P1)),
            format!("/projects/{project}/gates/forecasting?product={P1}#summary")
        );
        assert_eq!(
            link.href(project, None),
            format!("/projects/{project}/gates/forecasting#summary")
        );
        assert_eq!(
            target(Implementation, "plan", Product).href(project, Some(P1)),
            format!("/projects/{project}/gates/implementation")
        );
    }

    #[test]
    fn every_catalog_block_key_maps_to_an_element() {
        for (gate, keys) in [
            (
                StartingPoint,
                "passport-metrics product-catalog product-goal product-foundation",
            ),
            (TrafficReadiness, "company-gsc company-yandex-business"),
            (
                Implementation,
                "plan plan:paid_search plan:paid_reach plan:long_video plan:short_video plan:case \
                 plan:article plan:pr plan:email plan:loyalty plan:retarget visualization blog \
                 tools calendar",
            ),
            (Forecasting, "recommendations forecast"),
            (
                Evaluation,
                "evaluation tool:yandex_search tool:email tool:vk_ads",
            ),
            (
                Reports,
                "report:journal report:efficiency report:comparison",
            ),
        ] {
            for key in keys.split_whitespace() {
                target(gate, key, Product);
            }
        }
        assert_eq!(
            nav_target(StartingPoint, "product-catalog", Product, None),
            None
        );
        assert_eq!(nav_target(Evaluation, "unknown", Company, None), None);
        assert_eq!(nav_target(Calendar, "any", Company, None), None);
    }

    #[test]
    fn deep_links_select_the_product_and_follow_the_level() {
        let demand = target(Analytics, "product-demand", Product);
        assert_eq!(demand.selector, "#product-demand-block");
        assert_eq!(demand.product, Some(P1));
        let plan = nav_target(Implementation, "plan:paid_search", Company, None).unwrap();
        assert_eq!(
            plan.selector,
            "#g4-company-plan [data-plan-row=\"paid_search\"]"
        );
        assert_eq!(plan.parent.as_deref(), Some("#g4-company-plan"));
        assert_eq!(
            target(StartingPoint, "product-catalog", Product).page,
            TargetPage::Passport
        );
        let home = nav_target(Analytics, "site-audit:home", Company, None).unwrap();
        assert_eq!(home.selector, "#site-audit-home");
        assert_eq!(home.parent.as_deref(), Some("#site-audit"));
        let stage = target(Forecasting, "aware", Product);
        assert_eq!(
            (stage.selector.as_str(), stage.product),
            ("#stage-aware", Some(P1))
        );
        assert_eq!(target(Forecasting, "aware", Company).product, None);
        assert_eq!(
            target(Reports, "report:journal", Product).selector,
            "#report-product-journal"
        );
        let tool = target(Implementation, "tool:pr_publications", Company);
        assert_eq!(tool.selector, "#g4-tool-pr_publications");
        assert_eq!(tool.parent.as_deref(), Some("#g4-company-plan"));
        let campaign = target(Implementation, "direct-rsya", Product);
        assert_eq!(campaign.selector, "#g4-product-direct-rsya");
        assert_eq!(campaign.parent.as_deref(), Some("#g4-product-paid-tools"));
        assert_eq!(
            target(Evaluation, "setup", Product).selector,
            "section[data-gate-scope=\"product\"]"
        );
    }

    fn item(kind: NavigatorMissingKind) -> NavigatorMissingItem {
        NavigatorMissingItem {
            kind,
            field: None,
            filled: false,
            step: None,
            number: None,
            title: None,
        }
    }

    #[test]
    fn missing_lines_name_and_open_the_field_or_step() {
        let field = |field: &str, filled| NavigatorMissingItem {
            field: Some(field.into()),
            filled,
            ..item(NavigatorMissingKind::Field)
        };
        let step = NavigatorMissingItem {
            step: Some("s1".into()),
            number: Some(3),
            title: Some("Создать ресурс".into()),
            ..item(NavigatorMissingKind::Step)
        };
        for (key, item, expected) in [
            (
                "project-goal",
                field("metric", false),
                "Основной показатель",
            ),
            (
                "tool:pr_publications",
                field("service", false),
                "Заполните поле «Сервис»",
            ),
            (
                "tool:pr_publications",
                field("service", true),
                "Проверьте поле «Сервис»",
            ),
            ("company-ga4", step.clone(), "Шаг 03: Создать ресурс"),
            (
                "company-domain",
                item(NavigatorMissingKind::SiteCheck),
                "Проверить сайт: получить актуальный результат автоматически",
            ),
            (
                "basic-info",
                item(NavigatorMissingKind::Block),
                "Заполните блок",
            ),
        ] {
            assert_eq!(missing_label(key, &item), expected);
        }
        let goal = nav_target(StartingPoint, "project-goal", Company, None).unwrap();
        let budget = missing_target(
            &goal,
            StartingPoint,
            "project-goal",
            &field("budget", false),
        );
        assert_eq!(
            budget.selector,
            "#gate0-block-project-goal [data-goal-primary] [data-field=\"budget\"]"
        );
        assert_eq!(budget.parent.as_deref(), Some("#gate0-block-project-goal"));
        let ga4 = nav_target(TrafficReadiness, "company-ga4", Company, None).unwrap();
        let narrowed = missing_target(&ga4, TrafficReadiness, "company-ga4", &step);
        assert_eq!(narrowed.selector, "#g2-company-ga4-s1");
        assert_eq!(narrowed.parent.as_deref(), Some("#g2-group-google"));
        let product = target(TrafficReadiness, "product-page", Product);
        assert_eq!(
            missing_target(&product, TrafficReadiness, "product-page", &step).selector,
            "#product-step-product-page-s1, #g2-product-page-s1"
        );
        assert_eq!(
            missing_target(
                &ga4,
                TrafficReadiness,
                "company-ga4",
                &item(NavigatorMissingKind::Block)
            ),
            ga4
        );
    }

    fn step(state: NavigatorStepState) -> NavigatorRouteStep {
        NavigatorRouteStep {
            block: String::new(),
            check: None,
            external: false,
            gate: Some(Analytics),
            open: None,
            reason: None,
            state,
            status: None,
            title: String::new(),
        }
    }

    #[test]
    fn goal_routes_never_show_a_step_past_the_current_one() {
        use NavigatorStepState::*;
        let mut route = NavigatorRoute {
            complete: false,
            current: Some(1),
            done: 1,
            gaps: vec![],
            outcome: String::new(),
            percent: 33,
            steps: vec![step(Done), step(Open), step(Open)],
            total: 3,
        };
        assert_eq!(viewed_index(&route, None), 1);
        assert_eq!(viewed_index(&route, Some(2)), 1);
        assert_eq!(viewed_index(&route, Some(0)), 0);
        let labels = route.steps.iter().enumerate();
        let labels = labels.map(|(i, step)| list_label(step, i, route.current));
        assert_eq!(labels.collect::<Vec<_>>(), ["done", "current", "left"]);
        assert_eq!(list_label(&step(Unavailable), 0, Some(0)), "unavailable");
        route.current = None;
        assert_eq!(viewed_index(&route, Some(2)), 2);
        assert_eq!(viewed_index(&route, Some(9)), 2);
        assert_eq!(viewed_index(&route, None), 0);
    }

    #[test]
    fn quick_routes_show_the_remembered_step_or_the_first_not_done() {
        let step = |key: &str, status| NavigatorPathStep {
            gate: StartingPoint,
            key: key.into(),
            status,
            title: None,
        };
        let path = NavigatorPath {
            done: 1,
            launch_readiness: 0,
            next: Some(1),
            percent: 50,
            steps: vec![
                step("basic-info", BlockStatus::Ready),
                step("project-goal", BlockStatus::NotStarted),
            ],
            total: 2,
        };
        assert_eq!(quick_index(&path, None), 1);
        assert_eq!(quick_index(&path, Some("")), 1);
        assert_eq!(quick_index(&path, Some("starting-point:basic-info")), 0);
        assert_eq!(quick_index(&path, Some("analytics:gone")), 1);
    }

    #[test]
    fn unit_titles_prefer_the_product_name_only_on_the_product_route() {
        assert_eq!(
            unit_title(Reports, "work:1", Some(" Задача "), true),
            "Задача"
        );
        assert_eq!(
            unit_title(Analytics, "no-such-unit", None, true),
            "no-such-unit"
        );
        assert_eq!(
            unit_title(StartingPoint, "basic-info", None, false),
            t("gates.sidebar.steps.starting-point.basic-info")
        );
        assert!(exists("navigator.units.evaluation.setup"));
        assert_eq!(
            unit_title(Evaluation, "setup", None, true),
            t("navigator.units.evaluation.setup")
        );
    }
}
