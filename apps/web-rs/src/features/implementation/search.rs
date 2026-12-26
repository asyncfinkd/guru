//! «Яндекс Директ / Поиск · Продукт/Услуга»: the card with its audience and steps.

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{
    BlockStatus, ProductPaidTools, SearchBuild, SearchCampaignStatus, SearchCheckInput,
    SearchContentEdit, SearchExclusionInput, SearchField, SearchFieldInput, SearchGroupAddInput,
    SearchGroupFixedInput, SearchGroupPhraseInput, SearchPlanApprovalInput, SearchPlanPeriod,
    SearchSegmentInput, Uuid,
};
use guru_ui::{Alert, Disclosure};
use leptos::prelude::*;

use super::direct_status::LaunchStatus;
use super::message::kept;
use super::paid_launch_target::{SEARCH_LAUNCH, SEARCH_PLAN};
use super::paid_step::Step;
use super::search_groups::SearchGroups;
use super::search_launch::{SearchLaunchStep, launch_scope};
use super::search_plan::SearchPlanStep;
use super::tool_fields::{AudienceLink, Choice, LABEL, Leave, LeaveField, MUTED, Pick, ToolPill};
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::forms::serial_save::Serial;
use crate::i18n::t;
use crate::queries::{ProductKey, use_api_queries};

const K: &str = "implementation.paidTools.search";
/// The fields of this panel are as wide as their column makes them.
const FIELD: &str = "rounded-lg border border-line bg-surface px-2 py-1";

