//! The active goal route and the two quick routes of the navigator (React
//! `navigator-route.tsx`, `navigator-quick.tsx`, `navigator-missing.tsx`).
//!
//! The controls stay mounted while the viewed step or the data behind them
//! changes, so the focused button keeps its focus. Text is split into the same
//! text nodes as in React, because the browser shapes each node on its own.

use guru_contracts::{
    GateSlug, Navigator, NavigatorMissing, NavigatorMissingNote, NavigatorPath, NavigatorPathStep,
    NavigatorRoute, NavigatorRouteStep, NavigatorStepState, Product, Uuid,
};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::{
    Level, NavigatorState, View,
    open_target::use_open_target,
    panel::{BTN, ControlledSelect, LINK_BTN, Update, nav},
    quick_key,
    targets::{
        NavTarget, TargetPage, list_label, missing_label, missing_target, nav_target, quick_index,
        step_id, unit_title, viewed_index,
    },
};
use crate::{
    i18n::{Options, translate},
    queries::use_api_queries,
};

const GHOST_BTN: &str = "rounded-md border border-line bg-surface px-2 py-1 text-xs hover:bg-canvas focus-visible:outline-2 focus-visible:outline-brand disabled:cursor-not-allowed disabled:opacity-50";
const DETAILS: &str = "rounded-md border border-line bg-surface px-2 py-1.5";
const SOURCE_GATES: [GateSlug; 4] = [
    GateSlug::StartingPoint,
    GateSlug::Analytics,
    GateSlug::TrafficReadiness,
    GateSlug::Implementation,
];
/// How many lines «Не хватает:» shows (crates/domain navigator::missing::SHOWN).
const SHOWN: usize = 3;

#[derive(Clone, Copy)]
pub struct RouteContext {
    pub project: Option<Uuid>,
    pub state: Memo<NavigatorState>,
    pub data: Memo<Option<Navigator>>,
    pub products: Memo<Vec<Product>>,
    pub update: Update,
}

impl RouteContext {
    fn set(self, change: impl FnOnce(&mut NavigatorState) + 'static) {
        self.update.run(Box::new(change));
    }

    fn opener(self) -> Callback<NavTarget> {
        match self.project {
            Some(project) => use_open_target(project),
            None => Callback::new(|_| {}),
        }
    }
}

fn nav_args(key: &str, args: &[(&str, &str)]) -> String {
    translate(
        &format!("navigator.{key}"),
        Options {
            args,
            ..Default::default()
        },
    )
}

/// «Gate N · Название» and gate numbers from the loaded gate list.
#[derive(Clone, Copy)]
struct Gates(Memo<Vec<guru_contracts::GateDefinition>>);

impl Gates {
    fn load() -> Self {
        let gates = use_api_queries()
            .ok()
            .map(|queries| queries.gates.observe(|| Some(())));
        Self(Memo::new(move |_| {
            gates.and_then(|gates| gates.data()).unwrap_or_default()
        }))
    }
    fn find<R>(
        self,
        slug: GateSlug,
        f: impl FnOnce(&guru_contracts::GateDefinition) -> R,
    ) -> Option<R> {
        self.0
            .with(|gates| gates.iter().find(|gate| gate.slug == slug).map(f))
    }
    /// «Gate N», or «Gate 0–3» for a step without a gate.
    fn number(self, slug: Option<GateSlug>) -> String {
        match slug {
            Some(slug) => {
                let n = self
                    .find(slug, |gate| gate.display_number.to_string())
                    .unwrap_or_default();
                nav_args("route.gate", &[("n", &n)])
            }
            None => nav("route.gateAny"),
        }
    }
    fn label(self, slug: GateSlug) -> String {
        self.find(slug, |gate| {
            nav_args(
                "quick.gateLabel",
                &[
                    ("n", &gate.display_number.to_string()),
                    ("title", &gate.title),
                ],
            )
        })
        .unwrap_or_else(|| slug.as_str().to_owned())
    }
}

