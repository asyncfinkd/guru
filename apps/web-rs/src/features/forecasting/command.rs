//! «Цель и период» and «Исходные показатели» of the company or a product
//! (docs/domain/02-gates-3-5.md «Цель и период · Исходные показатели»). Port of
//! `company-command.tsx`. Only the period controls write.

use std::time::Duration;

use guru_contracts::{
    CompanyForecast, EvaluationTool, ForecastGoal, ForecastPeriodInput, ForecastPeriodKey,
    ForecastPeriodSettings, ForecastProductCampaigns, ForecastRegistryCampaign, GateSlug,
    GoalMetric, PassportPeriodLength, PassportRange, PassportTiming, Uuid,
};
use guru_ui::{Alert, Card, Disclosure, Skeleton};
use leptos::prelude::*;
use leptos_router::components::A;

use super::aladdin::CompanyAladdinParts;
use super::baseline::baseline_facts;
use super::business::ForecastBusiness;
use super::links::{LINK, TargetLink};
use super::page::ForecastScope;
use super::plan_context::{PeriodSource, plan_progress};
use super::targets::{command_links, day, goal_target};
use crate::features::evaluation::format::fmt;
use crate::features::lead_economic_limits::LeadEconomicLimits;
use crate::features::navigator::open_target::reveal_target;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::features::traffic::ui::gate_path;
use crate::forms::blur::on_leave;
use crate::i18n::t;
use crate::queries::{CompanyProductKey, use_api_queries};

const FIELD: &str = "w-full rounded-lg border border-line bg-canvas px-3 py-2 text-sm text-ink disabled:opacity-100";

fn tf(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("forecasting.{key}"), args)
}

/// A saved day, or «не определено».
fn known_day(value: Option<&str>) -> String {
    value
        .and_then(day)
        .unwrap_or_else(|| tf("period.undefined", &[]))
}

fn range(range: Option<&PassportRange>) -> String {
    range.map_or_else(
        || tf("period.undefined", &[]),
        |r| {
            format!(
                "{} – {}",
                known_day(Some(&r.start)),
                known_day(Some(&r.end))
            )
        },
    )
}

/// ru-RU, up to two decimals, with the unit of the metric.
fn amount(metric: Option<GoalMetric>, value: &str) -> String {
    let unit = match metric {
        Some(GoalMetric::Roi) => "%",
        Some(GoalMetric::Cpl | GoalMetric::Cpa | GoalMetric::Revenue | GoalMetric::Profit) => " ₽",
        _ => "",
    };
    fmt(Some(value)) + unit
}

#[component]
pub fn CompanyCommand(scope: ForecastScope) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .forecast
        .observe(move || cache.company_product_key(Some(scope.project), scope.product));
    let failure = Memo::new(move |_| query.failure().map(|error| error_message(&error)));
    let shown = Memo::new(move |_| query.data());
    let ready = Memo::new(move |_| shown.with(Option::is_some));
    (move || match failure.get() {
        Some(message) => view! { <Alert>{message}</Alert> }.into_any(),
        None if !ready.get() => view! { <Skeleton class_name="h-64" /> }.into_any(),
        None => {
            let data = Memo::new(move |previous: Option<&CompanyForecast>| {
                shown
                    .get()
                    .or_else(|| previous.cloned())
                    .expect("mounted with data")
            });
            view! {
                <Card id="forecast-plan" class_name="flex flex-col gap-6 p-6">
                    <section aria-label=tf("command", &[]) class="flex flex-col gap-6">
                        <GoalPart scope data />
                        <InputsPart scope data />
                        <CompanyAladdinParts scope
                            current=Memo::new(move |_| data.with(|data| data.plan_context.current.clone())) />
                    </section>
                </Card>
            }
            .into_any()
        }
    })
    .into_any()
}

#[component]
fn Readout(
    id: &'static str,
    label: String,
    hint: String,
    #[prop(into)] value: Signal<String>,
    #[prop(optional, into)] description: Signal<Option<String>>,
) -> impl IntoView {
    let reason = format!("{id}-reason");
    let described = reason.clone();
    view! {
        <label for=id class="flex flex-1 flex-col gap-1 text-sm">
            <span class="text-ink-muted">{label}</span>
            <input id=id type="number" readonly placeholder=hint class=FIELD
                prop:value=move || value.get() value=move || value.get()
                aria-describedby=move || description.with(Option::is_some).then(|| described.clone()) />
            {move || description.get().map(|text| view! {
                <span id=reason.clone() class="text-xs text-status-work">{text}</span>
            })}
        </label>
    }
}

