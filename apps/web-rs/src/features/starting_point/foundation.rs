//! «Стратегическая основа · Компания»: a read-only summary of the company
//! strategy blocks with links to them. Port of `company-foundation.tsx` and
//! `offer-history.tsx`.

use guru_contracts::{
    BlockStatus, CompanyFoundation, FoundationGoal, OfferVersion, OfferWording, Uuid,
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

#[derive(Clone)]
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

#[derive(Clone, Default)]
struct RowData {
    label: String,
    value: String,
    status: Option<BlockStatus>,
    status_label: Option<String>,
    segment_label: Option<String>,
    extras: Option<Vec<Extra>>,
    ctas: Option<Vec<Extra>>,
    history: Option<Vec<OfferVersion>>,
    empty_text: Option<String>,
    target: &'static str,
    source: String,
}

#[component]
fn Row(props: RowData) -> impl IntoView {
    let offer_open = disclosure_preference::<bool>(Some("company-offer-history"));
    let offer_shown = {
        let offer_open = offer_open.clone();
        Signal::derive(move || offer_open.get().unwrap_or(false))
    };
    let toggle_offer = move |_| offer_open.set(!offer_shown.get_untracked());
    let cta_open = RwSignal::new(None::<OfferWording>);
    let status = props.status.unwrap_or(BlockStatus::NotStarted);
    let has_value = !props.value.is_empty();
    let shown = if has_value {
        props.value.clone()
    } else {
        props.empty_text.clone().unwrap_or_else(|| tf("empty"))
    };
    let versions = props.history.clone();
    let has_offer_history = versions
        .as_ref()
        .is_some_and(|v| !history(v, OfferWording::Unified).is_empty());
    let target = props.target;
    let label = props.label.clone();
    let wording = versions.clone().map(|_| {
        let toggle = toggle_offer.clone();
        view! {
            <div class="flex items-start gap-1">
                <button type="button" aria-label=tf("showOfferHistory")
                    aria-expanded=move || has_offer_history.then(|| offer_shown.get().to_string())
                    class=format!("text-left text-sm font-semibold hover:underline {}", if has_value { "" } else { "text-ink-faint" })
                    on:click=toggle.clone()>
                    {shown.clone()}
                </button>
                {has_offer_history.then(|| {
                    let label = t("analytics.audience.history.offer");
                    view! {
                        <button type="button" aria-label=label.clone() title=label
                            aria-expanded=move || offer_shown.get().to_string()
                            class="ml-auto flex size-7 shrink-0 items-center justify-center rounded text-ink-muted hover:bg-canvas hover:text-ink"
                            on:click=toggle>
                            {history_icon()}
                        </button>
                    }
                })}
            </div>
        }
    });
    let plain = (versions.is_none()).then(|| {
        view! { <span class=format!("text-sm {}", if has_value { "" } else { "text-ink-faint" })>{shown.clone()}</span> }
    });
    let ctas = props.ctas.clone().unwrap_or_default().into_iter().map(|x| {
        let cta_history = match (&versions, x.wording) {
            (Some(v), Some(w)) => !history(v, w).is_empty(),
            _ => false,
        };
        let aria = ta("analytics.audience.history.cta", &[("label", &x.label)]);
        let empty = x.value.is_empty();
        let versions = versions.clone().unwrap_or_default();
        let wording = x.wording;
        let cta_label = x.label.clone();
        view! {
            <div class="flex flex-wrap items-center gap-x-2 text-xs">
                <small class="text-ink-muted">{x.label.clone()}</small>
                <span class=format!("min-w-0 flex-1 {}", if empty { "text-ink-faint" } else { "" })>
                    {if empty { tf("notFilled") } else { x.value.clone() }}
                </span>
                {cta_history.then(|| view! {
                    <button type="button" aria-label=aria.clone() title=aria.clone()
                        aria-expanded=move || (cta_open.get() == wording).to_string()
                        class="flex size-7 shrink-0 items-center justify-center rounded text-ink-muted hover:bg-canvas hover:text-ink"
                        on:click=move |_| cta_open.update(|o| *o = if *o == wording { None } else { wording })>
                        {history_icon()}
                    </button>
                })}
                {move || (cta_history && cta_open.get() == wording).then(|| wording.and_then(|w| {
                    offer_history(&versions, w, &cta_label).map(|history| view! { <div class="basis-full">{history}</div> })
                }))}
            </div>
        }
    }).collect_view();
    let unified_history = versions.clone().map(|versions| {
        move || {
            offer_shown
                .get()
                .then(|| offer_history(&versions, OfferWording::Unified, &label))
        }
    });
    view! {
        <article class="flex flex-wrap items-start justify-between gap-3 rounded-lg border border-line px-3 py-2">
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                {props.segment_label.clone().filter(|l| !l.is_empty()).map(|l| view! { <span class="text-xs text-ink-muted">{l}</span> })}
                <strong class="text-sm">{props.label.clone()}</strong>
                {wording}
                {plain}
                {foundation_details(props.extras.clone())}
                {ctas}
                {unified_history}
            </div>
            <div class="flex flex-col items-end gap-1">
                {match props.status_label.clone() {
                    Some(label) => view! { <span class="shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-faint">{label}</span> }.into_any(),
                    None => view! { <StatusPill status=status /> }.into_any(),
                }}
                <button type="button" class="text-xs font-medium text-brand hover:underline" on:click=move |_| jump(target)>
                    "→ "{props.source.clone()}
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
    (move || {
        if let Some(error) = query.error() {
            view! { <Alert>{error_message(&error)}</Alert> }.into_any()
        } else if let Some(data) = query.data() {
            view! { <Panel data /> }.into_any()
        } else {
            view! { <Skeleton class_name="h-24 w-full rounded-xl" /> }.into_any()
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

#[component]
fn Panel(data: CompanyFoundation) -> impl IntoView {
    let open = disclosure_preference::<bool>(Some("company-foundation"));
    let is_open = {
        let open = open.clone();
        Signal::derive(move || open.get().unwrap_or(false))
    };
    let goal = data.goals.iter().find(|g| g.primary).or(data.goals.first());
    let segment = data
        .segments
        .iter()
        .find(|s| s.primary)
        .or(data.segments.first());
    let preview: Vec<(String, String)> = [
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
    .collect();
    let source = |block: &str| {
        ta(
            &format!("{K}.source"),
            &[("block", &t(&format!("startingPoint.blocks.{block}")))],
        )
    };
    let details = move || {
        let goals: Vec<Option<FoundationGoal>> = if data.goals.is_empty() {
            vec![None]
        } else {
            data.goals.iter().cloned().map(Some).collect()
        };
        let goal_rows = goals
            .into_iter()
            .enumerate()
            .map(|(i, g)| {
                let label = if g.as_ref().is_none_or(|g| g.primary) {
                    t("startingPoint.goal.primary")
                } else {
                    ta("startingPoint.goal.additional", &[("n", &i.to_string())])
                };
                view! { <Row props=RowData {
                    label,
                    value: g.as_ref().map(|g| g.value.clone()).unwrap_or_default(),
                    status: g.as_ref().map(|g| g.status),
                    extras: Some(goal_extras(g.as_ref())),
                    target: "project-goal",
                    source: tf("goalSource"),
                    ..Default::default()
                } /> }
            })
            .collect_view();
        let segment_rows = if data.segments.is_empty() {
            view! { <Row props=RowData {
                label: t("startingPoint.segments.primary"),
                target: "segmentation",
                source: source("segmentation"),
                ..Default::default()
            } /> }
            .into_any()
        } else {
            data.segments.iter().enumerate().map(|(i, s)| view! { <Row props=RowData {
                label: if s.primary { t("startingPoint.segments.primary") } else { ta("startingPoint.segments.additional", &[("n", &i.to_string())]) },
                value: s.value.clone(),
                status: Some(s.status),
                target: "segmentation",
                source: tf("segmentSource"),
                ..Default::default()
            } /> }).collect_view().into_any()
        };
        let offer_rows = if data.offers.is_empty() {
            view! { <Row props=RowData {
                label: ta(&format!("{K}.offerN"), &[("n", "1")]),
                target: "offer",
                source: source("offer"),
                ..Default::default()
            } /> }
            .into_any()
        } else {
            data.offers.iter().map(|o| view! { <Row props=RowData {
                segment_label: Some(o.segment_label.clone()),
                label: tf("offer"),
                value: o.value.clone(),
                empty_text: Some(tf("offerEmpty")),
                status: Some(o.status),
                ctas: Some(vec![
                    Extra { label: tf("cta.primary"), value: o.cta_primary.clone(), wording: Some(OfferWording::CtaPrimary) },
                    Extra { label: tf("cta.secondary"), value: o.cta_secondary.clone(), wording: Some(OfferWording::CtaSecondary) },
                    Extra { label: tf("cta.alternative"), value: o.cta_alternative.clone(), wording: Some(OfferWording::CtaAlternative) },
                ]),
                history: Some(o.history.clone()),
                target: "offer",
                source: tf("offerSource"),
                ..Default::default()
            } /> }).collect_view().into_any()
        };
        let keywords = data.keywords.clone();
        view! {
            <div class="flex flex-col gap-4">
                <Step n=1 title=t("startingPoint.blocks.brand-purpose")>
                    <Row props=RowData {
                        label: tf("brand"),
                        value: data.brand_purpose.value.clone(),
                        status: Some(data.brand_purpose.status),
                        target: "brand-purpose",
                        source: tf("brandSource"),
                        ..Default::default()
                    } />
                </Step>
                <Step n=2 title=tf("goals")>{goal_rows}</Step>
                <Step n=3 title=t("startingPoint.segments.title")>{segment_rows}</Step>
                <Step n=4 title=t("startingPoint.blocks.positioning")>
                    <Row props=RowData {
                        label: tf("positioning"),
                        value: data.positioning.value.clone(),
                        status: Some(data.positioning.status),
                        target: "positioning",
                        source: source("positioning"),
                        ..Default::default()
                    } />
                </Step>
                <Step n=5>
                    <Row props=RowData {
                        label: t("startingPoint.blocks.usp"),
                        value: data.usp.value.clone(),
                        status: Some(data.usp.status),
                        status_label: (data.usp.status == BlockStatus::NotRequired).then(|| tf("optional")),
                        target: "usp",
                        source: source("usp"),
                        ..Default::default()
                    } />
                </Step>
                <Step n=6 title=t("startingPoint.blocks.offer")>{offer_rows}</Step>
                <Step n=7 title=t("startingPoint.blocks.keyword-foundation")>
                    <Disclosure preference="company-foundation:Panel" class_name="rounded-lg border border-line px-3 py-2">
                        <summary class="flex cursor-pointer flex-wrap items-center gap-x-3 gap-y-1">
                            <span class="text-xs uppercase tracking-wide text-ink-muted">{tf("keywords")}</span>
                            <strong class="text-sm">{if keywords.is_empty() { tf("noConfirmed") } else { tf("confirmed") }}</strong>
                            <span class="text-xs text-ink-muted">{data.keyword_count.clone()}</span>
                        </summary>
                        {if keywords.is_empty() {
                            view! { <p class="mt-2 text-xs text-ink-muted">{tf("noConfirmedLong")}</p> }.into_any()
                        } else {
                            view! {
                                <div class="mt-2 flex flex-col gap-1">
                                    <strong class="text-xs">{tf("confirmed")}</strong>
                                    <div class="flex flex-wrap gap-1">
                                        {keywords.into_iter().map(|w| view! { <span class="rounded-full border border-line px-2 py-0.5 text-xs">{w}</span> }).collect_view()}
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
    let status = data.status;
    view! {
        <section class="flex flex-col gap-3 rounded-xl border border-line bg-surface px-5 py-4">
            <div class="flex items-center justify-between gap-4">
                <strong class="text-sm">{tf("title")}</strong>
                <StatusPill status=status />
            </div>
            {(!preview.is_empty()).then(|| view! {
                <dl class="grid gap-2 sm:grid-cols-2">
                    {preview.into_iter().map(|(label, value)| view! {
                        <div>
                            <dt class="text-xs text-ink-muted">{label}</dt>
                            <dd class="text-sm">{value}</dd>
                        </div>
                    }).collect_view()}
                </dl>
            })}
            <button type="button" aria-expanded=move || is_open.get().to_string()
                class="self-start text-xs font-medium text-brand hover:underline"
                on:click=move |_| open.set(!is_open.get_untracked())>
                {move || if is_open.get() { tf("hide") } else { tf("show") }}
            </button>
            {move || is_open.get().then(details.clone())}
        </section>
    }
}
