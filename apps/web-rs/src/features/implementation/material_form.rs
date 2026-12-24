//! The form of one prepared material. Port of `creative-material-form.tsx`.

use guru_contracts::{
    ApprovedCreative, CreativeMediaKind, GateSlug, HistoricalMaterial, LifecycleChoice,
    MaterialAudience, MaterialContent, MaterialContext, MaterialInput, MaterialObjective,
    MaterialOption, MaterialPlan, MaterialView, MessageStage, Uuid,
};
use guru_ui::Button;
use leptos::prelude::*;
use leptos_router::components::A;

use super::material_model::{
    Draft, configured_channel, from_creative, from_event, is_of, option_key, platform_source,
    recommended, with_option,
};
use super::message::{Scope, kept, tm};
use super::plan::tp;
use crate::features::starting_point::company::ta;
use crate::features::traffic::ui::gate_path;
use crate::i18n::{exists, t};

const FIELD: &str = "rounded border border-line bg-surface px-2 py-1.5";
const LABEL: &str = "flex flex-col gap-1";

pub(super) fn tc(key: &str) -> String {
    tm(&format!("creative.{key}"))
}

fn tca(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("implementation.message.creative.{key}"), args)
}

/// A platform of the plan, or a tool of the calendar; an unknown one by its key.
pub(super) fn platform_name(platform: &str) -> String {
    let plan = format!("implementation.plan.platforms.{platform}");
    let tool = format!("calendar.tools.{platform}");
    [plan, tool]
        .iter()
        .find(|key| exists(key))
        .map_or_else(|| platform.to_owned(), |key| t(key))
}

fn row_label(option: &MaterialOption) -> String {
    tp(&format!("rows.{}.label", option.row.as_str()))
}

fn new_id() -> Option<Uuid> {
    window().crypto().ok()?.random_uuid().parse().ok()
}