#[component]
fn ProgressBar(
    #[prop(into)] text: Signal<String>,
    #[prop(into)] label: Signal<String>,
    #[prop(into)] percent: Signal<u32>,
) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1">
            <span class="text-ink-muted">{text}</span>
            <div class="h-1 overflow-hidden rounded-full bg-line" role="progressbar"
                aria-valuenow=move || percent.get().to_string() aria-valuemin="0" aria-valuemax="100" aria-label=label>
                <span class="block h-full bg-brand" style=move || format!("width: {}%", percent.get())></span>
            </div>
        </div>
    }
}

// ---- An active catalog route («Направление · Цель · Уровень · позиция»). ----

/// The resolved route of the active goal.
#[derive(Clone, PartialEq)]
struct GoalView {
    direction: String,
    goal: String,
    level: Level,
    product: Option<Uuid>,
    /// `None`: the catalog has no such position.
    product_name: Option<String>,
    route: NavigatorRoute,
    index: usize,
    key: String,
}

#[derive(Clone, PartialEq)]
enum Goal {
    Loading,
    ProductMissing,
    /// A route without steps shows nothing.
    Empty,
    Ready(Box<GoalView>),
}

#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Loading,
    ProductMissing,
    Empty,
    Ready,
}

fn resolve_goal(state: &NavigatorState, data: Option<&Navigator>, products: &[Product]) -> Goal {
    let Some(active) = &state.active else {
        return Goal::Empty;
    };
    let found = data.and_then(|data| {
        data.directions.iter().find_map(|direction| {
            let goal = direction
                .goals
                .iter()
                .find(|goal| goal.key == active.goal)?;
            Some((direction, goal))
        })
    });
    let Some((direction, goal)) = found else {
        return Goal::Loading;
    };
    let route = match active.level {
        Level::Company => Some(&goal.company),
        Level::Product => goal.product.as_ref(),
    };
    let Some(route) = route else {
        return Goal::ProductMissing;
    };
    if route.steps.is_empty() {
        return Goal::Empty;
    }
    let key = active.key();
    let product = active.product_id.as_deref().and_then(|id| id.parse().ok());
    Goal::Ready(Box::new(GoalView {
        direction: direction.title.clone(),
        goal: goal.title.clone(),
        level: active.level,
        product,
        product_name: products
            .iter()
            .find(|p| Some(p.id) == product)
            .map(|p| p.name.clone()),
        index: viewed_index(route, state.viewed.get(&key).copied()),
        route: route.clone(),
        key,
    }))
}

#[component]
pub fn GoalRoute(context: RouteContext) -> impl IntoView {
    let goal = Memo::new(move |_| {
        context.state.with(|state| {
            context.data.with(|data| {
                context
                    .products
                    .with(|products| resolve_goal(state, data.as_ref(), products))
            })
        })
    });
    let shown = Memo::new(move |_| {
        goal.with(|goal| match goal {
            Goal::Loading => Shown::Loading,
            Goal::ProductMissing => Shown::ProductMissing,
            Goal::Empty => Shown::Empty,
            Goal::Ready(_) => Shown::Ready,
        })
    });
    // Like the React state, kept while the panel shows a goal route.
    let source_gate = RwSignal::new(None::<GateSlug>);
    let gates = Gates::load();
    let open = context.opener();
    let change = move |_| context.set(|state| state.view = View::Form);
    move || match shown.get() {
        Shown::Loading => view! { <p class="text-xs text-ink-muted">"…"</p> }.into_any(),
        Shown::ProductMissing => view! {
            <div class="flex flex-col gap-2 text-xs">
                <p class="text-ink-muted">{nav("route.productMissing")}</p>
                <button type="button" class=LINK_BTN on:click=change>{nav("route.change")}</button>
            </div>
        }
        .into_any(),
        Shown::Empty => ().into_any(),
        Shown::Ready => view! { <ReadyRoute context goal source_gate gates open /> }.into_any(),
    }
}

/// Reads the ready route; the default while it is being replaced.
#[derive(Clone, Copy)]
struct Route(Memo<Goal>);

