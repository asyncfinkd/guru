//! «План РСЯ на период»: its period and budget, what an approval lacks and the
//! approved version. Port of `rsya-plan.tsx`.

use guru_contracts::{
    EvaluationTool, RsyaPlanApprovalInput, RsyaPlanDates, RsyaPlanSnapshot, RsyaPlanView,
};
use leptos::prelude::*;

use super::order_limit::OrderLimitPlan;
use super::rsya::{Rsya, tr, tra};
use super::rsya_model::is_budget;
use super::tool_fields::{INPUT, LABEL};
use super::tool_numbers::{currency, day};
use crate::features::analytics::unit_economics_view::number;
use crate::forms::serial_save::js_trim;

const QUIET: &str = "text-ink-muted";
const FIRST: &str = "0001-01-01";

fn tp(key: &str) -> String {
    tr(&format!("plan.{key}"))
}

#[component]
pub fn RsyaPlanForm(rsya: Rsya, plan: Memo<RsyaPlanView>, start_date: String) -> impl IntoView {
    let snapshot = plan.with_untracked(|plan| plan.approved.as_ref().map(|of| of.snapshot.clone()));
    let first = match &snapshot {
        Some(of) => (
            of.period.start.to_string(),
            of.period.end.to_string(),
            of.budget.clone(),
        ),
        None => (start_date, String::new(), String::new()),
    };
    let (start, end) = (RwSignal::new(first.0), RwSignal::new(first.1));
    let budget = RwSignal::new(first.2);
    let pending = Memo::new(move |_| rsya.pending());
    let amount = Memo::new(move |_| budget.with(|budget| js_trim(budget).to_owned()));
    let bad_budget = Memo::new(move |_| amount.with(|of| !of.is_empty() && !is_budget(of)));
    let bad_period =
        Memo::new(move |_| start.with(|s| end.with(|e| !s.is_empty() && !e.is_empty() && s > e)));
    let ready = Memo::new(move |_| {
        let filled = [start.with(String::is_empty), end.with(String::is_empty)] == [false; 2]
            && !amount.with(String::is_empty);
        let missing = plan.with(|plan| !plan.missing.is_empty());
        filled && !bad_budget.get() && !bad_period.get() && !missing
    });
    let approve = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if !ready.get_untracked() || pending.get_untracked() {
            return;
        }
        let date = |value: RwSignal<String>| value.with_untracked(|date| date.parse().ok());
        let (Some(start), Some(end)) = (date(start), date(end)) else {
            return;
        };
        let body = plan.with_untracked(|plan| RsyaPlanApprovalInput {
            budget: amount.get_untracked(),
            comparison_confirmed: plan.source.comparison.is_some(),
            expected_latest: plan.approved.as_ref().map(|of| of.id),
            period: RsyaPlanDates { end, start },
            revision: plan.revision.clone(),
        });
        rsya.approve(body);
    };
    let date = move |key: &str, value: RwSignal<String>, min: Signal<String>| {
        // Only typing changes it, so the browser keeps a date half typed.
        let first = value.get_untracked();
        view! {
            <label class=LABEL>
                <span>{tp(key)}</span>
                <input type="date" min=move || min.get() max="9999-12-31" required class=INPUT
                    prop:defaultValue=first disabled=move || pending.get()
                    on:input=move |event| value.set(event_target_value(&event)) />
            </label>
        }
    };
    let earliest = Signal::derive(move || {
        let start = start.get();
        if start.is_empty() {
            FIRST.to_owned()
        } else {
            start
        }
    });
    let vat = Memo::new(move |_| {
        plan.with(|plan| {
            plan.source
                .comparison
                .as_ref()
                .map(|of| of.vat_mode.clone())
        })
    });
    let basis = move || match vat.get() {
        Some(vat) => tra("plan.budgetBasis", &[("vat", vat)]),
        None => tp("budget"),
    };
    let economics = Memo::new(move |_| plan.with(|plan| plan.source.order_economics.clone()));
    let approved = snapshot
        .as_ref()
        .and_then(|of| of.source.order_economics.clone());
    let approved = StoredValue::new(approved);
    let limit = move || {
        let date = |value: RwSignal<String>| value.with(|date| date.parse().ok());
        view! {
            <OrderLimitPlan project=rsya.project placement=EvaluationTool::YandexRsya source=economics.get()
                approved=approved.get_value() period=(date(start), date(end)) />
        }
    };
    view! {
        <form class="mt-2 flex flex-col gap-2 rounded-lg border border-line p-2" on:submit=approve>
            <h6 class="font-semibold">{tp("title")}</h6>
            <div class="grid gap-2 sm:grid-cols-3">
                {date("start", start, Signal::stored(FIRST.to_owned()))}
                {date("end", end, earliest)}
                <label class=LABEL>
                    <span>{basis}</span>
                    <input inputmode="decimal" maxlength="15" required class=INPUT disabled=move || pending.get()
                        prop:value=move || budget.get() on:input=move |event| budget.set(event_target_value(&event)) />
                </label>
            </div>
            {limit}
            <Checks plan bad_period bad_budget />
            <button type="submit" class="self-start rounded-lg border border-line px-2 py-1 disabled:opacity-50"
                disabled=move || pending.get() || !ready.get()>
                {tp("approve")}
            </button>
            {snapshot.map(version)}
        </form>
    }
}

