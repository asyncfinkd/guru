//! Gate 0 «Компания» section. Port of `CompanySection`, `Block`, `BasicInfo`
//! and `SectionHeader` in `gate0-page.tsx`, `LazyDetails`, `StatusPill`,
//! `WorkflowGroup` and the company skeletons. Classes, elements and strings
//! follow the React reference.

use guru_api_client::ApiError;
use guru_contracts::{BlockStatus, StartingPointStatus, Uuid};
use guru_ui::{Alert, Disclosure, Skeleton, disclosure_preference};
use leptos::prelude::*;
use leptos_router::components::A;

use super::foundation::CompanyFoundationPanel;
use super::goals::ProjectGoalBlock;
use super::keywords::KeywordFoundationBlock;
use super::offers::OffersBlock;
use super::segments::SegmentationBlock;
use super::statements::{BrandPurposeBlock, PositioningBlock};
use super::usp::UspBlock;
use crate::forms::serial_save::{self, SaveState, is_field_error};
use crate::i18n::{Options, t, translate};
use crate::queries::{QueryView, use_api_queries};

pub(super) fn ta(key: &str, args: &[(&str, &str)]) -> String {
    translate(
        key,
        Options {
            args,
            ..Default::default()
        },
    )
}

pub(super) fn error_message(error: &ApiError) -> String {
    serial_save::error_message(error, || t("errors.generic"))
}

/// DOM id of a Gate 0 block, for «→ Gate 0 · …» links.
pub fn block_anchor(key: &str) -> String {
    format!("gate0-block-{key}")
}

/// Open a Gate 0 block (a section, or a disclosure it opens) and bring it into view.
pub fn jump(key: &str) {
    use wasm_bindgen::JsCast;
    let Some(element) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(&block_anchor(key)))
    else {
        return;
    };
    if let Some(details) = element.dyn_ref::<web_sys::HtmlDetailsElement>() {
        details.set_open(true);
    }
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    options.set_block(web_sys::ScrollLogicalPosition::Start);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}

pub(super) fn pill_classes(status: BlockStatus) -> &'static str {
    match status {
        BlockStatus::NotStarted => "border-line text-ink-muted",
        BlockStatus::InProgress => "border-status-work/40 text-status-work",
        BlockStatus::Ready => "border-status-ready/40 text-status-ready",
        BlockStatus::Problem => "border-status-problem/40 text-status-problem",
        BlockStatus::NotRequired => "border-line text-ink-faint",
    }
}

/// `starting-point/status-pill.tsx`.
#[component]
pub(super) fn StatusPill(#[prop(into)] status: Signal<BlockStatus>) -> impl IntoView {
    view! {
        <span class=move || format!("shrink-0 rounded-full border px-2 py-0.5 text-xs font-medium {}", pill_classes(status.get()))>
            {move || t(&format!("startingPoint.status.{}", status.get().as_str()))}
        </span>
    }
}

/// The error alert and `role=status` line shared by the serial forms.
#[component]
pub(super) fn SaveLine(#[prop(into)] state: Signal<SaveState>) -> impl IntoView {
    view! {
        {move || state.with(|state| state.error().filter(|error| !is_field_error(error)).map(error_message)).map(|message| {
            view! { <Alert>{message}</Alert> }
        })}
        <p role="status" class="text-xs text-ink-muted">{move || t(state.with(SaveState::status_key))}</p>
    }
}

/// `LazyDetails` inside a project disclosure scope: the remembered preference
/// opens it, and the body mounts on the first open and stays mounted.
#[component]
pub(super) fn LazyDetails(
    #[prop(optional, into)] id: Option<String>,
    #[prop(into)] storage_key: String,
    class_name: &'static str,
    body_class: &'static str,
    summary: ViewFn,
    children: ChildrenFn,
) -> impl IntoView {
    let remembered = disclosure_preference::<bool>(Some(&storage_key)).get();
    let opened = RwSignal::new(remembered == Some(true));
    view! {
        <Disclosure attr:id=id preference=storage_key class_name=class_name
            on_toggle=Callback::new(move |open: bool| if open { opened.set(true) })>
            {summary.run()}
            <div class=body_class>{move || opened.get().then(|| children())}</div>
        </Disclosure>
    }
}