impl Route {
    fn read<R: Default>(self, f: impl FnOnce(&GoalView) -> R) -> R {
        self.0.with(|goal| match goal {
            Goal::Ready(view) => f(view),
            _ => R::default(),
        })
    }
    fn step<R: Default>(self, f: impl FnOnce(&NavigatorRouteStep) -> R) -> R {
        self.read(|view| view.route.steps.get(view.index).map(f).unwrap_or_default())
    }
    fn memo<R: Default + Clone + PartialEq + Send + Sync + 'static>(
        self,
        f: impl Fn(&GoalView) -> R + Send + Sync + 'static,
    ) -> Memo<R> {
        Memo::new(move |_| self.read(&f))
    }
}

#[component]
fn ReadyRoute(
    context: RouteContext,
    goal: Memo<Goal>,
    source_gate: RwSignal<Option<GateSlug>>,
    gates: Gates,
    open: Callback<NavTarget>,
) -> impl IntoView {
    let route = Route(goal);
    let change = move |_| context.set(|state| state.view = View::Form);
    let view_step = move |index: usize| {
        let key = untrack(|| route.read(|view| view.key.clone()));
        context.set(move |state| {
            state.viewed.insert(key, index as u32);
        });
    };
    let index = route.memo(|view| view.index);
    let steps = route.memo(|view| view.route.steps.len());
    let complete = route.memo(|view| view.route.complete);
    let gaps = route.memo(|view| view.route.gaps.clone());
    let next_disabled = route.memo(|view| {
        view.index + 1 >= view.route.steps.len()
            || view
                .route
                .current
                .is_some_and(|current| view.index >= current as usize)
    });
    let counts = move |key: &'static str| {
        Signal::derive(move || {
            let (done, total) = route.read(|view| (view.route.done, view.route.total));
            nav_args(
                key,
                &[("done", &done.to_string()), ("total", &total.to_string())],
            )
        })
    };
    let level = move || {
        let level = route.read(|view| match view.level {
            Level::Company => "levels.company",
            Level::Product => "levels.product",
        });
        nav_args("route.level", &[("level", &nav(level))])
    };
    let product = move || {
        route.read(|view| {
            (view.level == Level::Product).then(|| {
                let name = view.product_name.clone();
                format!(" · {}", name.unwrap_or_else(|| nav("route.productMissing")))
            })
        })
    };
    view! {
        <div class="flex flex-col gap-2.5 text-xs">
            <div class="flex flex-col gap-0.5">
                <span class="text-ink-faint">{move || route.read(|view| view.direction.clone())}</span>
                <strong class="text-sm">{move || route.read(|view| view.goal.clone())}</strong>
                <span class="text-ink-muted">{level}{product}</span>
            </div>
            <Show when=move || complete.get()>
                <div class="flex flex-col gap-1.5 rounded-md border border-status-ready px-2 py-1.5">
                    <strong role="status">{nav("route.complete")}</strong>
                    <button type="button" class=LINK_BTN on:click=change>{nav("route.chooseNext")}</button>
                </div>
            </Show>
            <CurrentStep route source_gate gates open />
            <ProgressBar text=counts("route.progress") label=counts("route.progressLabel")
                percent=Signal::derive(move || route.read(|view| view.route.percent)) />
            <div class="flex gap-1.5">
                <button type="button" class=GHOST_BTN disabled=move || index.get() == 0
                    on:click=move |_| view_step(index.get_untracked().saturating_sub(1))>{nav("route.prev")}</button>
                <button type="button" class=GHOST_BTN disabled=move || next_disabled.get()
                    title=move || (next_disabled.get() && index.get() + 1 < steps.get()).then(|| nav("route.blocked"))
                    on:click=move |_| view_step(index.get_untracked() + 1)>{nav("route.next")}</button>
                <button type="button" class=GHOST_BTN
                    on:click=move |_| view_step(untrack(|| route.read(|view| view.route.current)).unwrap_or(0) as usize)>
                    {nav("route.current")}
                </button>
            </div>
            <Disclosure preference="route-steps" class_name=DETAILS>
                <summary class="cursor-pointer font-medium">{nav("route.steps")}</summary>
                <ol class="mt-1.5 flex flex-col gap-1">
                    <For each=move || 0..steps.get() key=|i| *i let:i>
                        <RouteStepItem route gates index=i on_view=Callback::new(view_step) />
                    </For>
                </ol>
            </Disclosure>
            <Show when=move || gaps.with(|gaps| !gaps.is_empty())>
                <Disclosure preference="route-gaps" class_name=DETAILS>
                    <summary class="cursor-pointer font-medium">{nav("route.gaps")}</summary>
                    <ul class="mt-1.5 flex list-disc flex-col gap-1 pl-4 text-ink-muted">
                        {move || gaps.get().into_iter().map(|gap| view! { <li>{gap}</li> }).collect_view()}
                    </ul>
                </Disclosure>
            </Show>
            <Disclosure preference="route-calculation" class_name=DETAILS>
                <summary class="cursor-pointer font-medium">{nav("route.howCounted")}</summary>
                <p class="mt-1.5 text-ink-muted">{nav("route.howCountedText")}</p>
            </Disclosure>
            <button type="button" class=BTN on:click=change>{nav("route.change")}</button>
        </div>
    }
}

