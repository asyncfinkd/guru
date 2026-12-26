//! «Допустимый CPL» rows of confirmed periods. Port of
//! `evaluation/lead-economic-limits.tsx` for one product.

use guru_contracts::{BusinessPeriodView, EvaluationTool, Uuid};
use leptos::prelude::*;

use super::analytics::unit_economics_view::number;
use super::evaluation::format::fmt;
use crate::i18n::{Options, t, translate};
use crate::queries::use_api_queries;

fn order(key: &str, args: &[(&str, &str)]) -> String {
    translate(
        &format!("analytics.unitEconomics.order.{key}"),
        Options {
            args,
            ..Default::default()
        },
    )
}

fn row(project: Uuid, product: Uuid, period: BusinessPeriodView) -> Option<impl IntoView> {
    let economics = period.period.economics?;
    let context = period.period.context;
    let tool = context.target.placement.as_str();
    let conversion = &economics.conversion;
    let limit = economics.allowed_cpl.as_deref().map_or_else(
        || "—".to_owned(),
        |cpl| format!("{} {}", fmt(Some(cpl)), context.currency),
    );
    let cohort = order(
        "cohort",
        &[
            ("qualified", &conversion.qualified.to_string()),
            ("paid", &conversion.paid.to_string()),
            ("pending", &conversion.pending.to_string()),
            ("multiple_orders", &conversion.multiple_orders.to_string()),
            ("unverified", &conversion.unverified.to_string()),
        ],
    );
    let gap = economics.goal_cpl_difference.map(|gap| {
        let class = if number(&gap) > 0.0 {
            "text-status-problem"
        } else {
            "text-ink-muted"
        };
        view! { <span class=class>{" "}{"·"}{" "}{order("cpl_plan_gap", &[("gap", &fmt(Some(&gap)))])}</span> }
    });
    // Text nodes are split as in React: the browser shapes each on its own.
    Some(view! {
        <p class="text-ink-muted">
            <a class="text-brand underline-offset-2 hover:underline"
                href=format!("/projects/{project}/gates/evaluation#g4-report-fact/{tool}/{product}/finance")>
                {t(&format!("evaluation.tools.{tool}.label"))}{" · "}{context.campaign}
            </a>
            {" "}{"· "}{context.period_start.to_string()}{" — "}{context.period_end.to_string()}{" ·"}{" "}
            {limit}{" "}{"· "}{cohort}
            {gap}
        </p>
    })
}

/// A lead cost limit is meaningful only with its original placement and
/// completed cohort.
#[component]
pub fn LeadEconomicLimits(
    project: Uuid,
    product: Uuid,
    /// Only the cohorts of this placement.
    #[prop(optional)]
    placement: Option<EvaluationTool>,
    /// Only the periods of this campaign at this placement.
    #[prop(optional)]
    campaign: Option<(EvaluationTool, Uuid)>,
) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let periods = queries
        .business
        .observe(move || cache.business_key(Some(project), Some(product), false));
    let rows = Memo::new(move |_| {
        periods
            .data()
            .unwrap_or_default()
            .into_iter()
            .filter(|p| {
                let target = &p.period.context.target;
                p.period.economics.is_some()
                    && p.period.context.product_id == Some(product)
                    && placement.is_none_or(|own| own == target.placement)
                    && campaign.is_none_or(|own| own == (target.placement, target.campaign_id))
            })
            .collect::<Vec<_>>()
    });
    view! {
        <div class="space-y-2 text-xs">
            <h4 class="font-medium">{order("allowed_cpl", &[])}</h4>
            {move || {
                let rows = rows.get();
                if rows.is_empty() {
                    view! { <p class="text-ink-muted">{order("cohort_unknown", &[])}</p> }.into_any()
                } else {
                    rows.into_iter().map(|period| row(project, product, period)).collect_view().into_any()
                }
            }}
        </div>
    }
    .into_any()
}
