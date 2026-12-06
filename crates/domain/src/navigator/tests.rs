use super::*;
use crate::sidebar::{Owner, Step as SidebarStep};
use BlockStatus::*;

/// Block keys a `Target::Block` may name (the web maps each to its anchor; `navigator-anchors.ts`).
const BLOCKS: [&str; 33] = [
    "passport-metrics",
    "product-catalog",
    "product-goal",
    "product-foundation",
    "company-gsc",
    "company-yandex-business",
    "plan",
    "plan:paid_search",
    "plan:paid_reach",
    "plan:long_video",
    "plan:short_video",
    "plan:case",
    "plan:article",
    "plan:pr",
    "plan:email",
    "plan:loyalty",
    "plan:retarget",
    "visualization",
    "blog",
    "tools",
    "calendar",
    "recommendations",
    "forecast",
    "evaluation",
    "report:journal",
    "report:efficiency",
    "report:comparison",
    "tool:yandex_organic",
    "tool:google_organic",
    "tool:yandex_rsya",
    "tool:google_search",
    "tool:google_display",
    "tool:youtube_video",
];
const TOOL_BLOCKS: [&str; 7] = [
    "tool:yandex_search",
    "tool:email",
    "tool:vk_ads",
    "tool:telegram_ads",
    "tool:telegram_seeding",
    "tool:meta_ads",
    "tool:facebook_content",
];

fn all_steps() -> Vec<(&'static Goal, Level, &'static Step)> {
    directions()
        .iter()
        .flat_map(|d| d.goals)
        .flat_map(|g| {
            [Level::Company, Level::Product]
                .into_iter()
                .flat_map(move |l| g.route(l).steps.iter().map(move |s| (g, l, s)))
        })
        .collect()
}

/// navigator-spec §4.1 / 05 «Catalog»: exactly 3 directions, 38 goals, 76 level routes and 230 steps.
#[test]
fn catalog_counts() {
    let goals: Vec<&Goal> = directions().iter().flat_map(|d| d.goals).collect();
    assert_eq!(directions().len(), 3);
    assert_eq!(goals.len(), 38);
    assert_eq!(goals.len() * 2, 76);
    assert_eq!(all_steps().len(), 230);
    let mut keys: Vec<&str> = goals.iter().map(|g| g.key).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 38, "goal keys are unique");
    // Every route has steps and an outcome.
    for g in &goals {
        for l in [Level::Company, Level::Product] {
            assert!(
                !g.route(l).steps.is_empty() && !g.route(l).outcome.is_empty(),
                "{}",
                g.key
            );
        }
    }
}

/// 05 «Catalog»: per goal, the number of steps (Компания / Продукт/Услуга) in catalog order.
#[test]
fn catalog_goals_and_step_counts() {
    let expected: [(&str, &str, usize, usize); 38] = [
        ("foundation", "business", 4, 3),
        ("foundation", "market", 4, 2),
        ("foundation", "offer", 4, 3),
        ("foundation", "economics", 3, 4),
        ("foundation", "site", 4, 4),
        ("foundation", "leads", 3, 3),
        ("foundation", "tracking", 4, 3),
        ("practice", "seo", 2, 3),
        ("practice", "webmaster", 3, 2),
        ("practice", "gsc", 3, 3),
        ("practice", "ybusiness", 3, 2),
        ("practice", "gbp", 1, 2),
        ("practice", "direct", 3, 8),
        ("practice", "rsya", 2, 5),
        ("practice", "gsearch", 3, 4),
        ("practice", "display", 3, 4),
        ("practice", "gyoutube", 2, 4),
        ("practice", "vkads", 2, 5),
        ("practice", "tgads", 2, 4),
        ("practice", "seeds", 2, 3),
        ("practice", "meta", 2, 5),
        ("practice", "vksmm", 2, 3),
        ("practice", "tgsmm", 2, 3),
        ("practice", "max", 2, 2),
        ("practice", "dzen", 2, 3),
        ("practice", "youtube", 2, 3),
        ("practice", "rutube", 2, 3),
        ("practice", "tiktok", 2, 2),
        ("practice", "instagram", 2, 3),
        ("practice", "facebook", 2, 2),
        ("practice", "pr", 2, 3),
        ("practice", "reviews", 2, 2),
        ("practice", "mail", 4, 4),
        ("practice", "loyalty", 3, 3),
        ("management", "results", 3, 4),
        ("management", "optimization", 3, 3),
        ("management", "strategy", 4, 6),
        ("management", "calendar", 3, 4),
    ];
    let actual: Vec<(&str, &str, usize, usize)> = directions()
        .iter()
        .flat_map(|d| {
            d.goals
                .iter()
                .map(move |g| (d.key, g.key, g.company.steps.len(), g.product.steps.len()))
        })
        .collect();
    assert_eq!(actual, expected);
    // Order spot checks: the Direct product route visits 0 → 1 → 2 → 3 → 4 → 5 → 3 → 4.
    let direct: Vec<Option<u8>> = goal("direct")
        .unwrap()
        .product
        .steps
        .iter()
        .map(|s| s.gate.map(|g| g.definition().display_number))
        .collect();
    assert_eq!(
        direct,
        [0, 1, 2, 3, 4, 5, 3, 4].map(Some).to_vec(),
        "repeated gate visits keep the catalog order"
    );
    assert_eq!(
        goal("business").unwrap().company.steps[0].title,
        "Заполнить базовые сведения"
    );
    // «Практическая реализация» keeps its four subgroups.
    let mut groups: Vec<&str> = directions()[1]
        .goals
        .iter()
        .filter_map(|g| g.group)
        .collect();
    groups.dedup();
    assert_eq!(groups.len(), 4);
    // «Что требует доработки» is listed on 24 routes and never adds steps.
    let gaps = directions()
        .iter()
        .flat_map(|d| d.goals)
        .flat_map(|g| [&g.company, &g.product])
        .filter(|r| !r.gaps.is_empty())
        .count();
    assert_eq!(gaps, 24);
}

