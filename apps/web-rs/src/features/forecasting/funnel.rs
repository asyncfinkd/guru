//! «Маркетинговая воронка 5A» of the company or a product
//! (docs/domain/02-gates-3-5.md «Маркетинговая воронка 5A · Компания», «Прогноз
//! · Продукт/Услуга»): per stage the «Текущий прогноз» checklist, the
//! «Показатели» rail and the recommendations. Port of `company-funnel.tsx`.

use guru_contracts::{
    AdjustedChange, CurrentForecast, FunnelEntry, FunnelMeasurement, FunnelMetric, FunnelStage,
    FunnelStageKey, GateSlug,
};
use guru_ui::{Alert, Card, Disclosure, Skeleton, StatusKind, StatusPill};
use leptos::prelude::*;

use super::adjusted::{format_change, format_value};
use super::business::ForecastBusiness;
use super::links::TargetLink;
use super::page::ForecastScope;
use super::stage_aladdin::StageAladdin;
use super::targets::{Target, metric_target, source_target};
use crate::features::analytics::customer_lifecycle::LifecycleSummary;
use crate::features::analytics::unit_economics_view::number;
use crate::features::evaluation::format::{fmt_date, fmt_date_time};
use crate::features::evaluation::links::{business_fact_hash, report_fact_hash};
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::ecommerce_report::EcommerceEvidence;
use crate::features::traffic::service::latest;
use crate::i18n::t;
use crate::queries::use_api_queries;

fn tf(key: &str) -> String {
    t(&format!("forecasting.funnel.{key}"))
}

#[component]
pub fn CompanyFunnel(scope: ForecastScope) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let key = move || cache.company_product_key(Some(scope.project), scope.product);
    let query = queries.forecast_funnel.observe(key);
    let forecast = queries.forecast.observe(key);
    let current = Memo::new(move |_| forecast.data()?.plan_context.current);
    // The measured days of the plan, else those of the initial facts.
    let period = Memo::new(move |_| {
        let data = forecast.data()?;
        let measured = data.plan_context.current.and_then(|current| {
            let end = current.estimate.complete_through?;
            Some((current.schedule.period.start, end))
        });
        measured.or_else(|| {
            let period = data.inputs.baseline?.period;
            Some((period.start, period.end))
        })
    });
    let failure = Memo::new(move |_| query.failure().map(|error| error_message(&error)));
    let shown = Memo::new(move |_| query.data());
    let ready = Memo::new(move |_| shown.with(Option::is_some));
    let stages = move || match failure.get() {
        Some(message) => view! { <Alert>{message}</Alert> }.into_any(),
        None if !ready.get() => view! { <Skeleton class_name="h-64" /> }.into_any(),
        None => {
            let data = latest(move || shown.get());
            let keys = move || {
                data.with(|data| {
                    let stages = data.stages.iter().enumerate();
                    stages
                        .map(|(i, stage)| (i, stage.stage))
                        .collect::<Vec<_>>()
                })
            };
            view! {
                <For each=keys key=|key| *key let:key>
                    <StageCard scope index=key.0 key=key.1 current stage=latest(move || {
                        data.with(|data| data.stages.iter().find(|row| row.stage == key.1).cloned())
                    }) />
                </For>
            }
            .into_any()
        }
    };
    view! {
        <section aria-labelledby="forecast-funnel-title" class="mt-6 flex flex-col gap-3">
            <h2 id="forecast-funnel-title" class="text-lg font-semibold">{tf("title")}</h2>
            <p class="text-sm text-ink-muted">{tf("note")}</p>
            {scope.product.map(|product| view! {
                <EcommerceEvidence project=scope.project product period />
            })}
            {stages}
        </section>
    }
    .into_any()
}

#[component]
fn StageCard(
    scope: ForecastScope,
    index: usize,
    key: FunnelStageKey,
    stage: Memo<FunnelStage>,
    current: Memo<Option<CurrentForecast>>,
) -> impl IntoView {
    let own = scope.product.is_some();
    let name = key.as_str();
    let title_id = format!("stage-{name}-title");
    let group = if own { "productStage" } else { "stage" };
    let complete = Memo::new(move |_| stage.with(|stage| stage.complete));
    let status = Signal::derive(move || {
        if complete.get() {
            StatusKind::Ready
        } else {
            StatusKind::InProgress
        }
    });
    let entries = Memo::new(move |_| stage.with(|stage| stage.entries.clone()));
    let metrics = Memo::new(move |_| stage.with(|stage| stage.metrics.clone()));
    let facts = Memo::new(move |_| {
        metrics.with(|metrics| {
            current.with(|current| {
                let rows = metrics.iter().map(|metric| {
                    let fact = current.as_ref().and_then(|current| {
                        let facts = current.funnel_measurements.iter();
                        let fact = facts.clone().find(|row| row.metric == *metric)?;
                        Some((fact.clone(), fact_source(scope, key, current)))
                    });
                    (*metric, fact)
                });
                rows.collect::<Vec<_>>()
            })
        })
    });
    let business = (key == FunnelStageKey::Act).then(|| {
        view! {
            <Disclosure preference="forecast-act-business">
                <summary class="cursor-pointer font-medium text-accent">
                    {t("evaluation.business.eventHistory")}
                </summary>
                <ForecastBusiness project=scope.project product=scope.product />
            </Disclosure>
        }
    });
    let lifecycle = matches!(
        key,
        FunnelStageKey::Ask | FunnelStageKey::Act | FunnelStageKey::Advocate
    );
    let lifecycle = lifecycle.then(|| {
        view! { <LifecycleSummary project=scope.project product=scope.product stage=name /> }
    });
    view! {
        <Card id=format!("stage-{name}") class_name="flex flex-col gap-4 p-6">
            <div class="flex flex-wrap items-center gap-3">
                <span class="rounded-md bg-canvas px-2 py-0.5 text-sm font-semibold">
                    {ta("forecasting.funnel.num", &[("n", &(index + 1).to_string())])}
                </span>
                <h3 id=title_id.clone() class="text-base font-semibold">{tf(&format!("{group}.{name}"))}</h3>
                <StatusPill status label=move || tf(if complete.get() { "complete" } else { "open" }) />
            </div>
            <div class="flex flex-col gap-2">
                <h4 class="text-sm font-semibold">{tf("current")}</h4>
                <div class="grid gap-6 md:grid-cols-[minmax(0,1fr)_minmax(0,18rem)]">
                    <ul aria-labelledby=title_id class="flex flex-col gap-3">
                        {move || entries.with(|entries| {
                            if entries.is_empty() {
                                return view! { <li class="text-sm text-ink-muted">{tf("none")}</li> }.into_any();
                            }
                            entries.iter().map(|entry| entry_line(scope, entry)).collect_view().into_any()
                        })}
                    </ul>
                    <div class="flex flex-col gap-2 rounded-lg border border-line p-3">
                        <span class="text-xs font-medium text-ink-muted">{tf("metrics")}</span>
                        <dl class="flex flex-col gap-1 text-sm">
                            {move || facts.with(|rows| {
                                rows.iter()
                                    .map(|(metric, fact)| metric_row(scope, *metric, fact.as_ref()))
                                    .collect_view()
                            })}
                        </dl>
                        <p class="text-xs text-ink-muted">
                            {tf(&format!("need.{name}"))}{" "}
                            <TargetLink project=scope.project target=Signal::stored(metric_target(key, own))
                                label=Signal::stored(tf("openSource")) />
                        </p>
                    </div>
                </div>
            </div>
            {business}
            {lifecycle}
            <StageAladdin scope stage=key metrics />
        </Card>
    }
}

