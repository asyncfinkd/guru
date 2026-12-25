//! Gate 0 «Компания» section. Port of `CompanySection`, `Block`, `BasicInfo`
//! and `SectionHeader` in `gate0-page.tsx`, `LazyDetails`, `StatusPill` and the
//! company skeletons. Classes, elements and strings
//! follow the React reference.

use guru_api_client::ApiError;
use guru_contracts::{BlockStatus, StartingPointStatus, Uuid};
use guru_ui::{Alert, Disclosure, Skeleton, disclosure_preference};
use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_location};

pub(crate) use super::foundation::{CompanyFoundationPanel, ProductFoundationPanel};
use super::goals::ProjectGoalBlock;
use super::keywords::KeywordFoundationBlock;
use super::marketing::MarketingSystemBlock;
use super::offers::OffersBlock;
use super::segments::SegmentationBlock;
use super::statements::{BrandPurposeBlock, PositioningBlock};
use super::usp::UspBlock;
use crate::features::gates::WorkflowGroup;
pub(super) use crate::features::gates::{block_anchor, jump};
use crate::forms::serial_save::{self, SaveState, is_field_error};
use crate::i18n::{Options, t, translate};
use crate::queries::use_api_queries;

pub(crate) fn ta(key: &str, args: &[(&str, &str)]) -> String {
    translate(
        key,
        Options {
            args,
            ..Default::default()
        },
    )
}

pub(crate) fn error_message(error: &ApiError) -> String {
    serial_save::error_message(error, || t("errors.generic"))
}

pub(crate) fn pill_classes(status: BlockStatus) -> &'static str {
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
pub(crate) fn StatusPill(#[prop(into)] status: Signal<BlockStatus>) -> impl IntoView {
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

/// Whether the address hash points at `anchor` itself (`Some(true)`) or into it.
fn hash_opens(hash: &str, anchor: &str) -> Option<bool> {
    match hash.strip_prefix('#')?.strip_prefix(anchor)? {
        "" => Some(true),
        rest => rest.starts_with('-').then_some(false),
    }
}

/// `LazyDetails` inside a project disclosure scope: the remembered preference
/// opens it, and the body mounts on the first open and stays mounted. With
/// `anchor`, an address hash `#anchor` (or `#anchor-…` inside it) opens it on
/// mount; `#anchor` also scrolls to the element with that id.
#[component]
pub(crate) fn LazyDetails(
    #[prop(optional, into)] id: Option<String>,
    #[prop(into)] storage_key: String,
    #[prop(optional)] anchor: &'static str,
    class_name: &'static str,
    body_class: &'static str,
    summary: ViewFn,
    children: ChildrenFn,
) -> impl IntoView {
    let remembered = disclosure_preference::<bool>(Some(&storage_key)).get();
    let target = Some(anchor)
        .filter(|anchor| !anchor.is_empty())
        .and_then(|anchor| {
            // The router's: a link inside the application changes `window.location`
            // only after its page has been rendered.
            let hash = use_location().hash.get_untracked();
            hash_opens(&hash, anchor).map(|whole| (anchor, whole))
        });
    // Set only once: a remembered block also gets `toggle` and would build its
    // body anew.
    let opened = RwSignal::new(remembered == Some(true) || target.is_some());
    let body = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        use leptos::wasm_bindgen::JsCast;
        let Some((anchor, whole)) = target else {
            return;
        };
        let details = body.get().and_then(|body| body.parent_element());
        if let Some(details) =
            details.and_then(|d| d.dyn_into::<web_sys::HtmlDetailsElement>().ok())
        {
            details.set_open(true);
        }
        if whole && let Some(element) = document().get_element_by_id(anchor) {
            element.scroll_into_view();
        }
    });
    view! {
        <Disclosure attr:id=id preference=storage_key class_name=class_name open=target.is_some()
            on_toggle=Callback::new(move |open: bool| if open && !opened.get_untracked() { opened.set(true) })>
            {summary.run()}
            <div node_ref=body class=body_class>{move || opened.get().then(|| children())}</div>
        </Disclosure>
    }
}

#[component]
pub(super) fn Block(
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
        "marketing-system" => view! { <MarketingSystemBlock project /> }.into_any(),
        _ => ().into_any(),
    }
}

/// Gate 0 «Компания»: the section header and the three workflow groups.
#[component]
pub(super) fn CompanyGroups(project: Uuid, data: Memo<StartingPointStatus>) -> impl IntoView {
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
pub(super) fn CompanyBlocksSkeleton() -> impl IntoView {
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
