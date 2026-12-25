//! «План, прогноз и факт»: the campaigns of the report against their plan and
//! forecast, the product goal's intervals and the changes of the forecast. Port
//! of `report-plan-forecast.tsx`.

use guru_contracts::{
    CampaignReportComparison, CampaignReportMetric, ForecastGoalAssessment, ForecastReportChange,
    GateSlug, GoalIntervalSource, LinkForecastChange, ReportFactMetric, ReportFactPeriod,
    ReportFactScope, SavedGoalBinding, Uuid,
};
use guru_ui::{encode_component, use_controlled_select};
use leptos::{html, prelude::*};
use leptos_router::components::A;

use crate::features::analytics::unit_economics_view::number;
use crate::features::evaluation::format::{fmt, fmt_date, fmt_date_time};
use crate::features::evaluation::links::{page_fact_hash, report_fact_hash};
use crate::features::navigator::open_target::use_open_target;
use crate::features::navigator::targets::{NavTarget, TargetPage};
use crate::features::starting_point::company::error_message;
use crate::features::starting_point::company::ta;
use crate::features::traffic::ui::gate_path;
use crate::i18n::t;
use crate::queries::use_api_queries;

const K: &str = "reports.sections.comparison";
const JOURNAL: &str = "evaluation.blocks.journal";
const CELL: &str = "px-2 py-1 text-left align-top";
const NUMBER: &str = "px-2 py-1 text-right align-top tabular-nums";
const LINKS: &str = "self-start text-brand underline underline-offset-2";

fn tc(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn tca(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("{K}.{key}"), args)
}

fn is_direct(scope: &ReportFactScope) -> bool {
    matches!(scope.tool.as_str(), "yandex_search" | "yandex_rsya")
}

/// The page of the fact: the exact report of Direct, or the fact of the page.
fn source_href(
    project: Uuid,
    scope: &ReportFactScope,
    report: Uuid,
    period: &ReportFactPeriod,
) -> String {
    let hash = if is_direct(scope) {
        let parts = [
            scope.source_id.clone(),
            scope.page_key.clone(),
            report.to_string(),
            period.start.to_string(),
            period.end.to_string(),
        ];
        let parts = parts.map(|part| encode_component(&part)).join("/");
        let page = report_fact_hash(scope.tool, scope.product_id);
        format!("{page}/report/{parts}")
    } else {
        page_fact_hash(scope.tool, scope.product_id, &scope.page_key)
    };
    format!("{}#{hash}", gate_path(project, GateSlug::Evaluation))
}

fn range(period: &ReportFactPeriod) -> String {
    let (start, end) = (fmt_date(Some(period.start)), fmt_date(Some(period.end)));
    format!("{start} — {end}")
}

fn delta(value: Option<&str>, percent: Option<&str>) -> String {
    let signed = |amount: &str| {
        let sign = if number(amount) > 0.0 { "+" } else { "" };
        format!("{sign}{}", fmt(Some(amount)))
    };
    match (value, percent) {
        (None, _) => "—".into(),
        (Some(value), None) => signed(value),
        (Some(value), Some(percent)) => format!("{} ({} %)", signed(value), signed(percent)),
    }
}

fn format_metric(value: Option<&str>, unit: Option<&str>) -> String {
    match (value, unit.filter(|unit| !unit.is_empty())) {
        (Some(_), Some(unit)) => {
            let unit = if unit == "RUB" { "₽" } else { unit };
            format!("{} {unit}", fmt(value))
        }
        _ => fmt(value),
    }
}

/// A campaign keeps its place while its data changes.
fn identity(row: &CampaignReportComparison) -> String {
    let scope = &row.scope;
    format!(
        "{:?}",
        (
            (
                &scope.source_id,
                scope.tool,
                &scope.page_key,
                &scope.page_url
            ),
            (row.period.start, row.period.end),
            (row.plan_id, row.forecast_id, row.report_id),
        )
    )
}

