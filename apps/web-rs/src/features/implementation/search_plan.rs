//! «3 Утверждённый план → Gate 4» of Search: the forecast, what an approval
//! lacks and the context of the plan. Port of `SearchPlanStep` in
//! `search-launch.tsx`.

use guru_contracts::{
    EvaluationTool, NaiveDate, SearchBuild, SearchField, SearchPlanApprovalInput,
    SearchPlanContext, SearchPlanGoal, SearchPlanPeriod, SearchPlanProposal, SearchPlanVersion,
    SearchPlanView,
};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::approved_campaign::ApprovedCampaign;
use super::message::kept;
use super::order_limit::OrderLimitPlan;
use super::plan::SMALL;
use super::search::Search;
use super::search_direct::moment;
use super::tool_fields::{Choice, INPUT, Leave, LeaveField, Pick};
use super::tool_numbers::{day, num};
use crate::features::starting_point::company::ta;
use crate::i18n::t;

const K: &str = "implementation.paidTools.plan";
const QUIET: &str = "text-ink-muted";
const FIELD: &str = "flex flex-col gap-0.5";

/// A field of the context, its name in the copy and its value.
type Context = (SearchField, &'static str, fn(&SearchPlanContext) -> &String);
const CONTEXT: [Context; 5] = [
    (SearchField::Currency, "currency", |of| &of.currency),
    (SearchField::ConversionDefinition, "conversion", |of| {
        &of.conversion_definition
    }),
    (SearchField::AttributionModel, "attribution", |of| {
        &of.attribution_model
    }),
    (SearchField::VatMode, "vat", |of| &of.vat_mode),
    (SearchField::Coverage, "coverage", |of| &of.coverage),
];
const ROWS: [&str; 5] = ["period", "impressions", "clicks", "spend", "conversions"];

fn tp(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn rows(of: &SearchPlanProposal, currency: &str) -> [String; 5] {
    let spend = match of.spend {
        None => num(None, 2),
        spend if currency.is_empty() => num(spend, 2),
        spend => format!("{} {currency}", num(spend, 2)),
    };
    [
        format!("{} — {}", day(of.period_start), day(of.period_end)),
        num(of.impressions, 0),
        num(of.clicks, 1),
        spend,
        num(of.conversions, 2),
    ]
}

/// Another saved period starts the step anew, as React's `key`.
#[component]
pub fn SearchPlanStep(search: Search, data: Memo<SearchBuild>) -> impl IntoView {
    let plan = Memo::new(move |_| data.with(|data| data.plan.clone()));
    let period = Memo::new(move |_| plan.with(|plan| (plan.period.start, plan.period.end)));
    view! {
        <For each=move || [period.get()] key=|period| *period let:period>
            <Plan search plan period />
        </For>
    }
}

#[component]
fn Plan(
    search: Search,
    plan: Memo<SearchPlanView>,
    period: (Option<NaiveDate>, Option<NaiveDate>),
) -> impl IntoView {
    let text = |date: Option<NaiveDate>| date.map(|date| date.to_string()).unwrap_or_default();
    let saved = StoredValue::new((text(period.0), text(period.1)));
    let (start, end) = saved.get_value();
    let (start, end) = (RwSignal::new(start), RwSignal::new(end));
    let dirty = Memo::new(move |_| {
        saved.with_value(|saved| start.with(|s| *s != saved.0) || end.with(|e| *e != saved.1))
    });
    let invalid =
        Memo::new(move |_| start.with(|s| end.with(|e| !s.is_empty() && !e.is_empty() && s > e)));
    let pending = Memo::new(move |_| search.pending());
    let date = move |key: &str, value: RwSignal<String>| {
        // Only typing changes it, so the browser keeps a date half typed.
        let first = value.get_untracked();
        view! {
            <label class=FIELD>
                <span class=QUIET>{tp(key)}</span>
                <input type="date" class=INPUT prop:defaultValue=first min="0001-01-01" max="9999-12-31"
                    disabled=move || pending.get() on:input=move |event| value.set(event_target_value(&event)) />
            </label>
        }
    };
    let save = move |_| {
        let date = |value: RwSignal<String>| value.with_untracked(|date| date.parse().ok());
        search.period(SearchPlanPeriod {
            start: date(start),
            end: date(end),
        });
    };
    let table = move || {
        plan.with(|plan| {
            let now = rows(&plan.proposal, &plan.context.currency);
            let approved = plan.approved.as_ref().map(|of| {
                let of = &of.snapshot;
                rows(&of.forecast, &of.context.currency)
            });
            let approved = approved.unwrap_or_else(|| ROWS.map(|_| "—".to_owned()));
            let rows = ROWS.into_iter().zip(now).zip(approved);
            let rows = rows.map(|((key, now), approved)| {
                view! {
                    <tr class="border-t border-line">
                        <td>{tp(key)}</td>
                        <td>{now}</td>
                        <td>{approved}</td>
                    </tr>
                }
            });
            rows.collect_view()
        })
    };
    let columns = ["metric", "now", "approved"]
        .map(|key| view! { <th class="font-normal">{tp(&format!("col.{key}"))}</th> });
    let reasons = move || {
        let reasons = plan.with(|plan| {
            let missing = plan.proposal.missing.iter();
            let missing = missing.map(|of| tp(&format!("missing.{}", of.as_str())));
            let approval = plan.approval_missing.iter();
            let approval = approval.map(|of| tp(&format!("approvalMissing.{}", of.as_str())));
            missing.chain(approval).collect::<Vec<_>>()
        });
        (!reasons.is_empty()).then(|| {
            view! { <p class="text-status-work">{tp("missingPrefix")}{reasons.join(", ")}</p> }
        })
    };
    let economics = Memo::new(move |_| {
        plan.with(|plan| {
            let approved = plan.approved.as_ref();
            let approved = approved.and_then(|of| of.snapshot.order_economics.clone());
            (plan.order_economics.clone(), approved)
        })
    });
    let limit = move || {
        let (source, approved) = economics.get();
        view! {
            <OrderLimitPlan project=search.project placement=EvaluationTool::YandexSearch source approved period />
        }
    };
    let goal = Memo::new(move |_| plan.with(|plan| plan.goal.clone()));
    view! {
        <div class="flex flex-col gap-3 text-xs">
            <div class="flex flex-wrap items-end gap-2">
                {date("periodStart", start)}
                {date("periodEnd", end)}
                <button type="button" class=SMALL on:click=save
                    disabled=move || !dirty.get() || invalid.get() || pending.get()>
                    {tp("savePeriod")}
                </button>
            </div>
            {move || invalid.get().then(|| view! {
                <p role="alert" class="text-status-problem">{tp("periodInvalid")}</p>
            })}
            <table class="w-full">
                <thead class="text-left uppercase text-ink-muted"><tr>{columns}</tr></thead>
                <tbody>{table}</tbody>
            </table>
            {reasons}
            {limit}
            <PlanContext search plan pending />
            {move || plan_goal(goal.get())}
            <Approval search plan pending dirty />
        </div>
    }
}

fn plan_goal(goal: Option<SearchPlanGoal>) -> AnyView {
    let Some(goal) = goal else {
        return view! { <p class=QUIET>{tp("goalMissing")}</p> }.into_any();
    };
    let args = [
        ("name", goal.name.as_str()),
        ("id", goal.id.as_str()),
        ("counter", goal.counter_id.as_str()),
    ];
    let state = if !goal.current_counter {
        "goalCounterMismatch"
    } else if goal.conversion_confirmed {
        "goalConfirmed"
    } else {
        "goalPending"
    };
    view! {
        <div class=QUIET>
            <p>{ta(&format!("{K}.goalSelected"), &args)}</p>
            <p>{tp(state)}</p>
        </div>
    }
    .into_any()
}

#[component]
fn PlanContext(search: Search, plan: Memo<SearchPlanView>, pending: Memo<bool>) -> impl IntoView {
    let fields = CONTEXT.map(|(field, label, read)| {
        let value = Memo::new(move |_| plan.with(|plan| read(&plan.context).clone()));
        let currency = field == SearchField::Currency;
        view! {
            <label class=FIELD>
                <span class=QUIET>{tp(label)}</span>
                <LeaveField kind=Leave::Plain value disabled=pending max=currency.then_some(3)
                    placeholder=currency.then(|| "RUB".to_owned())
                    on_save=move |value| search.field(field, value) />
            </label>
        }
    });
    let zone = Memo::new(move |_| plan.with(|plan| plan.context.time_zone.clone()));
    let zones = Memo::new(move |_| {
        plan.with(|plan| {
            let zones = plan.time_zones.iter();
            zones
                .map(|zone| (zone.clone(), zone.clone()))
                .collect::<Vec<Choice>>()
        })
    });
    let pick = move |value: String| {
        if value != zone.get_untracked() {
            search.field(SearchField::TimeZone, value);
        }
    };
    view! {
        <div class="grid gap-2 sm:grid-cols-2">
            {fields}
            <label class=FIELD>
                <span class=QUIET>{tp("timeZone")}</span>
                <Pick value=zone options=zones disabled=pending on_pick=pick />
            </label>
        </div>
    }
}

/// The last approved version and the approval of the shown forecast.
#[component]
fn Approval(
    search: Search,
    plan: Memo<SearchPlanView>,
    pending: Memo<bool>,
    dirty: Memo<bool>,
) -> impl IntoView {
    let approved = Memo::new(move |_| plan.with(|plan| plan.approved.clone()));
    let some = Memo::new(move |_| approved.with(Option::is_some));
    let version = move || {
        some.get().then(|| {
            let title = move || {
                approved.with(|of| {
                    let at = of.as_ref()?.approved_at.to_rfc3339();
                    let args = [("date", moment(&at))];
                    let args = args.each_ref().map(|(name, value)| (*name, value.as_str()));
                    Some(ta(&format!("{K}.versionDate"), &args))
                })
            };
            view! {
                <Disclosure preference="search-launch:ApprovedSearchPlan" class_name="rounded border border-line p-2">
                    <summary class="cursor-pointer">{title}</summary>
                    <div class="mt-2 flex flex-col gap-2">{move || approved.get().map(snapshot)}</div>
                </Disclosure>
            }
        })
    };
    let current = Memo::new(move |_| plan.with(|plan| plan.up_to_date));
    let blocked = move || {
        let ready = plan.with(|plan| plan.revision.as_ref().is_some_and(|of| !of.is_empty()));
        pending.get() || dirty.get() || !ready || current.get()
    };
    let approve = move |_| {
        let body = plan.with_untracked(|plan| {
            Some(SearchPlanApprovalInput {
                expected_latest: plan.approved.as_ref().map(|of| of.id),
                revision: plan.revision.clone()?,
            })
        });
        if let Some(body) = body {
            search.approve(body);
        }
    };
    let label = move || {
        tp(if current.get() {
            "currentApproved"
        } else {
            "approve"
        })
    };
    let campaign = move || {
        some.get().then(|| {
            let of = kept(move || approved.with(|of| of.as_ref().map(|of| (of.snapshot.product_id, of.id))));
            view! {
                <ApprovedCampaign project=search.project placement=EvaluationTool::YandexSearch
                    product=Signal::derive(move || of.get().0) version=Signal::derive(move || of.get().1) />
            }
        })
    };
    view! {
        {version}
        <button type="button" class=format!("{SMALL} self-start") disabled=blocked on:click=approve>
            {label}
        </button>
        {campaign}
    }
}

fn snapshot(version: SearchPlanVersion) -> impl IntoView {
    let of = version.snapshot;
    let context = CONTEXT.map(|(_, label, read)| {
        let value = read(&of.context);
        let value = if value.is_empty() { "—" } else { value };
        view! {
            <div>
                <dt class=QUIET>{tp(label)}</dt>
                <dd>{value.to_owned()}</dd>
            </div>
        }
    });
    let groups = of.groups.iter().map(|group| group.label.as_str());
    let groups = groups.collect::<Vec<_>>().join(", ");
    view! {
        <p class="break-all">{of.landing_url}</p>
        {plan_goal(Some(of.goal))}
        <dl class="grid gap-1 sm:grid-cols-2">
            {context}
            <div>
                <dt class=QUIET>{tp("timeZone")}</dt>
                <dd>{of.context.time_zone}</dd>
            </div>
            <div>
                <dt class=QUIET>{tp("fixedGroups")}</dt>
                <dd>{groups}</dd>
            </div>
        </dl>
    }
}
