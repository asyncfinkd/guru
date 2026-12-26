//! «Прогноз и факт»: the locked campaign forecasts. Port of `ForecastHistory`
//! in `forecast-sources.tsx` and of `CampaignSnapshot`.

use guru_contracts::{CampaignForecastSnapshot, GateSlug, ReportFactPeriod};
use guru_ui::{Alert, Card, Skeleton};
use leptos::prelude::*;
use leptos_router::components::A;

use super::page::ForecastScope;
use super::targets::Target;
use crate::features::evaluation::format::{fmt, fmt_date, fmt_date_time};
use crate::features::evaluation::links::report_fact_hash;
use crate::features::starting_point::company::error_message;
use crate::i18n::{Options, t, translate};
use crate::queries::{CampaignForecastKey, use_api_queries};

pub(super) fn lock(key: &str, args: &[(&str, &str)]) -> String {
    translate(
        &format!("forecasting.campaignLock.{key}"),
        Options {
            args,
            ..Default::default()
        },
    )
}

fn period(value: &ReportFactPeriod) -> String {
    format!(
        "{} — {}",
        fmt_date(Some(value.start)),
        fmt_date(Some(value.end))
    )
}

/// A locked forecast never changes.
#[component]
pub fn CampaignSnapshot(snapshot: CampaignForecastSnapshot, scope: ForecastScope) -> impl IntoView {
    let place = snapshot.scope;
    let tool = t(&format!("evaluation.tools.{}.label", place.tool.as_str()));
    let goal = snapshot.goal.and_then(|goal| {
        let metric = t(&format!(
            "forecasting.goal.metric.{}",
            goal.metric?.as_str()
        ));
        let args = [
            ("metric", metric.as_str()),
            ("value", &fmt(goal.target.as_deref())),
            ("version", &goal.version.to_string()),
        ];
        Some(view! { <p>{lock("goal", &args)}</p> })
    });
    let values = snapshot.values.into_iter().map(|row| {
        view! {
            <div class="contents">
                <dt>{lock(&format!("metric.{}", row.metric.as_str()), &[])}</dt>
                <dd>{fmt(Some(&row.value))}{" "}{row.unit}</dd>
            </div>
        }
    });
    let source = Target::at(
        GateSlug::Evaluation,
        report_fact_hash(place.tool, scope.product),
    );
    view! {
        <div class="flex flex-col gap-2 text-sm">
            <p class="font-medium">{place.page_name}{" "}{"·"}{" "}{tool}{" ·"}{" "}{snapshot.campaign_name}</p>
            <p class="break-all text-xs text-ink-muted">{place.page_url}</p>
            <p>
                {period(&snapshot.period)}{" ·"}{" "}
                {lock("approvedAt", &[("date", &fmt_date_time(&snapshot.plan_approved_at))])}
            </p>
            {goal}
            <dl class="grid grid-cols-2 gap-1 tabular-nums">{values.collect_view()}</dl>
            <A href=source.href(scope.project)
                attr:class="self-start text-brand underline underline-offset-2">
                {lock("basis", &[("period", &period(&snapshot.baseline_period)), ("vat", &snapshot.basis.vat)])}
            </A>
        </div>
    }
}

#[component]
pub fn ForecastHistory(scope: ForecastScope) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries.campaign_forecasts.observe(move || {
        cache
            .company_product_key(Some(scope.project), scope.product)
            .map(|scope| CampaignForecastKey {
                scope,
                params: None,
            })
    });
    let failure = Memo::new(move |_| query.failure());
    let pending = Memo::new(move |_| query.is_pending());
    let locks = Memo::new(move |_| query.data().map(|data| data.locks));
    let empty = Memo::new(move |_| locks.with(|locks| locks.as_ref().is_some_and(Vec::is_empty)));
    view! {
        <Card id="history-panel" class_name="flex flex-col gap-3 p-6">
            <h2 class="text-lg font-semibold">{t("forecasting.history.title")}</h2>
            {move || pending.get().then(|| view! { <Skeleton class_name="h-12" /> })}
            {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            {move || empty.get().then(|| view! {
                <p class="text-sm text-ink-muted">{t("forecasting.history.empty")}</p>
            })}
            <For each=move || locks.get().unwrap_or_default() key=|row| row.id let:row>
                <article id=format!("campaign-forecast-{}", row.id)
                    class="flex flex-col gap-2 rounded-lg border border-line p-3">
                    <p class="text-xs text-ink-muted">
                        {lock("savedAt", &[("date", &fmt_date_time(&row.locked_at))])}
                    </p>
                    <CampaignSnapshot snapshot=row.snapshot scope />
                </article>
            </For>
        </Card>
    }
    .into_any()
}
