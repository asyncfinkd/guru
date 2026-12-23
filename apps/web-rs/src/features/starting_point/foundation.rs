//! «Стратегическая основа · Компания»: a read-only summary of the company
//! strategy blocks with links to them. «· Продукт/Услуга»: the same for the
//! selected product. Port of `company-foundation.tsx`, `product-foundation.tsx`
//! and `offer-history.tsx`.

use guru_contracts::{
    BlockStatus, CompanyFoundation, FoundationGoal, FoundationJtbd, FoundationValue, OfferVersion,
    OfferWording, ProductFoundation, Uuid,
};
use guru_ui::{Alert, Disclosure, Skeleton, disclosure_preference};
use leptos::prelude::*;

use super::company::{StatusPill, error_message, jump, ta};
use crate::i18n::t;
use crate::queries::use_api_queries;

const K: &str = "startingPoint.foundation";

fn tf(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

#[derive(Clone, PartialEq)]
struct Extra {
    label: String,
    value: String,
    wording: Option<OfferWording>,
}

fn extra(label: String, value: impl Into<String>) -> Extra {
    Extra {
        label,
        value: value.into(),
        wording: None,
    }
}

/// One version of an offer wording, newest first, as `history()` in
/// `analytics/audience-view.ts`.
struct HistoryEntry {
    version: OfferVersion,
    current: bool,
    before: Option<String>,
}

fn history(versions: &[OfferVersion], field: OfferWording) -> Vec<HistoryEntry> {
    let own: Vec<&OfferVersion> = versions.iter().filter(|v| v.field == field).collect();
    let mut entries: Vec<HistoryEntry> = own
        .iter()
        .enumerate()
        .map(|(i, v)| HistoryEntry {
            version: (*v).clone(),
            current: i == own.len() - 1,
            before: (i > 0).then(|| own[i - 1].value.clone()),
        })
        .collect();
    entries.reverse();
    entries
}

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
fn history_icon() -> impl IntoView {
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

/// Version history of a company offer's unified wording or one CTA.
fn offer_history(versions: &[OfferVersion], wording: OfferWording, label: &str) -> Option<AnyView> {
    const H: &str = "analytics.audience.history";
    let entries = history(versions, wording);
    if entries.is_empty() {
        return None;
    }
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
            </section>
        }
        .into_any(),
    )
}

fn foundation_details(extras: Option<Vec<Extra>>) -> impl IntoView {
    extras.map(|extras| {
        view! {
            <div class="flex flex-wrap gap-x-4 gap-y-1">
                {extras.into_iter().map(|x| {
                    let empty = x.value.is_empty();
                    view! {
                        <span class="flex flex-col text-xs">
                            <small class="text-ink-muted">{x.label}</small>
                            <span class=if empty { "text-ink-faint" } else { "" }>
                                {if empty { tf("notFilled") } else { x.value }}
                            </span>
                        </span>
                    }
                }).collect_view()}
            </div>
        }
    })
}

#[derive(Clone, Default, PartialEq)]
struct RowData {
    label: String,
    value: String,
    status: Option<BlockStatus>,
    status_label: Option<String>,
    segment_label: Option<String>,
    extras: Option<Vec<Extra>>,
    /// The CTAs of an offer row; their labels are unique.
    ctas: Vec<Extra>,
    /// «Другие характеристики»: collapsed extras with a value.
    more: Vec<Extra>,
    /// Set for a company offer row only.
    history: Option<Vec<OfferVersion>>,
    empty_text: Option<String>,
    target: &'static str,
    source: String,
}

