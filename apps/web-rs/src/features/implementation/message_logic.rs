//! «Логика формирования + Проверка и источники». Port of `message-logic.tsx`:
//! the facts of a message with their sources and the review of 10 questions.

use guru_contracts::{
    MessageFact, MessageFactId, MessageLogic, MessageReview, MessageReviewVerdict, MessageStep,
    MessageSummaryPart, MessageSummaryPartKind, MessageSummaryRow,
};
use guru_ui::{Alert, Disclosure, Skeleton, StatusKind, StatusPill};
use leptos::prelude::*;
use leptos_router::components::A;
use serde::Serialize;

use super::message::{Scope, kept, tm};
use super::model::{METHODS, VERDICTS, from_unit_economics, tally, target};
use crate::features::starting_point::company::{
    LazyDetails, ProductFoundationPanel, error_message, ta,
};
use crate::features::traffic::ui::{LINK, gate_path};
use crate::i18n::{Options, t, translate};
use crate::queries::use_api_queries;

const BOX: &str = "rounded-lg border border-line";
const SUMMARY: &str = "cursor-pointer px-4 py-3 font-medium";
const PANEL: &str = "flex flex-col gap-3 border-t border-line px-4 py-3";
const V: &str = "implementation.message.logicView";

fn tv(key: &str) -> String {
    t(&format!("{V}.{key}"))
}

fn tva(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("{V}.{key}"), args)
}

const fn tone(verdict: MessageReviewVerdict) -> StatusKind {
    match verdict {
        MessageReviewVerdict::Ready => StatusKind::Ready,
        MessageReviewVerdict::Partial => StatusKind::InProgress,
        MessageReviewVerdict::Unconfirmed => StatusKind::NotStarted,
        MessageReviewVerdict::Conflict => StatusKind::Problem,
    }
}

/// The items of a read-only list; an item that changed is built anew. The
/// disclosures inside keep their state in the browser's preferences.
fn rows<T>(
    list: impl Fn() -> Vec<T> + Send + Sync + 'static,
    row: impl Fn(usize, T) -> AnyView + Clone + Send + Sync + 'static,
) -> impl IntoView
where
    T: Clone + Serialize + Send + Sync + 'static,
{
    let items = move || {
        let items = list().into_iter().enumerate();
        items
            .map(|(at, item)| (at, serde_json::to_string(&item).unwrap_or_default(), item))
            .collect::<Vec<_>>()
    };
    view! {
        <For each=items key=|(at, text, _)| (*at, text.clone()) children=move |(at, _, item)| row(at, item) />
    }
}

/// The facts load on the first open.
#[component]
pub fn MessageLogicPanel(scope: Scope) -> impl IntoView {
    let summary = ViewFn::from(|| view! { <summary class=SUMMARY>{tm("logic")}</summary> });
    // React gives this block no name, so it is not remembered.
    view! {
        <LazyDetails storage_key="" class_name=BOX body_class=PANEL summary>
            <Body scope />
        </LazyDetails>
    }
}

#[component]
fn Body(scope: Scope) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries.message_logic.observe(move || {
        cache
            .project_key(Some(scope.project))
            .map(|key| scope.of(key))
    });
    let failure = Memo::new(move |_| query.error());
    let loaded = Memo::new(move |_| query.data().is_some());
    (move || {
        if let Some(error) = failure.get() {
            return view! { <Alert>{error_message(&error)}</Alert> }.into_any();
        }
        if !loaded.get() {
            return view! { <Skeleton class_name="h-24" /> }.into_any();
        }
        view! { <Facts scope data=kept(move || query.data()) /> }.into_any()
    })
    .into_any()
}

#[component]
fn Facts(scope: Scope, data: Memo<MessageLogic>) -> impl IntoView {
    let methods = METHODS
        .iter()
        .map(|(key, href)| {
            let text = |part: &str| tm(&format!("method.{key}.{part}"));
            view! {
                <li>
                    <strong>{text("title")}</strong>
                    <p class="text-ink-muted">{text("text")}</p>
                    <a href=*href target="_blank" rel="noopener noreferrer" class=LINK>{text("link")}" ↗"</a>
                </li>
            }
        })
        .collect_view();
    view! {
        <Disclosure preference="message-logic:Body" class_name=BOX>
            <summary class=SUMMARY>{tv("strategy")}</summary>
            <div class=PANEL>
                {scope.product.map(|product| view! { <ProductFoundationPanel project=scope.project product /> })}
                {facts(scope, move || data.with(|data| data.strategy.clone()))}
            </div>
        </Disclosure>
        <Sources scope data />
        <Decision scope data />
        <Review scope data />
        <Disclosure preference="message-logic:Body:2" class_name=BOX>
            <summary class=SUMMARY>{tm("methods")}</summary>
            <ul class=PANEL>{methods}</ul>
        </Disclosure>
    }
}

