//! The «VK Реклама» row of the product's paid tools: the paid-social workspace
//! and the campaign card. Port of `vk-row.tsx` and `vk-query.ts`.

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{
    BlockStatus, Uuid, VkAds, VkAdsCreativeAddInput, VkAdsCreativeField, VkAdsCreativeFieldInput,
    VkAdsField, VkAdsFieldInput, VkAdsLaunchInput, VkAdsPlanInput, VkAdsStageStatusInput,
    VkAdsTargetFieldInput, VkAdsTargetSegmentInput, VkAdsWorkspace,
};
use guru_ui::{Alert, Disclosure, Skeleton};
use leptos::prelude::*;

use super::campaign_card::{CampaignCard, CampaignSaves, Tool};
use super::campaign_model::{Campaign, vk_field};
use super::message::kept;
use super::tool_fields::{Choice, INPUT, LABEL, Leave, LeaveField, MUTED, Pick, ToolPill};
use super::vk_creative::VkCreative;
use super::vk_stage::VkStage;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::i18n::t;
use crate::queries::{ProductKey, use_api_queries};

pub const VK: &str = "implementation.paidTools.vk";
const NAV: &str = "implementation.paidTools.nav.vk";
pub const BUTTON: &str = "rounded-lg border border-line px-3 py-1";

pub fn tv(key: &str) -> String {
    t(&format!("{VK}.{key}"))
}

/// Every write returns the whole row; the shared query takes it as it is.
#[derive(Clone, Copy)]
pub struct Vk {
    project: Uuid,
    product: Uuid,
    field: Save,
    stage: Save,
    plan: Save,
    launch: Save,
    add: Save,
    edit: Save,
    remove: Save,
    target: Save,
    segment: Save,
}

impl Vk {
    fn new(project: Uuid, product: Uuid) -> Self {
        let save = || Save::new(project);
        Self {
            project,
            product,
            field: save(),
            stage: save(),
            plan: save(),
            launch: save(),
            add: save(),
            edit: save(),
            remove: save(),
            target: save(),
            segment: save(),
        }
    }

    /// The first error of the row's writes.
    fn error(self) -> Option<ApiError> {
        [
            self.field,
            self.stage,
            self.plan,
            self.launch,
            self.add,
            self.edit,
            self.remove,
            self.target,
            self.segment,
        ]
        .into_iter()
        .find_map(|save| save.error.get())
    }

    fn send(
        self,
        save: Save,
        request: impl AsyncFnOnce(ApiClient) -> Result<VkAds, ApiError> + 'static,
        saved: impl FnOnce() + 'static,
    ) {
        let product_id = self.product;
        save.send(
            request,
            move |queries, project, next| {
                queries.vk_saved(
                    ProductKey {
                        project,
                        product_id,
                    },
                    next,
                );
            },
            saved,
        );
    }

    pub fn field(self, field: VkAdsField, value: String) {
        let (id, product) = (self.project, self.product);
        let body = VkAdsFieldInput { field, value };
        let request = async move |api: ApiClient| api.set_vk_field(id, product, &body).await;
        self.send(self.field, request, || {});
    }

    pub fn stage(self, body: VkAdsStageStatusInput) {
        let (id, product) = (self.project, self.product);
        let request = async move |api: ApiClient| api.set_vk_stage_status(id, product, &body).await;
        self.send(self.stage, request, || {});
    }

    fn plan(self, format: String, plan: u32) {
        let (id, product) = (self.project, self.product);
        let body = VkAdsPlanInput { format, plan };
        let request = async move |api: ApiClient| api.set_vk_plan(id, product, &body).await;
        self.send(self.plan, request, || {});
    }

    pub fn launch(self, launched: bool) {
        let (id, product) = (self.project, self.product);
        let body = VkAdsLaunchInput { launched };
        let request = async move |api: ApiClient| api.set_vk_launch(id, product, &body).await;
        self.send(self.launch, request, || {});
    }

