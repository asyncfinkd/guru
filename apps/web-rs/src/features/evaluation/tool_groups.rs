//! The tool groups of the company or a product and their cards. Port of
//! `tool-groups.tsx`.

use guru_contracts::{
    EvalExactDirectReport, EvaluationCatalog, EvaluationImportStatus, EvaluationPlatform,
    EvaluationTool, EvaluationToolView, GateSlug, Uuid,
};
use guru_ui::{Disclosure, DisclosureScope, StatusKind, StatusPill};
use leptos::{html, prelude::*};
use leptos_router::components::A;

use super::active_card::ActiveCard;
use super::active_tool::{Level, catalog_tools};
use super::business_workspace::SearchBusinessWorkspace;
use super::exact_direct_report::ExactDirectReportCard;
use super::export_guide::{GuideScope, Place, tool_purpose};
use super::links::report_fact_hash;
use crate::features::gates::WorkflowGroup;
use crate::features::traffic::ui::gate_path;
use crate::i18n::{t, ta};

fn te(key: &str) -> String {
    t(&format!("evaluation.{key}"))
}

/// One scope's tool groups; which tool is active and whether its card is open
/// come from the page.
#[derive(Clone, Copy)]
pub struct Tools {
    pub project: Uuid,
    pub product: Option<Uuid>,
    /// The product that the page shows.
    pub selected: Signal<Option<Uuid>>,
    pub name: Signal<String>,
    pub catalog: Memo<EvaluationCatalog>,
    /// The tool of this scope that is active, if any.
    pub active: Signal<Option<EvaluationTool>>,
    pub open: Signal<bool>,
    pub exact: Memo<Option<EvalExactDirectReport>>,
    pub exact_hash: Signal<String>,
    pub select: Callback<EvaluationTool>,
    pub reveal: Callback<EvaluationTool>,
}

impl Tools {
    fn level(self) -> Level {
        self.product.map_or(Level::Company, |_| Level::Product)
    }

    pub fn guide_scope(self) -> Signal<GuideScope> {
        let product = self.product.map(|id| id.to_string());
        Signal::derive(move || GuideScope {
            name: self.name.get(),
            product: product.clone(),
        })
    }
}

fn names(views: &[EvaluationToolView]) -> Vec<EvaluationTool> {
    views.iter().map(|view| view.tool).collect()
}

#[component]
pub fn ToolGroups(tools: Tools) -> impl IntoView {
    let catalog = tools.catalog;
    let any = Memo::new(move |_| {
        catalog.with(|catalog| !catalog.groups.is_empty() || !catalog.separate.is_empty())
    });
    let platforms = Memo::new(move |_| {
        catalog.with(|catalog| {
            let groups = catalog.groups.iter();
            groups.map(|group| group.platform).collect::<Vec<_>>()
        })
    });
    let separate = Memo::new(move |_| catalog.with(|catalog| names(&catalog.separate)));
    let level = tools.level().as_str();
    let place = Place {
        platform: EvaluationPlatform::Yandex,
        category: None,
    };
    view! {
        <Show when=move || any.get()>
            <WorkflowGroup title=t("gates.workflow.sourceResults") scope=level
                label_id=format!("gate4-workflow-{level}")>
                <For each=move || platforms.get() key=|platform| *platform let:platform>
                    <PlatformGroup tools platform />
                </For>
                <For each=move || separate.get() key=|tool| *tool let:tool>
                    <ToolCard tools tool place />
                </For>
            </WorkflowGroup>
        </Show>
    }
}