/// One summary row. Its elements stay mounted when a refetch changes the data,
/// as in React, so focus, open histories and a click in progress survive.
#[component]
fn Row(props: Memo<RowData>) -> impl IntoView {
    let offer_open = disclosure_preference::<bool>(Some("company-offer-history"));
    let offer_shown = {
        let offer_open = offer_open.clone();
        Signal::derive(move || offer_open.get().unwrap_or(false))
    };
    let toggle_offer = move |_| offer_open.set(!offer_shown.get_untracked());
    let cta_open = RwSignal::new(None::<OfferWording>);
    let versions = Memo::new(move |_| props.with(|p| p.history.clone()));
    let has_history = move |wording: OfferWording| {
        versions.with(|v| {
            v.as_ref()
                .is_some_and(|v| v.iter().any(|v| v.field == wording))
        })
    };
    let has_offer_history = Memo::new(move |_| has_history(OfferWording::Unified));
    let faint = move |classes: &'static str| {
        move || {
            let faint = props.with(|p| p.value.is_empty());
            format!("{classes} {}", if faint { "text-ink-faint" } else { "" })
        }
    };
    let shown = move || {
        props.with(|p| {
            if p.value.is_empty() {
                p.empty_text.clone().unwrap_or_else(|| tf("empty"))
            } else {
                p.value.clone()
            }
        })
    };
    let wording = if versions.with_untracked(Option::is_some) {
        let toggle = toggle_offer.clone();
        view! {
            <div class="flex items-start gap-1">
                <button type="button" aria-label=tf("showOfferHistory")
                    aria-expanded=move || has_offer_history.get().then(|| offer_shown.get().to_string())
                    class=faint("text-left text-sm font-semibold hover:underline")
                    on:click=toggle_offer>
                    {shown}
                </button>
                {move || has_offer_history.get().then(|| {
                    let label = t("analytics.audience.history.offer");
                    view! {
                        <button type="button" aria-label=label.clone() title=label
                            aria-expanded=move || offer_shown.get().to_string()
                            class="ml-auto flex size-7 shrink-0 items-center justify-center rounded text-ink-muted hover:bg-canvas hover:text-ink"
                            on:click=toggle.clone()>
                            {history_icon()}
                        </button>
                    }
                })}
            </div>
        }
        .into_any()
    } else {
        view! { <span class=faint("text-sm")>{shown}</span> }.into_any()
    };
    let cta_keys = Memo::new(move |_| {
        props.with(|p| {
            p.ctas
                .iter()
                .map(|x| (x.label.clone(), x.wording))
                .collect::<Vec<_>>()
        })
    });
    let cta = move |(label, wording): (String, Option<OfferWording>)| {
        let key = label.clone();
        let value = Memo::new(move |previous: Option<&String>| {
            props
                .with(|p| {
                    p.ctas
                        .iter()
                        .find(|x| x.label == key)
                        .map(|x| x.value.clone())
                })
                .or_else(|| previous.cloned())
                .unwrap_or_default()
        });
        let cta_history = Memo::new(move |_| wording.is_some_and(has_history));
        let aria = ta("analytics.audience.history.cta", &[("label", &label)]);
        let cta_label = label.clone();
        view! {
            <div class="flex flex-wrap items-center gap-x-2 text-xs">
                <small class="text-ink-muted">{label}</small>
                <span class=move || format!("min-w-0 flex-1 {}", if value.with(String::is_empty) { "text-ink-faint" } else { "" })>
                    {move || value.with(|v| if v.is_empty() { tf("notFilled") } else { v.clone() })}
                </span>
                {move || cta_history.get().then(|| view! {
                    <button type="button" aria-label=aria.clone() title=aria.clone()
                        aria-expanded=move || (cta_open.get() == wording).to_string()
                        class="flex size-7 shrink-0 items-center justify-center rounded text-ink-muted hover:bg-canvas hover:text-ink"
                        on:click=move |_| cta_open.update(|o| *o = if *o == wording { None } else { wording })>
                        {history_icon()}
                    </button>
                })}
                {move || (cta_history.get() && cta_open.get() == wording).then(|| wording.and_then(|w| {
                    versions
                        .with(|v| offer_history(v.as_deref().unwrap_or_default(), w, &cta_label))
                        .map(|history| view! { <div class="basis-full">{history}</div> })
                }))}
            </div>
        }
    };
    let unified_history = move || {
        offer_shown.get().then(|| {
            versions.with(|v| {
                let label = props.with_untracked(|p| p.label.clone());
                offer_history(
                    v.as_deref().unwrap_or_default(),
                    OfferWording::Unified,
                    &label,
                )
            })
        })
    };
    let status =
        Signal::derive(move || props.with(|p| p.status.unwrap_or(BlockStatus::NotStarted)));
    let more = Memo::new(move |_| props.with(|p| p.more.clone()));
    let has_more = Memo::new(move |_| more.with(|m| !m.is_empty()));
    view! {
        <article class="flex flex-wrap items-start justify-between gap-3 rounded-lg border border-line px-3 py-2">
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                {move || props.with(|p| p.segment_label.clone()).filter(|l| !l.is_empty())
                    .map(|l| view! { <span class="text-xs text-ink-muted">{l}</span> })}
                <strong class="text-sm">{move || props.with(|p| p.label.clone())}</strong>
                {wording}
                {move || foundation_details(props.with(|p| p.extras.clone()))}
                {move || has_more.get().then(|| view! {
                    <Disclosure preference="company-foundation:FoundationDetails" class_name="text-xs">
                        <summary class="cursor-pointer text-ink-muted">{t("startingPoint.productFoundation.more")}</summary>
                        <div class="mt-1 flex flex-wrap gap-x-4 gap-y-1">
                            {move || more.get().into_iter().map(|x| view! {
                                <span class="flex flex-col">
                                    <small class="text-ink-muted">{x.label}</small>
                                    <span>{x.value}</span>
                                </span>
                            }).collect_view()}
                        </div>
                    </Disclosure>
                })}
                <For each=move || cta_keys.get() key=|key| key.clone() let:key>{cta(key)}</For>
                {unified_history}
            </div>
            <div class="flex flex-col items-end gap-1">
                {move || match props.with(|p| p.status_label.clone()) {
                    Some(label) => view! { <span class="shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-faint">{label}</span> }.into_any(),
                    None => view! { <StatusPill status /> }.into_any(),
                }}
                <button type="button" class="text-xs font-medium text-brand hover:underline" on:click=move |_| jump(props.with_untracked(|p| p.target))>
                    "→ "{move || props.with(|p| p.source.clone())}
                </button>
            </div>
        </article>
    }
}