fn facts(
    scope: Scope,
    list: impl Fn() -> Vec<MessageFact> + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2">
            {rows(list, move |_, fact| source_row(scope, fact))}
        </div>
    }
}

#[component]
fn Sources(scope: Scope, data: Memo<MessageLogic>) -> impl IntoView {
    let count = Memo::new(move |_| data.with(|data| data.sources.len()));
    let missing = Memo::new(move |_| data.with(|data| data.missing.len()));
    let any_missing = Memo::new(move |_| missing.get() > 0);
    let fragments = move || {
        let options = Options {
            count: Some(count.get() as f64),
            ..Default::default()
        };
        translate(&format!("{V}.fragments"), options)
    };
    view! {
        <Disclosure preference="message-logic:Sources" class_name=BOX>
            <summary class=format!("{SUMMARY} flex flex-wrap items-center justify-between gap-2")>
                <span>{tv("sources")}</span>
                <span class="text-xs font-normal text-ink-muted">{fragments}</span>
            </summary>
            <div class=PANEL>
                <p class="text-ink-muted">
                    {move || tv(if count.get() > 0 { "sourceNote" } else { "sourceNoteEmpty" })}
                </p>
                {facts(scope, move || data.with(|data| data.sources.clone()))}
                {move || any_missing.get().then(|| view! {
                    <Disclosure preference="message-logic:Sources:2">
                        <summary class="cursor-pointer font-medium">
                            {move || tva("emptySources", &[("n", &missing.get().to_string())])}
                        </summary>
                        <div class="mt-3">{facts(scope, move || data.with(|data| data.missing.clone()))}</div>
                    </Disclosure>
                })}
            </div>
        </Disclosure>
    }
}

/// The text as a link to the field of its fact, or plain without a page.
fn source_link(scope: Scope, fact: &MessageFact, text: String, label: Option<String>) -> AnyView {
    let Some((gate, anchor)) = target(scope.product.is_some(), fact) else {
        return text.into_any();
    };
    let mut href = gate_path(scope.project, gate);
    if let Some(anchor) = anchor {
        href = format!("{href}#{anchor}");
    }
    view! {
        <A href=href attr:aria-label=label attr:class="underline underline-offset-2">{text}</A>
    }
    .into_any()
}

fn source_row(scope: Scope, fact: MessageFact) -> AnyView {
    let gate = fact
        .gate_number
        .map(|n| tva("gate", &[("n", &n.to_string())]))
        .unwrap_or_default();
    let label = tva("openSource", &[("gate", &gate), ("label", &fact.label)]);
    let link = source_link(scope, &fact, fact.label.clone(), Some(label));
    let id = fact.id.as_str();
    let count = fact.items.len();
    let items = (count > 0).then(|| {
        let items = fact.items.into_iter();
        view! {
            <Disclosure preference=format!("fact:{id}")>
                <summary class="cursor-pointer text-xs font-medium">
                    {tva("fullList", &[("n", &count.to_string())])}
                </summary>
                <ul class="mt-2 list-disc pl-5">{items.map(|item| view! { <li>{item}</li> }).collect_view()}</ul>
            </Disclosure>
        }
    });
    let value_class = if fact.value.is_empty() {
        "text-ink-muted"
    } else {
        "whitespace-pre-wrap"
    };
    let full_text = fact
        .full_text
        .then(|| full_text(format!("fact-note:{id}"), fact.value));
    view! {
        <article class="flex flex-col gap-1 rounded-lg border border-line px-3 py-2">
            <div class="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                {(!gate.is_empty()).then(|| view! { <span class="text-xs text-ink-muted">{gate}</span> })}
                <strong>{link}</strong>
                <span class="ml-auto text-xs text-ink-muted">{fact.status_label}</span>
            </div>
            <p class=value_class>{fact.preview}</p>
            {items}
            {full_text}
        </article>
    }
    .into_any()
}