/// «Статус · Gate N · Действие» in «Маршрут цели».
#[component]
fn RouteStepItem(
    route: Route,
    gates: Gates,
    index: usize,
    on_view: Callback<usize>,
) -> impl IntoView {
    let step = move |f: fn(&NavigatorRouteStep) -> String| {
        route.read(|view| view.route.steps.get(index).map(f).unwrap_or_default())
    };
    let label = move || {
        let label = route.read(|view| {
            let step = view.route.steps.get(index)?;
            Some(list_label(step, index, view.route.current))
        });
        label.map(|label| nav(&format!("route.list.{label}")))
    };
    let gate =
        move || gates.number(route.read(|view| view.route.steps.get(index).and_then(|s| s.gate)));
    let reachable = route.memo(move |view| {
        view.route
            .current
            .is_none_or(|current| index <= current as usize)
    });
    let current = route.memo(move |view| view.index == index);
    view! {
        <li>
            <button type="button"
                class="w-full rounded px-1 py-0.5 text-left hover:bg-canvas disabled:cursor-not-allowed disabled:text-ink-faint aria-[current=step]:font-semibold"
                disabled=move || !reachable.get()
                aria-current=move || current.get().then_some("step")
                on:click=move |_| on_view.run(index)>
                {label}{" · "}{gate}{" · "}{move || step(|step| step.title.clone())}
            </button>
        </li>
    }
}

#[component]
fn CurrentStep(
    route: Route,
    source_gate: RwSignal<Option<GateSlug>>,
    gates: Gates,
    open: Callback<NavTarget>,
) -> impl IntoView {
    let target = route.memo(|view| {
        let step = view.route.steps.get(view.index)?;
        let open = step.open.as_deref().filter(|open| !open.is_empty())?;
        nav_target(step.gate?, open, view.level, view.product)
    });
    let has_target = Memo::new(move |_| target.with(Option::is_some));
    let gate = Memo::new(move |_| route.step(|step| step.gate));
    let external = Memo::new(move |_| route.step(|step| step.external));
    let check =
        Memo::new(move |_| route.step(|step| step.check.clone().filter(|check| !check.is_empty())));
    let state = Memo::new(move |_| route.step(|step| Some(step.state)));
    let title = move || route.step(|step| step.title.clone());
    let position = move || {
        let (index, total) = route.read(|view| (view.index + 1, view.route.steps.len()));
        nav_args(
            "route.step",
            &[("n", &index.to_string()), ("total", &total.to_string())],
        )
    };
    let label = move || {
        route
            .read(|view| {
                let step = view.route.steps.get(view.index)?;
                Some(list_label(step, view.index, view.route.current))
            })
            .map(|label| nav(&format!("route.list.{label}")))
    };
    let status = move || {
        let status = route.step(|step| step.status);
        status.map(|status| format!(" · {}", nav(&format!("status.{}", status.as_str()))))
    };
    view! {
        <div class="flex flex-col gap-1">
            <div class="flex items-center justify-between gap-2 text-ink-muted">
                <span>{position}</span>
                <span class="font-medium">{label}</span>
            </div>
            <span class="text-ink-faint">
                {move || gates.number(gate.get())}{status}
                {move || external.get().then(|| format!(" · {}", nav("route.external")))}
            </span>
            <Show when=move || has_target.get() fallback=move || view! { <strong class="text-sm">{title}</strong> }>
                <button type="button" class=format!("{LINK_BTN} text-sm font-semibold")
                    on:click=move |_| if let Some(target) = target.get_untracked() { open.run(target); }>
                    {title}" →"
                </button>
            </Show>
            <span class="text-ink-muted">{nav("route.block")}{": "}{move || route.step(|step| step.block.clone())}</span>
            <Show when=move || check.with(Option::is_some)>
                <span class="text-ink-muted">{nav("route.check")}{": "}{move || check.get()}</span>
            </Show>
            <Show when=move || external.get()>
                <span class="text-ink-faint">{nav("route.externalHint")}</span>
            </Show>
            <Show when=move || state.get() == Some(NavigatorStepState::Unavailable)>
                <p class="rounded-md border border-status-problem px-2 py-1">
                    <strong>{nav("route.unavailable")}{"."}</strong>{" "}{move || route.step(|step| step.reason.clone())}
                </p>
            </Show>
            <Show when=move || state.get() == Some(NavigatorStepState::NoSource) && gate.get().is_some()>
                <p class="text-ink-faint">
                    {nav("route.noSource")}
                    {move || (!has_target.get()).then(|| format!(" {}", nav("route.noTarget")))}
                </p>
            </Show>
            <Show when=move || gate.get().is_none()>
                <SourceGate source_gate gates open />
            </Show>
        </div>
    }
}

