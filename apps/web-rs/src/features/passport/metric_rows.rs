//! «Исходные / Текущие показатели / Динамика».

use guru_contracts::{
    PassportChangeHeadline, PassportFact, PassportMetric, PassportMetricKind, PassportMetricReason,
    PassportMetricRow, PassportPeriodStatus, PassportProvider, PassportRange, PassportScope,
    PassportTone, YandexSource,
};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::assortment::row_memo;
use super::model::{action_text, day};
use super::page::moscow_time;
use crate::features::analytics::unit_economics_view::amount;
use crate::i18n::{Options, t, translate};

pub(super) fn tm(key: &str) -> String {
    t(&format!("passportMetrics.{key}"))
}

pub(super) fn tma(key: &str, args: &[(&str, &str)]) -> String {
    translate(
        &format!("passportMetrics.{key}"),
        Options {
            args,
            ..Default::default()
        },
    )
}

pub(super) fn no_date() -> String {
    tm("noDate")
}

pub(super) fn range_text(range: Option<&PassportRange>) -> String {
    range.map_or_else(
        || tm("undefined"),
        |range| {
            format!(
                "{} - {}",
                day(&range.start, no_date),
                day(&range.end, no_date)
            )
        },
    )
}

fn number(value: f64) -> String {
    amount(Some(value)).unwrap_or_default()
}

fn money(currency: &str) -> String {
    match currency {
        "RUB" => " ₽".into(),
        "" => String::new(),
        currency => format!(" {currency}"),
    }
}

fn value_text(fact: &PassportFact, kind: PassportMetricKind) -> String {
    let unit = match kind {
        PassportMetricKind::Pct => "%".into(),
        PassportMetricKind::Duration => " с".into(),
        PassportMetricKind::Money => money(&fact.currency),
        PassportMetricKind::Count | PassportMetricKind::Position => String::new(),
    };
    number(fact.value) + &unit
}

fn signed(value: f64, suffix: &str) -> String {
    let sign = if value > 0.0 {
        "+"
    } else if value < 0.0 {
        "−"
    } else {
        ""
    };
    format!("{sign}{}{suffix}", number(value.abs()))
}

fn delta_unit(kind: PassportMetricKind, currency: &str) -> String {
    match kind {
        PassportMetricKind::Pct => tm("unit.pp"),
        PassportMetricKind::Money => money(currency),
        PassportMetricKind::Position => tm("unit.position"),
        PassportMetricKind::Duration => tm("unit.seconds"),
        PassportMetricKind::Count => String::new(),
    }
}

/// The text of a missing value (`cell`) or of «Динамика» when a side is missing.
fn reason_text(row: &PassportMetricRow, cell: bool) -> String {
    let code = row.code.as_deref().unwrap_or_default();
    match row.phase {
        None => tm("noData"),
        Some(PassportMetricReason::FetchFailed) if !cell => {
            let text = action_text(code, YandexSource::Metrika, None);
            tma("fetchFailed", &[("text", &text)])
        }
        Some(PassportMetricReason::Notice) if !code.is_empty() => {
            let source = if row.provider == PassportProvider::Direct {
                YandexSource::Direct
            } else {
                YandexSource::Metrika
            };
            action_text(code, source, None)
        }
        Some(reason) => tm(&format!("reason.{}", reason.as_str())),
    }
}

fn value_cell(
    row: &PassportMetricRow,
    fact: Option<&PassportFact>,
    missing: bool,
    expected: Option<&PassportRange>,
) -> AnyView {
    let Some(fact) = fact else {
        let text = if missing {
            tm("notCalculated")
        } else {
            reason_text(row, true)
        };
        return view! { <span class="text-xs text-ink-muted">{text}</span> }.into_any();
    };
    let slice = (expected != Some(&fact.period)).then(|| {
        let text = tma(
            "availableSlice",
            &[("range", &range_text(Some(&fact.period)))],
        );
        view! { <div class="text-ink-muted">{text}</div> }
    });
    view! {
        <div class="text-xs">
            <strong class="text-sm font-semibold">{value_text(fact, row.kind)}</strong>
            {slice}
            {fact.partial.then(|| view! { <div class="text-status-problem">{tm("partialSlice")}</div> })}
        </div>
    }
    .into_any()
}

fn dynamics(row: &PassportMetricRow) -> impl IntoView + use<> {
    let change = row.change.as_ref();
    let why = if row.why.is_some() {
        Some(reason_text(row, false))
    } else {
        row.compare_why
            .map(|why| tm(&format!("compareWhy.{}", why.as_str())))
    };
    let tone = match change.map(|change| change.tone) {
        Some(PassportTone::Good) => "text-status-ready",
        Some(PassportTone::Bad) => "text-status-problem",
        _ => "",
    };
    let headline = match change {
        None => tm("notEvaluated"),
        Some(change) if change.headline == PassportChangeHeadline::Percent => {
            signed(change.relative.unwrap_or(0.0), "%")
        }
        Some(change) => tm(&format!("headline.{}", change.headline.as_str())),
    };
    let unit = delta_unit(
        row.kind,
        row.right.as_ref().map_or("", |fact| &fact.currency),
    );
    let outcome = change.map(|change| {
        let trend = tm(&format!("trend.{}", change.trend.as_str()));
        let delta = signed(change.change, &unit);
        let text = tma("outcome", &[("trend", &trend), ("delta", &delta)]);
        view! { <div class=tone>{text}</div> }
    });
    let class = change.map_or_else(String::new, |_| format!("font-medium {tone}"));
    view! {
        <div class="text-xs">
            <span class=class data-passport-metric-delta=change.map(|_| "")>{headline}</span>
            {outcome}
            {why.filter(|why| !why.is_empty()).map(|why| view! { <div class="text-ink-muted">{why}</div> })}
        </div>
    }
}