/// «Полный текст» of a value that is shown cut.
fn full_text(preference: String, text: String) -> impl IntoView {
    view! {
        <Disclosure preference>
            <summary class="cursor-pointer text-xs font-medium">{tv("fullText")}</summary>
            <p class="mt-2 whitespace-pre-wrap">{text}</p>
        </Disclosure>
    }
}

/// «Gate 0 · Оффер компании ↗»; the passport and unit economics name their
/// place instead. With `short` the link reads «<short> ↗» and its label names
/// the source.
fn source_button(scope: Scope, fact: &MessageFact, short: Option<String>) -> AnyView {
    let section = if fact.id == MessageFactId::CompanyProfile {
        tv("passport")
    } else {
        let gate = fact.gate_number.unwrap_or_default();
        tva("gate", &[("n", &gate.to_string())])
    };
    let label = if scope.product.is_some() && from_unit_economics(fact.id) {
        tv("unit")
    } else {
        fact.label.clone()
    };
    let full = tva("sourceButton", &[("section", &section), ("label", &label)]);
    let (text, label) = match short {
        Some(short) => (
            tva("shortSource", &[("label", &short)]),
            Some(format!(
                "{short} · {}",
                full.strip_suffix(" ↗").unwrap_or(&full)
            )),
        ),
        None => (full, None),
    };
    view! { <span class=LINK>{source_link(scope, fact, text, label)}</span> }.into_any()
}

fn source_buttons(scope: Scope, facts: Vec<MessageFact>) -> impl IntoView {
    facts
        .iter()
        .map(|fact| source_button(scope, fact, None))
        .collect_view()
}

fn summary_part(scope: Scope, part: MessageSummaryPart) -> AnyView {
    match part.kind {
        MessageSummaryPartKind::Text => {
            let full = part
                .full_text
                .filter(|text| !text.is_empty())
                .map(|text| full_text("message-logic:SummaryText".into(), text));
            view! { <p>{part.text}</p> {full} }.into_any()
        }
        MessageSummaryPartKind::Plain => view! { <p>{part.text}</p> }.into_any(),
        MessageSummaryPartKind::Muted => {
            view! { <p class="text-ink-muted">{part.text}</p> }.into_any()
        }
        MessageSummaryPartKind::Link => part
            .fact
            .map(|fact| {
                let short = (!part.text.is_empty()).then_some(part.text);
                view! { <div>{source_button(scope, &fact, short)}</div> }
            })
            .into_any(),
    }
}

fn step_row(scope: Scope, step: MessageStep) -> AnyView {
    let body = if step.stages {
        let stages = ["discover", "consider", "return"].map(|stage| {
            view! {
                <li>
                    <strong>{tm(&format!("stages.{stage}.title"))}</strong>
                    " · "
                    {tm(&format!("stages.{stage}.purpose"))}
                </li>
            }
        });
        view! { <ul class="flex flex-col gap-0.5">{stages.into_iter().collect_view()}</ul> }
            .into_any()
    } else if step.entries.is_empty() {
        view! { <p class="text-ink-muted">{step.note}</p> }.into_any()
    } else {
        let entries = step.entries.into_iter();
        entries
            .map(|entry| {
                view! { <p>{entry.text}" "<small class="text-ink-muted">{entry.status}</small></p> }
            })
            .collect_view()
            .into_any()
    };
    let links = (!step.links.is_empty()).then(
        || view! { <div class="flex flex-wrap gap-2">{source_buttons(scope, step.links)}</div> },
    );
    view! {
        <li class="flex flex-col gap-1 border-l-2 border-line pl-3">
            <p><strong>{step.label}</strong></p>
            {body}
            {links}
        </li>
    }
    .into_any()
}

