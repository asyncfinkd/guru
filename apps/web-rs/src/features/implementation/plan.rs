//! «Контент-план» of the company or a product: the period, the priorities, the
//! progress and the directions with their activities. Port of
//! `content-plan.tsx` and `content-plan-period.tsx`.

use std::time::Duration;

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{
    ContentPlan, GateSlug, ImplementationToolGroup, PlanBaseAd, PlanBaseFormat, PlanBaseInput,
    PlanPeriodInput, PlanPeriodUnit, PlanPriority, PlanProgressLine,
};
use guru_ui::{Alert, Disclosure, Skeleton};
use leptos::prelude::*;
use leptos_router::components::A;

use super::blog::CompanyBlogBlock;
use super::company_search::CompanyPaidTools;
use super::later::Later;
use super::materials::CreativeMaterials;
use super::message::{Scope, kept};
use super::plan_direction::{PRESSED, PlanDirection};
use super::plan_model::{period_parts, whole_number};
use super::product_tools::ProductTools;
use super::reveal::open_visualization;
use super::tools::{CompanyToolsGuide, ToolGroup, Tools};
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::features::traffic::ui::gate_path;
use crate::forms::serial_save::Serial;
use crate::i18n::t;
use crate::queries::{ApiQueries, FeatureKey, ProjectKey, use_api_queries};

pub(super) const SMALL: &str = "rounded-lg border border-line px-2.5 py-1 text-xs font-medium hover:bg-canvas disabled:cursor-not-allowed disabled:opacity-50";
pub(super) const FIELD: &str = "rounded-lg border border-line bg-surface px-2 py-1 text-sm";

pub(super) fn tp(key: &str) -> String {
    t(&format!("implementation.plan.{key}"))
}

pub(super) fn tpa(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("implementation.plan.{key}"), args)
}

/// The DOM id prefix of a plan's blocks.
pub(super) const fn plan_anchor(scope: Scope) -> &'static str {
    match scope.product {
        Some(_) => "g4-product",
        None => "g4-company",
    }
}

/// One plan and its changes. Each kind of change has its own pending state and
/// error, as a mutation of React; the first error of them is shown.
#[derive(Clone, Copy)]
pub(super) struct Plan {
    pub scope: Scope,
    priority: RwSignal<PlanPriority>,
    pub period: Save,
    pub base: Save,
    pub add: Save,
    pub date: Save,
    pub remove: Save,
    pub dock: Save,
    pub bind: Save,
}

impl Plan {
    fn new(scope: Scope, priority: RwSignal<PlanPriority>) -> Self {
        let own = || Save::new(scope.project);
        // Only the period and the base wait for their own earlier save.
        let queued = || Save::queued(scope.project, Serial::new());
        Self {
            scope,
            priority,
            period: queued(),
            base: queued(),
            add: own(),
            date: own(),
            remove: own(),
            dock: own(),
            bind: own(),
        }
    }

    fn error(self) -> Option<ApiError> {
        [
            self.period,
            self.base,
            self.add,
            self.date,
            self.remove,
            self.dock,
            self.bind,
        ]
        .into_iter()
        .find_map(|save| save.error.get())
    }

    /// Every change reads the plan again. As in React, it stays pending until
    /// the shown plan has come; `done` runs then.
    pub fn send<T: 'static>(
        self,
        save: Save,
        request: impl AsyncFnOnce(ApiClient) -> Result<T, ApiError> + 'static,
        done: impl FnOnce(T) + 'static,
    ) {
        if let Some(ready) = save.prepare() {
            ready.send_then(request, self.read_again(done), || {});
        }
    }

    fn read_again<T: 'static>(
        self,
        done: impl FnOnce(T) + 'static,
    ) -> impl AsyncFnOnce(ApiQueries, ProjectKey, T) + 'static {
        async move |queries: ApiQueries, key: ProjectKey, answer| {
            let scope = self.scope.of(key);
            queries.plan_changed(scope);
            // Without its page, nothing shows the plan.
            if let Some(params) = self.priority.try_get_untracked() {
                queries
                    .content_plan
                    .fetch(FeatureKey { scope, params })
                    .await;
            }
            done(answer);
        }
    }
}