/// A step without a gate: the user chooses where its source block is.
#[component]
fn SourceGate(
    source_gate: RwSignal<Option<GateSlug>>,
    gates: Gates,
    open: Callback<NavTarget>,
) -> impl IntoView {
    let choose = Callback::new(move |value: String| {
        source_gate.set(SOURCE_GATES.into_iter().find(|gate| gate.as_str() == value));
    });
    let value = Signal::derive(move || {
        source_gate
            .get()
            .map(|gate| gate.as_str().to_owned())
            .unwrap_or_default()
    });
    let title = move |gate: GateSlug| {
        gates
            .find(gate, |gate| {
                format!("{}. {}", gate.display_number, gate.title)
            })
            .unwrap_or_else(|| gate.as_str().to_owned())
    };
    view! {
        <div class="flex flex-col gap-1">
            <label class="flex flex-col gap-1">
                <span class="font-medium text-ink-muted">{nav("route.sourceGate")}</span>
                <ControlledSelect value on_change=choose>
                    <option value="">{nav("route.sourceGateChoose")}</option>
                    {SOURCE_GATES.into_iter().map(|gate| view! {
                        <option value=gate.as_str()>{move || title(gate)}</option>
                    }).collect_view()}
                </ControlledSelect>
            </label>
            <span class="text-ink-faint">{nav("route.sourceGateHint")}</span>
            <button type="button" class=GHOST_BTN disabled=move || source_gate.get().is_none()
                on:click=move |_| if let Some(gate) = source_gate.get_untracked() {
                    open.run(NavTarget {
                        page: TargetPage::Gate(gate),
                        selector: "main h1".into(),
                        hash: None,
                        parent: None,
                        product: None,
                    });
                }>{nav("route.openGate")}</button>
        </div>
    }
}

// ---- «Компания целиком» / «Продукт или услуга целиком» (docs/domain/05 «Quick routes»). ----

/// The viewed position on a loaded quick route.
#[derive(Clone, Copy)]
struct Quick {
    context: RouteContext,
    level: Level,
    path: Memo<Option<NavigatorPath>>,
    index: Memo<usize>,
    /// The remembered position's key.
    key: Memo<String>,
    open: Callback<NavTarget>,
}