fn detail(
    label: &str,
    fact: Option<&PassportFact>,
    kind: PassportMetricKind,
) -> impl IntoView + use<> {
    fact.map(|fact| {
        let provider = tm(&format!("provider.{}", fact.provider.as_str()));
        let received = if fact.received_at.is_empty() {
            String::new()
        } else {
            moscow_time(&fact.received_at)
        };
        let parts = [
            range_text(Some(&fact.period)),
            if fact.provider == PassportProvider::Business {
                provider
            } else {
                tma("api", &[("provider", &provider)])
            },
            received,
            value_text(fact, kind),
        ];
        let text = parts
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        view! { <p>{tma(label, &[("text", &text)])}</p> }
    })
}

#[component]
pub(super) fn Rows(scope: Memo<PassportScope>) -> impl IntoView {
    let page = Memo::new(move |_| scope.with(|scope| scope.landing.is_some()));
    let preliminary = Memo::new(move |_| {
        scope.with(|scope| {
            matches!(
                scope.status,
                PassportPeriodStatus::Preliminary | PassportPeriodStatus::AwaitingStatistics
            )
        })
    });
    let header = move |side: fn(&PassportScope) -> Option<&PassportRange>| {
        move || {
            scope.with(|scope| match side(scope) {
                Some(range) if scope.covered != 0 => tma(
                    "headerDays",
                    &[
                        ("range", &range_text(Some(range))),
                        ("n", &scope.covered.to_string()),
                    ],
                ),
                range => range_text(range),
            })
        }
    };
    let expected = Memo::new(move |_| {
        scope.with(|scope| {
            let timing = &scope.timing;
            (
                scope
                    .display_before
                    .clone()
                    .or_else(|| timing.before.clone()),
                scope.display_after.clone().or_else(|| timing.after.clone()),
            )
        })
    });
    view! {
        <div class="flex flex-col text-sm">
            <div class="grid grid-cols-[2fr_1fr_1fr_1fr] gap-3 border-b border-line pb-2 text-xs">
                <span></span>
                <div data-passport-metric-target="baseline">
                    <strong>{tm("baseline")}</strong>
                    <small class="block text-ink-muted">{header(|scope| scope.display_before.as_ref())}</small>
                </div>
                <div data-passport-metric-target="current">
                    <strong>{tm("current")}</strong>
                    <small class="block text-ink-muted">{header(|scope| scope.display_after.as_ref())}</small>
                </div>
                <div>
                    <strong>{tm("dynamics")}</strong>
                    <small class="block text-ink-muted">
                        {tm("dynamicsNote")}
                        {move || preliminary.get().then(|| tm("preliminary"))}
                    </small>
                </div>
            </div>
            <For each=move || scope.with(|scope| scope.rows.clone()) key=|row| row.metric let:row>
                {
                    let metric = row.metric;
                    let row = row_memo(row, move || scope.with(|scope| {
                        scope.rows.iter().find(|row| row.metric == metric).cloned()
                    }));
                    view! { <MetricRow metric row page expected /> }
                }
            </For>
        </div>
    }
}

type Sides = (Option<PassportRange>, Option<PassportRange>);

#[component]
fn MetricRow(
    metric: PassportMetric,
    row: Memo<PassportMetricRow>,
    page: Memo<bool>,
    expected: Memo<Sides>,
) -> impl IntoView {
    let name = move || {
        let own =
            page.get() && matches!(metric, PassportMetric::Traffic | PassportMetric::Visitors);
        let group = if own { "pageMetric" } else { "metric" };
        tm(&format!("{group}.{}", metric.as_str()))
    };
    let known = Memo::new(move |_| row.with(|row| row.left.is_some() || row.right.is_some()));
    let source = move || {
        let provider = row.with(|row| {
            let fact = row.right.as_ref().or(row.left.as_ref());
            fact.map_or(row.provider, |fact| fact.provider)
        });
        let source = tm(&format!("provider.{}", provider.as_str()));
        if known.get() {
            source
        } else {
            tma("expected", &[("source", &source)])
        }
    };
    view! {
        <section data-passport-metric=metric.as_str() class="grid grid-cols-[2fr_1fr_1fr_1fr] gap-3 border-b border-line py-2">
            <div>
                <strong class="font-medium">{name}</strong>
                <span class="block text-xs text-ink-muted">{source}</span>
                {move || known.get().then(|| view! {
                    <Disclosure preference="passport-metric-rows:Rows" class_name="mt-1 text-xs text-ink-muted">
                        <summary class="cursor-pointer">{tm("sourceDetails")}</summary>
                        {move || row.with(|row| detail("baselineSlice", row.left.as_ref(), row.kind))}
                        {move || row.with(|row| detail("currentSlice", row.right.as_ref(), row.kind))}
                    </Disclosure>
                })}
            </div>
            {move || row.with(|row| expected.with(|(before, _)| {
                value_cell(row, row.left.as_ref(), row.left_missing, before.as_ref())
            }))}
            {move || row.with(|row| expected.with(|(_, after)| {
                value_cell(row, row.right.as_ref(), row.right_missing, after.as_ref())
            }))}
            {move || row.with(dynamics)}
        </section>
    }
}