    /// `opened` gets the new card, the last one of the answer.
    fn add(self, idea: Option<String>, opened: RwSignal<Option<Uuid>>) {
        let (id, product) = (self.project, self.product);
        let last = StoredValue::new(None);
        let request = async move |api: ApiClient| {
            let body = VkAdsCreativeAddInput { idea };
            let next = api.add_vk_creative(id, product, &body).await?;
            last.try_set_value(next.workspace.creatives.last().map(|card| card.id));
            Ok(next)
        };
        self.send(self.add, request, move || opened.set(last.get_value()));
    }

    pub fn edit(self, creative: Uuid, field: VkAdsCreativeField, value: String) {
        let (id, product) = (self.project, self.product);
        let body = VkAdsCreativeFieldInput { field, value };
        let request =
            async move |api: ApiClient| api.edit_vk_creative(id, product, creative, &body).await;
        self.send(self.edit, request, || {});
    }

    pub fn remove(self, creative: Uuid) {
        let (id, product) = (self.project, self.product);
        let request =
            async move |api: ApiClient| api.delete_vk_creative(id, product, creative).await;
        self.send(self.remove, request, || {});
    }

    fn campaign(self) -> CampaignSaves {
        let (id, product) = (self.project, self.product);
        CampaignSaves {
            field: Callback::new(move |(field, value)| {
                let field = vk_field(field);
                let body = VkAdsTargetFieldInput { field, value };
                let request =
                    async move |api: ApiClient| api.set_vk_target_field(id, product, &body).await;
                self.send(self.target, request, || {});
            }),
            segment: Callback::new(move |segment_id| {
                let body = VkAdsTargetSegmentInput { segment_id };
                let request =
                    async move |api: ApiClient| api.set_vk_target_segment(id, product, &body).await;
                self.send(self.segment, request, || {});
            }),
        }
    }
}