#[component]
fn Step(
    n: u32,
    #[prop(optional, into)] title: Option<String>,
    children: Children,
) -> impl IntoView {
    let heading = title.clone();
    view! {
        <section class="flex gap-3" aria-label=title>
            <span aria-hidden="true" class="flex size-6 shrink-0 items-center justify-center rounded-full border border-line text-xs text-ink-muted">
                {n}
            </span>
            <div class="flex min-w-0 flex-1 flex-col gap-2">
                {heading.map(|title| view! { <h3 class="text-sm font-semibold">{title}</h3> })}
                {children()}
            </div>
        </section>
    }
}

#[component]
pub fn CompanyFoundationPanel(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .company_foundation
        .observe(move || cache.project_key(Some(project)));
    let phase = Memo::new(move |_| {
        if query.error().is_some() {
            0
        } else if query.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || query.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <Skeleton class_name="h-24 w-full rounded-xl" /> }.into_any(),
        _ => {
            let data = Memo::new(move |previous: Option<&CompanyFoundation>| {
                query.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <Panel data /> }.into_any()
        }
    })
    .into_any()
}

fn goal_extras(goal: Option<&FoundationGoal>) -> Vec<Extra> {
    let field = |key: &str| t(&format!("startingPoint.goal.fields.{key}"));
    vec![
        extra(
            field("metric"),
            goal.and_then(|g| g.metric)
                .map(|m| t(&format!("startingPoint.goal.metrics.{}", m.as_str())))
                .unwrap_or_default(),
        ),
        extra(
            field("target_value"),
            goal.and_then(|g| g.target_value.clone())
                .unwrap_or_default(),
        ),
        extra(
            field("deadline"),
            goal.and_then(|g| g.deadline)
                .map(|d| d.to_string())
                .unwrap_or_default(),
        ),
        extra(
            field("budget"),
            goal.and_then(|g| g.budget.clone()).unwrap_or_default(),
        ),
        extra(
            field("allowed_cost"),
            goal.and_then(|g| g.allowed_cost.clone())
                .unwrap_or_default(),
        ),
    ]
}