impl Quick {
    fn read<R: Default>(self, f: impl FnOnce(&NavigatorPath) -> R) -> R {
        self.path
            .with(|path| path.as_ref().map(f).unwrap_or_default())
    }
    fn product(self) -> Option<Uuid> {
        let id = self
            .context
            .state
            .with(|state| state.quick_product_id.clone());
        id.filter(|_| self.level == Level::Product)
            .and_then(|id| id.parse().ok())
    }
    fn title(self, step: &NavigatorPathStep) -> String {
        unit_title(
            step.gate,
            &step.key,
            step.title.as_deref(),
            self.level == Level::Product,
        )
    }
    fn target(self, step: &NavigatorPathStep) -> Option<NavTarget> {
        nav_target(step.gate, &step.key, self.level, self.product())
    }
    fn remember(self, id: String) {
        let key = self.key.get_untracked();
        self.context.set(move |state| {
            state.quick.insert(key, id);
        });
    }
    /// Views a step of the route.
    fn go(self, index: usize) {
        if let Some(id) = untrack(|| self.read(|path| path.steps.get(index).map(step_id))) {
            self.remember(id);
        }
    }
    /// Views a step and opens its block.
    fn open_step(self, index: usize) {
        let target =
            untrack(|| self.read(|path| path.steps.get(index).and_then(|step| self.target(step))));
        self.go(index);
        if let Some(target) = target {
            self.open.run(target);
        }
    }
}

#[component]
pub fn QuickRoute(context: RouteContext, level: Level) -> impl IntoView {
    let product = Memo::new(move |_| {
        let id = context
            .state
            .with(|state| state.quick_product_id.clone())
            .filter(|_| level == Level::Product)?;
        context.products.with(|products| {
            products
                .iter()
                .find(|product| product.id.to_string() == id)
                .map(|product| (id.clone(), product.name.clone()))
        })
    });
    let path = Memo::new(move |_| {
        context.data.with(|data| {
            let data = data.as_ref()?;
            match level {
                Level::Company => Some(data.company_path.clone()),
                Level::Product => product
                    .with(Option::is_some)
                    .then(|| data.product_path.clone())
                    .flatten(),
            }
        })
    });
    let key = Memo::new(move |_| {
        context
            .state
            .with(|state| quick_key(level, state.quick_product_id.as_deref()))
    });
    let index = Memo::new(move |_| {
        path.with(|path| {
            let path = path.as_ref()?;
            let key = key.get();
            context
                .state
                .with(|state| Some(quick_index(path, state.quick.get(&key).map(String::as_str))))
        })
        .unwrap_or(0)
    });
    let quick = Quick {
        context,
        level,
        path,
        index,
        key,
        open: context.opener(),
    };
    let gates = Gates::load();
    let has_path = Memo::new(move |_| path.with(Option::is_some));
    let heading = move || match level {
        Level::Company => nav("levels.company"),
        Level::Product => product
            .get()
            .map(|(_, name)| name)
            .unwrap_or_else(|| nav("quick.product")),
    };
    let close = move |_| {
        context.set(|state| {
            state.view = if state.active.is_some() {
                View::Route
            } else {
                View::Form
            };
        });
    };
    let picked = Signal::derive(move || product.get().map(|(id, _)| id).unwrap_or_default());
    let pick = Callback::new(move |value: String| {
        context.set(move |state| {
            state.quick_product_id = (!value.is_empty()).then_some(value);
        });
    });
    view! {
        <div class=move || if has_path.get() { "flex flex-col gap-2.5 text-xs" } else { "flex flex-col gap-2 text-xs" }>
            <div class="flex items-start justify-between gap-2">
                <strong class="text-sm">{heading}</strong>
                <button type="button" class=LINK_BTN on:click=close>{nav("quick.close")}</button>
            </div>
            {(level == Level::Product).then(|| view! {
                <label class="flex flex-col gap-1">
                    <span class="font-medium text-ink-muted">{nav("form.product")}</span>
                    <ControlledSelect value=picked on_change=pick>
                        <option value="">{nav("form.chooseProduct")}</option>
                        {move || context.products.get().into_iter().map(|product| view! {
                            <option value=product.id.to_string()>{product.name}</option>
                        }).collect_view()}
                    </ControlledSelect>
                </label>
            })}
            {move || if has_path.get() {
                view! { <QuickSteps quick gates /> }.into_any()
            } else {
                view! {
                    <p class="text-ink-muted">
                        {move || if level == Level::Product && product.with(Option::is_none) { nav("quick.pickProduct") } else { "…".into() }}
                    </p>
                }.into_any()
            }}
        </div>
    }
}