/// «Смысловая основа и согласование» without a draft, as in React.
#[component]
fn Decision(scope: Scope, data: Memo<MessageLogic>) -> impl IntoView {
    let intent = Memo::new(move |_| {
        data.with(|data| data.intent_line.clone().filter(|line| !line.is_empty()))
    });
    let summary_row = move |at: usize, row: MessageSummaryRow| {
        let parts = row.parts.into_iter();
        let parts = parts.map(|part| summary_part(scope, part)).collect_view();
        let line = move || {
            (at == 0)
                .then(|| intent.get())
                .flatten()
                .map(|line| view! { <p class="text-xs text-ink-muted">{line}</p> })
        };
        view! {
            <div class="contents">
                <section class="flex flex-col gap-1 rounded-lg border border-line px-3 py-2">
                    <h4 class="text-xs font-medium text-ink-muted">{row.title}</h4>
                    {parts}
                </section>
                {line}
            </div>
        }
        .into_any()
    };
    view! {
        <Disclosure preference="message-logic:Decision" class_name=BOX>
            <summary class=SUMMARY>{tv("decision")}</summary>
            <div class="flex flex-col gap-4 border-t border-line px-4 py-3">
                <ol class="flex flex-col gap-3">
                    {rows(
                        move || data.with(|data| data.formulation.clone()),
                        move |_, step| step_row(scope, step),
                    )}
                </ol>
                <div class="flex flex-col gap-3">
                    {rows(move || data.with(|data| data.summary.clone()), summary_row)}
                    <p class="text-xs text-ink-muted">{tv("decisionNote")}</p>
                </div>
            </div>
        </Disclosure>
    }
}

fn verdict_name(verdict: MessageReviewVerdict) -> String {
    tv(&format!("verdict.{}", verdict.as_str()))
}

/// «Сверка с 10 вопросами маркетинга».
#[component]
fn Review(scope: Scope, data: Memo<MessageLogic>) -> impl IntoView {
    let counts = move || {
        let counts = data.with(|data| tally(&data.review));
        let counts = counts.into_iter().map(|(verdict, n)| {
            let label = verdict_name(verdict);
            tva("tallyItem", &[("n", &n.to_string()), ("label", &label)])
        });
        let tally = counts.collect::<Vec<_>>().join(" / ");
        tva("preliminary", &[("tally", &tally)])
    };
    let guide = VERDICTS
        .iter()
        .map(|verdict| verdict.as_str())
        .chain(["stale"])
        .map(|key| {
            view! {
                <p>
                    <strong>{tv(&format!("verdict.{key}"))}</strong>
                    " · "
                    {tv(&format!("guideRows.{key}"))}
                </p>
            }
        })
        .collect_view();
    view! {
        <Disclosure preference="message-logic:Review" class_name=BOX>
            <summary class=SUMMARY>{tv("review")}</summary>
            <div class=PANEL>
                <p class="text-ink-muted">{tv("reviewIntro")}</p>
                <p class="text-ink-muted">{tv("formalPending")}</p>
                <p class="text-ink-muted">{counts}</p>
                <Disclosure preference="message-logic:Review:2">
                    <summary class="cursor-pointer font-medium">{tv("guide")}</summary>
                    <div class="mt-2 flex flex-col gap-1">{guide}</div>
                </Disclosure>
                <div class="flex flex-col gap-2">
                    {rows(
                        move || data.with(|data| data.review.clone()),
                        move |at, row| review_row(scope, at, row),
                    )}
                </div>
            </div>
        </Disclosure>
    }
}

fn review_row(scope: Scope, at: usize, row: MessageReview) -> AnyView {
    let verdict = verdict_name(row.verdict);
    let heading =
        |text: String| view! { <h5 class="text-xs font-medium text-ink-muted">{text}</h5> };
    let sources = move |facts: Vec<MessageFact>, none: &str| {
        let content = if facts.is_empty() {
            tv(none).into_any()
        } else {
            source_buttons(scope, facts).into_any()
        };
        view! { <div class="flex flex-wrap gap-2">{content}</div> }
    };
    view! {
        <Disclosure preference=format!("message-review:{}", row.label) class_name=BOX>
            <summary class="flex cursor-pointer flex-wrap items-center gap-3 px-3 py-2">
                <span class="text-xs text-ink-muted">{format!("{:02}", at + 1)}</span>
                <strong>{row.label}</strong>
                <span class="ml-auto"><StatusPill status=tone(row.verdict) label=verdict.clone() /></span>
            </summary>
            <div class="flex flex-col gap-3 border-t border-line px-3 py-2">
                <div>{heading(tv("answer"))}<p class="whitespace-pre-line">{row.answer}</p></div>
                <div>{heading(tva("why", &[("verdict", &verdict)]))}<p>{row.reason}</p></div>
                <div>{heading(tv("needed"))}<p>{row.needed}</p></div>
                <div>{heading(tv("fix"))}{sources(row.fields, "noFix")}</div>
                <div>{heading(tv("basis"))}{sources(row.sources, "noBasis")}</div>
            </div>
        </Disclosure>
    }
    .into_any()
}
