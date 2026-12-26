//! The market limits of the forecast. Port of `MarketForecastBoundary` in
//! `analytics/market-assessment.tsx`.

use guru_contracts::{
    CurrentForecast, GateSlug, MarketAssessment, MarketEstimate, MarketShare, MarketView,
};
use guru_ui::{Alert, Skeleton};
use leptos::prelude::*;
use leptos_router::components::A;

use super::page::ForecastScope;
use super::targets::Target;
use crate::features::evaluation::format::fmt;
use crate::features::starting_point::company::error_message;
use crate::i18n::t;
use crate::queries::use_api_queries;

fn tm(key: &str) -> String {
    t(&format!("market.{key}"))
}

#[component]
pub fn MarketForecastBoundary(scope: ForecastScope) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let key = move || cache.company_product_key(Some(scope.project), scope.product);
    let market = queries.market.observe(key);
    let forecast = queries.forecast.observe(key);
    let failure = Memo::new(move |_| market.failure().map(|error| error_message(&error)));
    let view = Memo::new(move |_| market.data());
    // While the forecast is read again it may still be the one of other limits.
    let current = Memo::new(move |_| {
        if forecast.is_loading() || forecast.is_refreshing() {
            return None;
        }
        forecast.data()?.plan_context.current
    });
    let object = scope
        .product
        .map_or_else(|| "company".to_owned(), |id| id.to_string());
    let source = Target::at(GateSlug::Analytics, format!("market-assessment-{object}"));
    let body = move || {
        if let Some(message) = failure.get() {
            return view! { <Alert>{message}</Alert> }.into_any();
        }
        match view.get() {
            None => view! { <Skeleton class_name="mt-2 h-12" /> }.into_any(),
            Some(MarketView { assessment }) => {
                let outcome = {
                    let assessment = assessment.clone();
                    move || current.with(|current| outcome(current.as_ref(), assessment.as_ref()))
                };
                view! {
                    <div class="mt-2 flex flex-col gap-2">
                        {limits(assessment.as_ref())}
                        {outcome}
                    </div>
                }
                .into_any()
            }
        }
    };
    view! {
        <section class="rounded-xl border border-line bg-surface p-4 text-sm">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h3 class="font-medium">{tm("title")}</h3>
                <A href=source.href(scope.project) attr:class="text-brand underline">{tm("openSource")}</A>
            </div>
            {body}
        </section>
    }
    .into_any()
}

fn limits(assessment: Option<&MarketAssessment>) -> impl IntoView + use<> {
    let about = assessment.map(|a| {
        view! {
            <p class="text-ink-muted">
                {a.category.clone()}{" · "}{a.segment.clone()}{" · "}{a.geography.clone()}{" · "}
                {a.start.to_string()}{" – "}{a.end.to_string()}{" ·"}{" "}{tm(a.unit.as_str())}
            </p>
        }
    });
    let measure = |name: &'static str, estimate: Option<&MarketEstimate>| {
        let value = match estimate {
            None => tm("unknown").into_any(),
            Some(e) => {
                let amount = if e.low == e.high {
                    e.low.clone()
                } else {
                    format!("{} – {}", e.low, e.high)
                };
                view! {
                    <div>{amount}{" "}{"· "}{tm(e.evidence.as_str())}</div>
                    <p class="mt-1 break-words text-xs text-ink-muted">
                        {e.source.clone()}{" · "}{e.source_date.to_string()}
                    </p>
                }
                .into_any()
            }
        };
        view! { <div><dt class="text-ink-muted">{tm(name)}</dt><dd>{value}</dd></div> }
    };
    view! {
        {about}
        <dl class="grid gap-2 sm:grid-cols-3">
            {measure("tam", assessment.and_then(|a| a.tam.as_ref()))}
            {measure("sam", assessment.and_then(|a| a.sam.as_ref()))}
            {measure("capacity", assessment.and_then(|a| a.capacity.as_ref()))}
        </dl>
    }
}

fn outcome(current: Option<&CurrentForecast>, assessment: Option<&MarketAssessment>) -> AnyView {
    let Some(current) = current else {
        return view! { <p>{tm("awaitForecast")}</p> }.into_any();
    };
    let financial = current.financial.as_ref();
    let unit = assessment.map(|assessment| assessment.unit);
    let market = current
        .market
        .as_ref()
        .filter(|_| unit.is_some() && current.market_unit == unit);
    let share = |value: Option<&MarketShare>| {
        value.map_or_else(
            || tm("unknown"),
            |v| format!("{}–{}%", fmt(Some(&v.low)), fmt(Some(&v.high))),
        )
    };
    let amount = |label: &str, value: Option<&str>, unit: &str| {
        let value = value.map_or_else(|| tm("unknown"), |v| fmt(Some(v)) + unit);
        view! { <div><dt class="text-xs text-ink-muted">{tm(label)}</dt><dd>{value}</dd></div> }
    };
    let orders = financial.and_then(|f| f.projected_orders.as_deref());
    let revenue = financial.and_then(|f| f.projected_revenue.as_deref());
    let profit = financial.and_then(|f| f.projected_profit.as_deref());
    let expected = market.and_then(|market| market.expected.as_deref());
    view! {
        <section class="space-y-2 border-t border-line pt-3">
            <h4 class="font-medium">{tm("currentOutcome")}</h4>
            <dl class="grid gap-2 sm:grid-cols-3">
                {amount("orders", orders, "")}
                {amount("revenue", revenue, " ₽")}
                {amount("profit", profit, " ₽")}
                <div>
                    <dt class="text-xs text-ink-muted">
                        {"SOM ·"}{" "}{tm(unit.map_or("unknown", |unit| unit.as_str()))}
                    </dt>
                    <dd>{expected.map_or_else(|| tm("unknown"), |v| fmt(Some(v)))}</dd>
                </div>
                <div>
                    <dt class="text-xs text-ink-muted">"SOM / SAM"</dt>
                    <dd>{share(market.and_then(|m| m.sam_share.as_ref()))}</dd>
                </div>
                <div>
                    <dt class="text-xs text-ink-muted">"SOM / TAM"</dt>
                    <dd>{share(market.and_then(|m| m.tam_share.as_ref()))}</dd>
                </div>
            </dl>
            <p class="text-xs text-ink-muted">{tm("outcomeMethod")}</p>
            {market.is_none().then(|| view! { <p class="text-xs text-ink-muted">{tm("incompatible")}</p> })}
        </section>
    }
    .into_any()
}