#[component]
fn QuickSteps(quick: Quick, gates: Gates) -> impl IntoView {
    let index = quick.index;
    let current = Memo::new(move |_| quick.read(|path| path.steps.get(index.get()).cloned()));
    let has_current = Memo::new(move |_| current.with(Option::is_some));
    let finished = Memo::new(move |_| quick.read(|path| path.total > 0 && path.done == path.total));
    let missing = Memo::new(move |_| {
        let step = current.get().filter(|_| !finished.get())?;
        quick.context.data.with(|data| {
            data.as_ref()?
                .missing
                .iter()
                .find(|missing| {
                    missing.gate == step.gate
                        && missing.key == step.key
                        && missing.product == (quick.level == Level::Product)
                })
                .cloned()
        })
    });
    // The panel of another step or product starts from its own state.
    let missing_step = Memo::new(move |_| {
        missing.with(|missing| {
            missing
                .as_ref()
                .map(|missing| (quick.key.get(), missing.gate, missing.key.clone()))
        })
    });
    let next = Memo::new(move |_| {
        quick.read(|path| {
            let next = path.next? as usize;
            path.steps.get(next).cloned().map(|step| (next, step))
        })
    });
    let has_next = Memo::new(move |_| next.with(Option::is_some));
    let out_of_scope = Memo::new(move |_| {
        if quick.level == Level::Product {
            return Vec::new();
        }
        quick
            .context
            .data
            .with(|data| data.as_ref().map(|data| data.out_of_scope.clone()))
            .unwrap_or_default()
    });
    let steps = Memo::new(move |_| quick.read(|path| path.steps.len()));
    let last = Memo::new(move |_| index.get() + 1 >= steps.get());
    let title = move || {
        current.with(|step| {
            step.as_ref()
                .map(|step| quick.title(step))
                .unwrap_or_default()
        })
    };
    let position = move || {
        nav_args(
            "quick.step",
            &[
                ("n", &(index.get() + 1).to_string()),
                ("total", &steps.get().to_string()),
            ],
        )
    };
    let status = move || {
        current.with(|step| {
            step.as_ref()
                .map(|step| nav(&format!("status.{}", step.status.as_str())))
        })
    };
    let counts = move |key: &'static str| {
        Signal::derive(move || {
            let (done, total, percent) = quick.read(|path| (path.done, path.total, path.percent));
            nav_args(
                key,
                &[
                    ("done", &done.to_string()),
                    ("total", &total.to_string()),
                    ("percent", &percent.to_string()),
                ],
            )
        })
    };
    view! {
        <Show when=move || has_current.get() fallback=|| view! { <p class="text-ink-muted">{nav("quick.empty")}</p> }>
            <button type="button" class=format!("{LINK_BTN} text-sm font-semibold")
                on:click=move |_| quick.open_step(index.get_untracked())>{title}</button>
            <div class="flex items-center justify-between gap-2 text-ink-muted">
                <span>{position}</span>
                <span class="font-medium">{status}</span>
            </div>
        </Show>
        <ProgressBar text=counts("quick.progress") label=counts("route.progress")
            percent=Signal::derive(move || quick.read(|path| path.percent)) />
        {move || if finished.get() {
            view! { <strong role="status">{nav("quick.finished")}</strong> }.into_any()
        } else if has_current.get() {
            view! {
                <span class="text-ink-faint">{move || current.get().map(|step| gates.label(step.gate))}</span>
            }.into_any()
        } else {
            ().into_any()
        }}
        {move || missing_step.get().map(|_| view! { <MissingDetails quick missing current /> })}
        <Disclosure preference="navigator-quick:QuickRoute" class_name=DETAILS>
            <summary class="cursor-pointer font-medium">{nav("route.howCounted")}</summary>
            <p class="mt-1.5 text-ink-muted">
                {move || nav_args("quick.howCountedText", &[("percent", &quick.read(|path| path.launch_readiness).to_string())])}
            </p>
        </Disclosure>
        <Show when=move || has_next.get()>
            <div class="flex flex-col gap-1">
                <span class="text-ink-faint">{nav("quick.next")}</span>
                <button type="button" class=LINK_BTN
                    on:click=move |_| if let Some((index, _)) = next.get_untracked() { quick.open_step(index); }>
                    {move || next.with(|next| next.as_ref().map(|(_, step)| quick.title(step)))}" →"
                </button>
            </div>
        </Show>
        <Show when=move || has_current.get()>
            <div class="flex gap-1.5">
                <button type="button" class=GHOST_BTN disabled=move || index.get() == 0
                    on:click=move |_| quick.go(index.get_untracked().saturating_sub(1))>{nav("route.prev")}</button>
                <button type="button" class=GHOST_BTN disabled=move || last.get()
                    on:click=move |_| quick.go(index.get_untracked() + 1)>{nav("route.next")}</button>
                <button type="button" class=GHOST_BTN
                    on:click=move |_| quick.remember(String::new())>{nav("route.current")}</button>
            </div>
        </Show>
        <Show when=move || out_of_scope.with(|units| !units.is_empty())>
            <Disclosure preference="navigator-quick:QuickRouteNavigation" class_name=DETAILS>
                <summary class="cursor-pointer font-medium">
                    {move || nav_args("quick.outOfScope", &[("n", &out_of_scope.with(Vec::len).to_string())])}
                </summary>
                <p class="mt-1.5 text-ink-muted">{nav("quick.outOfScopeText")}</p>
                <ul class="mt-1 flex list-disc flex-col gap-0.5 pl-4">
                    {move || out_of_scope.get().into_iter().map(|unit| view! {
                        <li>{gates.label(unit.gate)}{" · "}{unit_title(unit.gate, &unit.key, None, false)}</li>
                    }).collect_view()}
                </ul>
            </Disclosure>
        </Show>
    }
}

