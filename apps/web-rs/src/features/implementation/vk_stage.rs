//! One stage of «VK Реклама» with its fields. Port of `vk-stage.tsx`.

use guru_contracts::{
    VkAdsCreativeView, VkAdsFieldKind, VkAdsFieldView, VkAdsOption, VkAdsOverride, VkAdsStage,
    VkAdsStageStatusInput, VkAdsStageView, VkAdsWorkspace,
};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::message::kept;
use super::tool_fields::{Choice, INPUT, Leave, LeaveField, MUTED, Pick};
use super::vk::{VK, Vk, tv};
use crate::features::starting_point::company::ta;

const OVERRIDES: [VkAdsOverride; 4] = [
    VkAdsOverride::Auto,
    VkAdsOverride::NeedsAttention,
    VkAdsOverride::Problem,
    VkAdsOverride::NotRequired,
];

/// «Основной · Заказать» for a CTA, the value otherwise.
pub fn option_label(option: &VkAdsOption) -> String {
    match option.role {
        Some(role) => format!(
            "{} · {}",
            tv(&format!("cta.{}", role.as_str())),
            option.value
        ),
        None => option.value.clone(),
    }
}

/// A card in a select: its heading, text, format or «Креатив».
fn creative_label(card: &VkAdsCreativeView) -> String {
    if !card.headline.is_empty() {
        card.headline.clone()
    } else if !card.text.is_empty() {
        card.text.clone()
    } else if !card.format.is_empty() {
        tv(&format!("formats.{}", card.format))
    } else {
        tv("creatives.fallback")
    }
}

#[component]
pub fn VkStage(
    vk: Vk,
    workspace: Memo<VkAdsWorkspace>,
    stage: Memo<VkAdsStageView>,
) -> impl IntoView {
    let (of, number) = stage.with_untracked(|stage| (stage.stage, stage.number));
    let fields = Memo::new(move |_| {
        stage.with(|stage| stage.fields.iter().map(|f| f.field).collect::<Vec<_>>())
    });
    let hint = |key: &str| view! { <p class=MUTED>{tv(key)}</p> };
    let metrics = move || {
        let amount = |value: Option<f64>, unit: &str| match value {
            Some(value) => format!("{}{unit}", fixed(value)),
            None => "—".to_owned(),
        };
        let (ctr, cpl) = workspace.with(|ws| (amount(ws.ctr, "%"), amount(ws.cpl, " ₽")));
        ta(&format!("{VK}.metrics"), &[("ctr", &ctr), ("cpl", &cpl)])
    };
    let chosen = Memo::new(move |_| stage.with(|stage| stage.stage_override));
    let overridden = Memo::new(move |_| chosen.with(Option::is_some));
    let status = move || {
        overridden.get().then(|| {
            let options = OVERRIDES.map(|of| {
                (
                    of.as_str().to_owned(),
                    tv(&format!("override.{}", of.as_str())),
                )
            });
            let value = Signal::derive(move || {
                chosen
                    .get()
                    .map(|of| of.as_str().to_owned())
                    .unwrap_or_default()
            });
            let pick = move |picked: String| {
                let mut overrides = OVERRIDES.into_iter();
                if let Some(value) = overrides.find(|of| of.as_str() == picked) {
                    vk.stage(VkAdsStageStatusInput { stage: of, value });
                }
            };
            view! {
                <label class="flex max-w-xs flex-col gap-1">
                    <span class=MUTED>{tv("override.label")}</span>
                    <Pick value options=Signal::stored(options.to_vec()) on_pick=pick />
                </label>
            }
        })
    };
    view! {
        <Disclosure preference="vk-stage:VkStage" class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer items-center gap-3 px-3 py-2">
                <span class="flex size-6 items-center justify-center rounded-full border border-line text-xs">
                    {number}
                </span>
                <strong class="font-medium">{tv(&format!("stages.{}", of.as_str()))}</strong>
                <span class="ml-auto text-xs text-ink-muted">
                    {move || tv(&format!("status.{}", stage.with(|stage| stage.status.as_str())))}
                </span>
                <span aria-hidden="true">"⌄"</span>
            </summary>
            <div class="flex flex-col gap-3 border-t border-line px-3 py-3">
                {(of == VkAdsStage::Placements).then(|| hint("placementsHint"))}
                <div class="grid gap-2 sm:grid-cols-2">
                    <For each=move || fields.get() key=|field| *field let:field>
                        <VkField vk workspace field=kept(move || {
                            stage.with(|stage| stage.fields.iter().find(|f| f.field == field).cloned())
                        }) />
                    </For>
                </div>
                {(of == VkAdsStage::Analytics).then(|| view! { <p class=MUTED>{metrics}</p> })}
                {(of == VkAdsStage::Review).then(|| hint("moderationHint"))}
                {status}
                {(of == VkAdsStage::Launch).then(|| view! { <Launch vk workspace /> })}
            </div>
        </Disclosure>
    }
}

/// `Number.toFixed(2)`.
fn fixed(value: f64) -> String {
    js_sys::Number::from(value)
        .to_fixed(2)
        .map(String::from)
        .unwrap_or_default()
}