fn ts(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

/// Every write returns the whole block; the shared query takes it as it is.
#[derive(Clone, Copy)]
pub struct Search {
    pub project: Uuid,
    pub product: Uuid,
    field: Save,
    segment: Save,
    check: Save,
    exclusion: Save,
    pub add_group: Save,
    edit: Save,
    pub phrase: Save,
    fixed: Save,
    duplicate: Save,
    remove: Save,
    period: Save,
    approval: Save,
}

impl Search {
    fn new(project: Uuid, product: Uuid, queue: Serial) -> Self {
        let save = || Save::queued(project, queue);
        Self {
            project,
            product,
            field: save(),
            segment: save(),
            check: save(),
            exclusion: save(),
            add_group: save(),
            edit: save(),
            phrase: save(),
            fixed: save(),
            duplicate: save(),
            remove: save(),
            period: save(),
            approval: save(),
        }
    }

    fn saves(self) -> [Save; 12] {
        [
            self.field,
            self.segment,
            self.check,
            self.exclusion,
            self.add_group,
            self.edit,
            self.phrase,
            self.fixed,
            self.duplicate,
            self.remove,
            self.period,
            self.approval,
        ]
    }

    /// The first error of the card's writes.
    fn error(self) -> Option<ApiError> {
        self.saves().into_iter().find_map(|save| save.error.get())
    }

    /// Any write of the card holds the plan.
    pub fn pending(self) -> bool {
        self.saves().into_iter().any(|save| save.pending.get())
    }

    fn send(
        self,
        save: Save,
        request: impl AsyncFnOnce(ApiClient) -> Result<ProductPaidTools, ApiError> + 'static,
        saved: impl FnOnce() + 'static,
    ) {
        let product_id = self.product;
        save.send(
            request,
            move |queries, project, next| {
                let key = ProductKey {
                    project,
                    product_id,
                };
                queries.paid_tools_saved(key, next);
            },
            saved,
        );
    }

    pub fn field(self, field: SearchField, value: String) {
        let (id, product) = (self.project, self.product);
        let body = SearchFieldInput { field, value };
        let request = async move |api: ApiClient| api.set_search_field(id, product, &body).await;
        self.send(self.field, request, || {});
    }

    fn segment(self, segment_id: Option<Uuid>) {
        let (id, product) = (self.project, self.product);
        let body = SearchSegmentInput { segment_id };
        let request = async move |api: ApiClient| api.set_search_segment(id, product, &body).await;
        self.send(self.segment, request, || {});
    }

    pub fn check(self, key: String, checked: bool) {
        let (id, product) = (self.project, self.product);
        let body = SearchCheckInput { checked, key };
        let request = async move |api: ApiClient| api.set_search_check(id, product, &body).await;
        self.send(self.check, request, || {});
    }

    pub fn period(self, period: SearchPlanPeriod) {
        let (id, product) = (self.project, self.product);
        let request =
            async move |api: ApiClient| api.set_search_plan_period(id, product, &period).await;
        self.send(self.period, request, || {});
    }

    /// A refused approval reads the block again: its forecast may be another one.
    pub fn approve(self, body: SearchPlanApprovalInput) {
        let (id, product_id) = (self.project, self.product);
        let Ok(queries) = use_api_queries() else {
            return;
        };
        let request = async move |api: ApiClient| {
            let answer = api.approve_search_plan(id, product_id, &body).await;
            if answer.is_err()
                && let Some(project) = queries.cache.project_key(Some(id))
            {
                let key = ProductKey {
                    project,
                    product_id,
                };
                queries.paid_tools.refetch(key).await;
            }
            answer
        };
        self.send(self.approval, request, || {});
    }

    pub fn exclude(self, key: String, excluded: bool) {
        let (id, product) = (self.project, self.product);
        let body = SearchExclusionInput { key, excluded };
        let request =
            async move |api: ApiClient| api.set_search_exclusion(id, product, &body).await;
        self.send(self.exclusion, request, || {});
    }

    /// `opened` gets the new group, the last one of its JTBD.
    pub fn add_group(self, jtbd: String, opened: impl FnOnce(Option<Uuid>) + 'static) {
        let (id, product) = (self.project, self.product);
        let last = StoredValue::new(None);
        let request = async move |api: ApiClient| {
            let body = SearchGroupAddInput { jtbd };
            let next = api.add_search_group(id, product, &body).await?;
            let mut views = next.search.jtbd.iter();
            let view = views.find(|view| view.key == body.jtbd);
            last.try_set_value(view.and_then(|view| Some(view.groups.last()?.id)));
            Ok(next)
        };
        self.send(self.add_group, request, move || opened(last.get_value()));
    }

    pub fn edit(self, group: Uuid, edit: SearchContentEdit) {
        let (id, product) = (self.project, self.product);
        let request =
            async move |api: ApiClient| api.edit_search_group(id, product, group, &edit).await;
        self.send(self.edit, request, || {});
    }

    pub fn phrase(self, group: Uuid, key: String, included: bool, move_from: Option<Uuid>) {
        let (id, product) = (self.project, self.product);
        let body = SearchGroupPhraseInput {
            key,
            included,
            move_from,
        };
        let request = async move |api: ApiClient| {
            api.set_search_group_phrase(id, product, group, &body).await
        };
        self.send(self.phrase, request, || {});
    }

    pub fn fix(self, group: Uuid, fixed: bool, saved: impl FnOnce() + 'static) {
        let (id, product) = (self.project, self.product);
        let body = SearchGroupFixedInput { fixed };
        let request =
            async move |api: ApiClient| api.set_search_group_fixed(id, product, group, &body).await;
        self.send(self.fixed, request, saved);
    }

    pub fn duplicate(self, group: Uuid) {
        let (id, product) = (self.project, self.product);
        let request =
            async move |api: ApiClient| api.duplicate_search_group(id, product, group).await;
        self.send(self.duplicate, request, || {});
    }

    pub fn remove(self, group: Uuid) {
        let (id, product) = (self.project, self.product);
        let request = async move |api: ApiClient| api.delete_search_group(id, product, group).await;
        self.send(self.remove, request, || {});
    }
}

const fn tone(status: SearchCampaignStatus) -> BlockStatus {
    match status {
        SearchCampaignStatus::NotStarted => BlockStatus::NotStarted,
        SearchCampaignStatus::InProgress => BlockStatus::InProgress,
        SearchCampaignStatus::ReadyToLaunch => BlockStatus::Ready,
    }
}

#[component]
pub fn SearchCard(
    project: Uuid,
    product: Uuid,
    data: Memo<ProductPaidTools>,
    queue: Serial,
    #[prop(into)] subtitle: Signal<String>,
) -> impl IntoView {
    let search = Search::new(project, product, queue);
    let tool = Memo::new(move |_| data.with(|data| data.search.clone()));
    let status = Memo::new(move |_| tool.with(|tool| tool.status));
    let label = move || {
        t(&format!(
            "implementation.paidTools.status.{}",
            status.get().as_str()
        ))
    };
    let groups = move || {
        tool.with(|tool| {
            let groups = tool.jtbd.iter().map(|jtbd| jtbd.groups.len());
            groups.sum::<usize>().to_string()
        })
    };
    let launch = move || {
        let (ready, total) = tool.with(|tool| (tool.launch.count.ready, tool.launch.count.total));
        let (ready, total) = (ready.to_string(), total.to_string());
        ta(
            &format!("{K}.launchMeta"),
            &[("ready", &ready), ("total", &total)],
        )
    };
    let plan = move || {
        ts(if tool.with(|tool| tool.plan.approved.is_some()) {
            "planApproved"
        } else {
            "planNotApproved"
        })
    };
    view! {
        <Disclosure id="g4-product-direct-search" attr:data-paid-product=product.to_string() class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer items-center justify-between gap-3 px-3 py-2">
                <span class="flex flex-col">
                    <span class="font-medium">{t("implementation.paidTools.cards.search.title")}</span>
                    <span class=MUTED>{move || subtitle.get()}</span>
                </span>
                <ToolPill status=Signal::derive(move || tone(status.get())) label=Signal::derive(label) />
            </summary>
            <div class="flex flex-col gap-4 border-t border-line px-3 py-3">
                <span class="text-xs font-medium uppercase tracking-wide text-ink-muted">{ts("stage")}</span>
                <Audience search data=tool />
                {move || search.error().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                <Step number=1 title=ts("steps.groups") meta=Signal::derive(groups)>
                    <SearchGroups search data=tool />
                </Step>
                <Step id=SEARCH_LAUNCH number=2 title=ts("steps.launch") meta=Signal::derive(launch)>
                    <LaunchStatus scope=launch_scope(search, tool) />
                    <SearchLaunchStep search data=tool />
                </Step>
                <Step id=SEARCH_PLAN number=3 title=ts("steps.plan") meta=Signal::derive(plan)>
                    <SearchPlanStep search data=tool />
                </Step>
            </div>
        </Disclosure>
    }
}

/// «Аудитория и настройки канала»: the Gate 1 segment and the targeting fields.
#[component]
fn Audience(search: Search, data: Memo<SearchBuild>) -> impl IntoView {
    let segments = Memo::new(move |_| data.with(|data| data.segments.clone()));
    let options = Signal::derive(move || {
        let named = segments.get().into_iter().map(|of| {
            let name = if of.name.is_empty() {
                ts("segmentUnnamed")
            } else {
                of.name
            };
            (of.id.to_string(), name)
        });
        let none = (String::new(), ts("segmentNone"));
        std::iter::once(none).chain(named).collect::<Vec<Choice>>()
    });
    let picked = Signal::derive(move || {
        let id = data.with(|data| data.segment_id);
        id.map(|id| id.to_string()).unwrap_or_default()
    });
    let fields = Memo::new(move |_| {
        data.with(|data| {
            let fields = data.targeting.iter().map(|of| of.field);
            fields.collect::<Vec<_>>()
        })
    });
    let field = move |field: SearchField| {
        let value = kept(move || {
            data.with(|data| {
                let mut values = data.targeting.iter();
                values
                    .find(|of| of.field == field)
                    .map(|of| of.value.clone())
            })
        });
        let text = |part: &str| ts(&format!("targeting.{}.{part}", field.as_str()));
        view! {
            <label class=LABEL>
                <span class=MUTED>{text("label")}</span>
                <LeaveField kind=Leave::Area(2) class=FIELD value placeholder=text("placeholder")
                    on_save=move |value| search.field(field, value) />
            </label>
        }
    };
    view! {
        <section class="flex flex-col gap-2">
            <h5 class="font-semibold">{ts("audienceTitle")}</h5>
            <p class=MUTED>{ts("audienceLead")}</p>
            <label class=LABEL>
                <span class=MUTED>{ts("segment")}</span>
                <Pick class=FIELD value=picked options on_pick=move |id: String| search.segment(id.parse().ok()) />
            </label>
            {move || segments.with(Vec::is_empty).then(|| view! { <AudienceLink project=search.project /> })}
            <Disclosure preference="product-paid-tools:Audience" class_name="rounded-lg border border-line">
                <summary class="cursor-pointer px-3 py-2 text-xs font-medium">{ts("targetingTitle")}</summary>
                <div class="grid gap-2 border-t border-line px-3 py-2 sm:grid-cols-2">
                    <For each=move || fields.get() key=|field| *field children=field />
                </div>
            </Disclosure>
        </section>
    }
}
