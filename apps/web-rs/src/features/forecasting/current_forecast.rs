//! The forecast of the approved plan with its evidence. Port of
//! `CurrentForecastDetails` in `company-aladdin.tsx`.

use guru_contracts::{
    AdjustedUnit, CurrentForecast, EvaluationTool, GateSlug, HistoricalForecastError, MarketShare,
    ProductGoalMetric, Uuid,
};

use leptos::prelude::*;
use leptos_router::components::A;

use super::adjusted::format_value;
use super::links::TargetLink;
use super::page::ForecastScope;
use super::targets::{Target, goal_target};
use crate::features::evaluation::format::{fmt, fmt_date, fmt_date_time};
use crate::features::evaluation::links::business_fact_hash;
use crate::features::starting_point::company::ta;
use crate::i18n::t;

fn tc(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("forecasting.aladdin.current.{key}"), args)
}

/// The confirmed records behind one report of the campaign.
fn records(current: &CurrentForecast, product: Option<Uuid>, report: Option<Uuid>) -> Target {
    let hash = business_fact_hash(
        current.tool,
        product,
        current.campaign.id,
        &current.page_key,
        report,
    );
    Target::at(GateSlug::Evaluation, hash)
}

fn market_source(product: Option<Uuid>) -> Target {
    let object = product.map_or_else(|| "company".to_owned(), |id| id.to_string());
    Target::at(GateSlug::Analytics, format!("market-assessment-{object}"))
}

#[component]
pub fn CurrentForecastDetails(
    scope: ForecastScope,
    current: Memo<CurrentForecast>,
) -> impl IntoView {
    let (project, product) = (scope.project, scope.product);
    let read = move |get: fn(&CurrentForecast) -> String| move || current.with(get);
    let facts =
        move || current.with(|c| records(c, product, c.report_ids.first().copied()).href(project));
    let plan = move || {
        let object = if product.is_some() {
            "product"
        } else {
            "company"
        };
        let placement = match current.with(|c| c.tool) {
            EvaluationTool::YandexRsya => "rsya",
            _ => "search",
        };
        let hash = format!("g4-{object}-direct-{placement}");
        Target::at(GateSlug::Implementation, hash).href(project)
    };
    let market = Memo::new(move |_| current.with(|c| (c.market_conflict, c.market.clone())));
    // Text nodes are split as in React: the browser shapes each on its own.
    view! {
        <section class="flex flex-col gap-2 text-sm">
            <p>
                {read(|c| t(&format!("evaluation.tools.{}.label", c.tool.as_str())))}{" · "}
                {read(|c| c.campaign.name.clone())}{" "}{"· № "}{read(|c| c.campaign.external_id.clone())}
            </p>
            <p>{read(target_text)}</p>
            <p>{read(actual_text)}</p>
            <p>{read(|c| tc("gap", &[
                ("gap", &with_points(c, c.estimate.gap.as_deref())),
                ("missed", &c.missed_intervals.to_string()),
            ]))}</p>
            {product.is_none().then(|| view! {
                <p class="text-xs text-ink-muted">{tc("companyCoverage", &[])}</p>
            })}
            {move || market.with(|(conflict, market)| {
                let source = market_source(product).href(project);
                view! {
                    {conflict.then(|| view! {
                        <p class="text-status-work">
                            {tc("marketConflict", &[])}{" "}
                            <A href=source.clone() attr:class="underline">{t("market.openSource")}</A>
                        </p>
                    })}
                    {market.as_ref().map(|market| {
                        let shares = tc("marketShare", &[
                            ("sam", &share(market.sam_share.as_ref())),
                            ("tam", &share(market.tam_share.as_ref())),
                        ]);
                        let cap = market.restriction.map(|restriction| {
                            tc(&format!("marketCap.{}", restriction.as_str()), &[])
                        });
                        view! {
                            <div class="flex flex-col gap-1 text-xs">
                                {cap.map(|cap| view! { <p>{cap}</p> })}
                                <p>{shares}</p>
                                <A href=source.clone() attr:class="underline">{t("market.openSource")}</A>
                            </div>
                        }
                    })}
                }
            })}
            <A href=facts attr:class="text-xs underline">{t("forecasting.planContext.sourceFacts")}</A>
            <TargetLink project target=Signal::stored(goal_target(product.is_some()))
                label=Signal::stored(t("forecasting.goal.open")) />
            <A href=plan attr:class="text-xs underline">{t("forecasting.planContext.sourcePlan")}</A>
            <Evidence scope current />
        </section>
    }
}