#[component]
fn GoalPart(scope: ForecastScope, data: Memo<CompanyForecast>) -> impl IntoView {
    let goal = Memo::new(move |_| data.with(|data| data.goal.clone()));
    let timing = Memo::new(move |_| data.with(|data| data.timing.clone()));
    let own = scope.product.is_some();
    let metric_missing = Memo::new(move |_| !own && goal.with(|goal| goal.metric.is_none()));
    let metric = move || match goal.with(|goal| goal.metric) {
        Some(metric) => tf(&format!("goal.metric.{}", metric.as_str()), &[]),
        None if own => tf("goal.noMetric", &[]),
        None => t("startingPoint.goal.metricNotSelected"),
    };
    let note = move || {
        let last = timing.with(|timing| {
            let after = timing.after.as_ref().filter(|_| timing.planned);
            after.map(|after| after.end.clone())
        });
        goal.with(|goal| goal_note(goal, last.as_deref()))
    };
    view! {
        <div id="command-goal" class="flex flex-col gap-4">
            <div class="flex flex-wrap items-baseline gap-3">
                <h2 class="text-lg font-semibold">{tf("goal.title", &[])}</h2>
                <span class="text-sm text-ink-muted">
                    {move || tf(if goal.with(|goal| goal.valid) { "goal.valid" } else { "goal.invalid" }, &[])}
                </span>
            </div>
            <div class="flex flex-wrap gap-4">
                <label class="flex flex-1 flex-col gap-1 text-sm">
                    <span class="text-ink-muted">{tf("goal.goal", &[])}</span>
                    <select disabled aria-label=tf("goal.goal", &[]) class=FIELD>
                        <option>{metric}</option>
                    </select>
                </label>
                <Readout id="forecast-target" label=tf("goal.target", &[]) hint=tf("goal.targetHint", &[])
                    value=Signal::derive(move || goal.with(|goal| goal.target_readout.clone().unwrap_or_default())) />
            </div>
            <div class="flex flex-col gap-3 rounded-lg border border-line px-4 py-3">
                <div class="flex flex-wrap items-baseline gap-3">
                    <span class="text-sm font-semibold">{tf("period.label", &[])}</span>
                    <span class="text-sm text-ink-muted">
                        {move || t(&format!("passportMetrics.status.{}", timing.with(|timing| timing.status.as_str())))}
                    </span>
                </div>
                <PeriodControls scope data />
                <div class="flex flex-wrap gap-8 text-sm">
                    <div>
                        <small class="block text-ink-muted">{tf("period.before", &[])}</small>
                        <b>{move || timing.with(|timing| range(timing.before.as_ref()))}</b>
                    </div>
                    <div>
                        <small class="block text-ink-muted">{tf("period.after", &[])}</small>
                        <b>{move || timing.with(|timing| range(timing.after.as_ref()))}</b>
                    </div>
                </div>
                {move || timing.with(track)}
            </div>
            <p class="text-sm text-ink-muted">
                {note}{" "}
                <Show when=move || metric_missing.get() fallback=move || view! {
                    <TargetLink project=scope.project target=Signal::stored(goal_target(own))
                        label=Signal::stored(tf("goal.open", &[])) />
                }>
                    <CompanyGoalMetricLink project=scope.project />
                </Show>
            </p>
        </div>
    }
}

/// The elapsed part of the period, or why there is none.
fn track(timing: &PassportTiming) -> Option<AnyView> {
    if !timing.planned {
        let why = timing.why?;
        let text = t(&format!("passportMetrics.why.{}", why.as_str()));
        return Some(view! { <span class="text-sm text-ink-muted">{text}</span> }.into_any());
    }
    let (elapsed, n) = (timing.elapsed, timing.n);
    let width = format!("{}%", elapsed as f64 / n as f64 * 100.0);
    let text = tf(
        "period.elapsed",
        &[("elapsed", &elapsed.to_string()), ("n", &n.to_string())],
    );
    Some(
        view! {
            <div class="flex flex-col gap-1">
                <div role="progressbar" aria-label=tf("period.track", &[]) aria-valuemin="0"
                    aria-valuemax=n.to_string() aria-valuenow=elapsed.to_string()
                    class="h-2 overflow-hidden rounded-full bg-canvas">
                    <span class="block h-full bg-status-ready" style:width=width></span>
                </div>
                <span class="text-sm text-ink-muted">{text}</span>
            </div>
        }
        .into_any(),
    )
}

