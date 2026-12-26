//! The confirmed cohort's totals. All monetary facts come from the API.

use guru_contracts::{
    BusinessCosts, BusinessEconomics, BusinessPeriod, BusinessRecordKind, Product, Qualification,
    Uuid,
};
use leptos::prelude::*;

use super::format::fmt;
use crate::features::starting_point::company::ta;
use crate::i18n::{Options, t, translate};

pub(super) fn business_text(key: &str) -> String {
    t(&format!("evaluation.business.{key}"))
}

pub(super) fn business_number(value: Option<impl ToString>) -> String {
    fmt(value.map(|value| value.to_string()).as_deref())
}

pub(super) fn money(value: Option<&str>, currency: &str) -> String {
    value.map_or_else(
        || "—".to_owned(),
        |value| format!("{} {currency}", fmt(Some(value))),
    )
}

pub(super) fn product_name(products: &[Product], id: Uuid) -> String {
    products
        .iter()
        .find(|product| product.id == id)
        .map_or_else(|| id.to_string(), |product| product.name.clone())
}

#[component]
fn Fact(label: String, value: String) -> impl IntoView {
    view! { <div class="min-w-0 break-words"><dt class="text-xs text-ink-muted">{label}</dt><dd>{value}</dd></div> }
}

#[component]
pub(super) fn SoldProducts(
    period: BusinessPeriod,
    product: Option<Uuid>,
    products: Vec<Product>,
) -> impl IntoView {
    let rows = product.zip(period.scope_sales).map_or_else(
        || period.sold_products.into_iter().collect::<Vec<_>>(),
        |(id, sales)| vec![(id, sales)],
    );
    let currency = period.context.currency;
    view! {
        <section class="space-y-2 border-t border-line pt-3">
            <h4 class="font-medium">{business_text("soldProducts")}</h4>
            <p class="text-xs text-ink-muted">{business_text("soldExplanation")}</p>
            {rows.into_iter().map(|(id, sales)| {
                let missing = sales.unknown_composition_orders;
                let unallocated = sales.unallocated_paid_orders.saturating_sub(missing);
                view! {
                    <div class="rounded-lg border border-line p-3">
                        <p class="font-medium">{product_name(&products, id)}</p>
                        <dl class="grid grid-cols-2 gap-2">
                            <Fact label=business_text("paid_orders") value=business_number(sales.paid_orders) />
                            <Fact label=business_text("quantity") value=fmt(sales.quantity.as_deref()) />
                            <Fact label=business_text("received") value=money(sales.received.as_deref(), &currency) />
                            <Fact label=business_text("paid_order_cost") value=money(sales.paid_order_cost.as_deref(), &currency) />
                        </dl>
                        {(missing != 0).then(|| view! { <p class="text-xs text-ink-muted">{count("unknownComposition", missing)}</p> })}
                        {(unallocated != 0).then(|| view! { <p class="text-xs text-ink-muted">{count("unallocated", unallocated)}</p> })}
                    </div>
                }
            }).collect_view()}
        </section>
    }
}

fn count(key: &str, value: u64) -> String {
    translate(
        &format!("evaluation.business.{key}"),
        Options {
            count: Some(value as f64),
            ..Default::default()
        },
    )
}