/// A new version, or the saved one of `material`. It is mounted anew for every
/// approved creative and saved revision.
#[component]
pub(super) fn MaterialForm(
    scope: Scope,
    data: Memo<MaterialPlan>,
    creative: ApprovedCreative,
    #[prop(optional)] material: Option<Memo<MaterialView>>,
    pending: RwSignal<bool>,
    save: Callback<MaterialInput>,
) -> impl IntoView {
    let saved = material.map(|material| material.get_untracked());
    let id = saved.as_ref().map(|saved| saved.id).or_else(new_id);
    let first = saved.as_ref().map(|saved| Draft {
        content: saved.content.clone(),
        placed: false,
    });
    let first = first.or_else(|| {
        data.with_untracked(|data| Some(from_creative(&creative, data.options.first()?)))
    });
    // The list shows a form only while a format is offered.
    let Some(first) = first else {
        return ().into_any();
    };
    let draft = RwSignal::new(first);
    let date = RwSignal::new(
        saved
            .map(|saved| saved.date.to_string())
            .unwrap_or_default(),
    );
    let creative = StoredValue::new(creative);
    let existing = RwSignal::new(None::<Uuid>);
    let historical = Memo::new(move |_| match material {
        Some(_) => Vec::new(),
        None => data.with(|data| data.historical.clone()),
    });
    let event = Memo::new(move |_| {
        let id = existing.get()?;
        historical.with(|events| events.iter().find(|event| event.id == id).cloned())
    });
    let options = Memo::new(move |_| {
        event
            .get()
            .map(|event| event.options)
            .unwrap_or_else(|| data.with(|data| data.options.clone()))
    });
    let option = Memo::new(move |_| {
        draft.with(|draft| {
            options.with(|options| {
                let mut options = options.iter();
                options
                    .find(|option| is_of(option, &draft.content))
                    .cloned()
            })
        })
    });
    let choose_event = move |event| {
        let id = event_target_value(&event).parse::<Uuid>().ok();
        existing.set(id);
        let found = historical
            .with_untracked(|events| events.iter().find(|event| Some(event.id) == id).cloned());
        creative.with_value(|creative| match found {
            Some(event) => {
                let next =
                    draft.with_untracked(|draft| from_event(creative, &event, &draft.content));
                if let Some(next) = next {
                    date.set(event.date.to_string());
                    draft.set(next);
                }
            }
            None => {
                let first = data.with_untracked(|data| data.options.first().cloned());
                if let Some(first) = first {
                    draft.set(from_creative(creative, &first));
                }
                date.set(String::new());
            }
        });
    };
    let choose_option = move |changed| {
        let key = event_target_value(&changed);
        let next = options.with_untracked(|options| {
            let mut options = options.iter();
            options
                .find(|item| option_key(item.row, &item.platform) == key)
                .cloned()
        });
        let Some(next) = next else {
            return;
        };
        let keep = material.is_some() || event.with_untracked(Option::is_some);
        let current = option.get_untracked();
        let next = draft.with_untracked(|draft| {
            creative
                .with_value(|creative| with_option(draft, creative, current.as_ref(), &next, keep))
        });
        draft.set(next);
    };
    let submit = move |submitted: leptos::ev::SubmitEvent| {
        submitted.prevent_default();
        let event = event.get_untracked();
        let bound = event.as_ref();
        let (Some(id), Ok(date)) = (
            bound.map(|event| event.id).or(id),
            date.get_untracked().parse(),
        ) else {
            return;
        };
        let revision = material
            .map(|material| material.with_untracked(|material| material.revision))
            .or_else(|| bound.map(|event| event.revision));
        save.run(MaterialInput {
            id,
            creative_id: creative.with_value(|creative| creative.id),
            revision,
            bind_existing: bound.is_some(),
            date,
            content: draft.with_untracked(|draft| draft.content.clone()),
        });
    };
    let cancelled = move || {
        material.is_some_and(|material| material.with(|material| material.status == "cancelled"))
    };
    let bound = Memo::new(move |_| event.with(Option::is_some));
    let offered = Memo::new(move |_| option.with(Option::is_some));
    let has_events = Memo::new(move |_| historical.with(|events| !events.is_empty()));
    let events = move || {
        has_events.get().then(|| view! {
            <label class=LABEL>
                {tc("historical")}
                <select class=FIELD on:change=choose_event>
                    <option value="" prop:selected=move || existing.with(Option::is_none)>{tc("newMaterial")}</option>
                    <For each=move || historical.get() key=|event| (event.id, event_label(event)) let:event>
                        <EventOption event existing />
                    </For>
                </select>
            </label>
        })
    };
    let missing =
        move || {
            (!offered.get()).then(|| view! {
            <option value=move || draft.with(|d| option_key(d.content.row, &d.content.platform))
                disabled=true prop:selected=true>
                {move || draft.with(|draft| draft.content.platform.clone())}
            </option>
        })
        };
    let option_view = move |item: MaterialOption| {
        let label = format!("{} · {}", row_label(&item), platform_name(&item.platform));
        let value = option_key(item.row, &item.platform);
        view! {
            <option value=value prop:selected=move || draft.with(|draft| is_of(&item, &draft.content))>{label}</option>
        }
    };
    let shown = kept({
        let first = MaterialOption {
            platform: String::new(),
            row: draft.with_untracked(|draft| draft.content.row),
        };
        move || Some(option.get().unwrap_or_else(|| first.clone()))
    });
    view! {
        <form class="flex flex-col gap-2 rounded-lg border border-line p-3" on:submit=submit>
            {events}
            <label class=LABEL>
                {tc("format")}
                <select required=true class=FIELD on:change=choose_option>
                    {missing}
                    <For each=move || options.get() key=|item| option_key(item.row, &item.platform) children=option_view />
                </select>
            </label>
            <StageFields data draft />
            <TextFields draft />
            <label class=LABEL>
                {tp("date")}
                <input type="date" required=true class=FIELD prop:value=move || date.get()
                    disabled=move || bound.get() on:input=move |event| date.set(event_target_value(&event)) />
            </label>
            {move || offered.get().then(|| view! { <Instructions scope option=shown /> })}
            <Button button_type="submit" class_name="self-start"
                attr:disabled=move || pending.get() || !offered.get() || cancelled()>
                {move || tc(if bound.get() { "bind" } else { "saveMaterial" })}
            </Button>
        </form>
    }
    .into_any()
}

