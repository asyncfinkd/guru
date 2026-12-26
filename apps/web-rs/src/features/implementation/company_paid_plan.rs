//! The approved plan of a company's ad group, with the budget that several
//! campaigns can share. Port of `company-paid-plan.tsx`.

use guru_contracts::{
    CompanyLaunch, CompanyPlanApproval, CompanyPlanVatMode, CompanyPlanVersion, CompanyPlanView,
    CompanySharedBudgetInput, RsyaPlanDates, Uuid,
};
use leptos::prelude::*;

use super::company_launch_model::same_context;
use super::direct_links::LinkScope;
use super::message::kept;
use super::plan::SMALL;
use super::search_direct::moment;
use super::tool_fields::MUTED;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::forms::serial_save::js_trim;
use crate::i18n::t;
use crate::queries::{AdGroup, AdGroupKey, CompanyProductKey, use_api_queries};

const K: &str = "implementation.companyPaidPlan";
const FIELD: &str = "rounded-lg border border-line bg-surface px-2 py-1";
const COLUMN: &str = "flex flex-col gap-1";
const PROBLEM: &str = "text-xs text-status-problem";

fn tk(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn tka(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("{K}.{key}"), args)
}

fn period(of: &RsyaPlanDates) -> String {
    let (start, end) = (of.start.to_string(), of.end.to_string());
    tka("period", &[("start", &start), ("end", &end)])
}

#[component]
pub fn CompanyPaidPlan(scope: LinkScope, launch: Memo<CompanyLaunch>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <p class=PROBLEM>{error_message(&error)}</p> }.into_any(),
    };
    // The plan belongs to the saved launch, its page and its goal.
    let params = Memo::new(move |_| {
        launch.with(|of| {
            let page = of.page.as_ref().map(|page| (&page.key, &page.url));
            let goal = of.goal.as_ref().map(|goal| (&goal.id, &goal.counter));
            serde_json::to_string(&(of.version, page, goal)).unwrap_or_default()
        })
    });
    let cache = queries.cache;
    let key = move || {
        Some(AdGroupKey {
            scope: CompanyProductKey {
                project: cache.project_key(Some(scope.project))?,
                product_id: None,
            },
            group: AdGroup {
                placement: scope.placement,
                id: scope.group,
            },
            params: params.get(),
        })
    };
    let query = queries.company_paid_plan.observe(key);
    let failure = Memo::new(move |_| query.failure());
    let loaded = Memo::new(move |_| query.data().is_some());
    let editing = RwSignal::new(false);
    let save = Save::new(scope.project);
    let plans = StoredValue::new_local(queries.company_paid_plan);
    let approve = Callback::new(move |body: CompanyPlanApproval| {
        let Some(key) = untrack(key) else {
            return;
        };
        let (saved, plans) = (key.clone(), plans.get_value());
        save.send(
            async move |api| {
                let answer = api
                    .approve_company_plan(scope.project, scope.placement, scope.group, &body)
                    .await;
                // A refused approval reads the plan again: it may have changed.
                if answer.is_err() {
                    plans.refetch(key).await;
                }
                answer
            },
            move |queries, _, next| queries.company_plan_approved(saved, next),
            move || editing.set(false),
        );
    });
    let content = move || {
        if let Some(error) = failure.get() {
            return view! { <p class=PROBLEM>{error_message(&error)}</p> }.into_any();
        }
        if !loaded.get() {
            return view! { <p class="text-xs">{tk("loading")}</p> }.into_any();
        }
        let plan = kept(move || query.data());
        view! { <Plan plan editing save approve /> }.into_any()
    };
    view! { {content} }.into_any()
}