#[component]
pub fn ContentPlanBlock(scope: Scope, priority: RwSignal<PlanPriority>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let company = scope.product.is_none();
    let project_key = move || cache.project_key(Some(scope.project));
    let query = queries.content_plan.observe(move || {
        project_key().map(|key| FeatureKey {
            scope: scope.of(key),
            params: priority.get(),
        })
    });
    let company_tools = queries
        .company_tools
        .observe(move || project_key().filter(|_| company));
    let tools = Tools {
        project: scope.project,
        data: Memo::new(move |_| company_tools.data()),
        error: Memo::new(move |_| company_tools.error()),
        queue: Serial::new(),
    };
    let failure = Memo::new(move |_| query.error());
    // React keeps the shown plan while another priority is being read.
    let shown = Memo::new(move |previous: Option<&Option<ContentPlan>>| {
        query.data().or_else(|| {
            previous
                .cloned()
                .flatten()
                .filter(|_| failure.with(Option::is_none))
        })
    });
    let loaded = Memo::new(move |_| shown.with(Option::is_some));
    let previous = Memo::new(move |_| loaded.get() && query.data().is_none());
    let plan = Plan::new(scope, priority);
    let disclosed = RwSignal::new(false);
    let body = move || {
        loaded.get().then(|| {
            let data = kept(move || shown.get());
            view! { <Body plan data priority tools previous /> }
        })
    };
    view! {
        <Disclosure id=format!("{}-plan", plan_anchor(scope)) class_name="rounded-xl border border-line bg-surface"
            on_toggle=Callback::new(move |next| disclosed.set(next))>
            <summary class="flex cursor-pointer flex-col px-5 py-4">
                <span class="text-sm font-medium">{tp(if company { "title" } else { "titleProduct" })}</span>
                <span class="text-xs text-ink-muted">{tp("subtitle")}</span>
            </summary>
            <div class="flex flex-col gap-5 border-t border-line px-5 py-4 text-sm">
                {move || (!loaded.get() && failure.with(Option::is_none)).then(|| view! { <Skeleton class_name="h-40" /> })}
                {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                {body}
                {company.then(|| view! { <CompanyToolsGuide tools /> })}
                {company.then(|| view! { <CompanyPaidTools project=scope.project visible=disclosed /> })}
                {scope.product.map(|product| view! { <ProductTools project=scope.project product /> })}
            </div>
        </Disclosure>
    }
    .into_any()
}

#[component]
fn Body(
    plan: Plan,
    data: Memo<ContentPlan>,
    priority: RwSignal<PlanPriority>,
    tools: Tools,
    previous: Memo<bool>,
) -> impl IntoView {
    let directions = Memo::new(move |_| {
        data.with(|data| {
            data.directions
                .iter()
                .map(|d| d.direction)
                .collect::<Vec<_>>()
        })
    });
    let article = Memo::new(move |_| tools.has(ImplementationToolGroup::Article));
    let scale = Memo::new(move |_| priority.get() == PlanPriority::Scale);
    let evaluation = gate_path(plan.scope.project, GateSlug::Evaluation);
    view! {
        <h4 class="font-semibold">{tp("heading")}</h4>
        <Period plan data previous />
        <Priorities plan data priority />
        <Progress data />
        <CreativeMaterials scope=plan.scope />
        {move || plan.error().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
        <For each=move || directions.get() key=|stage| *stage let:stage>
            <PlanDirection plan tools data direction=kept(move || {
                data.with(|data| data.directions.iter().find(|d| d.direction == stage).cloned())
            }) />
        </For>
        {move || article.get().then(|| view! {
            <ToolGroup tools group=ImplementationToolGroup::Article open=true>
                <CompanyBlogBlock project=plan.scope.project />
            </ToolGroup>
        })}
        {move || scale.get().then(|| view! {
            <section class="flex flex-col items-start gap-2">
                <h4 class="font-semibold">{tp("scaleNone")}</h4>
                <p>{tp("scaleNoneText")}</p>
                <div class="flex flex-wrap gap-2">
                    <A href=evaluation.clone() attr:class=SMALL>{tp("toEvaluation")}</A>
                    <button type="button" class=SMALL on:click=move |_| priority.set(PlanPriority::All)>
                        {tp("openAll")}
                    </button>
                </div>
            </section>
        })}
    }
}

const UNITS: [PlanPeriodUnit; 4] = [
    PlanPeriodUnit::Week,
    PlanPeriodUnit::Month,
    PlanPeriodUnit::Quarter,
    PlanPeriodUnit::Year,
];

#[derive(Clone, PartialEq)]
struct PeriodDraft {
    edit: u32,
    count: String,
    unit: PlanPeriodUnit,
}

/// «Период планирования»: saved after a pause, or when the plan goes.
#[component]
fn Period(plan: Plan, data: Memo<ContentPlan>, previous: Memo<bool>) -> impl IntoView {
    let scope = plan.scope;
    let draft = RwSignal::new(None::<PeriodDraft>);
    let edits = StoredValue::new(0u32);
    let later = Later::new();
    let count = Memo::new(move |_| match draft.get() {
        Some(draft) => draft.count,
        None => data.with(|data| data.period.count.to_string()),
    });
    let unit = Memo::new(move |_| match draft.get() {
        Some(draft) => draft.unit,
        None => data.with(|data| data.period.unit),
    });
    let change = move |count: String, unit: PlanPeriodUnit| {
        let edit = edits.get_value() + 1;
        edits.set_value(edit);
        later.cancel();
        let whole = whole_number(&count);
        draft.set(Some(PeriodDraft { edit, count, unit }));
        let (Some(count), Some(ready)) = (whole, plan.period.prepare()) else {
            return;
        };
        let commit = move || {
            let body = PlanPeriodInput { count, unit };
            ready.send_then(
                async move |api| match scope.product {
                    Some(product) => {
                        api.set_product_plan_period(scope.project, product, &body)
                            .await
                    }
                    None => api.set_plan_period(scope.project, &body).await,
                },
                plan.read_again(|()| {}),
                move || {
                    draft.try_update(|draft| {
                        if draft.as_ref().is_some_and(|draft| draft.edit == edit) {
                            *draft = None;
                        }
                    });
                },
            );
        };
        later.schedule(Duration::from_millis(400), commit);
    };
    let label = move || {
        let (key, parts) = data.with(|data| period_parts(data.period.start, data.period.end));
        let parts: Vec<_> = parts
            .iter()
            .map(|(name, part)| (*name, part.as_str()))
            .collect();
        tpa(key, &parts)
    };
    let input = NodeRef::<leptos::html::Input>::new();
    // While «1.» is typed, the input reports "": writing it back would erase it.
    Effect::new(move |_| {
        let count = count.get();
        if let Some(input) = input.get()
            && input.value() != count
        {
            input.set_value(&count);
        }
    });
    let options = UNITS
        .map(|of| view! {
            <option value=of.as_str() prop:selected=move || unit.get() == of>{tp(&format!("units.{}", of.as_str()))}</option>
        })
        .into_iter()
        .collect_view();
    let pick = move |event| {
        let value = event_target_value(&event);
        if let Some(unit) = UNITS.into_iter().find(|unit| unit.as_str() == value) {
            change(count.get_untracked(), unit);
        }
    };
    view! {
        <div class="flex flex-wrap items-end justify-between gap-4">
            <div class="flex flex-col">
                <strong>{tp("period")}</strong>
                <small class="text-ink-muted">{label}</small>
            </div>
            <div class="flex flex-wrap gap-3">
                <label class="flex flex-col gap-1">
                    <span class="text-xs text-ink-muted">{tp("count")}</span>
                    <input node_ref=input class=format!("{FIELD} w-24") type="number" min="1" max="999" step="1"
                        disabled=move || previous.get()
                        on:input=move |event| change(event_target_value(&event), unit.get_untracked()) />
                </label>
                <label class="flex flex-col gap-1">
                    <span class="text-xs text-ink-muted">{tp("unit")}</span>
                    <select class=FIELD disabled=move || previous.get() on:change=pick>{options}</select>
                </label>
            </div>
        </div>
    }
}

const PRIORITIES: [PlanPriority; 4] = [
    PlanPriority::Base,
    PlanPriority::Improve,
    PlanPriority::Scale,
    PlanPriority::All,
];
const FORMATS: [PlanBaseFormat; 2] = [PlanBaseFormat::Case, PlanBaseFormat::Carousel];
const ADS: [PlanBaseAd; 3] = [
    PlanBaseAd::PaidSearch,
    PlanBaseAd::PaidReach,
    PlanBaseAd::None,
];

#[component]
fn Priorities(
    plan: Plan,
    data: Memo<ContentPlan>,
    priority: RwSignal<PlanPriority>,
) -> impl IntoView {
    let scope = plan.scope;
    let current = Memo::new(move |_| data.with(|data| data.priority));
    let format = Memo::new(move |_| data.with(|data| data.base_format));
    let ad = Memo::new(move |_| data.with(|data| data.base_ad));
    let save = move |body: PlanBaseInput| {
        plan.send(
            plan.base,
            async move |api| match scope.product {
                Some(product) => {
                    api.set_product_plan_base(scope.project, product, &body)
                        .await
                }
                None => api.set_plan_base(scope.project, &body).await,
            },
            |()| {},
        );
    };
    let buttons = PRIORITIES
        .map(|of| view! {
            <button type="button" aria-pressed=move || (current.get() == of).to_string() class=PRESSED
                on:click=move |_| priority.set(of)>{tp(&format!("priority.{}", of.as_str()))}</button>
        })
        .into_iter()
        .collect_view();
    let hint = move || {
        let hint = tp(&format!("hint.{}", current.get().as_str()));
        (!hint.is_empty()).then(|| view! { <small class="text-ink-muted">{hint}</small> })
    };
    // The saved value stays shown until the plan has been read again.
    let formats = NodeRef::<leptos::html::Select>::new();
    let ads = NodeRef::<leptos::html::Select>::new();
    let pick_format = move |_| {
        let Some(select) = formats.get_untracked() else {
            return;
        };
        let chosen = FORMATS.into_iter().find(|of| of.as_str() == select.value());
        select.set_value(format.get_untracked().as_str());
        save(PlanBaseInput {
            ad: None,
            format: chosen,
        });
    };
    let pick_ad = move |_| {
        let Some(select) = ads.get_untracked() else {
            return;
        };
        let chosen = ADS.into_iter().find(|of| of.as_str() == select.value());
        select.set_value(ad.get_untracked().as_str());
        save(PlanBaseInput {
            ad: chosen,
            format: None,
        });
    };
    let format_options = FORMATS.map(|of| view! {
        <option value=of.as_str() prop:selected=move || format.get() == of>{tp(&format!("baseFormats.{}", of.as_str()))}</option>
    });
    let ad_options = ADS.map(|of| view! {
        <option value=of.as_str() prop:selected=move || ad.get() == of>{tp(&format!("baseAds.{}", of.as_str()))}</option>
    });
    view! {
        <div class="flex flex-col gap-2">
            <strong>{tp("priorities")}</strong>
            <div class="flex flex-wrap gap-2" role="group" aria-label=tp("priorityGroup")>{buttons}</div>
            <div class="flex flex-wrap items-center gap-2">
                {hint}
                <button type="button" class=SMALL on:click=move |_| open_visualization(plan_anchor(scope))>
                    {tp("toCalendar")}
                </button>
            </div>
            <Disclosure preference="content-plan:Priorities" class_name="rounded-lg border border-line px-3 py-2">
                <summary class="cursor-pointer">{tp("baseTitle")}</summary>
                <div class="mt-2 flex flex-wrap gap-3">
                    <label class="flex flex-col gap-1">
                        <span class="text-xs text-ink-muted">{tp("baseFormat")}</span>
                        <select node_ref=formats class=FIELD on:change=pick_format>{format_options.into_iter().collect_view()}</select>
                    </label>
                    <label class="flex flex-col gap-1">
                        <span class="text-xs text-ink-muted">{tp("baseAd")}</span>
                        <select node_ref=ads class=FIELD on:change=pick_ad>{ad_options.into_iter().collect_view()}</select>
                    </label>
                </div>
                <p class="mt-2 flex flex-wrap items-center gap-2">
                    <small class="text-ink-muted">{tp("baseNote")}</small>
                    <A href=gate_path(scope.project, GateSlug::TrafficReadiness) attr:class=SMALL>{tp("readiness")}</A>
                </p>
            </Disclosure>
        </div>
    }
}

/// «Базовая норма» and the lines of the company and the products; a product's
/// plan has the one line.
#[component]
pub(super) fn Progress(data: Memo<ContentPlan>) -> impl IntoView {
    let progress = Memo::new(move |_| data.with(|data| data.progress.clone()));
    let line = |label: &str, line: &PlanProgressLine| {
        let part = |key: &str, value: String| view! { <span>{tp(key)}" "<b>{value}</b></span> };
        view! {
            <div class="flex flex-wrap gap-x-4 gap-y-1">
                <strong>{tp(label)}</strong>
                {part("progressPlan", line.plan.to_string())}
                {part("progressCreated", line.created.to_string())}
                {part("progressDone", format!("{}%", line.percent))}
                {part("progressRemaining", line.remaining.to_string())}
                {part("progressPublished", line.published.to_string())}
            </div>
        }
    };
    let lines = move || {
        progress.with(|progress| match &progress.company {
            Some(company) => view! {
                {line("progressCompany", company)}
                {line("progressProduct", &progress.product)}
            }
            .into_any(),
            None => line("progressProductOnly", &progress.product).into_any(),
        })
    };
    let total = move || progress.with(|p| tpa("progressTotal", &[("n", &p.total.to_string())]));
    view! {
        <div class="flex flex-col gap-2" role="group" aria-label=tp("progressLabel")>
            <strong>{total}</strong>
            {lines}
        </div>
    }
}