fn source(block: &str) -> String {
    ta(
        &format!("{K}.source"),
        &[("block", &t(&format!("startingPoint.blocks.{block}")))],
    )
}

/// The `RowData` of one list item; the last one is kept while a removed item's
/// row unmounts.
fn item_row<T: Send + Sync + 'static>(
    data: Memo<T>,
    row: impl Fn(&T) -> Option<RowData> + Send + Sync + 'static,
) -> Memo<RowData> {
    Memo::new(move |previous: Option<&RowData>| {
        data.with(&row)
            .or_else(|| previous.cloned())
            .unwrap_or_default()
    })
}

fn goal_row(data: &CompanyFoundation, id: Option<Uuid>) -> Option<RowData> {
    let found = data
        .goals
        .iter()
        .enumerate()
        .find(|(_, g)| Some(g.id) == id);
    if id.is_some() && found.is_none() {
        return None;
    }
    let goal = found.map(|(_, g)| g);
    Some(RowData {
        label: match found {
            Some((i, g)) if !g.primary => {
                ta("startingPoint.goal.additional", &[("n", &i.to_string())])
            }
            _ => t("startingPoint.goal.primary"),
        },
        value: goal.map(|g| g.value.clone()).unwrap_or_default(),
        status: goal.map(|g| g.status),
        extras: Some(goal_extras(goal)),
        target: "project-goal",
        source: tf("goalSource"),
        ..Default::default()
    })
}

fn segment_row(data: &CompanyFoundation, id: Option<Uuid>) -> Option<RowData> {
    let Some(id) = id else {
        return Some(RowData {
            label: t("startingPoint.segments.primary"),
            target: "segmentation",
            source: source("segmentation"),
            ..Default::default()
        });
    };
    let (i, s) = data.segments.iter().enumerate().find(|(_, s)| s.id == id)?;
    Some(RowData {
        label: if s.primary {
            t("startingPoint.segments.primary")
        } else {
            ta(
                "startingPoint.segments.additional",
                &[("n", &i.to_string())],
            )
        },
        value: s.value.clone(),
        status: Some(s.status),
        target: "segmentation",
        source: tf("segmentSource"),
        ..Default::default()
    })
}

fn offer_row(data: &CompanyFoundation, id: Option<Uuid>) -> Option<RowData> {
    let Some(id) = id else {
        return Some(RowData {
            label: ta(&format!("{K}.offerN"), &[("n", "1")]),
            target: "offer",
            source: source("offer"),
            ..Default::default()
        });
    };
    let o = data.offers.iter().find(|o| o.id == id)?;
    let cta = |key: &str, value: &str, wording| Extra {
        label: tf(&format!("cta.{key}")),
        value: value.to_owned(),
        wording: Some(wording),
    };
    Some(RowData {
        segment_label: Some(o.segment_label.clone()),
        label: tf("offer"),
        value: o.value.clone(),
        empty_text: Some(tf("offerEmpty")),
        status: Some(o.status),
        ctas: vec![
            cta("primary", &o.cta_primary, OfferWording::CtaPrimary),
            cta("secondary", &o.cta_secondary, OfferWording::CtaSecondary),
            cta(
                "alternative",
                &o.cta_alternative,
                OfferWording::CtaAlternative,
            ),
        ],
        history: Some(o.history.clone()),
        target: "offer",
        source: tf("offerSource"),
        ..Default::default()
    })
}