#[component]
fn Plan(
    plan: Memo<CompanyPlanView>,
    editing: RwSignal<bool>,
    save: Save,
    approve: Callback<CompanyPlanApproval>,
) -> impl IntoView {
    let previous = Memo::new(move |_| {
        plan.with(|plan| {
            let latest = plan.versions.first();
            latest.is_some_and(|of| !same_context(&of.snapshot.source, plan.source.as_ref()))
        })
    });
    let latest = move || plan.with(|plan| plan.versions.first().map(|of| version(plan, of)));
    let some_older = Memo::new(move |_| plan.with(|plan| plan.versions.len() > 1));
    let older = move || {
        plan.with(|plan| {
            let rows = plan.versions.iter().skip(1).map(|of| {
                view! { <li>{version(plan, of)}</li> }
            });
            rows.collect_view()
        })
    };
    let source = Memo::new(move |_| plan.with(|plan| plan.source.is_some()));
    let missing = move || {
        (!source.get()).then(|| {
            let rows = plan.with(|plan| {
                let rows = plan.missing.iter().map(|issue| {
                    view! { <li>{tk(&format!("missing.{}", issue.as_str()))}</li> }
                });
                rows.collect_view()
            });
            view! { <ul class="list-disc pl-5 text-xs text-ink-muted">{rows}</ul> }
        })
    };
    // Another revision starts the form anew.
    let form = Memo::new(move |_| {
        let revision = plan.with(|plan| plan.revision.clone());
        (editing.get() && source.get()).then_some(revision)
    });
    view! {
        <div class="flex flex-col gap-2 text-sm">
            {move || previous.get().then(|| view! {
                <p class="text-xs text-status-work">{tk("previousContext")}</p>
            })}
            {latest}
            {move || some_older.get().then(|| view! {
                <details class=MUTED>
                    <summary class="cursor-pointer">{tk("history")}</summary>
                    <ul class="mt-2 flex flex-col gap-2 pl-3">{older}</ul>
                </details>
            })}
            {missing}
            <button type="button" class=format!("{SMALL} self-start")
                disabled=move || !source.get() || save.pending.get()
                on:click=move |_| editing.update(|open| *open = !*open)>
                {move || tk(if editing.get() { "cancel" } else { "approve" })}
            </button>
            <For each=move || form.get() key=String::clone let:_revision>
                <ApprovalForm plan pending=save.pending approve />
            </For>
            {move || save.error.get().map(|error| view! { <p class=PROBLEM>{error_message(&error)}</p> })}
        </div>
    }
}

/// An approved version, drawn anew when it changes.
fn version(plan: &CompanyPlanView, of: &CompanyPlanVersion) -> impl IntoView + use<> {
    const KS: &str = "implementation.directStrategy";
    let snapshot = &of.snapshot;
    let source = &snapshot.source;
    let line = |text: String| view! { <span>{text}</span> };
    let known = |text: &Option<String>| text.clone().filter(|text| !text.is_empty());
    let budgets = plan.campaign_budgets.iter();
    let campaign = budgets
        .into_iter()
        .find(|of| Some(of.id) == snapshot.shared_budget_id)
        .map(|of| {
            let args = [
                ("name", of.snapshot.name.as_str()),
                ("amount", of.snapshot.budget.as_str()),
            ];
            line(tka("campaignAmount", &args))
        });
    let strategy = known(&source.strategy).map_or_else(
        || t(&format!("{KS}.noApprovedStrategy")),
        |strategy| tka("strategyValue", &[("strategy", &strategy)]),
    );
    let compared = snapshot.comparison.as_ref().map(|of| of.vat_mode.clone());
    let vat = match snapshot.vat_mode {
        Some(mode) => tk(&format!("vatMode.{}", mode.as_str())),
        None => known(&compared).unwrap_or_else(|| t(&format!("{KS}.vatUnknown"))),
    };
    let budget = known(&snapshot.budget).map_or_else(
        || tk("placementUnknown"),
        |amount| tka("placementAmount", &[("amount", &amount)]),
    );
    let number = |key: &str, value: Option<f64>| {
        value.map(|value| line(tka(key, &[("value", &value.to_string())])))
    };
    let clicks = number("approvedClicks", snapshot.clicks.map(f64::from));
    let conversions = number("approvedConversions", snapshot.conversions);
    let approved = moment(&of.approved_at.to_rfc3339());
    view! {
        <div class="flex flex-col gap-1 text-xs">
            {line(tka("approvedAt", &[("date", &approved)]))}
            <span>{source.page.name.clone()}" · "{source.goal.name.clone()}" ·"{" "}{period(&source.period)}</span>
            <span class="break-all text-ink-muted">{source.page.url.clone()}</span>
            {line(strategy)}
            {line(vat)}
            {line(budget)}
            {campaign}
            {clicks}
            {conversions}
        </div>
    }
}