fn included_costs(period: &BusinessPeriod) -> String {
    type CostField = fn(&BusinessCosts) -> &Option<String>;
    let fields: [(&str, CostField); 7] = [
        ("goods", |costs| &costs.goods),
        ("packaging", |costs| &costs.packaging),
        ("commission", |costs| &costs.commission),
        ("seller_shipping", |costs| &costs.seller_shipping),
        ("fixed", |costs| &costs.fixed),
        ("taxes", |costs| &costs.taxes),
        ("other", |costs| &costs.other),
    ];
    fields
        .into_iter()
        .filter(|(_, field)| {
            period.records.iter().any(|entry| {
                let lead = &entry.lead;
                (lead.qualification == Qualification::Qualified
                    || lead.record_kind == BusinessRecordKind::DirectOrder)
                    && lead
                        .orders
                        .iter()
                        .any(|order| field(&order.costs).is_some())
            })
        })
        .map(|(key, _)| business_text(&format!("costs.{key}")))
        .collect::<Vec<_>>()
        .join(", ")
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum OutcomesMode {
    #[default]
    All,
    Business,
    Finance,
}

#[component]
pub fn Outcomes(period: BusinessPeriod, #[prop(optional)] mode: OutcomesMode) -> impl IntoView {
    let metrics = &period.metrics;
    let counts = [
        ("qualified_leads", metrics.qualified_leads),
        ("orders", metrics.orders),
        ("paid_orders", metrics.paid_orders),
        ("payment_events", metrics.payment_events),
        ("refund_events", metrics.refund_events),
        (
            "unverified_leads",
            (metrics.unverified_leads != 0).then_some(metrics.unverified_leads),
        ),
        (
            "excluded_leads",
            (metrics.excluded_leads != 0).then_some(metrics.excluded_leads),
        ),
    ];
    let amounts = [
        ("spend", period.spend.as_deref()),
        ("qualified_cpl", metrics.qualified_cpl.as_deref()),
        ("paid_order_cost", metrics.paid_order_cost.as_deref()),
        ("payments", metrics.payments.as_deref()),
        ("refunds", metrics.refunds.as_deref()),
        ("received", metrics.received.as_deref()),
        ("verified_costs", metrics.verified_costs.as_deref()),
        ("period_costs", period.period_costs.as_deref()),
        ("net_profit", period.net_profit.as_deref()),
    ];
    let costs = included_costs(&period);
    let currency = period.context.currency.clone();
    view! {
        {(mode != OutcomesMode::Finance).then(|| view! { <h4 class="font-medium">{business_text("acquisitionTotals")}</h4> })}
        <dl class="grid grid-cols-2 gap-3 sm:grid-cols-3">
            {(mode != OutcomesMode::Finance).then(|| counts.into_iter().map(|(key, value)| {
                view! { <Fact label=business_text(key) value=business_number(value) /> }
            }).collect_view())}
            {(mode != OutcomesMode::Business).then(|| amounts.into_iter().map(|(key, value)| {
                view! { <Fact label=business_text(key) value=money(value, &currency) /> }
            }).collect_view())}
        </dl>
        {period.economics.filter(|_| mode != OutcomesMode::Finance).map(|economics| view! { <EconomicDiagnostic economics currency /> })}
        {(mode != OutcomesMode::Business && !costs.is_empty()).then(|| view! {
            <p class="text-xs text-ink-muted">{ta("evaluation.business.includedCosts", &[("categories", &costs)])}</p>
        })}
        {(mode != OutcomesMode::Business && period.net_profit.is_none()).then(|| view! {
            <p class="text-xs text-ink-muted">{business_text("profitPending")}</p>
        })}
    }
}

const ORDER: &str = "analytics.unitEconomics.order";

fn order_text(key: &str) -> String {
    t(&format!("{ORDER}.{key}"))
}

#[component]
pub fn EconomicDiagnostic(economics: BusinessEconomics, currency: String) -> impl IntoView {
    let source = economics.source.as_ref();
    let allowed_cpa = source
        .and_then(|source| source.limits.allowed_cpa)
        .map(|value| value.to_string());
    let values = [
        ("allowed_cpa", allowed_cpa.as_deref()),
        ("allowed_cpl", economics.allowed_cpl.as_deref()),
        ("allowed_cpc", economics.allowed_cpc.as_deref()),
        ("cpa_difference", economics.cpa_difference.as_deref()),
        ("cpl_difference", economics.cpl_difference.as_deref()),
        (
            "remaining_approved_budget",
            economics.remaining_approved_budget.as_deref(),
        ),
    ];
    let conversion = economics.conversion;
    let cohort = ta(
        &format!("{ORDER}.cohort"),
        &[
            ("qualified", &conversion.qualified.to_string()),
            ("paid", &conversion.paid.to_string()),
            ("pending", &conversion.pending.to_string()),
            ("multiple_orders", &conversion.multiple_orders.to_string()),
            ("unverified", &conversion.unverified.to_string()),
        ],
    );
    view! {
        <section class="space-y-2 border-t border-line pt-3">
            <h4 class="font-semibold">{order_text("title")}</h4>
            {source.map(|source| view! { <p class="text-xs text-ink-muted">{ta(&format!("{ORDER}.version"), &[("version", &source.model_version.to_string())])}</p> })}
            {economics.approved_source.map(|source| {
                let allowed = source.limits.allowed_cpa.map(|value| value.to_string());
                view! { <p class="text-xs text-ink-muted">{ta(&format!("{ORDER}.approved_version"), &[
                    ("version", &source.model_version.to_string()), ("value", &money(allowed.as_deref(), "₽")),
                ])}</p> }
            })}
            <dl class="grid grid-cols-2 gap-3 sm:grid-cols-3">
                {values.into_iter().map(|(key, value)| view! { <Fact label=order_text(key) value=money(value, &currency) /> }).collect_view()}
            </dl>
            <p class="text-xs text-ink-muted">{cohort}</p>
            {conversion.ratio.is_none().then(|| view! { <p class="text-xs text-status-work">{order_text("cohort_unknown")}</p> })}
            {economics.budget_risk.then(|| view! { <p class="text-xs text-status-work">{order_text("budget_risk")}</p> })}
            {economics.learning.map(|learning| view! {
                <div class="text-xs text-ink-muted">
                    <p>{ta(&format!("{ORDER}.learning"), &[
                        ("strategy", &learning.strategy), ("goal", learning.goal_id.as_deref().unwrap_or("—")),
                        ("count", &fmt(learning.conversions.as_deref())), ("date", &learning.checked_at.date_naive().to_string()),
                    ])}</p>
                    <p>{ta(&format!("{ORDER}.learning_budget"), &[
                        ("cost", &fmt(learning.ten_conversion_cost.as_deref())), ("budget", &fmt(learning.weekly_budget.as_deref())),
                    ])}</p>
                    {learning.goal_tracking_check.then(|| view! { <p class="text-xs text-status-work">{order_text("learning_check")}</p> })}
                </div>
            })}
            <p class="text-xs text-status-work">{order_text(if economics.over_limit { "over_limit" } else { "check_source" })}</p>
        </section>
    }
}