#[component]
fn PlatformGroup(tools: Tools, platform: EvaluationPlatform) -> impl IntoView {
    let categories = Memo::new(move |_| {
        tools.catalog.with(|catalog| {
            let mut groups = catalog.groups.iter();
            let own = groups.find(|group| group.platform == platform);
            let categories = own.into_iter().flat_map(|group| &group.categories);
            categories
                .map(|own| (own.category, names(&own.direct), names(&own.tools)))
                .collect::<Vec<_>>()
        })
    });
    let name = te(&format!("platforms.{}", platform.as_str()));
    let title = ta(
        &format!("evaluation.groupTitle.{}", tools.level().as_str()),
        &[("platform", &name)],
    );
    view! {
        <Disclosure preference=format!("platform:{}", platform.as_str())
            class_name="rounded-xl border border-line bg-surface"
            attr:data-evaluation-platform=platform.as_str()>
            <summary class="cursor-pointer px-5 py-4 text-sm font-medium">{title}</summary>
            <div class="flex flex-col gap-4 border-t border-line px-5 py-4">
                <For each=move || categories.get() key=Clone::clone
                    children=move |(category, direct, own)| {
                        let place = Place { platform, category: Some(category) };
                        let title = te(&format!("categories.{}", category.as_str()));
                        let label = title.clone();
                        let cards = move |own: Vec<EvaluationTool>| own.into_iter()
                            .map(|tool| view! { <ToolCard tools tool place /> })
                            .collect_view();
                        view! {
                            <section aria-label=label class="flex flex-col gap-2">
                                <h3 class="text-xs font-semibold tracking-wide text-ink-muted uppercase">{title}</h3>
                                {(!direct.is_empty()).then(|| view! {
                                    <Disclosure preference=format!("direct-family:{}", category.as_str())
                                        class_name="rounded-lg border border-line"
                                        attr:data-evaluation-family="yandex_direct">
                                        <summary class="cursor-pointer px-4 py-3 text-sm font-medium">{te("directFamily")}</summary>
                                        <div class="flex flex-col gap-2 border-t border-line px-4 py-3">
                                            {cards(direct)}
                                        </div>
                                    </Disclosure>
                                })}
                                {cards(own)}
                            </section>
                        }
                    }
                />
            </div>
        </Disclosure>
    }
}

/// Only the colours of the pill; its label is the import state.
const fn pill(status: EvaluationImportStatus) -> StatusKind {
    match status {
        EvaluationImportStatus::NotLoaded => StatusKind::NotStarted,
        EvaluationImportStatus::Loaded => StatusKind::Ready,
    }
}

/// A tool: name, import state, purpose. A click on the header makes it the
/// active tool, whose card opens with everything; a click on the header of the
/// open active card only closes it.
#[component]
fn ToolCard(tools: Tools, tool: EvaluationTool, place: Place) -> impl IntoView {
    let status = Memo::new(move |_| {
        tools.catalog.with(|catalog| {
            catalog_tools(catalog)
                .find(|own| own.tool == tool)
                .and_then(|own| own.status)
        })
    });
    let active = Memo::new(move |_| tools.active.get() == Some(tool));
    let open = Memo::new(move |_| active.get() && tools.open.get());
    let node = NodeRef::<html::Details>::new();
    let border = move || {
        if active.get() {
            "rounded-lg border border-ink-muted"
        } else {
            "rounded-lg border border-line"
        }
    };
    view! {
        <details node_ref=node class=border id=report_fact_hash(tool, tools.product)
            data-evaluation-tool=tool.as_str() data-active=move || active.get().then_some("true")
            open=move || open.get()
            on:toggle=move |_| {
                // Opened by a link, not by its header.
                if node.get_untracked().is_some_and(|node| node.open()) && !open.get_untracked() {
                    tools.reveal.run(tool);
                }
            }>
            <summary class="cursor-pointer px-4 py-3" on:click=move |event| {
                event.prevent_default();
                tools.select.run(tool);
            }>
                <span class="flex min-w-0 flex-col gap-0.5">
                    <span class="flex flex-wrap items-center gap-2">
                        <strong class="text-sm font-medium">{te(&format!("tools.{}.label", tool.as_str()))}</strong>
                        {move || status.get().map(|status| view! {
                            <StatusPill status=pill(status) label=te(&format!("status.{}", status.as_str())) />
                        })}
                    </span>
                    {tool_purpose(tool).map(|purpose| view! {
                        <span class="text-xs text-ink-muted">{purpose}</span>
                    })}
                </span>
            </summary>
            <Show when=move || open.get()>
                <DisclosureScope name=format!("tool:{}", tool.as_str())>
                    <div class="flex flex-col gap-4 border-t border-line px-4 py-3">
                        <Workspace tools tool place />
                    </div>
                </DisclosureScope>
            </Show>
        </details>
    }
}