/// «Что мешает готовности · Не хватает:» / «Что заполнить» of the viewed step.
#[component]
fn MissingDetails(
    quick: Quick,
    missing: Memo<Option<NavigatorMissing>>,
    current: Memo<Option<NavigatorPathStep>>,
) -> impl IntoView {
    let Some(first) = missing.get_untracked() else {
        return ().into_any();
    };
    let blocking = Signal::derive(move || {
        missing.with(|missing| missing.as_ref().is_some_and(|missing| missing.blocking))
    });
    let lines = move || {
        let missing = missing.get()?;
        let target = current.with(|step| step.as_ref().and_then(|step| quick.target(step)));
        if let Some(note) = missing.note {
            return Some(
                view! {
                    <span>{nav(&format!("missing.notes.{}", note.as_str()))}</span>
                    {(note == NavigatorMissingNote::FooterUndecided).then(|| view! { <span>{nav("missing.footerAction")}</span> })}
                }
                .into_any(),
            );
        }
        let more = missing.items.len().saturating_sub(SHOWN);
        let items = missing.items.iter().take(SHOWN).map(|item| {
            let label = missing_label(&missing.key, item);
            let target = target
                .as_ref()
                .map(|target| missing_target(target, missing.gate, &missing.key, item));
            match target {
                Some(target) => view! {
                    <li>
                        <button type="button" class=format!("{LINK_BTN} text-left")
                            on:click=move |_| quick.open.run(target.clone())>{label}</button>
                    </li>
                }
                .into_any(),
                None => view! { <li>{label}</li> }.into_any(),
            }
        });
        Some(
            view! {
                <span>{nav("missing.lacking")}</span>
                <ul class="flex flex-col gap-0.5">{items.collect_view()}</ul>
                {(more > 0).then(|| view! { <span>{nav_args("missing.more", &[("n", &more.to_string())])}</span> })}
            }
            .into_any(),
        )
    };
    view! {
        <Disclosure preference=format!("missing:{}:{}", first.gate.as_str(), first.key) class_name=DETAILS open=blocking>
            <summary class="cursor-pointer font-medium">
                {move || nav(if blocking.get() { "missing.blocking" } else { "missing.fill" })}
            </summary>
            <div class="mt-1.5 flex flex-col gap-1 text-ink-muted">{lines}</div>
        </Disclosure>
    }
    .into_any()
}
