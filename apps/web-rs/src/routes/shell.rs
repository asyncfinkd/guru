//! The project shell (React `routes/project-layout.tsx`): header, sidebar with
//! quick task, passport link, navigator and gate list, and the routed main area.

use guru_contracts::{BlockStatus, GateDefinition, GateSlug, SidebarGate, Uuid};
use guru_ui::{Alert, DisclosureScope, ProjectDisclosureScope, disclosure_preference};
use leptos::prelude::*;
use leptos_router::{
    components::{A, Outlet},
    hooks::{use_location, use_params_map},
};

use super::{
    header::AppHeader,
    sidebar_anchors::{StepAnchor, step_anchor, step_title},
};
use crate::{
    features::{navigator::targets::ProductSidebar, quick_task::QuickTask},
    i18n::{Options, t, translate},
    queries::{ProjectKey, use_api_queries},
};

const ACTIVE: &str = " bg-brand-soft !text-brand font-medium";

/// One line of a gate's block list; `status` `None`: a link without a status dot.
#[derive(Clone, PartialEq)]
struct SidebarItem {
    key: String,
    title: String,
    status: Option<BlockStatus>,
    opens: Opens,
}

/// What a click on a block does.
#[derive(Clone, PartialEq)]
enum Opens {
    /// A company step: the navigator remembers it, then its anchor is revealed.
    Company(Option<StepAnchor>),
    Anchor(StepAnchor),
    /// A step of this product: it opens through the navigator, which selects
    /// the product first.
    Product(String),
}

/// The company block list of a gate, with the Gate 3 «Визуализация» link.
fn company_items(gate: GateSlug, list: Option<&SidebarGate>) -> Vec<SidebarItem> {
    let mut items = list
        .map(|list| list.steps.as_slice())
        .unwrap_or_default()
        .iter()
        .map(|step| SidebarItem {
            key: step.key.clone(),
            title: step_title(t, gate, &step.key, step.title.as_deref()),
            status: Some(step.status),
            opens: Opens::Company(step_anchor(gate, &step.key)),
        })
        .collect::<Vec<_>>();
    if gate == GateSlug::Implementation && !items.is_empty() {
        items.push(SidebarItem {
            key: "visualization".into(),
            title: t("gates.sidebar.visualization"),
            status: None,
            opens: Opens::Anchor(StepAnchor::new("g4-company-visualization")),
        });
    }
    items
}

/// The steps of «Продукт или услуга целиком» in one gate.
fn product_items(gate: GateSlug, sidebar: &ProductSidebar) -> Vec<SidebarItem> {
    sidebar
        .items(gate)
        .into_iter()
        .map(|(key, title, status)| SidebarItem {
            key,
            title,
            status: Some(status),
            opens: Opens::Product(sidebar.product.clone()),
        })
        .collect()
}

fn show_progress(gate: GateSlug, list: Option<&SidebarGate>) -> Option<(u32, u32)> {
    let list = list?;
    let (blocks, progress) = (list.blocks?, list.progress?);
    (gate != GateSlug::Reports || blocks > 0).then_some((blocks, progress))
}

fn status_name(status: BlockStatus) -> &'static str {
    match status {
        BlockStatus::NotStarted => "not_started",
        BlockStatus::InProgress => "in_progress",
        BlockStatus::Ready => "ready",
        BlockStatus::Problem => "problem",
        BlockStatus::NotRequired => "not_required",
    }
}