/// ROI differs by percentage points.
fn with_points(current: &CurrentForecast, value: Option<&str>) -> String {
    let points = value.is_some() && current.schedule.metric == ProductGoalMetric::Roi;
    fmt(value) + if points { " п. п." } else { "" }
}

fn target_text(c: &CurrentForecast) -> String {
    tc(
        "target",
        &[
            ("target", &fmt(Some(&c.estimate.target))),
            ("version", &c.schedule.version.to_string()),
            ("end", &fmt_date(Some(c.schedule.period.end))),
        ],
    )
}

fn actual_text(c: &CurrentForecast) -> String {
    let estimate = &c.estimate;
    tc(
        "actual",
        &[
            ("fact", &fmt(estimate.actual.as_deref())),
            ("date", &fmt_date(estimate.complete_through)),
            ("left", &with_points(c, estimate.remaining.as_deref())),
            ("days", &estimate.days_left.to_string()),
        ],
    )
}

fn share(share: Option<&MarketShare>) -> String {
    share.map_or_else(
        || t("market.unknown"),
        |share| format!("{}–{}%", fmt(Some(&share.low)), fmt(Some(&share.high))),
    )
}

/// The disclosure keeps its state while the forecast is read again.
#[component]
fn Evidence(scope: ForecastScope, current: Memo<CurrentForecast>) -> impl IntoView {
    let (project, product) = (scope.project, scope.product);
    let read = move |get: fn(&CurrentForecast) -> String| move || current.with(get);
    let reports = Memo::new(move |_| current.with(|c| c.report_ids.clone()));
    let errors = Memo::new(move |_| current.with(|c| c.historical_errors.clone()));
    view! {
        <details class="text-xs text-ink-muted">
            <summary class="cursor-pointer">{tc("basis", &[])}</summary>
            <p>{read(|c| tc(
                if c.schedule.metric == ProductGoalMetric::Roi { "roiMethod" } else { "method" }, &[]))}</p>
            {move || current.with(financial)}
            <p>{read(|c| tc("budget", &[
                ("limit", &fmt(c.budget_limit.as_deref())),
                ("currency", c.financial.as_ref().map_or("RUB", |f| &f.currency)),
                ("projection", &fmt(c.budget_projection.as_deref())),
            ]))}</p>
            <p>{read(range_text)}</p>
            {move || current.with(|c| c.basis.as_ref().map(|basis| {
                let parts = [&basis.currency, &basis.vat, &basis.time_zone, &basis.attribution,
                    &basis.coverage];
                let parts: Vec<&str> = parts.into_iter().map(String::as_str)
                    .filter(|part| !part.is_empty()).collect();
                view! { <p>{parts.join(" · ")}</p> }
            }))}
            <p>{tc("limits", &[])}</p>
            {move || current.with(|c| economics(project, c))}
            <p>{move || tc("history", &[("n", &errors.with(Vec::len).to_string())])}</p>
            {move || errors.with(|errors| errors.iter().map(past_error).collect_view())}
            <p>{read(|c| tc("source", &[
                ("date", &c.checked_at.as_ref().map_or_else(|| "—".into(), fmt_date_time)),
                ("reports", if c.report_ids.is_empty() { "—" } else { "" }),
                ("plan", &c.plan_version.to_string()),
            ]))}</p>
            <For each=move || reports.get() key=|report| *report let:report>
                <A href=move || current.with(|c| records(c, product, Some(report)).href(project))
                    attr:class="block break-all underline">{report.to_string()}</A>
            </For>
        </details>
    }
}