/// «Сохранённая цель: …» or «Для проверки достижения цели укажите …».
/// Two texts, as in React.
fn goal_note(goal: &ForecastGoal, last_day: Option<&str>) -> (String, Option<String>) {
    if let (true, Some(target)) = (goal.valid, goal.target.as_deref()) {
        let deadline = goal.deadline.map(|date| date.to_string());
        let text = tf(
            "goal.saved",
            &[
                ("target", &amount(goal.metric, target)),
                ("deadline", &known_day(deadline.as_deref())),
            ],
        );
        return (text, (!goal.current).then(|| tf("goal.checkDeadline", &[])));
    }
    let date = known_day(last_day);
    let gaps = goal.missing.iter();
    let fields: Vec<_> = gaps
        .map(|gap| tf(&format!("goal.gap.{}", gap.as_str()), &[("date", &date)]))
        .collect();
    let fields = if fields.is_empty() {
        tf("goal.needDates", &[])
    } else {
        fields.join(", ")
    };
    (tf("goal.need", &[("fields", &fields)]), None)
}

/// Opens the metric of the company's primary goal. Port of
/// `starting-point/company-goal-metric-link.tsx`.
#[component]
fn CompanyGoalMetricLink(project: Uuid) -> impl IntoView {
    const PARENT: &str = "#gate0-block-project-goal";
    let reveal = move |_| {
        reveal_target(
            format!("{PARENT} [data-goal-primary] [data-field=\"metric\"]"),
            Some(PARENT.into()),
            Duration::from_secs(6),
        );
    };
    view! {
        <A href=format!("{}{PARENT}", gate_path(project, GateSlug::StartingPoint)) attr:class=LINK on:click=reveal>
            {t("startingPoint.goal.chooseMetric")}
        </A>
    }
}

const LENGTHS: [(PassportPeriodLength, &str); 4] = [
    (PassportPeriodLength::Days7, "7"),
    (PassportPeriodLength::Days14, "14"),
    (PassportPeriodLength::Days28, "28"),
    (PassportPeriodLength::Custom, "custom"),
];