/// The parts of the shell that need the browser: the navigator's stored state
/// and its deep links.
#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;
    use crate::{
        features::navigator::{
            Level, NavigatorStore, View,
            open_target::{NavTarget, use_open_target},
            targets::nav_target,
        },
        routes::sidebar_anchors::reveal,
    };

    /// The product lists while the navigator shows «Продукт или услуга целиком»
    /// for a product; `None`: the company lists.
    pub fn use_product_sidebar(
        project_id: &str,
        project: Option<ProjectKey>,
    ) -> Memo<Option<ProductSidebar>> {
        let store = NavigatorStore::for_project(project_id);
        let product = Memo::new(move |_| {
            let state = store.state();
            (state.view == View::Product)
                .then_some(state.quick_product_id)
                .flatten()
        });
        let queries = use_api_queries().expect("API context");
        let cache = queries.cache;
        let navigator = queries.navigator.observe(move || {
            let product = product.get()?.parse::<Uuid>().ok()?;
            cache.navigator_key(project.map(|project| project.project_id), Some(product))
        });
        Memo::new(move |_| {
            Some(ProductSidebar {
                product: product.get()?,
                steps: navigator.data()?.product_path?.steps,
            })
        })
    }

    #[derive(Clone, Copy)]
    pub struct OpenStep {
        project: Uuid,
        open: Callback<NavTarget>,
    }

    pub fn use_open_step(project: Option<ProjectKey>) -> Option<OpenStep> {
        project.map(|project| OpenStep {
            project: project.project_id,
            open: use_open_target(project.project_id),
        })
    }

    impl OpenStep {
        pub(super) fn run(self, gate: GateSlug, item: &SidebarItem) {
            let store = NavigatorStore::for_project(&self.project.to_string());
            let anchor = match &item.opens {
                Opens::Product(product) => {
                    store.update(|state| {
                        state.remember_product_step(product, gate.as_str(), &item.key)
                    });
                    let product = product.parse().ok();
                    if let Some(target) = nav_target(gate, &item.key, Level::Product, product) {
                        self.open.run(target);
                    }
                    return;
                }
                Opens::Company(anchor) => {
                    store.update(|state| state.remember_company_step(gate.as_str(), &item.key));
                    anchor.clone()
                }
                Opens::Anchor(anchor) => Some(anchor.clone()),
            };
            if let Some(anchor) = anchor {
                reveal(anchor, std::time::Duration::from_millis(5000));
            }
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
mod browser {
    use super::*;

    pub fn use_product_sidebar(
        _project_id: &str,
        _project: Option<ProjectKey>,
    ) -> Memo<Option<ProductSidebar>> {
        Memo::new(|_| None)
    }

    #[derive(Clone, Copy)]
    pub struct OpenStep;

    pub fn use_open_step(_project: Option<ProjectKey>) -> Option<OpenStep> {
        None
    }

    impl OpenStep {
        pub(super) fn run(self, _gate: GateSlug, _item: &SidebarItem) {}
    }
}
use browser::{OpenStep, use_open_step, use_product_sidebar};

#[cfg(target_arch = "wasm32")]
#[component]
fn Navigator(project_id: String, project: Option<ProjectKey>) -> impl IntoView {
    view! { <crate::features::navigator::panel::NavigatorPanel project_id project /> }
}
#[cfg(not(target_arch = "wasm32"))]
#[component]
fn Navigator(project_id: String, project: Option<ProjectKey>) -> impl IntoView {
    let _ = (project_id, project);
}

#[component]
pub fn ProjectShell() -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return view! { <Alert>{t("errors.generic")}</Alert> }.into_any();
    };
    let params = use_params_map();
    let cache = queries.cache;
    let me = queries.me.observe(move || Some(cache.auth_epoch()));
    // Memoized as one value: gate navigation and background refetches must keep
    // the mounted shell (open composer text, mobile toggle, focus), as in React.
    let identity = Memo::new(move |_| {
        let project_id = params.read().get("projectId").unwrap_or_default();
        let key = cache.project_key(project_id.parse::<Uuid>().ok());
        let user = me.data().map(|me| me.id.to_string()).unwrap_or_default();
        (project_id, key, user)
    });
    let shell = move || {
        let (project_id, key, user) = identity.get();
        view! {
            <ProjectDisclosureScope user_id=user project_id=project_id.clone()>
                <ShellFrame project_id key />
            </ProjectDisclosureScope>
        }
    };
    shell.into_any()
}

#[component]
fn ShellFrame(project_id: String, key: Option<ProjectKey>) -> impl IntoView {
    let queries = use_api_queries().expect("API context");
    let project = queries.project.observe(move || key);
    let gates = queries.gates.observe(move || Some(()));
    let sidebar = queries.sidebar.observe(move || key);
    let product = use_product_sidebar(&project_id, key);
    let open_step = use_open_step(key);
    let pathname = use_location().pathname;
    let nav_gates = Memo::new(move |_| {
        gates
            .data()
            .unwrap_or_default()
            .into_iter()
            .filter(|gate| gate.in_navigation)
            .collect::<Vec<_>>()
    });
    let passport = format!("/projects/{project_id}/passport");
    let passport_href = passport.clone();
    // Memoized so a project refetch does not remount the routed page.
    let project_error = Memo::new(move |_| {
        if key.is_none() {
            return Some(t("errors.notFound"));
        }
        project.error().map(|error| {
            error
                .server_message()
                .map(str::to_owned)
                .unwrap_or_else(|| t("errors.notFound"))
        })
    });
    view! {
        <div class="flex min-h-screen flex-col">
            <AppHeader />
            <div class="flex min-w-0 flex-1 flex-col lg:flex-row">
                <DisclosureScope name="sidebar">
                    <NavigationFrame>
                        <A href="/" attr:class="mb-4 block px-2 text-xs text-ink-muted hover:text-ink">"← "{t("projects.back")}</A>
                        <p class="mb-4 truncate px-2 text-lg font-semibold">{move || project.data().map(|project| project.name).unwrap_or_else(|| " ".into())}</p>
                        <QuickTask project_id=project_id.clone() project=key />
                        <A href=passport_href.clone()
                            attr:class=move || format!("mb-6 block rounded-lg px-2 py-2 text-sm text-ink-muted hover:bg-canvas hover:text-ink{}", if pathname.get() == passport { ACTIVE } else { "" })>
                            {t("startingPoint.passport.nav")}
                        </A>
                        <Navigator project_id=project_id.clone() project=key />
                        <p class="mb-2 px-2 text-xs font-medium tracking-wide text-ink-faint uppercase">{t("gates.navTitle")}</p>
                        <nav aria-label=t("gates.navTitle")>
                            <ul class="flex flex-col gap-0.5">
                                <For each=move || nav_gates.get() key=|gate| gate.slug children={
                                    let project_id = project_id.clone();
                                    move |gate| {
                                        let slug = gate.slug;
                                        let list = Signal::derive(move || sidebar.data().and_then(|lists| lists.into_iter().find(|list| list.slug == slug)));
                                        view! { <GateLink gate project_id=project_id.clone() list product open_step /> }
                                    }
                                } />
                            </ul>
                        </nav>
                    </NavigationFrame>
                </DisclosureScope>
                <main class="min-w-0 flex-1 px-4 py-6 sm:px-6 lg:px-10 lg:py-8">
                    {move || match project_error.get() {
                        Some(message) => view! { <Alert>{message}</Alert> }.into_any(),
                        None => {
                            let name = pathname.get();
                            view! { <DisclosureScope name=name><Outlet /></DisclosureScope> }.into_any()
                        }
                    }}
                </main>
            </div>
        </div>
    }
}