#[component]
pub fn ReportPlanForecast(
    project: Uuid,
    rows: Memo<Vec<CampaignReportComparison>>,
) -> impl IntoView {
    let empty = Memo::new(move |_| rows.with(Vec::is_empty));
    move || {
        if empty.get() {
            return view! { <p class="text-ink-muted">{tc("empty")}</p> }.into_any();
        }
        view! {
            <div class="flex w-full min-w-0 flex-col gap-3">
                <For each=move || rows.get() key=identity let:row>
                    <CampaignComparison project rows row />
                </For>
            </div>
        }
        .into_any()
    }
}

#[component]
fn CampaignComparison(
    project: Uuid,
    rows: Memo<Vec<CampaignReportComparison>>,
    row: CampaignReportComparison,
) -> impl IntoView {
    let key = identity(&row);
    let (scope, forecast) = (row.scope.clone(), row.forecast_id);
    let row = Memo::new(move |shown: Option<&CampaignReportComparison>| {
        rows.with(|rows| rows.iter().find(|row| identity(row) == key).cloned())
            .or_else(|| shown.cloned())
            .unwrap_or_else(|| row.clone())
    });
    let changes = Memo::new(move |_| row.with(|row| row.changes.clone()));
    // Linking a change leaves the rest of the card as it is.
    let facts = Memo::new(move |_| {
        let mut row = row.get();
        row.changes.clear();
        row
    });
    let changed = Memo::new(move |_| changes.with(|changes| !changes.is_empty()));
    let product = scope.product_id;
    view! {
        <article class="flex min-w-0 flex-col gap-2 rounded-lg border border-line p-3 text-xs">
            {move || campaign(project, facts.get())}
            {move || changed.get().then(|| view! { <DecisionHistory project product forecast changes /> })}
        </article>
    }
}

fn campaign(project: Uuid, row: CampaignReportComparison) -> impl IntoView {
    let open = use_open_target(project);
    let scope = row.scope;
    let tool = t(&format!("evaluation.tools.{}.label", scope.tool.as_str()));
    let page = if scope.page_name == scope.page_url {
        scope.page_url.clone()
    } else {
        format!("{} · {}", scope.page_name, scope.page_url)
    };
    let plan = row.plan_at.map(|at| {
        let text = tca("planAt", &[("date", &fmt_date_time(&at))]);
        view! { <span title=row.plan_id.map(|id| id.to_string())>{text}</span> }
    });
    let product = scope.product_id;
    let forecast = row.forecast_at.map(|at| {
        let id = row.forecast_id.map(|id| id.to_string()).unwrap_or_default();
        let show = move |_| {
            open.run(NavTarget {
                page: TargetPage::Gate(GateSlug::Forecasting),
                selector: format!("#campaign-forecast-{id}"),
                hash: None,
                parent: None,
                product,
            });
        };
        view! {
            <button type="button" class=LINKS title=row.forecast_plan_id.map(|id| id.to_string()) on:click=show>
                {tca("forecastAt", &[("date", &fmt_date_time(&at))])}
            </button>
        }
    });
    let report = row.report_id.map(|id| {
        let name = row.report_name.clone().filter(|name| !name.is_empty());
        view! {
            <A href=source_href(project, &scope, id, &row.period) attr:title=id.to_string() attr:class=LINKS>
                {name.unwrap_or_else(|| tc("factSource"))}
            </A>
        }
    });
    let summary = match (&row.goal_binding, &row.goal) {
        (Some(binding), goal) => Some(goal_summary(binding, goal.is_some()).into_any()),
        (None, Some(_)) => None,
        (None, None) => Some(
            view! { <p class="text-ink-muted">{t("evaluation.directGoal.noSelection")}</p> }
                .into_any(),
        ),
    };
    let intervals = row
        .goal
        .map(|goal| goal_intervals(project, goal, &row.goal_sources, &scope));
    view! {
        <h5 class="text-sm font-semibold">
            {row.campaign_name}{" · "}{tool}{" ·"}{" "}{range(&row.period)}
        </h5>
        <p class="break-all text-ink-muted">{page}</p>
        <div class="flex flex-wrap gap-x-4 gap-y-1">{plan}{forecast}{report}</div>
        {comparison_metrics(row.metrics)}
        {summary}
        {intervals}
    }
}