#[component]
fn Block(
    key: &'static str,
    project: Uuid,
    #[prop(into)] status: Signal<BlockStatus>,
    children: ChildrenFn,
) -> impl IntoView {
    let title = t(&format!("startingPoint.blocks.{key}"));
    let summary = ViewFn::from(move || {
        let title = title.clone();
        view! {
            <summary class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
                <span class="text-sm font-medium">{title}</span>
                <StatusPill status />
            </summary>
        }
    });
    view! {
        <LazyDetails id=block_anchor(key) storage_key=format!("{project}:starting-point:{key}")
            class_name="rounded-xl border border-line bg-surface" body_class="border-t border-line px-5 py-4"
            summary>
            {children()}
        </LazyDetails>
    }
}

#[component]
pub(super) fn SectionHeader(title: String, lead: String) -> impl IntoView {
    view! {
        <div class="mb-4">
            <h2 class="text-lg font-semibold">{title}</h2>
            <p class="mt-1 text-sm text-ink-muted">{lead}</p>
        </div>
    }
}

/// `features/gates/workflow-group.tsx`.
#[component]
pub fn WorkflowGroup(
    title: String,
    scope: &'static str,
    #[prop(into)] label_id: String,
    children: Children,
) -> impl IntoView {
    let heading = ta(
        "gates.workflow.label",
        &[
            ("title", &title),
            ("scope", &t(&format!("gates.workflow.{scope}"))),
        ],
    );
    let heading_id = label_id.clone();
    view! {
        <section aria-labelledby=label_id class="flex min-w-0 flex-col gap-2">
            <h3 id=heading_id class="text-sm font-semibold text-ink-muted">{heading}</h3>
            {children()}
        </section>
    }
}

const COMPANY_GROUPS: &[(&str, &[&str])] = &[
    ("baseline", &["basic-info", "project-goal", "brand-purpose"]),
    (
        "audienceOffer",
        &[
            "segmentation",
            "positioning",
            "usp",
            "offer",
            "keyword-foundation",
        ],
    ),
    ("infrastructure", &["marketing-system"]),
];

fn block_body(key: &'static str, project: Uuid) -> AnyView {
    match key {
        "basic-info" => view! { <BasicInfo project /> }.into_any(),
        "project-goal" => view! { <ProjectGoalBlock project /> }.into_any(),
        "brand-purpose" => view! { <BrandPurposeBlock project /> }.into_any(),
        "segmentation" => view! { <SegmentationBlock project /> }.into_any(),
        "positioning" => view! { <PositioningBlock project /> }.into_any(),
        "usp" => view! { <UspBlock project /> }.into_any(),
        "offer" => view! { <OffersBlock project /> }.into_any(),
        "keyword-foundation" => view! { <KeywordFoundationBlock project /> }.into_any(),
        // The marketing system body follows in G00c; its summary and status are
        // complete.
        _ => ().into_any(),
    }
}

/// Gate 0 «Компания»: the section header and the three workflow groups.
#[component]
pub fn CompanySection(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let status = queries
        .starting_point_status
        .observe(move || cache.project_key(Some(project)));
    let phase = Memo::new(move |_| {
        if status.error().is_some() {
            0
        } else if status.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || status.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! {
            <section>
                <SectionHeader title=t("startingPoint.gate.company") lead=t("startingPoint.gate.companyLead") />
                <CompanyBlocksSkeleton />
            </section>
        }
        .into_any(),
        _ => view! { <Groups project status /> }.into_any(),
    })
    .into_any()
}

#[component]
fn Groups(project: Uuid, status: QueryView<StartingPointStatus>) -> impl IntoView {
    let data = Memo::new(move |previous: Option<&StartingPointStatus>| {
        status
            .data()
            .or_else(|| previous.cloned())
            .expect("mounted with data")
    });
    let groups = COMPANY_GROUPS
        .iter()
        .map(|&(title, keys)| {
            let shown = Memo::new(move |_| {
                data.with(|data| {
                    data.blocks
                        .iter()
                        .filter(|block| block.scope == "company")
                        .filter_map(|block| keys.iter().find(|key| **key == block.key).copied())
                        .collect::<Vec<&'static str>>()
                })
            });
            view! {
                <WorkflowGroup title=t(&format!("gates.workflow.{title}")) scope="company"
                    label_id=format!("gate0-workflow-company-{title}")>
                    {(title == "audienceOffer").then(|| view! { <CompanyFoundationPanel project /> })}
                    <For each=move || shown.get() key=|key| *key let:key>
                        {
                            let block_status = Signal::derive(move || data.with(|data| {
                                data.blocks.iter().find(|block| block.key == key)
                                    .map_or(BlockStatus::NotStarted, |block| block.status)
                            }));
                            view! { <Block key project status=block_status>{move || block_body(key, project)}</Block> }
                        }
                    </For>
                </WorkflowGroup>
            }
        })
        .collect_view();
    view! {
        <section>
            <SectionHeader title=t("startingPoint.gate.company") lead=t("startingPoint.gate.companyLead") />
            <div class="flex min-w-0 flex-col gap-4">{groups}</div>
        </section>
    }
}

