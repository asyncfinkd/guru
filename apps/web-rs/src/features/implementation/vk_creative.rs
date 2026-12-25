//! A card of «Карточки рекламных креативов». Port of `vk-creative.tsx`.

use guru_contracts::{
    VkAdsCreativeField, VkAdsCreativeView, VkAdsOption, VkAdsOrigin, VkAdsStatus, VkAdsWorkspace,
};
use leptos::prelude::*;

use super::tool_fields::{Choice, LABEL, Leave, LeaveField, MUTED, Pick};
use super::vk::{Vk, tv};
use super::vk_stage::{format_options, option_label};

const STATUSES: [VkAdsStatus; 9] = [
    VkAdsStatus::NotStarted,
    VkAdsStatus::InProgress,
    VkAdsStatus::Ready,
    VkAdsStatus::NeedsAttention,
    VkAdsStatus::Problem,
    VkAdsStatus::NotRequired,
    VkAdsStatus::OnModeration,
    VkAdsStatus::Rejected,
    VkAdsStatus::Launched,
];

fn tc(key: &str) -> String {
    tv(&format!("creatives.{key}"))
}

/// The value a field inherits while it has none, and where it comes from.
type Inherited = (String, Option<VkAdsOrigin>);

/// An offer or a CTA of Gate 0: the card's own, the shown one and whether that
/// one is gone.
struct Source {
    own: bool,
    selected: String,
    missing: bool,
}