/// 05 «Step addresses»: every one of the 230 addresses resolves to a known source unit, a native block, the
/// hypothesis' source gate, or an explicit missing-destination reason (the list is in the doc).
#[test]
fn step_addresses_resolve() {
    let (mut units, mut blocks, mut source, mut missing) = (0, 0, 0, Vec::new());
    for (g, l, s) in all_steps() {
        match s.target {
            Target::Units(keys) => {
                let gate = s.gate.expect("a unit step names its gate");
                for k in keys {
                    assert!(known_unit(gate, k), "{} {:?}: unknown unit {k}", g.key, l);
                }
                units += 1;
            }
            Target::Block(k) => {
                assert!(
                    BLOCKS.contains(&k) || TOOL_BLOCKS.contains(&k),
                    "{}: unknown block {k}",
                    g.key
                );
                blocks += 1;
            }
            Target::SourceGate => source += 1,
            Target::Missing(reason) => {
                assert!(!reason.is_empty());
                missing.push((g.key, l, s.title));
            }
        }
    }
    assert_eq!(units + blocks + source + missing.len(), 230);
    assert_eq!((units, blocks, source, missing.len()), (101, 115, 1, 13));
}

/// 05 «External steps»: «Внешний шаг» marks as in the catalog (14 steps).
#[test]
fn external_steps() {
    let external: Vec<(&str, &str)> = all_steps()
        .into_iter()
        .filter(|(_, _, s)| s.external)
        .map(|(g, _, s)| (g.key, s.title))
        .collect();
    assert_eq!(external.len(), 14);
    assert!(external.contains(&("direct", "Подтвердить запуск во внешнем кабинете")));
    assert!(external.contains(&("tracking", "Сверить событие GA4 или Meta")));
}

fn sources(units: &[(GateSlug, &str, BlockStatus)]) -> Sources {
    Sources {
        units: units
            .iter()
            .map(|(g, k, s)| (*g, Unit::new(*k, Owner::Company, *s)))
            .collect(),
    }
}