/// Rows keyed by id; an empty list shows one empty row (`None`).
fn rows<T: Send + Sync + 'static>(
    data: Memo<T>,
    ids: fn(&T) -> Vec<Uuid>,
    row: fn(&T, Option<Uuid>) -> Option<RowData>,
) -> impl IntoView {
    let ids = Memo::new(move |_| {
        let ids = data.with(ids);
        if ids.is_empty() {
            vec![None]
        } else {
            ids.into_iter().map(Some).collect()
        }
    });
    view! {
        <For each=move || ids.get() key=|id| *id let:id>
            <Row props=item_row(data, move |data| row(data, id)) />
        </For>
    }
}

fn preview(data: &CompanyFoundation) -> Vec<(String, String)> {
    let goal = data.goals.iter().find(|g| g.primary).or(data.goals.first());
    let segment = data
        .segments
        .iter()
        .find(|s| s.primary)
        .or(data.segments.first());
    [
        (tf("preview.goal"), goal.map(|g| g.value.clone())),
        (tf("preview.segment"), segment.map(|s| s.value.clone())),
        (
            tf("preview.positioning"),
            Some(data.positioning.value.clone()),
        ),
        (tf("preview.usp"), Some(data.usp.value.clone())),
    ]
    .into_iter()
    .filter_map(|(label, value)| value.filter(|v| !v.is_empty()).map(|v| (label, v)))
    .collect()
}

