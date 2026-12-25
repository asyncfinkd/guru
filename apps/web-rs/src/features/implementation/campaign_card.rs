//! The campaign card of «Мастер кампаний» and of «Таргет · VK Реклама». Port of
//! `master-card.tsx` and `vk-target.tsx`.

use guru_contracts::{MasterCampaignField, MasterCampaignLabel, Uuid};
use guru_ui::{Alert, Disclosure};
use leptos::prelude::*;

use super::campaign_model::Campaign;
use super::tool_fields::{
    AudienceLink, Choice, INPUT, LABEL, Leave, LeaveField, MUTED, Pick, ToolPill,
};
use crate::features::starting_point::company::error_message;
use crate::i18n::t;

const K: &str = "implementation.paidTools";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Master,
    Vk,
}

impl Tool {
    /// A text that both cards share, kept with «Мастер кампаний».
    fn common(key: &str) -> String {
        t(&format!("{K}.master.{key}"))
    }
    /// A text of this card's own.
    fn own(self, key: &str) -> String {
        match self {
            Self::Master => Self::common(key),
            Self::Vk => t(&format!("{K}.vk.target.{key}")),
        }
    }
    fn card(self, key: &str) -> String {
        let card = match self {
            Self::Master => "master",
            Self::Vk => "vkTarget",
        };
        t(&format!("{K}.cards.{card}.{key}"))
    }
}

fn search(key: &str) -> String {
    t(&format!("{K}.search.{key}"))
}

#[derive(Clone, Copy)]
pub struct CampaignSaves {
    pub field: Callback<(MasterCampaignField, String)>,
    pub segment: Callback<Option<Uuid>>,
}

/// Adds the empty option before the others.
fn with_empty(empty: String, options: impl IntoIterator<Item = Choice>) -> Vec<Choice> {
    std::iter::once((String::new(), empty))
        .chain(options)
        .collect()
}

#[component]
pub fn CampaignCard(
    tool: Tool,
    project: Uuid,
    data: Memo<Campaign>,
    saves: CampaignSaves,
    /// «Мастер кампаний» shows its own errors; VK's are above the card.
    #[prop(optional)]
    error: Option<Signal<Option<guru_api_client::ApiError>>>,
    #[prop(default = false.into(), into)] open: Signal<bool>,
) -> impl IntoView {
    let master = tool == Tool::Master;
    let status = Memo::new(move |_| data.with(|data| data.status));
    let label = move || {
        data.with(|data| match data.label {
            MasterCampaignLabel::Status => {
                master.then(|| t(&format!("{K}.rsya.status.{}", data.status.as_str())))
            }
            label => Some(Tool::common(&format!("label.{}", label.as_str()))),
        })
    };
    let id = if master {
        "g4-product-direct-master"
    } else {
        "g4-product-vk-target"
    };
    let failure = move || {
        let error = error.and_then(|error| error.get());
        error.map(|error| view! { <Alert>{error_message(&error)}</Alert> })
    };
    view! {
        <Disclosure id open class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer items-center justify-between gap-3 px-3 py-2">
                <span class="flex flex-col">
                    <span class="font-medium">{tool.card("title")}</span>
                    <span class=MUTED>{tool.card("subtitle")}</span>
                </span>
                <ToolPill status label=Signal::derive(label) />
            </summary>
            <div class="flex flex-col gap-3 border-t border-line px-3 py-3 text-sm">
                {failure}
                {(!master).then(|| view! {
                    <span class="text-xs font-medium uppercase tracking-wide text-ink-muted">{tool.own("role")}</span>
                })}
                <Settings tool data saves />
                <Audience tool project data saves />
                {(!master).then(|| view! { <p class="text-xs italic text-ink-muted">{Tool::common("note")}</p> })}
            </div>
        </Disclosure>
    }
}

fn value_of(data: Memo<Campaign>, field: MasterCampaignField) -> Signal<String> {
    Signal::derive(move || data.with(|data| data.value(field)))
}