fn comparison_metrics(metrics: Vec<CampaignReportMetric>) -> impl IntoView {
    const COLUMNS: [&str; 6] = [
        "metric",
        "plan",
        "forecast",
        "fact",
        "planChange",
        "forecastChange",
    ];
    let head = COLUMNS.map(|column| {
        let class = if column == "metric" { CELL } else { NUMBER };
        view! { <th scope="col" class=class>{tc(&format!("columns.{column}"))}</th> }
    });
    let rows = metrics.into_iter().map(|row| {
        let spend = row.metric == ReportFactMetric::AdSpend;
        let value =
            |value: Option<&str>, unit: Option<&str>| format_metric(value, unit.filter(|_| spend));
        let plan = match row.plan_reason {
            Some(reason) => t(&format!("evaluation.approved.reasons.{}", reason.as_str())),
            None => delta(row.plan_difference.as_deref(), row.plan_percent.as_deref()),
        };
        let forecast = match row.forecast_reason {
            Some(reason) => tc(&format!("reason.{}", reason.as_str())),
            None => delta(
                row.forecast_difference.as_deref(),
                row.forecast_percent.as_deref(),
            ),
        };
        view! {
            <tr class="border-t border-line">
                <th scope="row" class=format!("{CELL} font-normal")>
                    {t(&format!("reports.sections.dynamics.metric.{}", row.metric.as_str()))}
                </th>
                <td class=NUMBER>{value(row.plan.as_deref(), row.plan_unit.as_deref())}</td>
                <td class=NUMBER>{value(row.forecast.as_deref(), row.forecast_unit.as_deref())}</td>
                <td class=NUMBER>{value(row.fact.as_deref(), Some(&row.unit))}</td>
                <td class=NUMBER>{plan}</td>
                <td class=NUMBER>{forecast}</td>
            </tr>
        }
    });
    view! {
        <div class="overflow-x-auto">
            <table class="w-full">
                <thead><tr>{head.collect_view()}</tr></thead>
                <tbody>{rows.collect_view()}</tbody>
            </table>
        </div>
    }
}

/// The product goal chosen for the campaign, as it was then.
fn goal_summary(binding: &SavedGoalBinding, assessed: bool) -> impl IntoView + use<> {
    let snapshot = &binding.snapshot;
    let saved = &snapshot.goal;
    let metric = saved.metric.map_or("null", |metric| metric.as_str());
    let version = tca(
        "goalVersion",
        &[
            ("metric", &t(&format!("forecasting.goal.metric.{metric}"))),
            ("version", &saved.version.to_string()),
        ],
    );
    let description = snapshot.description.clone().filter(|text| !text.is_empty());
    let fields = [
        ("budget", &snapshot.budget),
        ("allowedCost", &snapshot.allowed_cost),
        ("plannedSales", &snapshot.planned_sales),
    ];
    let fields = fields.into_iter().filter_map(|(field, value)| {
        let value = fmt(Some(value.as_deref()?));
        let label = t(&format!("startingPoint.productGoal.fields.{field}"));
        Some(view! { <p>{label}{": "}{value}</p> })
    });
    let whole = (!assessed).then(|| {
        let text = tca(
            "whole",
            &[
                ("plan", &fmt(saved.target.as_deref())),
                ("fact", "—"),
                ("result", &tc("reason.no_fact")),
            ],
        );
        view! { <p>{text}</p> }
    });
    let at = binding.selected_at;
    view! {
        <section class="border-t border-line pt-2">
            <p>{version}{" "}{"· "}<time datetime=at.to_rfc3339()>{fmt_date_time(&at)}</time></p>
            {description.map(|text| view! { <p>{text}</p> })}
            {fields.collect_view()}
            {whole}
        </section>
    }
}

