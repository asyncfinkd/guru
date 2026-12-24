//! Version history of a company offer, in «Стратегическая основа» and in
//! «Целевая аудитория». Port of `offer-history.tsx`.

use guru_contracts::{OfferVersion, OfferWording};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::company::ta;
use crate::features::analytics::audience_view::history;
use crate::i18n::t;

fn locale_time(time: &chrono::DateTime<chrono::Utc>) -> String {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(&time.to_rfc3339()));
    if date.get_time().is_nan() {
        ta("analytics.audience.history.noDate", &[])
    } else {
        date.to_locale_string("ru-RU", &wasm_bindgen::JsValue::UNDEFINED)
            .into()
    }
}

/// The clock-with-arrow icon of legacy «История оффера» / «История: <CTA>».
pub(super) fn history_icon() -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.7"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M3 12a9 9 0 1 0 2.6-6.4" />
            <path d="M3 4v4h4" />
            <path d="M12 7v5l3 2" />
        </svg>
    }
}

fn evidence(title: String, rows: Vec<(String, String)>) -> impl IntoView {
    view! {
        <Disclosure preference="offer-history:Evidence">
            <summary class="cursor-pointer text-ink-muted">{title}</summary>
            <dl class="mt-1 grid grid-cols-[7rem_1fr] gap-x-2 gap-y-0.5">
                {rows.into_iter().map(|(label, value)| view! {
                    <div class="contents">
                        <dt class="text-ink-muted">{label}</dt>
                        <dd class="whitespace-pre-line">{value}</dd>
                    </div>
                }).collect_view()}
            </dl>
        </Disclosure>
    }
}

/// Version history of a company offer's unified wording or one CTA. `legacy` is
/// the text a portrait kept without approval.
pub(crate) fn offer_history(
    versions: &[OfferVersion],
    wording: OfferWording,
    label: &str,
    legacy: &str,
) -> Option<AnyView> {
    const H: &str = "analytics.audience.history";
    let entries = history(versions, wording);
    if entries.is_empty() && legacy.is_empty() {
        return None;
    }
    let legacy = (!legacy.is_empty()).then(|| legacy.to_owned());
    let is_offer = wording == OfferWording::Unified;
    let empty = if is_offer {
        t(&format!("{H}.emptyOffer"))
    } else {
        t(&format!("{H}.emptyCta"))
    };
    let aria = if is_offer {
        t(&format!("{H}.offer"))
    } else {
        ta(&format!("{H}.cta"), &[("label", label)])
    };
    let items = entries
        .into_iter()
        .map(|entry| {
            let v = entry.version;
            let fields = |pairs: [(&str, &String); 4]| {
                pairs
                    .into_iter()
                    .filter(|(_, x)| !crate::forms::serial_save::js_trim(x).is_empty())
                    .map(|(f, x)| (t(&format!("analytics.audience.fields.{f}")), x.clone()))
                    .collect::<Vec<_>>()
            };
            let need = fields([
                ("jtbd", &v.jtbd),
                ("problem", &v.problem),
                ("criteria", &v.criteria),
                ("objections", &v.objections),
            ]);
            let none = String::new();
            let mut lenses = fields([
                ("rational", &v.rational),
                ("irrational", &v.irrational),
                ("social", &v.social),
                ("", &none),
            ]);
            lenses.retain(|(label, _)| !label.is_empty());
            let value = if v.value.is_empty() { empty.clone() } else { v.value.clone() };
            let before = entry.before.map(|before| {
                let shown = if before.is_empty() { empty.clone() } else { before };
                ta(&format!("{H}.before"), &[("value", &shown)])
            });
            let reason = v.reason.clone().filter(|r| !r.is_empty()).unwrap_or_else(|| {
                if v.origin == "gate0" { t(&format!("{H}.gate0")) } else { t(&format!("{H}.noReason")) }
            });
            view! {
                <li class="flex flex-col gap-0.5 border-t border-line pt-2 first:border-t-0 first:pt-0">
                    <div class="flex items-center justify-between gap-2">
                        <strong>{if entry.current { t(&format!("{H}.current")) } else { t(&format!("{H}.previous")) }}</strong>
                        <time class="text-ink-muted">{locale_time(&v.approved_at)}</time>
                    </div>
                    <p class="whitespace-pre-line">{value}</p>
                    {before.map(|before| view! { <small class="text-ink-muted">{before}</small> })}
                    <small class="text-ink-muted">{reason}</small>
                    {(is_offer && !need.is_empty()).then(|| evidence(t(&format!("{H}.need")), need))}
                    {(is_offer && !lenses.is_empty()).then(|| evidence(t(&format!("{H}.benefits")), lenses))}
                </li>
            }
        })
        .collect_view();
    Some(
        view! {
            <section class="flex flex-col gap-2 rounded-lg border border-line bg-surface p-2 text-xs" aria-label=aria>
                <ol class="flex flex-col gap-2">{items}</ol>
                {legacy.map(|legacy| view! {
                    <p class="text-ink-muted">{t(&format!("{H}.legacy"))}<br />{legacy}</p>
                })}
            </section>
        }
        .into_any(),
    )
}