fn range_text(c: &CurrentForecast) -> String {
    let estimate = &c.estimate;
    let n = estimate.comparable_intervals.to_string();
    match (
        estimate.range_low.as_deref(),
        estimate.range_high.as_deref(),
    ) {
        (Some(low), Some(high)) => tc(
            "range",
            &[
                ("low", &fmt(Some(low))),
                ("high", &fmt(Some(high))),
                ("n", &n),
            ],
        ),
        _ => tc("noRange", &[("n", &n)]),
    }
}

fn past_error(row: &HistoricalForecastError) -> impl IntoView + use<> {
    let error = tc(
        "error",
        &[
            ("predicted", &fmt(Some(&row.predicted))),
            ("actual", &fmt(Some(&row.actual))),
            ("error", &fmt(Some(&row.error))),
        ],
    );
    view! {
        <p>
            {fmt_date(Some(row.period.start))}{" — "}{fmt_date(Some(row.period.end))}{" ·"}{" "}
            {error}{" "}{"· "}{row.forecast_id.to_string()}
        </p>
    }
}

fn financial(c: &CurrentForecast) -> Option<impl IntoView + use<>> {
    let metric = c.schedule.metric;
    let facts = c
        .financial
        .as_ref()
        .filter(|_| metric != ProductGoalMetric::Leads)?;
    let label = |value: &Option<String>, unit: &str| {
        value
            .as_deref()
            .map_or_else(|| "—".to_owned(), |value| fmt(Some(value)) + unit)
    };
    let text = tc(
        "financialFact",
        &[
            ("revenue", &label(&facts.actual_revenue, " ₽")),
            ("profit", &label(&facts.actual_profit, " ₽")),
            ("roi", &label(&facts.actual_roi, " %")),
        ],
    );
    let roi = metric == ProductGoalMetric::Roi && facts.actual_roi.is_none();
    let gaps = [
        (facts.currency != "RUB", "financialCurrency"),
        (facts.actual_revenue.is_none(), "financialRevenueMissing"),
        (facts.actual_profit.is_none(), "financialProfitMissing"),
        (roi, "financialRoiMissing"),
    ];
    let gaps = gaps
        .into_iter()
        .filter(|(shown, _)| *shown)
        .map(|(_, key)| view! { <p>{tc(key, &[])}</p> })
        .collect_view();
    Some(view! { <div class="space-y-1"><p>{text}</p>{gaps}</div> })
}

fn economics(project: Uuid, c: &CurrentForecast) -> AnyView {
    let own = c.economics.as_ref();
    let Some((economics, source)) = own.and_then(|own| Some((own, own.source.as_ref()?))) else {
        return view! { <p>{tc("economicsUnavailable", &[])}</p> }.into_any();
    };
    let limit = |value| format_value(value, AdjustedUnit::Rub, "—");
    let text = tc(
        "economics",
        &[
            ("cpa", &fmt(economics.cpa_difference.as_deref())),
            ("cpl", &fmt(economics.cpl_difference.as_deref())),
            ("allowedCpl", &fmt(economics.allowed_cpl.as_deref())),
            ("allowedCpa", &limit(source.limits.allowed_cpa)),
            ("breakEven", &limit(source.limits.break_even_cpa)),
            ("version", &source.model_version.to_string()),
        ],
    );
    let approved = economics.approved_source.as_ref().map(|approved| {
        let version = approved.model_version.to_string();
        view! { <p>{tc("approvedEconomics", &[("version", &version)])}</p> }
    });
    let source = Target::at(GateSlug::Analytics, "unit-economics-block").href(project);
    view! {
        <div>
            <p>{text}</p>
            {approved}
            <A href=source attr:class="text-xs underline">{t("forecasting.inputs.unitLink")}</A>
        </div>
    }
    .into_any()
}