#[component]
fn NavigationFrame(children: Children) -> impl IntoView {
    let open = RwSignal::new(false);
    let id = "project-navigation";
    view! {
        <aside class="min-w-0 shrink-0 border-b border-line bg-surface lg:w-72 lg:border-r lg:border-b-0">
            <button type="button" class="flex w-full items-center justify-between gap-3 px-4 py-3 text-left text-sm font-medium lg:hidden"
                aria-expanded=move || open.get().to_string() aria-controls=id on:click=move |_| open.update(|open| *open = !*open)>
                {t("gates.navTitle")}
                <span aria-hidden="true">{move || if open.get() { "−" } else { "+" }}</span>
            </button>
            <div id=id class=move || format!("{} max-h-[50svh] overflow-y-auto px-4 py-4 lg:sticky lg:top-0 lg:block lg:max-h-screen lg:py-6", if open.get() { "block" } else { "hidden" })>
                {children()}
            </div>
        </aside>
    }
}

/// «N. Название · K блоков, прогресс X%» with the disclosure of the gate's company blocks.
#[component]
fn GateLink(
    gate: GateDefinition,
    project_id: String,
    list: Signal<Option<SidebarGate>>,
    product: Memo<Option<ProductSidebar>>,
    open_step: Option<OpenStep>,
) -> impl IntoView {
    let slug = gate.slug;
    let name = format!("{}. {}", gate.display_number, gate.title);
    let href = format!("/projects/{project_id}/gates/{}", slug.as_str());
    let pathname = use_location().pathname;
    // Remembered per product and for the company, in the sidebar's scope.
    let scope_name = Memo::new(move |_| {
        product.with(|sidebar| {
            let scope = sidebar.as_ref().map_or("company", |s| s.product.as_str());
            format!("gate:{}:{scope}", slug.as_str())
        })
    });
    let owner = StoredValue::new(Owner::current().expect("component owner"));
    let expanded = move |name: &str| {
        owner.with_value(|owner| owner.with(|| disclosure_preference::<bool>(Some(name))))
    };
    let is_expanded = Memo::new(move |_| expanded(&scope_name.get()).get().unwrap_or(false));
    let items = Memo::new(move |_| {
        product.with(|sidebar| match sidebar {
            Some(sidebar) => product_items(slug, sidebar),
            None => company_items(slug, list.get().as_ref()),
        })
    });
    let list_id = format!("sidebar-blocks-{}", slug.as_str());
    let toggle_name = name.clone();
    let toggle_label = move || {
        let key = if is_expanded.get() {
            "gates.sidebar.hide"
        } else {
            "gates.sidebar.show"
        };
        translate(
            key,
            Options {
                args: &[("gate", &toggle_name)],
                ..Default::default()
            },
        )
    };
    let blocks_label = translate(
        "gates.sidebar.blocks",
        Options {
            args: &[("gate", &name)],
            ..Default::default()
        },
    );
    let active_href = href.clone();
    let link_href = href.clone();
    let list_href = href;
    let control_id = list_id.clone();
    view! {
        <li>
            <div class="relative">
                <A href=link_href
                    attr:class=move || format!("flex items-center gap-3 rounded-lg py-2 pr-10 pl-2 text-sm text-ink-muted hover:bg-canvas hover:text-ink{}", if pathname.get() == active_href { ACTIVE } else { "" })>
                    <span class="flex h-6 w-6 shrink-0 items-center justify-center rounded-md border border-line bg-surface text-xs font-semibold tabular-nums">{gate.display_number}</span>
                    <span class="flex flex-col leading-snug">
                        <span>{gate.title.clone()}</span>
                        {move || show_progress(slug, list.get().as_ref()).map(|(blocks, progress)| view! {
                            <span class="text-xs font-normal text-ink-faint">
                                {translate("startingPoint.gate.progress", Options { args: &[("blocks", &blocks.to_string()), ("progress", &progress.to_string())], ..Default::default() })}
                            </span>
                        })}
                    </span>
                </A>
                <Show when=move || !items.get().is_empty()>
                    <button type="button"
                        class="absolute inset-y-0 right-1 my-auto flex h-8 w-8 items-center justify-center rounded-md text-ink-faint hover:bg-canvas hover:text-ink"
                        aria-expanded=move || is_expanded.get().to_string() aria-controls=control_id.clone()
                        aria-label=toggle_label.clone() title=toggle_label.clone()
                        on:click=move |_| expanded(&scope_name.get_untracked()).set(!is_expanded.get_untracked())>
                        <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2"
                            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"
                            class=move || format!("transition-transform motion-reduce:transition-none {}", if is_expanded.get() { "rotate-90" } else { "" })>
                            <path d="m9 5 7 7-7 7" />
                        </svg>
                    </button>
                </Show>
            </div>
            <Show when=move || !items.get().is_empty()>
                <ul id=list_id.clone() hidden=move || !is_expanded.get() aria-label=blocks_label.clone()
                    class="mt-0.5 mb-1 ml-4 flex flex-col gap-0.5 border-l border-line pl-2">
                    {
                        let list_href = list_href.clone();
                        move || items.get().into_iter().map(|item| {
                            let done = matches!(item.status, Some(BlockStatus::Ready | BlockStatus::NotRequired));
                            let clicked = item.clone();
                            let (title, label, status) = (item.title.clone(), item.title.clone(), item.status);
                            view! {
                                <li>
                                    <A href=list_href.clone() attr:title=title
                                        on:click=move |event| {
                                            // A product step opens through the navigator instead of the link.
                                            if matches!(clicked.opens, Opens::Product(_)) { event.prevent_default(); }
                                            if let Some(open) = open_step { open.run(slug, &clicked); }
                                        }
                                        attr:class="flex items-start gap-2 rounded-md px-1.5 py-1.5 text-xs leading-snug text-ink-muted hover:bg-canvas hover:text-ink">
                                        {match status {
                                            None => view! { <span aria-hidden="true" class="mt-0.5 h-2 w-2 shrink-0"></span> }.into_any(),
                                            Some(_) => view! { <span aria-hidden="true" class=format!("mt-0.5 h-2 w-2 shrink-0 rounded-full border {}", if done { "border-status-ready bg-status-ready" } else { "border-ink-faint" })></span> }.into_any(),
                                        }}
                                        <span>
                                            {label}
                                            {status.map(|status| view! {
                                                <span class="sr-only">{format!(" · {}", t(&format!("startingPoint.status.{}", status_name(status))))}</span>
                                            })}
                                        </span>
                                    </A>
                                </li>
                            }
                        }).collect_view()
                    }
                </ul>
            </Show>
        </li>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_contracts::SidebarStep;

    fn list(slug: GateSlug, blocks: Option<u32>, steps: &[&str]) -> SidebarGate {
        SidebarGate {
            blocks,
            progress: blocks.map(|_| 40),
            slug,
            steps: steps
                .iter()
                .map(|key| SidebarStep {
                    key: (*key).into(),
                    status: BlockStatus::Ready,
                    title: None,
                })
                .collect(),
        }
    }

    #[test]
    fn gate_progress_and_implementation_visualization_follow_react() {
        assert_eq!(
            show_progress(
                GateSlug::Reports,
                Some(&list(GateSlug::Reports, Some(0), &[]))
            ),
            None
        );
        assert_eq!(
            show_progress(
                GateSlug::Analytics,
                Some(&list(GateSlug::Analytics, Some(0), &[]))
            ),
            Some((0, 40))
        );
        assert_eq!(
            show_progress(
                GateSlug::Analytics,
                Some(&list(GateSlug::Analytics, None, &[]))
            ),
            None
        );
        let implementation = company_items(
            GateSlug::Implementation,
            Some(&list(GateSlug::Implementation, Some(2), &["message"])),
        );
        assert_eq!(implementation.len(), 2);
        assert_eq!(implementation[1].key, "visualization");
        assert_eq!(implementation[1].status, None);
        assert!(
            company_items(
                GateSlug::Implementation,
                Some(&list(GateSlug::Implementation, Some(0), &[]))
            )
            .is_empty()
        );
    }
}