#[component]
fn Launch(vk: Vk, workspace: Memo<VkAdsWorkspace>) -> impl IntoView {
    let can = Memo::new(move |_| workspace.with(|ws| (ws.can_ready, ws.can_launch)));
    let class = "rounded-lg border border-line px-3 py-1 disabled:opacity-50";
    view! {
        <div class="flex flex-wrap gap-2">
            <button type="button" class=class disabled=move || !can.get().0 on:click=move |_| vk.launch(false)>
                {tv("launch.ready")}
            </button>
            <button type="button" class=class disabled=move || !can.get().1 on:click=move |_| vk.launch(true)>
                {tv("launch.launched")}
            </button>
        </div>
        <p class=MUTED>{tv("launch.hint")}</p>
        {move || (!can.get().0).then(|| view! { <p class=MUTED>{tv("launch.notReady")}</p> })}
    }
}

/// The options of a select field after its empty one, and the empty one's text.
fn select_options(field: &VkAdsFieldView, ws: &VkAdsWorkspace) -> Option<Vec<Choice>> {
    let (empty, options): (_, Vec<Choice>) = match field.kind {
        VkAdsFieldKind::Source => {
            let missing = field.missing;
            let missing = missing.then(|| (field.value.clone(), tv("missing")));
            let options = field.options.iter();
            let options = options.map(|of| (of.id.clone(), option_label(of)));
            ("source", missing.into_iter().chain(options).collect())
        }
        VkAdsFieldKind::Creative => {
            let cards = ws.creatives.iter();
            let cards = cards.map(|card| (card.id.to_string(), creative_label(card)));
            ("creative", cards.collect())
        }
        VkAdsFieldKind::Format => ("format", format_options(ws)),
        VkAdsFieldKind::Select => {
            let choices = field.choices.iter();
            let text = |of: &String| tv(&format!("choices.{}.{of}", field.field.as_str()));
            ("select", choices.map(|of| (of.clone(), text(of))).collect())
        }
        VkAdsFieldKind::Launch => {
            let choices = ["ready", "launched", "paused"];
            let choices = choices.map(|of| (of.into(), tv(&format!("choices.launch_status.{of}"))));
            ("launch", choices.into())
        }
        _ => return None,
    };
    let empty = (String::new(), tv(&format!("empty.{empty}")));
    Some(std::iter::once(empty).chain(options).collect())
}

pub fn format_options(ws: &VkAdsWorkspace) -> Vec<Choice> {
    let formats = ws.formats.iter();
    let text = |of: &String| tv(&format!("formats.{of}"));
    formats
        .map(|row| (row.format.clone(), text(&row.format)))
        .collect()
}

/// A stage field: its label with «*» when required, the control and «↳ …».
#[component]
fn VkField(vk: Vk, workspace: Memo<VkAdsWorkspace>, field: Memo<VkAdsFieldView>) -> impl IntoView {
    let (of, kind) = field.with_untracked(|field| (field.field, field.kind));
    let name = tv(&format!("fields.{}", of.as_str()));
    let value = Signal::derive(move || field.with(|field| field.value.clone()));
    let invalid = Memo::new(move |_| field.with(|field| field.invalid));
    let class = Signal::derive(move || {
        let problem = if invalid.get() {
            " border-status-problem"
        } else {
            ""
        };
        format!("{INPUT}{problem}")
    });
    let save = move |value: String| vk.field(of, value);
    let input = |kind: &'static str, min, step| Leave::Typed(kind, min, step);
    let leave = match kind {
        VkAdsFieldKind::Textarea => Some(Leave::Area(2)),
        VkAdsFieldKind::Url => Some(input("url", None, None)),
        VkAdsFieldKind::Number => Some(input("number", Some("0"), Some("any"))),
        VkAdsFieldKind::Date => Some(input("date", None, None)),
        VkAdsFieldKind::Text => Some(input("text", None, None)),
        _ => None,
    };
    let control = if let Some(kind) = leave {
        view! { <LeaveField kind value class label=name.clone() invalid=invalid.into() on_save=save /> }
            .into_any()
    } else if kind == VkAdsFieldKind::Checkbox {
        let checked = Memo::new(move |_| value.with(|value| value == "true"));
        let change = move |event| {
            let on = event_target_checked(&event);
            // React shows the saved value until the answer has come.
            use leptos::wasm_bindgen::JsCast;
            let box_ = event
                .target()
                .and_then(|target| target.dyn_into::<leptos::web_sys::HtmlInputElement>().ok());
            if let Some(box_) = box_ {
                box_.set_checked(checked.get_untracked());
            }
            save(if on { "true".into() } else { String::new() });
        };
        view! {
            <input aria-label=name.clone() type="checkbox" class="size-4"
                prop:checked=move || checked.get() on:change=change />
        }
        .into_any()
    } else {
        let options = Memo::new(move |_| {
            field.with(|field| {
                workspace
                    .with(|ws| select_options(field, ws))
                    .unwrap_or_default()
            })
        });
        view! { <Pick value options class label=name.clone() invalid=invalid.into() on_pick=save /> }
            .into_any()
    };
    let required = Memo::new(move |_| field.with(|field| field.required));
    let origin = Memo::new(move |_| field.with(|field| field.origin));
    let class = if kind == VkAdsFieldKind::Checkbox {
        "flex gap-1 flex-row-reverse items-center justify-end"
    } else {
        "flex gap-1 flex-col"
    };
    view! {
        <label class=class>
            <span class=MUTED>
                {name}
                {move || required.get().then(|| view! { <em class="not-italic text-status-problem">" *"</em> })}
            </span>
            {control}
            {move || origin.get().map(|of| view! {
                <small class="text-xs text-ink-faint">"↳ "{tv(&format!("origins.{}", of.as_str()))}</small>
            })}
        </label>
    }
}