fn goal_intervals(
    project: Uuid,
    goal: ForecastGoalAssessment,
    sources: &[GoalIntervalSource],
    scope: &ReportFactScope,
) -> impl IntoView + use<> {
    const COLUMNS: [&str; 7] = [
        "period", "minimum", "fact", "change", "complete", "status", "source",
    ];
    let schedule = &goal.schedule;
    let metric = t(&format!(
        "forecasting.goal.metric.{}",
        schedule.metric.as_str()
    ));
    let result = |result: &str| tc(&format!("result.{result}"));
    let whole = tca(
        "whole",
        &[
            ("plan", &fmt(Some(&schedule.total))),
            ("fact", &fmt(goal.total_actual.as_deref())),
            ("result", &result(goal.total_result.as_str())),
        ],
    );
    let intervals = schedule.interval_days.map(|_| {
        let result = result(goal.interval_result.as_str());
        view! { <p>{tca("intervalResult", &[("result", &result)])}</p> }
    });
    let head = COLUMNS.map(|column| {
        let title = if column == "source" {
            tc("factSource")
        } else {
            tc(&format!("columns.{column}"))
        };
        view! { <th scope="col" class=CELL>{title}</th> }
    });
    let version = schedule.version.to_string();
    let rows = goal.intervals.iter().map(|row| {
        let source = sources.iter().find(|source| {
            source.period.start == row.period.start
                && Some(source.period.end) == row.complete_through
        });
        let status = format!("forecasting.planContext.status.{}", row.status.as_str());
        view! {
            <tr class="border-t border-line">
                <th scope="row" class=format!("{CELL} font-normal")>{range(&row.period)}</th>
                <td class=CELL>{fmt(Some(&row.minimum))}</td>
                <td class=CELL>{fmt(row.actual.as_deref())}</td>
                <td class=CELL>{delta(row.difference.as_deref(), None)}</td>
                <td class=CELL>{fmt_date(row.complete_through)}</td>
                <td class=CELL>{t(&status)}</td>
                <td class=CELL>{interval_evidence(project, scope, source)}</td>
            </tr>
        }
    });
    view! {
        <section class="flex min-w-0 flex-col gap-1 border-t border-line pt-2">
            <h6 class="font-semibold">
                {tca("goalVersion", &[("metric", &metric), ("version", &version)])}
            </h6>
            <p>{whole}</p>
            {intervals}
            <div class="overflow-x-auto">
                <table class="w-full">
                    <thead><tr>{head.collect_view()}</tr></thead>
                    <tbody>{rows.collect_view()}</tbody>
                </table>
            </div>
        </section>
    }
}

fn interval_evidence(
    project: Uuid,
    scope: &ReportFactScope,
    source: Option<&GoalIntervalSource>,
) -> AnyView {
    let Some(source) = source.cloned() else {
        return "—".into_any();
    };
    let id = source.report_id;
    let href = source_href(project, scope, id, &source.period);
    view! {
        <div title=id.to_string()>
            <A href=href attr:class=LINKS>
                {source.source}
            </A>
            <div>{source.basis.coverage}</div>
            <div>{fmt_date_time(&source.checked_at)}</div>
        </div>
    }
    .into_any()
}