fn event_label(event: &HistoricalMaterial) -> String {
    let mut label = format!("{} · {} · {}", event.date, event.title, event.format);
    if event.options.is_empty() {
        label.push_str(&format!(" · {}", tc("historicalUnknown")));
    }
    label
}

/// An event of the calendar; without a clear format it cannot be bound.
#[component]
fn EventOption(event: HistoricalMaterial, existing: RwSignal<Option<Uuid>>) -> impl IntoView {
    let id = event.id;
    let unknown = event.options.is_empty();
    let label = event_label(&event);
    view! {
        <option value=id.to_string() disabled=unknown prop:selected=move || existing.get() == Some(id)>{label}</option>
    }
}

const AUDIENCES: [MaterialAudience; 4] = [
    MaterialAudience::NewAudience,
    MaterialAudience::ViewedWithoutOrder,
    MaterialAudience::ExistingCustomer,
    MaterialAudience::Mixed,
];
const OBJECTIVES: [MaterialObjective; 4] = [
    MaterialObjective::Learn,
    MaterialObjective::Compare,
    MaterialObjective::Order,
    MaterialObjective::RepeatOrFeedback,
];
const STAGES: [MessageStage; 3] = [
    MessageStage::Discover,
    MessageStage::Consider,
    MessageStage::Return,
];

fn stage_title(stage: MessageStage) -> String {
    tm(&format!("stages.{}.title", stage.as_str()))
}