/// The selected tool, or the exact historical report named by the link.
#[component]
fn Workspace(tools: Tools, tool: EvaluationTool, place: Place) -> impl IntoView {
    let monitoring = tool == EvaluationTool::YandexOrganic && tools.product.is_none();
    move || {
        let exact = tools
            .exact
            .get()
            .filter(|report| report.placement == tool && report.page.product_id == tools.product);
        if let Some(report) = exact {
            let hash = tools.exact_hash.get();
            let content = if tool == EvaluationTool::YandexSearch {
                view! { <SearchBusinessWorkspace tools report=report.clone() /> }.into_any()
            } else {
                view! { <ActiveCard tools tool place exact=report.clone() /> }.into_any()
            };
            return view! {
                <ExactDirectReportCard project=tools.project hash report />
                {content}
            }
            .into_any();
        }
        if tool == EvaluationTool::YandexSearch {
            return view! { <SearchBusinessWorkspace tools /> }.into_any();
        }
        view! {
            {monitoring.then(|| view! { <WebmasterMonitoring project=tools.project /> })}
            <ActiveCard tools tool place />
        }
        .into_any()
    }
}

/// «Контроль индексации и позиций»: steps 3.1–3.3 of «Вебмастер». The checks
/// need its API, which is not ported in React either: «Проверить» stays
/// disabled and every step «Требует наблюдения».
#[component]
fn WebmasterMonitoring(project: Uuid) -> impl IntoView {
    let tw = |key: &str| te(&format!("webmaster.{key}"));
    let gate2 = format!(
        "{}#g2-company-webmaster",
        gate_path(project, GateSlug::TrafficReadiness)
    );
    let step = move |number: &'static str| {
        let ts = move |key: &str| tw(&format!("steps.s3{number}.{key}"));
        view! {
            <li class="flex flex-col gap-1 rounded-md border border-line px-3 py-2 text-sm">
                <span class="flex flex-wrap items-center gap-2">
                    <span class="text-xs text-ink-muted">"3."{number}</span>
                    <strong class="font-medium">{ts("title")}</strong>
                    <StatusPill status=StatusKind::InProgress label=tw("attention") />
                </span>
                <p class="text-xs text-ink-muted">{ts("lead")}</p>
                <Disclosure preference="tool-groups:WebmasterMonitoring">
                    <summary class="cursor-pointer text-xs font-medium">{tw("how")}</summary>
                    <p class="mt-1 text-xs">{ts("how")}</p>
                </Disclosure>
                <p class="text-xs">{tw("press")}</p>
                <p class="text-xs text-ink-muted">{tw("notChecked")}</p>
                <span class="flex flex-wrap items-center gap-3">
                    <button type="button" disabled title=tw("checkUnavailable")
                        class="self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50">
                        {tw("check")}
                    </button>
                    <a href="https://webmaster.yandex.ru/" target="_blank" rel="noopener noreferrer"
                        class="text-xs font-medium underline underline-offset-2">
                        {tw("open")}
                    </a>
                </span>
            </li>
        }
    };
    view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line px-4 py-3" aria-labelledby="g4-wm-title">
            <header class="flex flex-wrap items-center justify-between gap-2">
                <h4 id="g4-wm-title" class="text-sm font-semibold">{tw("title")}</h4>
                <A href=gate2 attr:class="text-xs font-medium underline underline-offset-2">{tw("openGate2")}</A>
            </header>
            <ol class="flex flex-col gap-3">{["1", "2", "3"].map(step).collect_view()}</ol>
        </section>
    }
}