#[component]
fn Checks(
    plan: Memo<RsyaPlanView>,
    bad_period: Memo<bool>,
    bad_budget: Memo<bool>,
) -> impl IntoView {
    let comparison = move || {
        plan.with(|plan| {
            let of = plan.source.comparison.as_ref()?;
            let args = [
                ("coverage", of.coverage.clone()),
                ("zone", of.time_zone.clone()),
            ];
            Some(view! { <p class=QUIET>{tra("plan.comparison", &args)}</p> })
        })
    };
    let invalid = move || {
        let key = match (bad_period.get(), bad_budget.get()) {
            (true, _) => "periodInvalid",
            (_, true) => "budgetInvalid",
            _ => return None,
        };
        Some(view! { <p role="alert" class="text-status-problem">{tp(key)}</p> })
    };
    let goal = move || {
        plan.with(|plan| {
            let of = plan.source.goal.as_ref()?;
            let args = [
                ("name", of.name.clone()),
                ("id", of.id.clone()),
                ("counter", of.counter_id.clone()),
            ];
            Some(view! { <p>{tra("plan.goal", &args)}</p> })
        })
    };
    let missing = move || {
        plan.with(|plan| {
            let lines = plan.missing.iter();
            let lines =
                lines.map(|of| view! { <li>{tp(&format!("missing.{}", of.as_str()))}</li> });
            (!plan.missing.is_empty()).then(|| {
                view! { <ul class="list-disc pl-4 text-status-work">{lines.collect_view()}</ul> }
            })
        })
    };
    view! {
        {comparison}
        {invalid}
        {goal}
        {missing}
    }
}

/// The approved version, which never changes.
fn version(of: RsyaPlanSnapshot) -> impl IntoView {
    let args = [
        ("start", day(of.period.start)),
        ("end", day(of.period.end)),
        ("amount", currency(number(&of.budget), &of.currency)),
    ];
    let comparison = of.source.comparison.map(|of| {
        let args = [
            ("coverage", of.coverage),
            ("zone", of.time_zone),
            ("vat", of.vat_mode),
        ];
        view! { <p class=QUIET>{tra("plan.approvedComparison", &args)}</p> }
    });
    view! {
        <div class="flex flex-col gap-1 border-t border-line pt-2">
            <p class="font-medium">{tra("plan.approved", &args)}</p>
            <p class="break-all">{of.source.landing_url}</p>
            {comparison}
            <p class=QUIET>{tp("unknownForecast")}</p>
        </div>
    }
}