#[component]
fn Settings(tool: Tool, data: Memo<Campaign>, saves: CampaignSaves) -> impl IntoView {
    use MasterCampaignField as F;
    let master = tool == Tool::Master;
    let area = Leave::Area(if master { 2 } else { 1 });
    let choice = move |field: F, title: &str, texts: &str, keys: &[&str]| {
        let options = keys
            .iter()
            .map(|key| ((*key).to_owned(), Tool::common(&format!("{texts}.{key}"))));
        let options = with_empty(tool.own("unset"), options);
        view! {
            <label class=LABEL>
                <span class=MUTED>{Tool::common(title)}</span>
                <Pick value=value_of(data, field) options=Signal::stored(options)
                    on_pick=move |value| saves.field.run((field, value)) />
            </label>
        }
    };
    let text = move |field: F, title: String, placeholder: Signal<Option<String>>, kind: Leave| {
        view! {
            <label class=LABEL>
                <span class=MUTED>{title}</span>
                <LeaveField kind value=value_of(data, field) placeholder
                    on_save=move |value| saves.field.run((field, value)) />
            </label>
        }
    };
    let name = Signal::derive(move || {
        let name = data.with(|data| data.default_name.clone());
        (master || !name.is_empty()).then_some(name)
    });
    let objective = Signal::derive(move || {
        let default = if master {
            "objectivePlaceholder"
        } else {
            "objectiveDefault"
        };
        let own = data.with(|data| data.default_objective.clone());
        Some(own.unwrap_or_else(|| tool.own(default)))
    });
    let fixed = |text: String| Signal::stored(Some(text));
    let landing = Memo::new(move |_| data.with(|data| data.landing_url.clone()));
    let shown_landing = move || match landing.get() {
        url if url.is_empty() => Tool::common("landingNone"),
        url => url,
    };
    let landing = if master {
        view! {
            <span class=move || if landing.with(String::is_empty) { "text-ink-muted" } else { "" }>{shown_landing}</span>
            <span class=MUTED>{tool.own("landingSource")}</span>
        }
        .into_any()
    } else {
        view! {
            <span class="flex flex-wrap gap-2">
                <span>{shown_landing}</span>
                <span class="text-xs text-ink-faint">{tool.own("landingSource")}</span>
            </span>
        }
        .into_any()
    };
    let statuses = ["draft", "ready", "launched", "paused"];
    view! {
        <div class="grid gap-2 sm:grid-cols-2">
            {choice(F::Decision, "decision", "decisions", &["prepare", "hold", "launched"])}
            {choice(F::LaunchStatus, "launchStatus", "launchStatuses", &statuses)}
            {text(F::CampaignName, Tool::common("name"), name, Leave::Plain)}
            {text(F::Objective, Tool::common("objective"), objective, area)}
            <div class="flex flex-col gap-1">
                <span class=MUTED>{Tool::common("landing")}</span>
                {landing}
            </div>
            {text(F::Budget, Tool::common("budget"), fixed(tool.own("budgetPlaceholder")), Leave::Plain)}
            {text(F::Utm, Tool::common("utm"), fixed(Tool::common("utmPlaceholder")), Leave::Plain)}
            {text(F::Creative, tool.own("creative"), fixed(tool.own("creativePlaceholder")), area)}
            {text(F::Notes, tool.own("notes"), fixed(tool.own("notesPlaceholder")), area)}
        </div>
    }
}