/// The context of the version and its stage.
#[component]
fn StageFields(data: Memo<MaterialPlan>, draft: RwSignal<Draft>) -> impl IntoView {
    let context = Memo::new(move |_| draft.with(|draft| draft.content.context.clone()));
    let part = move |read: fn(&MaterialContext) -> Option<Uuid>| {
        Memo::new(move |_| context.with(|context| context.as_ref().and_then(read)))
    };
    let update = move |change: &dyn Fn(&mut MaterialContext)| {
        draft.update(|draft| {
            draft.placed = true;
            let context = draft.content.context.get_or_insert(MaterialContext {
                audience: None,
                jtbd_id: None,
                objective: None,
                segment_id: None,
            });
            change(context);
        });
    };
    let audience = Memo::new(move |_| context.with(|context| context.as_ref()?.audience));
    let objective = Memo::new(move |_| context.with(|context| context.as_ref()?.objective));
    let stage = Memo::new(move |_| draft.with(|draft| draft.content.stage));
    let recommendation = Memo::new(move |_| {
        data.with(|data| {
            context.with(|context| recommended(&data.context_options, context.as_ref()))
        })
    });
    let goal = move || {
        data.with(|data| match &data.context_options.goal {
            Some(goal) => {
                let metric = t(&format!("startingPoint.goal.metrics.{}", goal.metric));
                tca(
                    "scopeGoal",
                    &[("metric", &metric), ("target", &goal.target)],
                )
            }
            None => tc("missingScopeGoal"),
        })
    };
    let segments = Memo::new(move |_| data.with(|data| data.context_options.segments.clone()));
    let jobs = Memo::new(move |_| data.with(|data| data.context_options.jobs.clone()));
    let requires_job = Memo::new(move |_| data.with(|data| data.context_options.requires_job));
    let segment = part(|context| context.segment_id);
    let job = part(|context| context.jtbd_id);
    let choose_audience = move |event| {
        let value = event_target_value(&event);
        let chosen = AUDIENCES.into_iter().find(|of| of.as_str() == value);
        update(&|context| context.audience = chosen);
    };
    let choose_objective = move |event| {
        let value = event_target_value(&event);
        let chosen = OBJECTIVES.into_iter().find(|of| of.as_str() == value);
        update(&|context| context.objective = chosen);
    };
    let choose_stage = move |event| {
        let value = event_target_value(&event);
        let chosen = STAGES.into_iter().find(|of| of.as_str() == value);
        draft.update(|draft| {
            draft.placed = true;
            draft.content.stage = chosen;
        });
    };
    let audiences = AUDIENCES.map(|of| view! {
        <option value=of.as_str() prop:selected=move || audience.get() == Some(of)>{tc(&format!("audiences.{}", of.as_str()))}</option>
    });
    let objectives = OBJECTIVES.map(|of| view! {
        <option value=of.as_str() prop:selected=move || objective.get() == Some(of)>{tc(&format!("objectives.{}", of.as_str()))}</option>
    });
    let stages = STAGES.map(|of| view! {
        <option value=of.as_str() prop:selected=move || stage.get() == Some(of)>{stage_title(of)}</option>
    });
    let advice = move || match recommendation.get() {
        Some(stage) => {
            let reason = tc(&format!("stageReasons.{}", stage.as_str()));
            tca(
                "recommendation",
                &[("stage", &stage_title(stage)), ("reason", &reason)],
            )
        }
        None => tc("missingRecommendation"),
    };
    let automatic = move || match recommendation.get() {
        Some(stage) => tca("automaticStage", &[("stage", &stage_title(stage))]),
        None => tc("unknownContext"),
    };
    view! {
        <div class="flex flex-col gap-2 rounded border border-line p-2">
            <p class="text-xs text-ink-muted">{goal}</p>
            <div class="grid gap-2 sm:grid-cols-2">
                <SourceSelect label=tc("segment") items=segments value=segment
                    change=Callback::new(move |id| update(&|context| context.segment_id = id)) />
                {move || requires_job.get().then(|| view! {
                    <SourceSelect label=tc("jtbd") items=jobs value=job
                        change=Callback::new(move |id| update(&|context| context.jtbd_id = id)) />
                })}
                <label class=LABEL>
                    {tc("audience")}
                    <select class=FIELD on:change=choose_audience>
                        <option value="" prop:selected=move || audience.get().is_none()>{tc("unknownContext")}</option>
                        {audiences.into_iter().collect_view()}
                    </select>
                </label>
                <label class=LABEL>
                    {tc("objective")}
                    <select class=FIELD on:change=choose_objective>
                        <option value="" prop:selected=move || objective.get().is_none()>{tc("unknownContext")}</option>
                        {objectives.into_iter().collect_view()}
                    </select>
                </label>
            </div>
            <p class="text-xs text-ink-muted">{advice}</p>
            <label class=LABEL>
                {tc("stage")}
                <select class=FIELD on:change=choose_stage>
                    <option value="" prop:selected=move || stage.get().is_none()>{automatic}</option>
                    {stages.into_iter().collect_view()}
                </select>
            </label>
        </div>
    }
}

/// A segment or a job; one that is gone stays shown until another is chosen.
#[component]
fn SourceSelect(
    label: String,
    items: Memo<Vec<LifecycleChoice>>,
    value: Memo<Option<Uuid>>,
    change: Callback<Option<Uuid>>,
) -> impl IntoView {
    let gone = Memo::new(move |_| {
        value
            .get()
            .filter(|id| items.with(|items| items.iter().all(|item| item.id != *id)))
    });
    let item = move |item: LifecycleChoice| {
        view! {
            <option value=item.id.to_string() prop:selected=move || value.get() == Some(item.id)>{item.name}</option>
        }
    };
    view! {
        <label class=LABEL>
            {label}
            <select class=FIELD on:change=move |event| change.run(event_target_value(&event).parse().ok())>
                <option value="" prop:selected=move || value.get().is_none()>{tc("unknownContext")}</option>
                {move || gone.get().map(|id| view! {
                    <option value=id.to_string() disabled=true prop:selected=true>{tc("unavailableContext")}</option>
                })}
                <For each=move || items.get() key=|item| (item.id, item.name.clone()) children=item />
            </select>
        </label>
    }
}