/// The changes made after the forecast, and linking another one to it.
#[component]
fn DecisionHistory(
    project: Uuid,
    product: Option<Uuid>,
    forecast: Option<Uuid>,
    changes: Memo<Vec<ForecastReportChange>>,
) -> impl IntoView {
    let queries = StoredValue::new_local(use_api_queries().ok());
    let open = use_open_target(project);
    let picked = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let parts = move |linked: bool| {
        Memo::new(move |_| {
            changes.with(|changes| {
                let changes = changes.iter().filter(|change| change.linked == linked);
                changes.cloned().collect::<Vec<_>>()
            })
        })
    };
    let (linked, available) = (parts(true), parts(false));
    let more = Memo::new(move |_| available.with(|changes| !changes.is_empty()));
    let link = move |_| {
        let (Some(queries), Some(forecast_id)) = (queries.get_value(), forecast) else {
            return;
        };
        let (Some(key), Ok(iteration_id)) = (
            queries.cache.project_key(Some(project)),
            picked.get_untracked().parse::<Uuid>(),
        ) else {
            return;
        };
        pending.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            let body = LinkForecastChange {
                forecast_id,
                iteration_id,
                product_id: product,
            };
            let answer = queries.api().link_forecast_change(project, &body).await;
            if answer.is_ok() && queries.cache.is_current(key.session.epoch) {
                queries.report_changed(key);
            }
            // Nothing is left to update once the campaign is gone.
            pending.try_set(false);
            match answer {
                Ok(()) => drop(picked.try_set(String::new())),
                Err(failure) => drop(error.try_set(Some(error_message(&failure)))),
            }
        });
    };
    let scope = if product.is_some() {
        "product"
    } else {
        "company"
    };
    let change = move |change: ForecastReportChange| {
        let id = change.id;
        let show = move |_| {
            open.run(NavTarget {
                page: TargetPage::Gate(GateSlug::Evaluation),
                selector: format!("#evaluation-iteration-{id}"),
                hash: None,
                parent: Some(format!(
                    "section[data-gate-scope=\"{scope}\"] [data-evaluation-block=\"journal\"]"
                )),
                product,
            });
        };
        let metric = t(&format!("{JOURNAL}.targetMetrics.{}", change.metric));
        let status = t(&format!("{JOURNAL}.iterationStatuses.{}", change.status));
        view! {
            <div class="flex flex-col gap-1">
                <button type="button" class=LINKS on:click=show>
                    {fmt_date(Some(change.change_date))}{" · "}{change.after}
                </button>
                <p>{metric}{" ·"}{" "}{status}{" ·"}{" "}{fmt_date(change.check_date)}</p>
                {(!change.outcome.is_empty()).then(|| view! { <p>{change.outcome}</p> })}
            </div>
        }
    };
    let select = NodeRef::<html::Select>::new();
    use_controlled_select(select, Signal::derive(move || picked.get()).into());
    let options = move || {
        let changes = available.get().into_iter();
        changes
            .map(|change| {
                let text = utf16_prefix(&change.after, 120);
                view! {
                    <option value=change.id.to_string()>
                        {fmt_date(Some(change.change_date))}{" · "}{text}
                    </option>
                }
            })
            .collect_view()
    };
    view! {
        <section class="border-t border-line pt-2 flex flex-col gap-2">
            <h6 class="font-semibold">{t(&format!("{JOURNAL}.title"))}</h6>
            {move || linked.get().into_iter().map(change).collect_view()}
            {move || more.get().then(|| view! {
                <div class="flex flex-wrap gap-2">
                    <select node_ref=select aria-label=t(&format!("{JOURNAL}.form.title"))
                        class="min-w-0 max-w-full rounded border border-line bg-surface p-1"
                        on:change=move |event| picked.set(event_target_value(&event))>
                        <option value="">{t("evaluation.approved.unlinked")}</option>
                        {options}
                    </select>
                    <button class="text-brand underline" type="button" on:click=link
                        disabled=move || picked.with(String::is_empty) || pending.get()>
                        {t(&format!("{JOURNAL}.form.save"))}
                    </button>
                </div>
            })}
            {move || error.get().map(|message| view! { <p class="text-status-problem">{message}</p> })}
        </section>
    }
}

/// JavaScript's `slice(0, length)`, which counts UTF-16 units.
fn utf16_prefix(text: &str, length: usize) -> String {
    let mut units = 0;
    text.chars()
        .take_while(|character| {
            units += character.len_utf16();
            units <= length
        })
        .collect()
}