/// «Базовые сведения · Компания».
#[component]
fn BasicInfo(project: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let project_query = queries
        .project
        .observe(move || cache.project_key(Some(project)));
    let profile = queries
        .profile
        .observe(move || cache.project_key(Some(project)));
    let labels = [
        "startingPoint.passport.name",
        "startingPoint.passport.niche",
        "startingPoint.passport.website",
        "startingPoint.passport.geography",
        "startingPoint.passport.description",
    ];
    let rows = move || {
        let (Some(project), Some(profile)) = (project_query.data(), profile.data()) else {
            return None;
        };
        Some(
            [
                Some(project.name),
                profile.niche,
                profile.website,
                profile.geography,
                profile.description,
            ]
            .into_iter()
            .zip(labels)
            .map(|(value, label)| (t(label), value.unwrap_or_default()))
            .collect::<Vec<_>>(),
        )
    };
    // A refetch without a new error keeps the passport link mounted.
    let failure = Memo::new(move |_| project_query.error().or_else(|| profile.error()));
    view! {
        {move || match failure.get() {
            Some(error) => view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
            None => view! {
                <div class="flex flex-col gap-4">
                    {move || match rows() {
                        None => view! { <BasicInfoSkeleton labels=labels.iter().map(|label| t(label)).collect() /> }.into_any(),
                        Some(rows) => view! {
                            <dl class="grid grid-cols-1 gap-x-6 gap-y-3 text-sm sm:grid-cols-[12rem_1fr]">
                                {rows.into_iter().map(|(label, value)| {
                                    let empty = value.is_empty();
                                    view! {
                                        <div class="contents">
                                            <dt class="text-ink-muted">{label}</dt>
                                            <dd class=if empty { "text-ink-faint" } else { "text-ink" }>
                                                {if empty { t("startingPoint.gate.notSpecified") } else { value }}
                                            </dd>
                                        </div>
                                    }
                                }).collect_view()}
                            </dl>
                        }.into_any(),
                    }}
                    <div>
                        <A href=format!("/projects/{project}/passport")
                            attr:class="inline-flex h-9 items-center rounded-lg border border-line px-3 text-sm font-medium hover:bg-canvas">
                            {t("startingPoint.gate.openPassport")}
                        </A>
                    </div>
                </div>
            }.into_any(),
        }}
    }
    .into_any()
}

// Placeholders that match the loaded blocks 1:1 (`skeletons.tsx`).

#[component]
pub(super) fn Loading(class_name: &'static str, children: Children) -> impl IntoView {
    view! {
        <div role="status" aria-busy="true" aria-label=t("startingPoint.gate.loading") class=class_name>
            {children()}
        </div>
    }
}

#[component]
pub(super) fn FieldSkeleton(#[prop(optional)] area: bool) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1.5 ">
            <Skeleton class_name="h-4 w-32" />
            <Skeleton class_name=if area { "h-[58px] rounded-lg" } else { "h-10 rounded-lg" } />
            <Skeleton class_name="h-3 w-3/4" />
        </div>
    }
}

#[component]
pub(super) fn SaveLineSkeleton() -> impl IntoView {
    view! { <Skeleton class_name="h-3 w-48" /> }
}

#[component]
pub(super) fn ScopeSkeleton() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1.5">
            <Skeleton class_name="h-4 w-40" />
            <Skeleton class_name="h-4 w-full" />
        </div>
    }
}

#[component]
fn BasicInfoSkeleton(labels: Vec<String>) -> impl IntoView {
    view! {
        <dl class="grid grid-cols-1 gap-x-6 gap-y-3 text-sm sm:grid-cols-[12rem_1fr]">
            {labels.into_iter().map(|label| view! {
                <div class="contents">
                    <dt class="text-ink-muted">{label}</dt>
                    <dd class="flex items-center"><Skeleton class_name="h-4 w-2/3" /></dd>
                </div>
            }).collect_view()}
        </dl>
    }
}

#[component]
fn CompanyBlocksSkeleton() -> impl IntoView {
    view! {
        <Loading class_name="flex flex-col gap-2">
            {(0..5).map(|_| view! {
                <div class="flex items-center justify-between gap-4 rounded-xl border border-line bg-surface px-5 py-4">
                    <Skeleton class_name="h-4 w-48" />
                    <Skeleton class_name="h-5 w-20 rounded-full" />
                </div>
            }).collect_view()}
        </Loading>
    }
}