#[component]
fn Panel(data: Memo<CompanyFoundation>) -> impl IntoView {
    let open = disclosure_preference::<bool>(Some("company-foundation"));
    let is_open = {
        let open = open.clone();
        Signal::derive(move || open.get().unwrap_or(false))
    };
    let shown = Memo::new(move |_| is_open.get());
    let preview = Memo::new(move |_| data.with(preview));
    let keywords = Memo::new(move |_| data.with(|d| d.keywords.clone()));
    let no_keywords = Memo::new(move |_| keywords.with(Vec::is_empty));
    let details = move || {
        view! {
            <div class="flex flex-col gap-4">
                <Step n=1 title=t("startingPoint.blocks.brand-purpose")>
                    <Row props=item_row(data, |d| Some(RowData {
                        label: tf("brand"),
                        value: d.brand_purpose.value.clone(),
                        status: Some(d.brand_purpose.status),
                        target: "brand-purpose",
                        source: tf("brandSource"),
                        ..Default::default()
                    })) />
                </Step>
                <Step n=2 title=tf("goals")>{rows(data, |d| d.goals.iter().map(|g| g.id).collect(), goal_row)}</Step>
                <Step n=3 title=t("startingPoint.segments.title")>
                    {rows(data, |d| d.segments.iter().map(|s| s.id).collect(), segment_row)}
                </Step>
                <Step n=4 title=t("startingPoint.blocks.positioning")>
                    <Row props=item_row(data, |d| Some(RowData {
                        label: tf("positioning"),
                        value: d.positioning.value.clone(),
                        status: Some(d.positioning.status),
                        target: "positioning",
                        source: source("positioning"),
                        ..Default::default()
                    })) />
                </Step>
                <Step n=5>
                    <Row props=item_row(data, |d| Some(RowData {
                        label: t("startingPoint.blocks.usp"),
                        value: d.usp.value.clone(),
                        status: Some(d.usp.status),
                        status_label: (d.usp.status == BlockStatus::NotRequired).then(|| tf("optional")),
                        target: "usp",
                        source: source("usp"),
                        ..Default::default()
                    })) />
                </Step>
                <Step n=6 title=t("startingPoint.blocks.offer")>
                    {rows(data, |d| d.offers.iter().map(|o| o.id).collect(), offer_row)}
                </Step>
                <Step n=7 title=t("startingPoint.blocks.keyword-foundation")>
                    <Disclosure preference="company-foundation:Panel" class_name="rounded-lg border border-line px-3 py-2">
                        <summary class="flex cursor-pointer flex-wrap items-center gap-x-3 gap-y-1">
                            <span class="text-xs uppercase tracking-wide text-ink-muted">{tf("keywords")}</span>
                            <strong class="text-sm">{move || if no_keywords.get() { tf("noConfirmed") } else { tf("confirmed") }}</strong>
                            <span class="text-xs text-ink-muted">{move || data.with(|d| d.keyword_count.clone())}</span>
                        </summary>
                        {move || if no_keywords.get() {
                            view! { <p class="mt-2 text-xs text-ink-muted">{tf("noConfirmedLong")}</p> }.into_any()
                        } else {
                            view! {
                                <div class="mt-2 flex flex-col gap-1">
                                    <strong class="text-xs">{tf("confirmed")}</strong>
                                    <div class="flex flex-wrap gap-1">
                                        {move || keywords.get().into_iter().map(|w| view! { <span class="rounded-full border border-line px-2 py-0.5 text-xs">{w}</span> }).collect_view()}
                                    </div>
                                </div>
                            }.into_any()
                        }}
                    </Disclosure>
                    <button type="button" class="self-start text-xs font-medium text-brand hover:underline"
                        on:click=move |_| jump("keyword-foundation")>
                        "→ "{source("keyword-foundation")}
                    </button>
                </Step>
            </div>
        }
    };
    view! {
        <section class="flex flex-col gap-3 rounded-xl border border-line bg-surface px-5 py-4">
            <div class="flex items-center justify-between gap-4">
                <strong class="text-sm">{tf("title")}</strong>
                <StatusPill status=Signal::derive(move || data.with(|d| d.status)) />
            </div>
            {move || {
                let rows = preview.get();
                (!rows.is_empty()).then(|| view! {
                    <dl class="grid gap-2 sm:grid-cols-2">
                        {rows.into_iter().map(|(label, value)| view! {
                            <div>
                                <dt class="text-xs text-ink-muted">{label}</dt>
                                <dd class="text-sm">{value}</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                })
            }}
            <button type="button" aria-expanded=move || is_open.get().to_string()
                class="self-start text-xs font-medium text-brand hover:underline"
                on:click=move |_| open.set(!is_open.get_untracked())>
                {move || if is_open.get() { tf("hide") } else { tf("show") }}
            </button>
            {move || shown.get().then(details)}
        </section>
    }
}

const P: &str = "startingPoint.productFoundation";

fn tp(key: &str) -> String {
    t(&format!("{P}.{key}"))
}

fn filled<const N: usize>(items: [(String, &String); N]) -> Vec<Extra> {
    items
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(label, value)| extra(label, value.as_str()))
        .collect()
}

/// «Стратегическая основа · Продукт/Услуга»: a read-only summary of the
/// selected product's strategy.
#[component]
pub fn ProductFoundationPanel(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .product_foundation
        .observe(move || cache.product_key(Some(project), Some(product)));
    let phase = Memo::new(move |_| {
        if query.error().is_some() {
            0
        } else if query.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || query.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <Skeleton class_name="h-24 w-full rounded-xl" /> }.into_any(),
        _ => {
            let data = Memo::new(move |previous: Option<&ProductFoundation>| {
                query.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <ProductPanel data /> }.into_any()
        }
    })
    .into_any()
}

fn product_segment_row(data: &ProductFoundation, id: Option<Uuid>) -> Option<RowData> {
    let Some(id) = id else {
        return Some(RowData {
            label: tp("steps.segment"),
            target: "product",
            source: tp("sources.product"),
            ..Default::default()
        });
    };
    let (i, s) = data.segments.iter().enumerate().find(|(_, s)| s.id == id)?;
    Some(RowData {
        segment_label: Some(s.label.clone()),
        label: if data.segments.len() == 1 {
            tp("steps.segment")
        } else {
            ta(&format!("{P}.segmentN"), &[("n", &(i + 1).to_string())])
        },
        value: s.value.clone(),
        status: Some(s.status),
        extras: Some(filled([(tp("who"), &s.who), (tp("need"), &s.need)])),
        more: filled([
            (tp("geography"), &s.geography),
            (tp("values"), &s.values),
            (tp("behavior"), &s.behavior),
        ]),
        target: "segmentation",
        source: tp("sources.segment"),
        ..Default::default()
    })
}

/// A step with one value and one source block.
fn value_row(
    data: Memo<ProductFoundation>,
    step: &'static str,
    value: fn(&ProductFoundation) -> &FoundationValue,
    target: &'static str,
    source: &'static str,
) -> impl IntoView {
    let props = item_row(data, move |data| {
        let value = value(data);
        Some(RowData {
            label: tp(&format!("steps.{step}")),
            value: value.value.clone(),
            status: Some(value.status),
            target,
            source: tp(&format!("sources.{source}")),
            ..Default::default()
        })
    });
    view! { <Row props /> }
}

fn intent_row(data: &ProductFoundation) -> Option<RowData> {
    let intent = &data.intent;
    let names: Vec<_> = intent
        .secondary
        .iter()
        .map(|i| t(&format!("startingPoint.intent.names.{}", i.as_str())))
        .collect();
    Some(RowData {
        label: tp("steps.intent"),
        value: intent.value.clone(),
        status: Some(intent.status),
        extras: (!names.is_empty()).then(|| vec![extra(tp("secondary"), names.join(" · "))]),
        target: "marketing-system",
        source: tp("sources.platform"),
        ..Default::default()
    })
}

fn product_offer_row(data: &ProductFoundation) -> Option<RowData> {
    let offer = &data.offer;
    Some(RowData {
        label: tp("steps.offer"),
        value: offer.value.clone(),
        empty_text: Some(tf("offerEmpty")),
        status: Some(offer.status),
        ctas: filled([
            (tf("cta.primary"), &offer.cta_primary),
            (tf("cta.secondary"), &offer.cta_secondary),
            (tf("cta.alternative"), &offer.cta_alternative),
        ]),
        target: "product",
        source: tp("sources.product"),
        ..Default::default()
    })
}

fn product_positioning_row(data: &ProductFoundation) -> Option<RowData> {
    let positioning = &data.positioning;
    let (target, source) = if positioning.inherited {
        ("positioning", "company")
    } else {
        ("product", "product")
    };
    Some(RowData {
        label: tp("steps.positioning"),
        value: positioning.value.clone(),
        status: Some(positioning.status),
        target,
        source: tp(&format!("sources.{source}")),
        ..Default::default()
    })
}

fn product_preview(data: &ProductFoundation) -> Vec<(String, String)> {
    let promise = if data.offer.value.is_empty() {
        (tp("preview.usp"), Some(data.usp.value.clone()))
    } else {
        (tp("preview.offer"), Some(data.offer.value.clone()))
    };
    [
        (
            tp("preview.jtbd"),
            data.jtbd.first().map(|j| j.text.clone()),
        ),
        (
            tp("preview.segment"),
            data.segments.first().map(|s| s.value.clone()),
        ),
        promise,
    ]
    .into_iter()
    .filter_map(|(label, value)| value.filter(|v| !v.is_empty()).map(|v| (label, v)))
    .collect()
}

#[component]
fn JtbdDetails(id: Uuid, data: Memo<ProductFoundation>) -> impl IntoView {
    let item = Memo::new(move |previous: Option<&Option<(usize, FoundationJtbd)>>| {
        data.with(|d| {
            let (i, j) = d.jtbd.iter().enumerate().find(|(_, j)| j.id == id)?;
            Some((i + 1, j.clone()))
        })
        .or_else(|| previous.cloned().flatten())
    });
    let read = move |text: fn(usize, &FoundationJtbd) -> String| {
        move || item.with(|item| item.as_ref().map(|(n, j)| text(*n, j)))
    };
    view! {
        <Disclosure preference=format!("jtbd:{id}") class_name="rounded-lg border border-line px-3 py-2">
            <summary class="flex cursor-pointer flex-wrap items-center gap-x-3 gap-y-1">
                <span class="text-xs text-ink-muted">
                    {read(|n, j| ta(
                        &format!("{P}.{}", if j.primary { "jtbdPrimary" } else { "jtbdAdditional" }),
                        &[("n", &n.to_string())],
                    ))}
                </span>
                <strong class="text-sm">{read(|_, j| j.text.clone())}</strong>
                <span class="text-xs text-ink-muted">
                    {read(|_, j| ta(&format!("{P}.finalCount"), &[("count", &j.final_count.to_string())]))}
                </span>
            </summary>
            <button type="button" class="mt-2 text-xs font-medium text-brand hover:underline" on:click=move |_| jump("product")>
                "→ "{tp("openJtbd")}
            </button>
        </Disclosure>
    }
}

#[component]
fn ProductPanel(data: Memo<ProductFoundation>) -> impl IntoView {
    let open = disclosure_preference::<bool>(Some("product-foundation"));
    let is_open = {
        let open = open.clone();
        Signal::derive(move || open.get().unwrap_or(false))
    };
    let shown = Memo::new(move |_| is_open.get());
    let preview = Memo::new(move |_| data.with(product_preview));
    let jtbd = Memo::new(move |_| data.with(|d| d.jtbd.iter().map(|j| j.id).collect::<Vec<_>>()));
    let no_final = Memo::new(move |_| data.with(|d| d.jtbd.iter().all(|j| j.final_count == 0)));
    let details = move || {
        view! {
            <div class="flex flex-col gap-4">
                <Step n=1 title=tp("steps.jtbd")>
                    {move || jtbd.with(Vec::is_empty).then(|| view! { <p class="text-xs text-ink-muted">{tp("choosePrimary")}</p> })}
                    <For each=move || jtbd.get() key=|id| *id let:id><JtbdDetails id data /></For>
                    {move || no_final.get().then(|| view! { <p class="text-xs text-ink-muted">{tp("noFinal")}</p> })}
                </Step>
                <Step n=2>{rows(data, |d| d.segments.iter().map(|s| s.id).collect(), product_segment_row)}</Step>
                <Step n=3><Row props=item_row(data, intent_row) /></Step>
                <Step n=4>{value_row(data, "usp", |d| &d.usp, "product", "product")}</Step>
                <Step n=5><Row props=item_row(data, product_offer_row) /></Step>
                <Step n=6>{value_row(data, "name", |d| &d.name, "basic-info", "passport")}</Step>
                <Step n=7>{value_row(data, "description", |d| &d.description, "product", "description")}</Step>
                <Step n=8>{value_row(data, "landing", |d| &d.landing, "marketing-system", "platform")}</Step>
                <Step n=9><Row props=item_row(data, product_positioning_row) /></Step>
            </div>
        }
    };
    view! {
        <section id="gate0-product-foundation" class="flex flex-col gap-3 rounded-xl border border-line bg-surface px-5 py-4">
            <div class="flex flex-wrap items-baseline justify-between gap-2">
                <strong class="text-sm">{tp("title")}</strong>
                <small class="text-xs text-ink-muted">{move || data.with(|d| d.product_name.clone())}</small>
            </div>
            {move || {
                let rows = preview.get();
                (!rows.is_empty()).then(|| view! {
                    <dl class="grid gap-2 sm:grid-cols-3">
                        {rows.into_iter().map(|(label, value)| view! {
                            <div>
                                <dt class="text-xs text-ink-muted">{label}</dt>
                                <dd class="text-sm">{value}</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                })
            }}
            <button type="button" aria-expanded=move || is_open.get().to_string()
                class="self-start text-xs font-medium text-brand hover:underline"
                on:click=move |_| open.set(!is_open.get_untracked())>
                {move || if is_open.get() { tf("hide") } else { tf("show") }}
            </button>
            {move || shown.get().then(details)}
        </section>
    }
}