#[component]
fn Audience(
    tool: Tool,
    project: Uuid,
    data: Memo<Campaign>,
    saves: CampaignSaves,
) -> impl IntoView {
    let master = tool == Tool::Master;
    let (title, lead) = (Tool::common("audienceTitle"), search("audienceLead"));
    let heading = if master {
        view! { <div><h5 class="font-semibold">{title}</h5><p class=MUTED>{lead}</p></div> }
            .into_any()
    } else {
        view! {
            <div class="flex flex-col">
                <strong class="font-medium">{title}</strong>
                <small class=MUTED>{lead}</small>
            </div>
        }
        .into_any()
    };
    let none = move |key: &str| {
        if master {
            Tool::common(key)
        } else {
            tool.own("unset_segment")
        }
    };
    let no_segment = none("segmentNone");
    let segments = Signal::derive(move || {
        let named = |(id, name): Choice| {
            let name = if name.is_empty() {
                search("segmentUnnamed")
            } else {
                name
            };
            (id, name)
        };
        let segments = data.with(|data| data.segments.clone());
        with_empty(no_segment.clone(), segments.into_iter().map(named))
    });
    let segment = Memo::new(move |_| data.with(|data| data.segment));
    let picked = Signal::derive(move || segment.get().map(|id| id.to_string()).unwrap_or_default());
    let targeting = Memo::new(move |_| data.with(|data| data.targeting.clone()));
    let chosen = Memo::new(move |_| segment.with(Option::is_some));
    let no_jtbd = StoredValue::new(none("jtbdNone"));
    let details = move || {
        if !chosen.get() {
            return view! { <AudienceLink project /> }.into_any();
        }
        let options = Signal::derive(move || {
            with_empty(no_jtbd.get_value(), data.with(|data| data.jtbd.clone()))
        });
        view! {
            <label class=LABEL>
                <span class=MUTED>{Tool::common("jtbd")}</span>
                <Pick value=value_of(data, MasterCampaignField::Jtbd) options
                    on_pick=move |value| saves.field.run((MasterCampaignField::Jtbd, value)) />
            </label>
            <Summary tool data />
        }
        .into_any()
    };
    let field = move |field: MasterCampaignField| {
        let key = format!("targeting.{}", field.as_str());
        view! {
            <label class=LABEL>
                <span class=MUTED>{search(&format!("{key}.label"))}</span>
                <LeaveField kind=Leave::Area(if master { 2 } else { 1 }) value=value_of(data, field)
                    placeholder=search(&format!("{key}.placeholder"))
                    on_save=move |value| saves.field.run((field, value)) />
            </label>
        }
    };
    let preference = if master {
        "master-card:MasterCard:2"
    } else {
        "vk-target:VkTargetCard:2"
    };
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-line px-3 py-2">
            {heading}
            <label class=LABEL>
                <span class=MUTED>{Tool::common("segment")}</span>
                <Pick class=INPUT value=picked options=segments
                    on_pick=move |id: String| saves.segment.run(id.parse().ok()) />
            </label>
            {details}
            <Disclosure preference open=master class_name="rounded-lg border border-line">
                <summary class="cursor-pointer px-3 py-2 text-xs font-medium">{search("targetingTitle")}</summary>
                <div class="grid gap-2 border-t border-line px-3 py-2 sm:grid-cols-2">
                    <For each=move || targeting.get() key=|field| *field children=field />
                </div>
            </Disclosure>
        </section>
    }
}

#[component]
fn Summary(tool: Tool, data: Memo<Campaign>) -> impl IntoView {
    let master = tool == Tool::Master;
    let rows = ["who", "need", "jtbd", "value"];
    let row = move |(index, key): (usize, &'static str)| {
        let text = Memo::new(move |_| data.with(|data| data.summary[index].clone()));
        let empty = if key == "jtbd" { "jtbd" } else { "segment" };
        let texts = if master {
            "summaryPrompt"
        } else {
            "summaryEmpty"
        };
        let prompt = tool.own(&format!("{texts}.{empty}"));
        let class = move || {
            master.then(|| {
                if text.with(String::is_empty) {
                    "text-ink-muted"
                } else {
                    ""
                }
            })
        };
        view! {
            <div class="contents">
                <dt class="text-ink-muted">{Tool::common(&format!("summary.{key}"))}</dt>
                <dd class=class>{move || match text.get() {
                    text if text.is_empty() => prompt.clone(),
                    text => text,
                }}</dd>
            </div>
        }
    };
    view! {
        <dl class="grid gap-1 text-xs sm:grid-cols-[10rem_1fr]">
            {rows.into_iter().enumerate().map(row).collect_view()}
        </dl>
    }
}