/// 05 «Readiness of a step»: done only when every source unit is «Готово» / «Не требуется»; the deep link opens the
/// first unit not done; blocks without a status and missing destinations never count.
#[test]
fn readiness_of_a_step() {
    let src = sources(&[
        (GateSlug::TrafficReadiness, "product-landing", Ready),
        (GateSlug::TrafficReadiness, "product-lead", InProgress),
        (
            GateSlug::TrafficReadiness,
            "product-yandex-metrika",
            NotStarted,
        ),
        (GateSlug::Analytics, "site-audit:home", Ready),
        (GateSlug::Analytics, "site-audit:blog", NotRequired),
        (GateSlug::Analytics, "product-card:hero", Ready),
    ]);
    let direct = &goal("direct").unwrap().product;
    let traffic = resolve(&direct.steps[2], &src);
    assert_eq!(traffic.state, StepState::Open);
    assert_eq!(traffic.status, Some(InProgress));
    assert_eq!(traffic.open.as_deref(), Some("product-lead"));
    // Gate 3 «Поиск» reads the product's «Яндекс Директ / Поиск» campaign; absent here → no status.
    assert_eq!(resolve(&direct.steps[3], &src).state, StepState::NoSource);
    let unavailable = goal("tgads")
        .unwrap()
        .product
        .steps
        .iter()
        .find(|s| matches!(s.target, Target::Missing(_)))
        .unwrap();
    assert_eq!(resolve(unavailable, &src).state, StepState::Unavailable);
    assert_eq!(resolve(&direct.steps[0], &src).state, StepState::NoSource);
    // Prefix and product-page groups.
    let audit = resolve(&goal("site").unwrap().company.steps[1], &src);
    assert_eq!(audit.state, StepState::Done);
    let page = resolve(&goal("site").unwrap().product.steps[1], &src);
    assert_eq!(
        (page.state, page.open.as_deref()),
        (StepState::Done, Some("product-card:hero"))
    );
    // A unit absent in this context has no status: shown, not counted.
    let demand = resolve(&goal("market").unwrap().product.steps[0], &src);
    assert_eq!(demand.state, StepState::NoSource);
}

/// 05 «Progress and passing»: X of Y over steps with a source status; the current step is the first open one;
/// «Далее» does not pass it; «Маршрут завершён» only when all applicable steps are done.
#[test]
fn progress_and_passing() {
    use StepState::*;
    let p = progress(&[Done, NoSource, Open, Unavailable, Open]);
    assert_eq!(
        p,
        Progress {
            done: 1,
            total: 3,
            current: Some(2),
            percent: 33,
            complete: false
        }
    );
    assert!(reachable(&p, 1) && reachable(&p, 2) && !reachable(&p, 3));
    let p = progress(&[Done, NoSource, Done]);
    assert!(p.complete && reachable(&p, 2));
    // Nothing confirmable: not complete.
    assert!(!progress(&[NoSource, Unavailable]).complete);
}

/// 05 «Quick routes»: the company path is the sidebar's company steps; «Выполнено N из M · X%» counts «Готово» and
/// «Не требуется»; «Следующее действие» is the first step not done; «Вне расчёта» lists the mixed units.
#[test]
fn quick_routes() {
    let lists = [
        GateList {
            slug: GateSlug::StartingPoint,
            summary: None,
            steps: vec![
                SidebarStep {
                    key: "basic-info".into(),
                    status: Ready,
                },
                SidebarStep {
                    key: "project-goal".into(),
                    status: InProgress,
                },
            ],
        },
        GateList {
            slug: GateSlug::Evaluation,
            summary: None,
            steps: vec![SidebarStep {
                key: "setup".into(),
                status: NotRequired,
            }],
        },
    ];
    let path = company_path(&lists);
    assert_eq!(path.len(), 3);
    assert_eq!(
        completion(&path),
        Completion {
            done: 2,
            total: 3,
            percent: 67
        }
    );
    assert_eq!(next(&path), Some(1));
    assert_eq!(completion(&[]).percent, 0);
    // Weighted pre-launch readiness: gates before «Реализация», in-between statuses half.
    assert_eq!(launch_readiness(&path), 75);

    let units = vec![
        (
            GateSlug::StartingPoint,
            Unit::new("marketing-system", Owner::Mixed, NotStarted),
        ),
        (
            GateSlug::StartingPoint,
            Unit::new("product", Owner::Product, Ready),
        ),
        (
            GateSlug::Analytics,
            Unit::new("site-audit:blog", Owner::Mixed, Ready),
        ),
        (
            GateSlug::Analytics,
            Unit::new("unit-economics", Owner::Product, InProgress),
        ),
    ];
    let product = product_path(&units);
    assert_eq!(
        product.iter().map(|s| s.key.as_str()).collect::<Vec<_>>(),
        ["product", "unit-economics"]
    );
    assert_eq!(
        out_of_scope(&units),
        [
            (GateSlug::StartingPoint, "marketing-system".to_owned()),
            (GateSlug::Analytics, "site-audit:blog".to_owned())
        ]
    );
}