#[component]
fn ApprovalForm(
    plan: Memo<CompanyPlanView>,
    pending: RwSignal<bool>,
    approve: Callback<CompanyPlanApproval>,
) -> impl IntoView {
    let campaign_key = window().crypto().ok().map(|crypto| crypto.random_uuid());
    let campaign_key: Option<Uuid> = campaign_key.and_then(|key| key.parse().ok());
    let text = || RwSignal::new(String::new());
    let (shared, vat, budget) = (text(), text(), text());
    let (clicks, conversions) = (text(), text());
    let (name, campaign_budget) = (text(), text());
    let trimmed = move |of: RwSignal<String>| of.with_untracked(|of| js_trim(of).to_owned());
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let vat_mode = match vat.get_untracked().as_str() {
            "with_vat" => Some(CompanyPlanVatMode::WithVat),
            "without_vat" => Some(CompanyPlanVatMode::WithoutVat),
            _ => None,
        };
        let number = |of| trimmed(of).parse::<f64>().ok();
        // The browser has checked that the number is whole and not negative.
        let clicks = number(clicks);
        if clicks.is_some_and(|clicks| clicks > f64::from(u32::MAX)) {
            return;
        }
        let shared = shared.get_untracked();
        let shared_budget = if shared == "approve" {
            let Some(campaign_key) = campaign_key else {
                return;
            };
            Some(CompanySharedBudgetInput::Approve {
                budget: trimmed(campaign_budget),
                campaign_key,
                name: trimmed(name),
            })
        } else {
            let version_id = shared.parse().ok();
            version_id.map(|version_id| CompanySharedBudgetInput::Existing { version_id })
        };
        let (revision, expected_latest) = plan.with_untracked(|plan| {
            let latest = plan.versions.first().map(|of| of.id);
            (plan.revision.clone(), latest)
        });
        approve.run(CompanyPlanApproval {
            budget: Some(trimmed(budget)).filter(|budget| !budget.is_empty()),
            clicks: clicks.map(|clicks| clicks as u32),
            comparison_confirmed: vat_mode == Some(CompanyPlanVatMode::WithoutVat),
            conversions: number(conversions),
            expected_latest,
            revision,
            shared_budget,
            vat_mode,
        });
    };
    let typed = move |of: RwSignal<String>| move |event| of.set(event_target_value(&event));
    let input = move |key: &str, value: RwSignal<String>, required: bool| {
        view! {
            <label class=COLUMN>
                {tk(key)}
                <input class=FIELD inputmode="decimal" required=required on:input=typed(value) />
            </label>
        }
    };
    let number = move |key: &str, value: RwSignal<String>, step: &'static str| {
        view! {
            <label class=COLUMN>
                {tk(key)}
                <input class=FIELD type="number" min="0" step=step on:input=typed(value) />
            </label>
        }
    };
    let dates = move || {
        plan.with(|plan| {
            let source = plan.source.as_ref();
            source.map(|of| view! { <p>{period(&of.period)}</p> })
        })
    };
    let strategy = move || {
        let strategy = plan.with(|plan| plan.source.as_ref().and_then(|of| of.strategy.clone()));
        strategy.filter(|of| !of.is_empty()).map_or_else(
            || tk("strategyUnknown"),
            |strategy| tka("strategyValue", &[("strategy", &strategy)]),
        )
    };
    let draft = move || {
        let amount = plan.with(|plan| plan.draft_budget.clone());
        (!amount.is_empty()).then(|| {
            view! { <p class="text-ink-muted">{tka("draftBudget", &[("amount", &amount)])}</p> }
        })
    };
    let budgets = move || {
        plan.with(|plan| {
            let dates = plan.source.as_ref().map(|of| &of.period);
            let same = plan.campaign_budgets.iter();
            let same = same.filter(|of| Some(&of.snapshot.period) == dates);
            let rows = same.map(|of| {
                let text = format!("{} · {} ₽", of.snapshot.name, of.snapshot.budget);
                view! { <option value=of.id.to_string()>{text}</option> }
            });
            rows.collect_view()
        })
    };
    let modes = ["unknown", "without_vat", "with_vat"].map(|mode| {
        let value = if mode == "unknown" { "" } else { mode };
        view! { <option value=value>{tk(&format!("vatMode.{mode}"))}</option> }
    });
    let campaign = Memo::new(move |_| shared.with(|of| of == "approve"));
    let campaign = move || {
        campaign.get().then(|| {
            name.set(String::new());
            campaign_budget.set(String::new());
            view! {
                <div class="grid gap-2 sm:grid-cols-2">
                    <label class=COLUMN>
                        {tk("campaignName")}
                        <input class=FIELD maxlength=200 required on:input=typed(name) />
                    </label>
                    {input("campaignBudget", campaign_budget, true)}
                </div>
            }
        })
    };
    view! {
        <form class="flex flex-col gap-2 rounded-lg border border-line p-3 text-xs" on:submit=submit>
            <fieldset disabled=move || pending.get() class="flex flex-col gap-2">
                {dates}
                <p>{strategy}</p>
                {input("placementBudget", budget, false)}
                <label class=COLUMN>
                    {tk("vatLabel")}
                    <select class=FIELD on:change=typed(vat)>{modes.collect_view()}</select>
                </label>
                <p class="text-ink-muted">{tk("comparison")}</p>
                {draft}
                <label class=COLUMN>
                    {tk("sharedBudget")}
                    <select class=FIELD on:change=typed(shared)>
                        <option value="">{tk("noSharedBudget")}</option>
                        {budgets}
                        <option value="approve">{tk("approveSharedBudget")}</option>
                    </select>
                </label>
                {campaign}
                <div class="grid gap-2 sm:grid-cols-2">
                    {number("clicks", clicks, "1")}
                    {number("conversions", conversions, "any")}
                </div>
                <button type="submit" class=format!("{SMALL} self-start")>{tk("save")}</button>
            </fieldset>
        </form>
    }
}
