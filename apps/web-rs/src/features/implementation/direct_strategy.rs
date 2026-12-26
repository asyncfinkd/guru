//! The recommended strategy beside the approved budget and what Direct really
//! uses. Port of `direct-strategy-summary.tsx`.

use guru_contracts::{
    DirectApprovedBudgetView, DirectBudgetComparison, DirectBudgetReason, DirectLaunchCampaign,
    DirectLaunchStatus, DirectLimit, DirectLimitPeriod,
};
use leptos::prelude::*;
use serde_json::Value;

use super::direct_status::{DirectScope, dotted, reason};
use super::search_direct::moment;
use super::tool_fields::MUTED;
use super::tool_numbers::day;
use crate::features::evaluation::format::fmt;
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::{Options, t, translate};

const K: &str = "implementation.directStrategy";

fn tk(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn tka(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("{K}.{key}"), args)
}

/// `value || undefined` of a text.
fn known(text: Option<String>) -> Option<String> {
    text.filter(|text| !text.is_empty())
}

#[component]
pub fn StrategySummary(
    scope: DirectScope,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let query = scope.observe()?;
    let data = Memo::new(move |_| query.data());
    let failure = Memo::new(move |_| query.failure());
    let loading = move || data.with(Option::is_none) && failure.with(Option::is_none);
    let error = move || {
        failure.get().map(|error| {
            view! { <p class="text-status-problem">{error_message(&error)}</p> }
        })
    };
    let live = move || {
        let data = data.get()?;
        if data.status != DirectLaunchStatus::Available {
            return Some(view! { <p class=MUTED>{reason(data.status)}</p> }.into_any());
        }
        let failed = failure.with(Option::is_some);
        let rows = data.campaigns.into_iter().map(|of| campaign(of, failed));
        Some(rows.collect_view().into_any())
    };
    Some(view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line p-3 text-xs">
            {children.map(|children| view! {
                <div class="flex flex-col gap-2">
                    <h6 class="font-semibold">{tk("recommended")}</h6>
                    {children()}
                </div>
            })}
            <div class="flex flex-col gap-1">
                <h6 class="font-semibold">{tk("approved")}</h6>
                {move || approved(data.with(|data| data.as_ref()?.approved.clone()))}
            </div>
            <div class="flex flex-col gap-2">
                <h6 class="font-semibold">{tk("live")}</h6>
                {move || loading().then(|| view! { <p class=MUTED>{tk("loading")}</p> })}
                {error}
                {live}
            </div>
        </section>
    })
}

fn approved(plan: Option<DirectApprovedBudgetView>) -> AnyView {
    let Some(plan) = plan else {
        return view! { <p class=MUTED>{tk("noApproved")}</p> }.into_any();
    };
    let currency = if plan.currency.is_empty() {
        "—"
    } else {
        &plan.currency
    };
    let amount = tka(
        "approvedAmount",
        &[
            ("amount", &fmt(plan.amount.as_deref())),
            ("currency", currency),
            ("start", &day(plan.period.from)),
            ("end", &day(plan.period.to)),
        ],
    );
    let date = moment(&plan.approved_at.to_rfc3339());
    let strategy = known(plan.strategy_text).unwrap_or_else(|| match plan.strategy {
        Some(strategy) => tk(&format!("approvedStrategy.{}", strategy.as_str())),
        None => tk("noApprovedStrategy"),
    });
    view! {
        <p>{amount}</p>
        <p class=MUTED>
            {known(plan.vat_mode).unwrap_or_else(|| tk("vatUnknown"))}
            " · "
            {tka("approvedAt", &[("date", &date)])}
        </p>
        <p>{strategy}</p>
    }
    .into_any()
}

/// `failed`: Direct was asked again and did not answer.
fn campaign(of: DirectLaunchCampaign, failed: bool) -> impl IntoView {
    let checked = match of.checked_at {
        Some(at) => tka("checkedAt", &[("date", &moment(&at.to_rfc3339()))]),
        None => tk("unchecked"),
    };
    let stale = (of.stale || failed).then(|| format!(" · {}", tk("stale")));
    let settings = of.strategy.as_ref();
    let strategy = known(settings.and_then(|of| of.strategy.clone()));
    let strategy = strategy.map_or_else(
        || tk("strategyUnknown"),
        |strategy| {
            let default = Value::String(strategy.clone());
            translate(
                &format!("{K}.types.{strategy}"),
                Options {
                    default_value: Some(&default),
                    ..Default::default()
                },
            )
        },
    );
    let payment = match settings.and_then(|of| of.payment) {
        Some(payment) => tk(&format!("payment.{}", payment.as_str())),
        None => tk("paymentUnknown"),
    };
    let reach = settings.map(|of| {
        let text = tk(&format!("scope.{}", of.scope.as_str()));
        view! { <p>{text}</p> }
    });
    let limit = limit(
        settings.and_then(|of| of.limit.as_ref()),
        of.strategy_currency.as_deref(),
    );
    let compared = if failed {
        DirectBudgetComparison::Unknown {
            reason: DirectBudgetReason::Stale,
        }
    } else {
        of.budget_comparison
    };
    let compared = match compared {
        DirectBudgetComparison::Unknown { reason } => tk(&format!("reason.{}", reason.as_str())),
        DirectBudgetComparison::Differs { delta } => {
            let currency = of.strategy_currency.as_deref().unwrap_or_default();
            tka(
                "differs",
                &[("delta", &fmt(Some(&delta))), ("currency", currency)],
            )
        }
        DirectBudgetComparison::Matches => tk("matches"),
    };
    view! {
        <article class="flex flex-col gap-1 rounded border border-line p-2">
            <p class="font-medium">{tka("campaign", &[("id", &of.id)])}{dotted(&of.name)}</p>
            <p class=MUTED>{checked}{stale}</p>
            <p>{strategy}" · "{payment}</p>
            {reach}
            {limit}
            <p class=MUTED>{compared}</p>
        </article>
    }
}

fn limit(limit: Option<&DirectLimit>, currency: Option<&str>) -> AnyView {
    let Some(limit) = limit else {
        return view! { <p>{tk("limitUnknown")}</p> }.into_any();
    };
    let amount = fmt(Some(&limit.amount));
    let sum = [
        ("amount", amount.as_str()),
        ("currency", currency.unwrap_or("—")),
    ];
    let text = match &limit.period {
        DirectLimitPeriod::Week => tka("weekly", &sum),
        DirectLimitPeriod::Dates { end, start } => {
            let (start, end) = (day(*start), day(*end));
            tka(
                "period",
                &[sum[0], sum[1], ("start", &start), ("end", &end)],
            )
        }
    };
    let adaptive = limit
        .adaptive
        .then(|| view! { <p class=MUTED>{tk("adaptive")}</p> });
    view! { <p>{text}</p>{adaptive} }.into_any()
}