#[component]
pub fn VkRow(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries.vk_ads.observe(move || {
        cache.project_key(Some(project)).map(|project| ProductKey {
            project,
            product_id: product,
        })
    });
    let data = Memo::new(move |_| query.data());
    let failure = Memo::new(move |_| query.error());
    let loaded = Memo::new(move |_| data.with(Option::is_some));
    let status = Memo::new(move |_| {
        data.with(|data| {
            data.as_ref()
                .map_or(BlockStatus::NotStarted, |data| data.row_status)
        })
    });
    let body = move || {
        loaded.get().then(|| {
            let data = kept(move || data.get());
            view! { <Body project product data /> }
        })
    };
    view! {
        <Disclosure preference="vk-row:VkRow" class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer flex-wrap items-center gap-3 px-3 py-2">
                <span class="font-medium">{t(&format!("{NAV}.platform"))}</span>
                <span class="text-ink-muted">{t(&format!("{NAV}.tool"))}</span>
                <span class="text-ink-muted">{t(&format!("{NAV}.formats"))}</span>
                <span class="ml-auto"><ToolPill status /></span>
                <span aria-hidden="true">"›"</span>
            </summary>
            <div class="flex flex-col gap-2 border-t border-line px-3 py-2">
                {move || (!loaded.get() && failure.with(Option::is_none)).then(|| view! { <Skeleton class_name="h-24" /> })}
                {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                {body}
            </div>
        </Disclosure>
    }
    .into_any()
}

#[component]
fn Body(project: Uuid, product: Uuid, data: Memo<VkAds>) -> impl IntoView {
    let vk = Vk::new(project, product);
    let context = Memo::new(move |_| data.with(|data| data.context.clone()));
    let workspace = Memo::new(move |_| data.with(|data| data.workspace.clone()));
    let campaign = Memo::new(move |_| Campaign::from(data.with(|data| data.target.clone())));
    let or = |value: String, empty: &str| match value.is_empty() {
        true => tv(&format!("context.{empty}")),
        false => value,
    };
    let rows = move || {
        let of = context.get();
        [
            ("segment", of.segment),
            ("offer", of.offer),
            ("action", of.action),
            ("page", of.page),
        ]
        .map(|(key, value)| {
            view! {
                <div class="contents">
                    <dt class="text-ink-muted">{tv(&format!("context.{key}"))}</dt>
                    <dd class="font-medium">{or(value, "none")}</dd>
                </div>
            }
        })
        .into_iter()
        .collect_view()
    };
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-dashed border-line px-3 py-2">
            <div class="flex flex-col">
                <small class=MUTED>{tv("context.title")}</small>
                <strong>{move || or(context.with(|of| of.product.clone()), "productNone")}</strong>
            </div>
            <dl class="grid gap-1 text-xs sm:grid-cols-[8rem_1fr]">{rows}</dl>
            {move || vk.error().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <Platform vk workspace />
        </section>
        <CampaignCard tool=Tool::Vk project data=campaign saves=vk.campaign() />
    }
}

/// «VK Реклама · Аудитория → размещения → креатив → запуск · N / 9 этапов».
#[component]
fn Platform(vk: Vk, workspace: Memo<VkAdsWorkspace>) -> impl IntoView {
    let counts = Memo::new(move |_| workspace.with(|ws| (ws.ready_stages, ws.total_stages)));
    let count = move |key: &str| {
        let (done, total) = counts.get();
        ta(
            &format!("{VK}.{key}"),
            &[("done", &done.to_string()), ("total", &total.to_string())],
        )
    };
    let stages = Memo::new(move |_| {
        workspace.with(|ws| ws.stages.iter().map(|of| of.stage).collect::<Vec<_>>())
    });
    let facts = Memo::new(move |_| workspace.with(|ws| ws.facts.clone()));
    let fact = move || {
        let of = facts.get();
        let result = if of.result.is_empty() {
            "—".to_owned()
        } else {
            of.result
        };
        [
            ("planned", of.planned.to_string()),
            ("ready", of.ready.to_string()),
            ("launched", of.launched.to_string()),
            ("spent", format!("{} ₽", spent(of.spent))),
            ("result", result),
        ]
        .map(|(key, value)| {
            view! {
                <div class="flex flex-col rounded-lg border border-line px-2 py-1">
                    <small class=MUTED>{tv(&format!("planFact.{key}"))}</small>
                    <strong>{value}</strong>
                </div>
            }
        })
        .into_iter()
        .collect_view()
    };
    view! {
        <Disclosure preference="vk-row:Platform" class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer flex-wrap items-center gap-3 px-3 py-2">
                <span class="flex flex-col">
                    <span class="font-medium">{tv("platform")}</span>
                    <small class=MUTED>{tv("flow")}</small>
                </span>
                <span class="ml-auto text-xs text-ink-muted">{move || count("stagesCount")}</span>
                <span aria-hidden="true">"⌄"</span>
            </summary>
            <div class="flex flex-col gap-3 border-t border-line px-3 py-3">
                <div class="flex items-center gap-3">
                    <strong class="text-sm">{move || count("progress")}</strong>
                    <progress class="flex-1" max=move || counts.get().1 value=move || counts.get().0></progress>
                </div>
                <div class="flex flex-col gap-2">
                    <For each=move || stages.get() key=|stage| *stage let:stage>
                        <VkStage vk workspace stage=kept(move || {
                            workspace.with(|ws| ws.stages.iter().find(|of| of.stage == stage).cloned())
                        }) />
                    </For>
                </div>
                <Formats vk workspace />
                <Creatives vk workspace />
                <section class="flex flex-col gap-2">
                    <h4 class="font-semibold">{tv("planFact.title")}</h4>
                    <div class="grid grid-cols-2 gap-2 sm:grid-cols-5">{fact}</div>
                </section>
            </div>
        </Disclosure>
    }
}

/// «Форматы и план»: the plan of a format, its ready cards and their angles.
#[component]
fn Formats(vk: Vk, workspace: Memo<VkAdsWorkspace>) -> impl IntoView {
    let formats = Memo::new(move |_| {
        workspace.with(|ws| {
            let formats = ws.formats.iter().map(|of| of.format.clone());
            formats.collect::<Vec<_>>()
        })
    });
    let row = move |format: String| {
        let of = format.clone();
        let row = kept(move || {
            workspace.with(|ws| ws.formats.iter().find(|row| row.format == of).cloned())
        });
        let name = tv(&format!("formats.{format}"));
        let label = ta(&format!("{VK}.planAria"), &[("format", &name)]);
        let save = move |typed: String| {
            let plan = whole_plan(&typed);
            if plan != row.with_untracked(|row| row.plan) {
                vk.plan(format.clone(), plan);
            }
        };
        let angles = move || {
            let angles = row.with(|row| row.angles.clone());
            (!angles.is_empty()).then(|| {
                view! { <small class="text-xs text-ink-faint">{angles}</small> }
            })
        };
        view! {
            <div class="flex flex-wrap items-center gap-3 text-sm">
                <strong class="min-w-48">{name}</strong>
                <label class="flex items-center gap-1">
                    {tv("plan")}
                    <LeaveField kind=Leave::Typed("number", Some("0"), None) class=format!("{INPUT} w-20")
                        value=Signal::derive(move || row.with(|row| row.plan.to_string())) label on_save=save />
                </label>
                <span>{move || ta(&format!("{VK}.done"), &[("count", &row.with(|row| row.completed.to_string()))])}</span>
                <em class="not-italic text-ink-muted">
                    {move || tv(&format!("status.{}", row.with(|row| row.status.as_str())))}
                </em>
                {angles}
            </div>
        }
    };
    view! {
        <Disclosure preference="vk-row:Formats" class_name="rounded-lg border border-line">
            <summary class="cursor-pointer px-3 py-2 font-medium">{tv("formatsTitle")}</summary>
            <div class="flex flex-col gap-2 border-t border-line px-3 py-2">
                <For each=move || formats.get() key=String::clone children=row />
            </div>
        </Disclosure>
    }
}

/// At most three digits after the comma, as `Intl` in the reference.
fn spent(value: f64) -> String {
    let number = js_sys::Number::from(value);
    number.to_locale_string("ru-RU").into()
}

/// `Math.max(0, Math.floor(Number(typed) || 0))`; the cast stops at 0. A number
/// input has a valid number or nothing.
fn whole_plan(typed: &str) -> u32 {
    typed.parse::<f64>().unwrap_or_default().floor() as u32
}

/// «Карточки рекламных креативов · N», «+ Креатив» and «Создать из идеи».
#[component]
fn Creatives(vk: Vk, workspace: Memo<VkAdsWorkspace>) -> impl IntoView {
    let tc = |key: &str| tv(&format!("creatives.{key}"));
    let idea = RwSignal::new(String::new());
    let opened = RwSignal::new(None);
    let cards = Memo::new(move |_| {
        workspace.with(|ws| ws.creatives.iter().map(|card| card.id).collect::<Vec<_>>())
    });
    let title = move || {
        let count = cards.with(Vec::len).to_string();
        ta(&format!("{VK}.creatives.title"), &[("count", &count)])
    };
    let ideas = Signal::derive(move || {
        let ideas = workspace.with(|ws| ws.ideas.clone()).into_iter();
        std::iter::once((String::new(), tv("creatives.pickIdea")))
            .chain(ideas.map(|idea| (idea.id, idea.name)))
            .collect::<Vec<Choice>>()
    });
    let from_idea = move |_| {
        let idea = idea.get_untracked();
        if !idea.is_empty() {
            vk.add(Some(idea), opened);
        }
    };
    let empty = move || {
        cards
            .with(Vec::is_empty)
            .then(|| view! { <p class=MUTED>{tv("creatives.empty")}</p> })
    };
    view! {
        <section class="flex flex-col gap-2">
            <div class="flex items-center justify-between gap-2">
                <h4 class="font-semibold">{title}</h4>
                <button type="button" class=BUTTON on:click=move |_| vk.add(None, opened)>{tc("add")}</button>
            </div>
            <div class="flex flex-wrap items-end gap-2">
                <label class=LABEL>
                    <span class=MUTED>{tc("import")}</span>
                    <Pick value=idea options=ideas on_pick=move |picked| idea.set(picked) />
                </label>
                <button type="button" class=BUTTON on:click=from_idea>{tc("fromIdea")}</button>
            </div>
            <div class="flex flex-col gap-2">
                <For each=move || cards.get() key=|id| *id let:id>
                    <VkCreative vk workspace opened=Signal::derive(move || opened.get() == Some(id))
                        card=kept(move || {
                            workspace.with(|ws| ws.creatives.iter().find(|card| card.id == id).cloned())
                        }) />
                </For>
                {empty}
            </div>
        </section>
    }
}