type Read = fn(&MaterialContent) -> &String;
type Write = fn(&mut MaterialContent, String);

#[component]
fn TextFields(draft: RwSignal<Draft>) -> impl IntoView {
    let input = move |key: &'static str,
                      input_type: &'static str,
                      limit: Option<&'static str>,
                      get: Read,
                      set: Write| {
        view! {
            <label class=LABEL>
                {tc(key)}
                <input required=true type=input_type maxlength=limit class=FIELD
                    prop:value=move || draft.with(|draft| get(&draft.content).clone())
                    on:input=move |event| draft.update(|draft| set(&mut draft.content, event_target_value(&event))) />
            </label>
        }
    };
    let choose_kind = move |event| {
        let video = event_target_value(&event) == CreativeMediaKind::Video.as_str();
        draft.update(|draft| {
            draft.content.media_kind = if video {
                CreativeMediaKind::Video
            } else {
                CreativeMediaKind::Photo
            };
        });
    };
    let kind = move |kind: CreativeMediaKind| {
        view! {
            <option value=kind.as_str() prop:selected=move || draft.with(|draft| draft.content.media_kind == kind)>
                {tc(kind.as_str())}
            </option>
        }
    };
    view! {
        {input("headline", "text", Some("200"), |d| &d.headline, |d, text| d.headline = text)}
        <label class=LABEL>
            {tc("description")}
            <textarea required=true rows="3" class=FIELD
                prop:value=move || draft.with(|draft| draft.content.description.clone())
                on:input=move |event| draft.update(|draft| draft.content.description = event_target_value(&event)) />
        </label>
        {input("cta", "text", Some("240"), |d| &d.call_to_action, |d, text| d.call_to_action = text)}
        <label class=LABEL>
            {tc("mediaKind")}
            <select class=FIELD on:change=choose_kind>
                {kind(CreativeMediaKind::Photo)}
                {kind(CreativeMediaKind::Video)}
            </select>
        </label>
        {input("media", "url", None, |d| &d.media_url, |d, text| d.media_url = text)}
        {input("landing", "url", None, |d| &d.landing_url, |d, text| d.landing_url = text)}
    }
}

/// «Что сделать / Где нажать / Сверка» of the chosen platform.
#[component]
fn Instructions(scope: Scope, option: Memo<MaterialOption>) -> impl IntoView {
    let source = Memo::new(move |_| option.with(|option| platform_source(&option.platform)));
    let channel = Memo::new(move |_| option.with(|option| configured_channel(&option.platform)));
    let place = move || {
        if let Some(path) = source.get().map(|source| source.0).or(channel.get()) {
            return tc(&format!("paths.{path}"));
        }
        option.with(|option| {
            let key = format!("implementation.plan.platforms.{}", option.platform);
            let name = if exists(&key) {
                t(&key)
            } else {
                option.platform.clone()
            };
            tca("where", &[("platform", &name)])
        })
    };
    let href = format!(
        "{}#gate0-block-marketing-system",
        gate_path(scope.project, GateSlug::StartingPoint)
    );
    view! {
        <details class="text-xs rounded border border-line p-2">
            <summary class="cursor-pointer">{tc("instructions")}</summary>
            <p>{move || tca("what", &[("format", &option.with(row_label))])}</p>
            <p>{place}</p>
            <p>{tc("check")}</p>
            {move || channel.get().map(|_| view! {
                <A href=href.clone() attr:class="underline">{tc("channelSource")}</A>
            })}
            {move || source.get().map(|(_, url)| view! {
                <a class="underline" href=url target="_blank" rel="noreferrer">{tc("source")}</a>
            })}
        </details>
    }
}