/// «Дата изменений», «Длительность» and «Дней».
#[component]
fn PeriodControls(scope: ForecastScope, data: Memo<CompanyForecast>) -> impl IntoView {
    let settings = Memo::new(move |_| data.with(|data| data.settings.clone()));
    let save = Save::new(scope.project);
    let set = move |key: ForecastPeriodKey, value: String| {
        let Some(ready) = save.prepare() else { return };
        let body = ForecastPeriodInput { key, value };
        let (project, product) = (scope.project, scope.product);
        ready.send_then(
            async move |api| match product {
                Some(product) => {
                    api.set_product_forecast_period(project, product, &body)
                        .await
                }
                None => api.set_company_forecast_period(project, &body).await,
            },
            async move |queries, project, next| {
                queries.forecast_period_saved(
                    CompanyProductKey {
                        project,
                        product_id: product,
                    },
                    next,
                );
            },
            || (),
        );
    };
    let busy = save.pending;
    let change = Memo::new(move |_| settings.with(|settings| settings.change.clone()));
    let duration = Memo::new(move |_| settings.with(|settings| settings.duration));
    let custom = move || duration.get() == Some(PassportPeriodLength::Custom);
    let days =
        Memo::new(move |_| settings.with(|settings| (settings.duration, shown_days(settings))));
    const DATE: &str = "w-44 rounded-lg border border-line bg-surface px-2 py-1 text-sm";
    const DAYS: &str =
        "w-24 rounded-lg border border-line bg-surface px-2 py-1 text-sm read-only:bg-canvas";
    view! {
        <div class="flex flex-col gap-2">
            <div class="flex flex-wrap items-end gap-6">
                <label class="flex flex-col gap-1 text-xs">
                    <span class="text-ink-muted">{tf("period.change", &[])}</span>
                    // Saved on blur: a date field reports valid partial years
                    // (0002…) while the year is being typed. Another saved value
                    // starts a new field, as React's `key`.
                    <For each=move || [change.get()] key=|value| value.clone() let:value>
                        <input type="date" aria-label=tf("period.change", &[]) class=DATE value=value.clone()
                            disabled=move || busy.get()
                            on:blur=move |event| {
                                on_leave(&event, move |value| {
                                    if value != change.get_untracked() { set(ForecastPeriodKey::Change, value); }
                                });
                            } />
                    </For>
                </label>
                <div class="flex flex-col gap-1 text-xs">
                    <span class="text-ink-muted">{tf("period.duration", &[])}</span>
                    <div role="group" aria-label=tf("period.durationGroup", &[]) class="flex gap-1">
                        {LENGTHS.map(|(length, value)| {
                            let pressed = move || duration.get() == Some(length);
                            let label = if length == PassportPeriodLength::Custom {
                                tf("period.custom", &[])
                            } else {
                                tf("period.days", &[("n", value)])
                            };
                            view! {
                                <button type="button" aria-pressed=move || pressed().to_string()
                                    disabled=move || busy.get()
                                    on:click=move |_| set(ForecastPeriodKey::Duration, value.to_owned())
                                    class=move || format!("rounded-lg border px-3 py-1 text-sm {}",
                                        if pressed() { "border-brand bg-brand-soft font-medium" }
                                        else { "border-line bg-surface" })>
                                    {label}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
                <label class="flex flex-col gap-1 text-xs">
                    <span class="text-ink-muted">{tf("period.customDays", &[])}</span>
                    <For each=move || [days.get()] key=|days| days.clone() let:days>
                        <input type="number" min="1" max="550" step="1" class=DAYS
                            aria-label=tf("period.customDaysLabel", &[]) value=days.1.clone()
                            readonly=move || !custom() disabled=move || busy.get()
                            on:blur=move |event| {
                                on_leave(&event, move |value| {
                                    let saved = settings.with_untracked(|settings| settings.custom.clone());
                                    if untrack(custom) && value != saved { set(ForecastPeriodKey::Custom, value); }
                                });
                            } />
                    </For>
                </label>
            </div>
            <PeriodSource context=Signal::derive(move || data.with(|data| data.plan_context.clone()))
                selected=Signal::derive(move || settings.with(|settings| settings.plan_version_id))
                busy on_select=Callback::new(move |value| set(ForecastPeriodKey::Plan, value)) />
            {move || save.error.get().map(|error| view! {
                <span class="text-xs text-status-problem">{error_message(&error)}</span>
            })}
        </div>
    }
}

fn shown_days(settings: &ForecastPeriodSettings) -> String {
    match settings.duration {
        Some(PassportPeriodLength::Custom) => settings.custom.clone(),
        Some(length) => length.as_str().to_owned(),
        None => String::new(),
    }
}

#[component]
fn InputsPart(scope: ForecastScope, data: Memo<CompanyForecast>) -> impl IntoView {
    let own = scope.product.is_some();
    let inputs = Memo::new(move |_| data.with(|data| data.inputs.clone()));
    let read = move |get: fn(&guru_contracts::ForecastInputs) -> Option<String>| {
        Signal::derive(move || inputs.with(get).unwrap_or_default())
    };
    let mismatch = Signal::derive(move || {
        data.with(|data| data.plan_context.plan_budget_vat_mismatch)
            .then(|| tf("inputs.budgetVatMismatch", &[]))
    });
    let planned = Memo::new(move |_| data.with(|data| data.timing.planned));
    let campaign = Memo::new(move |_| {
        data.with(|data| {
            let context = &data.plan_context;
            let mut plans = context.plans.iter();
            let plan = plans.find(|plan| Some(plan.version) == context.active_plan_version)?;
            let paid = matches!(
                plan.tool,
                EvaluationTool::YandexSearch | EvaluationTool::YandexRsya
            );
            let campaign = plan.campaign.as_ref().filter(|_| paid)?;
            Some((plan.tool, campaign.id))
        })
    });
    let limits = scope.product.map(|product| {
        view! {
            <For each=move || campaign.get() key=|campaign| *campaign let:campaign>
                <LeadEconomicLimits project=scope.project product campaign />
            </For>
        }
    });
    let registry = Memo::new(move |_| inputs.with(|inputs| inputs.product_campaigns.clone()));
    let listed = Memo::new(move |_| registry.with(Option::is_some));
    let context = Memo::new(move |_| data.with(|data| data.plan_context.clone()));
    let baseline = Memo::new(move |_| inputs.with(|inputs| inputs.baseline.clone()));
    view! {
        <div id="command-inputs" class="flex flex-col gap-4">
            <h2 class="text-lg font-semibold">{tf("inputs.title", &[])}</h2>
            <div class="flex flex-wrap gap-4">
                <Readout id="forecast-budget" label=tf("inputs.budget", &[]) hint=tf("inputs.budgetHint", &[])
                    value=read(|inputs| inputs.budget.clone()) description=mismatch />
                <Readout id="forecast-cpl" label=tf("inputs.cpl", &[]) hint=tf("inputs.cplHint", &[])
                    value=read(|inputs| inputs.desired_cpl.clone()) />
                {own.then(|| view! {
                    <Readout id="forecast-economic-cpa" label=t("analytics.unitEconomics.order.allowed_cpa")
                        hint=t("analytics.unitEconomics.notSet")
                        value=read(|inputs| {
                            let limits = &inputs.order_economics.as_ref()?.limits;
                            limits.allowed_cpa.map(|cpa| cpa.to_string())
                        }) />
                })}
            </div>
            {limits}
            <div class="flex flex-col gap-1 text-sm text-ink-muted">
                <Show when=move || listed.get() fallback=move || view! {
                    <span>{move || tf("inputs.campaigns", &[("n", &inputs.with(|inputs| inputs.campaigns).to_string())])}</span>
                }>
                    <CampaignRegistry rows=Signal::derive(move || registry.get().unwrap_or(ForecastProductCampaigns {
                        confirmed_page: vec![], direct: vec![] })) />
                </Show>
                {move || inputs.with(|inputs| inputs.search_groups.as_ref().map(|groups| tf("inputs.searchGroups",
                    &[("fixed", &groups.fixed.to_string()), ("draft", &groups.draft.to_string())])))
                    .map(|text| view! { <span>{text}</span> })}
                {move || inputs.with(|inputs| inputs.calendar.as_ref().map(|calendar| tf("inputs.calendar",
                    &[("planned", &calendar.planned.to_string()), ("done", &calendar.done.to_string())])))
                    .map(|text| view! { <span>{text}</span> })}
                <span>
                    {move || command_links(own, planned.get()).into_iter().enumerate().map(|(i, (label, target))| view! {
                        <span>
                            {(i > 0).then_some(" · ")}
                            <TargetLink project=scope.project target=Signal::stored(target)
                                label=Signal::stored(tf(&format!("inputs.{label}Link"), &[])) />
                        </span>
                    }).collect_view()}
                </span>
            </div>
            {move || context.with(|context| plan_progress(context, scope.project, scope.product))}
            {move || baseline_facts(scope.project, baseline.get())}
            <Disclosure preference="forecast-confirmed-business">
                <summary class="cursor-pointer text-accent">{t("evaluation.business.title")}</summary>
                <ForecastBusiness project=scope.project product=scope.product />
            </Disclosure>
        </div>
    }
}

#[component]
fn CampaignRegistry(#[prop(into)] rows: Signal<ForecastProductCampaigns>) -> impl IntoView {
    let counts =
        Memo::new(move |_| rows.with(|rows| (rows.direct.len(), rows.confirmed_page.len())));
    view! {
        <Disclosure preference="forecast-product-campaign-registry">
            <summary class="cursor-pointer text-accent">
                {move || {
                    let (direct, page) = counts.get();
                    tf("inputs.campaigns", &[("n", &(direct + page).to_string())])
                }}
                <span class="text-ink-muted">
                    {" · "}
                    {move || {
                        let (direct, page) = counts.get();
                        tf("inputs.campaignBreakdown",
                            &[("direct", &direct.to_string()), ("confirmedPage", &page.to_string())])
                    }}
                </span>
            </summary>
            <div class="mt-2 flex flex-col gap-3 pl-4">
                {move || (counts.get() == (0, 0)).then(|| view! { <p>{tf("inputs.campaignEmpty", &[])}</p> })}
                {move || rows.with(|rows| campaign_group("campaignDirect", &rows.direct))}
                {move || rows.with(|rows| campaign_group("campaignPage", &rows.confirmed_page))}
            </div>
        </Disclosure>
    }
}

fn campaign_group(title: &str, rows: &[ForecastRegistryCampaign]) -> Option<impl IntoView + use<>> {
    let title = (!rows.is_empty()).then(|| tf(&format!("inputs.{title}"), &[]))?;
    let rows = rows.iter().map(|row| {
        let placements = row.placements.iter();
        let placements =
            placements.map(|tool| t(&format!("evaluation.tools.{}.label", tool.as_str())));
        let name = Some(&row.name).filter(|name| **name != row.external_id);
        let own = [name, Some(&row.external_id), Some(&row.account_id)];
        let identity: Vec<String> = own
            .into_iter()
            .flatten()
            .cloned()
            .chain(placements)
            .filter(|text| !text.is_empty())
            .collect();
        view! { <li>{identity.join(" · ")}</li> }
    });
    Some(view! {
        <section>
            <h3 class="font-medium text-ink">{title}</h3>
            <ul class="mt-1 flex flex-col gap-1">{rows.collect_view()}</ul>
        </section>
    })
}