/// Exposure comes from the tool's report, the rest from the confirmed records.
fn fact_source(scope: ForecastScope, stage: FunnelStageKey, current: &CurrentForecast) -> Target {
    let hash = match stage {
        FunnelStageKey::Aware | FunnelStageKey::Appeal => {
            report_fact_hash(current.tool, scope.product)
        }
        _ => business_fact_hash(
            current.tool,
            scope.product,
            current.campaign.id,
            &current.page_key,
            current.report_ids.first().copied(),
        ),
    };
    Target::at(GateSlug::Evaluation, hash)
}

fn metric_row(
    scope: ForecastScope,
    metric: FunnelMetric,
    fact: Option<&(FunnelMeasurement, Target)>,
) -> impl IntoView + use<> {
    let value = |fact: &FunnelMeasurement, value: &str| {
        format_value(Some(number(value)), fact.unit, &tf("missing"))
    };
    let shown = fact.map_or_else(|| tf("missing"), |(fact, _)| value(fact, &fact.value));
    let evidence = fact.map(|(fact, source)| {
        let previous = fact.previous.as_deref().zip(fact.previous_period.as_ref());
        let previous = previous.map(|(previous, period)| {
            let change = AdjustedChange::Delta {
                value: number(&fact.value) - number(previous),
            };
            let (start, end) = (fmt_date(Some(period.start)), fmt_date(Some(period.end)));
            let text = ta(
                "forecasting.funnel.previousFact",
                &[
                    ("date", &format!("{start} — {end}")),
                    ("value", &value(fact, previous)),
                    ("change", &format_change(&change, fact.unit)),
                ],
            );
            view! { <p>{text}</p> }
        });
        let indirect = fact.indirect.then(|| format!(" · {}", tf("indirect")));
        view! {
            <dd class="col-span-2 text-xs text-ink-muted">
                {fmt_date(Some(fact.period.start))}{" —"}{" "}{fmt_date(Some(fact.period.end))}{" ·"}{" "}
                {fmt_date_time(&fact.checked_at)}{indirect}
                {previous}
                <TargetLink project=scope.project target=Signal::stored(source.clone())
                    label=Signal::stored(t("forecasting.planContext.sourceFacts")) />
            </dd>
        }
    });
    view! {
        <div class="grid grid-cols-[minmax(0,1fr)_auto] gap-1 border-b border-line pb-1">
            <dt>{tf(&format!("metric.{}", metric.as_str()))}</dt>
            <dd class="text-ink-muted">{shown}</dd>
            {evidence}
        </div>
    }
}

/// The fact, else the gap of an open item, else where the item comes from.
fn entry_line(scope: ForecastScope, entry: &FunnelEntry) -> impl IntoView + use<> {
    let source = format!("source.{}", entry.source.as_str());
    let detail = match &entry.fact {
        Some(fact) => {
            let certainty = tf(&format!("certainty.{}", fact.certainty.as_str()));
            format!("{certainty} · {}", fact.items.join(" · "))
        }
        None if entry.ready => tf(&format!("{source}.origin")),
        None => tf(&format!("{source}.gap")),
    };
    let (tone, state) = if entry.ready {
        ("text-status-ready", "complete")
    } else {
        ("text-status-work", "open")
    };
    view! {
        <li class="flex flex-col gap-0.5 text-sm">
            <span class="flex flex-wrap items-baseline gap-2">
                <span class="font-medium">{tf(&format!("{source}.label"))}</span>
                <span class=format!("text-xs {tone}")>{tf(state)}</span>
            </span>
            <span class="text-ink-muted">
                {detail}{" "}
                <TargetLink project=scope.project target=Signal::stored(source_target(entry.source))
                    label=Signal::stored(tf("sourceLink")) />
            </span>
        </li>
    }
}