#[component]
pub fn VkCreative(
    vk: Vk,
    workspace: Memo<VkAdsWorkspace>,
    card: Memo<VkAdsCreativeView>,
    /// The card just added opens.
    opened: Signal<bool>,
) -> impl IntoView {
    use VkAdsCreativeField as F;
    let id = card.with_untracked(|card| card.id);
    let opened = Memo::new(move |_| opened.get());
    let save = move |field: F| move |value: String| vk.edit(id, field, value);
    let name = |field: F| tc(&format!("fields.{}", field.as_str()));
    let text = move |field: F,
                     own: fn(&VkAdsCreativeView) -> &String,
                     inherited: fn(&VkAdsCreativeView) -> Inherited,
                     kind: Leave| {
        let value = Signal::derive(move || {
            card.with(|card| match own(card) {
                own if own.is_empty() => inherited(card).0,
                own => own.clone(),
            })
        });
        let origin = Memo::new(move |_| {
            card.with(|card| {
                let (value, origin) = inherited(card);
                origin.filter(|_| own(card).is_empty() && !value.is_empty())
            })
        });
        view! {
            <label class=LABEL>
                <span class=MUTED>{name(field)}</span>
                <LeaveField kind value on_save=save(field) />
                {move || origin.get().map(from)}
            </label>
        }
    };
    let none: fn(&VkAdsCreativeView) -> Inherited = |_| (String::new(), None);
    let plain = Leave::Typed("text", None, Some("any"));
    let number = Leave::Typed("number", Some("0"), Some("any"));
    let source = move |field: F,
                       of: fn(&VkAdsCreativeView) -> Source,
                       list: fn(&VkAdsWorkspace) -> &Vec<VkAdsOption>| {
        let options = Memo::new(move |_| {
            let empty = (String::new(), tv("empty.source"));
            let source = card.with(of);
            let missing = source.missing;
            let missing = missing.then(|| (source.selected, tc("missing")));
            workspace.with(|ws| {
                let list = list(ws).iter().map(|of| (of.id.clone(), option_label(of)));
                let first = std::iter::once(empty).chain(missing);
                first.chain(list).collect::<Vec<Choice>>()
            })
        });
        let inherited = Memo::new(move |_| {
            let source = card.with(of);
            !source.own && !source.selected.is_empty() && !source.missing
        });
        view! {
            <label class=LABEL>
                <span class=MUTED>{name(field)}</span>
                <Pick value=Signal::derive(move || card.with(of).selected) options on_pick=save(field) />
                {move || inherited.get().then(|| from(VkAdsOrigin::SourceProduct))}
            </label>
        }
    };
    let formats = Memo::new(move |_| {
        let empty = (String::new(), tv("empty.format"));
        let formats = workspace.with(format_options);
        std::iter::once(empty).chain(formats).collect::<Vec<_>>()
    });
    let statuses = STATUSES.map(|of| {
        (
            of.as_str().to_owned(),
            tv(&format!("status.{}", of.as_str())),
        )
    });
    let title = move || {
        card.with(|card| {
            [&card.headline, &card.text]
                .into_iter()
                .find(|text| !text.is_empty())
                .cloned()
                .unwrap_or_else(|| tc("new"))
        })
    };
    let format = Memo::new(move |_| card.with(|card| card.format.clone()));
    let shown_format = move || match format.get() {
        format if format.is_empty() => tc("noFormat"),
        format => tv(&format!("formats.{format}")),
    };
    let status = Memo::new(move |_| card.with(|card| card.status));
    let remove = move |_| {
        if window()
            .confirm_with_message(&tc("removeConfirm"))
            .unwrap_or(false)
        {
            vk.remove(id);
        }
    };
    let offer = |card: &VkAdsCreativeView| Source {
        own: !card.offer_ref.is_empty(),
        selected: card.offer_selected.clone(),
        missing: card.offer_missing,
    };
    let cta = |card: &VkAdsCreativeView| Source {
        own: !card.cta_ref.is_empty(),
        selected: card.cta_selected.clone(),
        missing: card.cta_missing,
    };
    view! {
        <details class="rounded-lg border border-line" open=move || opened.get()>
            <summary class="flex cursor-pointer flex-wrap items-center gap-3 px-3 py-2">
                <strong class="font-medium">{title}</strong>
                <span class=MUTED>{shown_format}</span>
                <em class="ml-auto text-xs not-italic text-ink-muted">
                    {move || tv(&format!("status.{}", status.get().as_str()))}
                </em>
                <span aria-hidden="true">"⌄"</span>
            </summary>
            <div class="flex flex-col gap-3 border-t border-line px-3 py-3">
                <div class="grid gap-2 sm:grid-cols-2">
                    {text(F::CampaignGoal, |card| &card.campaign_goal, |card| (card.goal_fallback.clone(), card.goal_origin), plain)}
                    <label class=LABEL>
                        <span class=MUTED>{name(F::Format)}</span>
                        <Pick value=format options=formats on_pick=save(F::Format) />
                    </label>
                    {text(F::CreativeAngle, |card| &card.creative_angle, none, plain)}
                    {source(F::OfferRef, offer, |ws| &ws.offers)}
                    {source(F::CtaRef, cta, |ws| &ws.cta)}
                    {text(F::Asset, |card| &card.asset, none, plain)}
                    {text(F::Text, |card| &card.text, none, Leave::Area(2))}
                    {text(F::Headline, |card| &card.headline, none, plain)}
                    {text(F::Destination, |card| &card.destination, |card| (card.destination_fallback.clone(), card.destination_origin), plain)}
                    {text(F::Budget, |card| &card.budget, none, number)}
                    {text(F::Spend, |card| &card.spend, none, number)}
                    {text(F::Result, |card| &card.result, none, plain)}
                    <label class=LABEL>
                        <span class=MUTED>{name(F::Status)}</span>
                        <Pick value=Signal::derive(move || status.get().as_str().to_owned())
                            options=Signal::stored(statuses.to_vec()) on_pick=save(F::Status) />
                    </label>
                </div>
                <p class=MUTED>{tc("hint")}</p>
                <button type="button" on:click=remove
                    class="self-start rounded-lg border border-line px-3 py-1 text-status-problem">
                    {tc("remove")}
                </button>
            </div>
        </details>
    }
}

fn from(origin: VkAdsOrigin) -> impl IntoView {
    view! {
        <small class="text-xs text-ink-faint">"↳ "{tv(&format!("origins.{}", origin.as_str()))}</small>
    }
}
