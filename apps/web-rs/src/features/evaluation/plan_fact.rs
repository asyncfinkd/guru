//! «План и прогноз», report facts and comparable periods of an evaluation tool.

use guru_contracts::{
    EvalImportMetric, EvalObservationView, EvalPlanLine, EvalPlanLinkInput, EvalToolData,
    EvaluationDataView, EvaluationTool, GateSlug, Uuid,
};
use guru_ui::{Disclosure, use_controlled_select};
use leptos::html;
use leptos::leptos_dom::helpers::event_target_value;
use leptos::prelude::*;
use leptos_router::components::A;

use super::format::{fmt, fmt_date, percent};
use crate::features::navigator::open_target::{
    NavTarget, TargetPage, id_selector, use_open_target_with_selection_error,
};
use crate::features::starting_point::company::error_message;
use crate::features::traffic::{latest, ui::gate_path};
use crate::i18n::{Options, t, ta, translate_value};
use crate::queries::use_api_queries;

type Data = Memo<Option<EvaluationDataView>>;

const NOTE: &str = "text-xs text-ink-muted";
const CELL: &str = "px-2 py-1.5";
const CARD: &str = "flex flex-col gap-2 rounded-md border border-line px-3 py-2 text-xs";
const DISCLOSURE: &str = "rounded-md border border-line";
const SUMMARY: &str = "cursor-pointer px-3 py-2 text-xs font-medium";
const SOURCE_LINK: &str = "rounded-lg border border-line px-2 py-1";
const SOURCES: [GateSlug; 5] = [
    GateSlug::StartingPoint,
    GateSlug::Analytics,
    GateSlug::TrafficReadiness,
    GateSlug::Implementation,
    GateSlug::Forecasting,
];

fn plan(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("evaluation.active.plan.{key}"), args)
}

fn compare(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("evaluation.active.compare.{key}"), args)
}

fn tool_name(tool: EvaluationTool) -> String {
    t(&format!("evaluation.tools.{}.name", tool.as_str()))
}

fn metric_label(metric: EvalImportMetric) -> String {
    t(&format!("evaluation.active.metrics.{}", metric.as_str()))
}

fn display(value: Option<&str>, unit: &str) -> String {
    match value {
        None => compare("noData", &[]),
        Some(value) if unit.is_empty() => fmt(Some(value)),
        Some(value) => format!("{} {unit}", fmt(Some(value))),
    }
}

fn fallback(text: &str, key: &str) -> String {
    if text.is_empty() {
        plan(key, &[])
    } else {
        text.into()
    }
}

fn plan_name(line: &EvalPlanLine) -> &str {
    if line.campaign_name.is_empty() {
        &line.key
    } else {
        &line.campaign_name
    }
}

fn line_text(line: &EvalPlanLine) -> String {
    let status = if line.launch_status.is_empty() {
        plan("noStatus", &[])
    } else {
        plan(&format!("launchStatuses.{}", line.launch_status), &[])
    };
    plan(
        "line",
        &[
            ("name", plan_name(line)),
            ("status", &status),
            ("budget", &fallback(&line.budget, "noBudget")),
            ("key", &line.key),
        ],
    )
}

#[component]
pub fn PlanSection(
    project: Uuid,
    product: Option<Uuid>,
    tool: EvaluationTool,
    data: Data,
    state: Memo<Option<EvalToolData>>,
) -> impl IntoView {
    let lines = Memo::new(move |_| {
        data.with(|data| {
            data.iter()
                .flat_map(|data| &data.plans)
                .filter(|line| line.tool == tool)
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let observations = Memo::new(move |_| {
        state.with(|state| {
            state
                .iter()
                .flat_map(|state| &state.observations)
                .filter(|observation| {
                    tool != EvaluationTool::YandexRsya
                        || observation.plan_key.is_some()
                        || lines.with(|lines| {
                            lines
                                .iter()
                                .any(|line| Some(line.product_id) == observation.product_id)
                        })
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    view! {
        <For each=move || observations.get()
            key=|o| (o.campaign_id, o.period_start, o.period_end)
            children=move |o| {
                let key = (o.campaign_id, o.period_start, o.period_end);
                let observation = latest(move || observations.with(|rows| {
                    rows.iter()
                        .find(|o| (o.campaign_id, o.period_start, o.period_end) == key)
                        .cloned()
                }));
                view! { <PlanDetails project product tool data observation /> }
            }
        />
        {move || lines.with(|lines| lines.iter().map(|line| view! {
            <p class="text-xs" data-evaluation-plan-line=line.key.clone()>{line_text(line)}</p>
        }).collect_view())}
        <A href=gate_path(project, GateSlug::Implementation)
            attr:class="self-start text-xs font-medium underline underline-offset-2">
            {plan("open", &[])}
        </A>
    }
}

#[component]
fn PlanDetails(
    project: Uuid,
    product: Option<Uuid>,
    tool: EvaluationTool,
    data: Data,
    observation: Memo<EvalObservationView>,
) -> impl IntoView {
    let key = observation
        .with_untracked(|o| format!("plan:{}:{}:{}", o.campaign_id, o.period_start, o.period_end));
    let campaign = observation.with_untracked(|o| o.campaign_id);
    let options = Memo::new(move |_| {
        let own = observation.with(|o| o.product_id);
        data.with(|data| {
            data.iter()
                .flat_map(|data| &data.plans)
                .filter(|line| Some(line.product_id) == own)
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let select = NodeRef::<html::Select>::new();
    let value = move || observation.with(|o| o.plan_key.clone().unwrap_or_default());
    use_controlled_select(select, value.into());
    let queries = StoredValue::new_local(use_api_queries());
    let change = move |event| {
        let next = event_target_value(&event);
        if let Some(select) = select.get_untracked() {
            select
                .set_value(&observation.with_untracked(|o| o.plan_key.clone().unwrap_or_default()));
        }
        let Ok(queries) = queries.get_value() else {
            return;
        };
        busy.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            let input = EvalPlanLinkInput {
                approved_version_id: None,
                campaign_id: campaign,
                plan_key: (!next.is_empty()).then_some(next),
                remove_approved: None,
                tool,
            };
            match queries
                .api()
                .set_evaluation_plan_link(project, &input)
                .await
            {
                Ok(()) => {
                    if let Some(key) = queries.cache.project_key(Some(project)) {
                        queries.evaluation_changed(key);
                    }
                    if let Some(key) = queries.cache.company_product_key(Some(project), product) {
                        queries.evaluation_data.fetch(key).await;
                    }
                }
                Err(_) => {
                    // The plan-link handler shows the localized generic failure.
                    error.try_set(Some(t("errors.generic")));
                }
            }
            busy.try_set(false);
        });
    };
    view! {
        <Disclosure preference=key class_name=DISCLOSURE attr:data-evaluation-plan=campaign.to_string()>
            <summary class=SUMMARY>{plan("details", &[])}</summary>
            <div class="flex flex-col gap-2 border-t border-line px-3 py-2 text-xs">
                <p>{move || observation.with(|o| o.plan_reason.map_or_else(
                    || plan("confirmed", &[]),
                    |reason| plan(&format!("reasons.{}", reason.as_str()), &[]),
                ))}</p>
                <Show when=move || options.with(|options| !options.is_empty())>
                    <label class="flex flex-col gap-1 font-medium">
                        {plan("link", &[])}
                        <select node_ref=select disabled=move || busy.get() on:change=change
                            class="rounded-md border border-line bg-surface px-2 py-1.5 text-sm">
                            <option value="">{plan("noLink", &[])}</option>
                            {move || options.with(|options| options.iter().map(|line| view! {
                                <option value=line.key.clone()>{plan(
                                    "option", &[("name", plan_name(line)), ("key", &line.key)]
                                )}</option>
                            }).collect_view())}
                        </select>
                    </label>
                </Show>
                <Show when=move || busy.get()><p class=NOTE>{plan("saving", &[])}</p></Show>
                {move || error.get().map(|message| view! {
                    <p role="alert" class="text-xs text-danger">{message}</p>
                })}
                <p>{plan("forecastNone", &[])}</p>
                <p>{plan("notHistorical", &[])}</p>
                <p class="flex flex-wrap gap-2">
                    {SOURCES.into_iter().map(|gate| {
                        if let (GateSlug::Forecasting, Some(product)) = (gate, product) {
                            return view! {
                                <ProductForecastSource project product label=plan("sources.forecasting", &[]) />
                            }.into_any();
                        }
                        view! {
                            <A href=gate_path(project, gate) attr:class=SOURCE_LINK>
                                {plan(&format!("sources.{}", gate.as_str()), &[])}
                            </A>
                        }.into_any()
                    }).collect_view()}
                </p>
            </div>
        </Disclosure>
    }
}

#[component]
pub(super) fn ProductForecastSource(project: Uuid, product: Uuid, label: String) -> impl IntoView {
    let error = RwSignal::new(None::<String>);
    let report = Callback::new(move |failure: Option<guru_api_client::ApiError>| {
        error.try_set(Some(
            failure
                .as_ref()
                .map_or_else(|| t("forecasting.scope.unavailable"), error_message),
        ));
    });
    let open = use_open_target_with_selection_error(project, Some(report));
    let target = NavTarget {
        page: TargetPage::Gate(GateSlug::Forecasting),
        selector: id_selector("summary"),
        hash: Some("summary".into()),
        parent: None,
        product: Some(product),
    };
    let href = target.href(project, Some(product));
    view! {
        <A href=href attr:class=SOURCE_LINK on:click=move |event| {
            if event.button() != 0 || event.meta_key() || event.ctrl_key() || event.shift_key() || event.alt_key() {
                return;
            }
            event.prevent_default();
            error.set(None);
            open.run(target.clone());
        }>{label}</A>
        {move || error.get().map(|message| view! { <span role="alert" class="text-danger">{message}</span> })}
    }
}

#[component]
pub fn FactCard(o: EvalObservationView, tool: EvaluationTool) -> impl IntoView {
    let title = plan(
        "cardTitle",
        &[("tool", &tool_name(tool)), ("campaign", &o.campaign)],
    );
    let product = o
        .product_id
        .map_or_else(|| plan("unattributed", &[]), |id| id.to_string());
    let details = plan(
        "cardMeta",
        &[
            ("start", &fmt_date(Some(o.period_start))),
            ("end", &fmt_date(Some(o.period_end))),
            ("currency", &fallback(&o.currency, "noCurrency")),
            ("zone", &fallback(&o.time_zone, "noZone")),
            ("kind", &plan(&format!("kinds.{}", o.kind), &[])),
            ("product", &product),
        ],
    );
    let source = plan(
        "cardSource",
        &[
            ("source", &fallback(&o.source, "noSource")),
            (
                "id",
                if o.external_id.is_empty() {
                    "—"
                } else {
                    &o.external_id
                },
            ),
            (
                "definition",
                &fallback(&o.conversion_definition, "noDefinition"),
            ),
        ],
    );
    let partial = partial_period(&o);
    let goals = o
        .direct_api
        .unwrap_or_default()
        .then(|| direct_goal_facts(&o, false));
    let metric_table = metric_table(&o, false);
    view! {
        <article class=CARD data-evaluation-fact=o.campaign_id.to_string()>
            <h5 class="text-sm font-medium">{title}</h5>
            <p class=NOTE>{details}</p>
            <p class=NOTE>{source}</p>
            {partial}
            {metric_table}
            {goals}
        </article>
    }
}

fn partial_period(o: &EvalObservationView) -> Option<impl IntoView + use<>> {
    o.requested_period_end.map(|end| {
        view! {
            <p class=NOTE>{ta("evaluation.partialDirectPeriod", &[
                ("through", &fmt_date(Some(o.period_end))), ("end", &fmt_date(Some(end)))
            ])}</p>
        }
    })
}

pub(super) fn columns() -> Vec<String> {
    translate_value("evaluation.active.compare.columns", Options::default())
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|column| column.as_str().map(str::to_owned))
        .collect()
}

pub(super) fn metric_table(o: &EvalObservationView, with_plan: bool) -> impl IntoView + use<> {
    let labels = columns();
    let headers: Vec<_> = labels
        .into_iter()
        .enumerate()
        .filter_map(|(i, label)| (with_plan || i == 0 || i == 2).then_some(label))
        .collect();
    let currency = o.currency.clone();
    let rows = o.rows.iter().map(|r| {
        let unit = match r.metric {
            EvalImportMetric::Spend | EvalImportMetric::ActualRevenue => fallback(&currency, "noCurrency"),
            _ => {
                let key = format!("evaluation.active.compare.units.{}", r.metric.as_str());
                let value = t(&key);
                if value == key { compare("units.other", &[]) } else { value }
            }
        };
        let fact = display(r.fact.as_deref(), "");
        let relative = r.relative.as_deref().map(|relative| {
            let percent = percent(Some(relative));
            format!(" ({})", display(percent.as_deref(), "%"))
        });
        view! {
            <tr class="border-b border-line last:border-0">
                <th scope="row" class="px-2 py-1.5 font-normal">
                    {metric_label(r.metric)} {" "}<small class="text-ink-muted">{unit}</small>
                </th>
                {with_plan.then(|| view! { <td class=CELL>{display(r.plan.as_deref(), "")}</td> })}
                <td class=CELL>{fact}</td>
                {with_plan.then(|| view! { <td class=CELL>{display(r.absolute.as_deref(), "")}{relative}</td> })}
            </tr>
        }
    }).collect_view();
    view! {
        <div class="overflow-x-auto">
            <table class="w-full text-left text-xs">
                <thead><tr class="border-b border-line text-ink-muted uppercase">
                    {headers.into_iter().map(|label| view! {
                        <th scope="col" class="px-2 py-1.5 font-medium">{label}</th>
                    }).collect_view()}
                </tr></thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
}

pub(super) fn direct_goal_facts(
    o: &EvalObservationView,
    show_campaign: bool,
) -> impl IntoView + use<> {
    let goal = o.selected_goal.as_ref();
    let source = goal.map_or_else(
        || t("evaluation.directGoal.noSelection"),
        |goal| {
            ta(
                "evaluation.directGoal.source",
                &[
                    ("counter", &goal.result.selection.counter_id),
                    ("goal", &goal.result.selection.goal_id),
                    ("model", &goal.result.attribution),
                ],
            )
        },
    );
    let cpa = goal.and_then(|goal| goal.cpa.as_deref());
    let cpa = match cpa {
        Some(cpa) => format!("{} {}", fmt(Some(cpa)), o.currency),
        None => fmt(None),
    };
    let metrics = [
        ("all", fmt(o.metrics.get("conversions").map(String::as_str))),
        (
            "conversions",
            fmt(goal.and_then(|goal| goal.result.conversions.as_deref())),
        ),
        ("cpa", cpa),
    ];
    view! {
        <section class="flex flex-col gap-1 rounded-md border border-line p-2 text-xs">
            {show_campaign.then(|| view! {
                <h5 class="font-medium">
                    {o.campaign.clone()}{" · "}{fmt_date(Some(o.period_start))}{" —"}{" "}{fmt_date(Some(o.period_end))}
                </h5>
            })}
            <p class="font-medium">{t("evaluation.directGoal.title")}</p>
            <p>{source}</p>
            <dl class="grid grid-cols-2 gap-2 sm:grid-cols-3">
                {metrics.into_iter().map(|(key, value)| view! {
                    <div><dt>{t(&format!("evaluation.directGoal.{key}"))}</dt>
                    <dd class="font-medium tabular-nums">{value}</dd></div>
                }).collect_view()}
            </dl>
        </section>
    }
}

#[component]
pub fn CompareSection(state: Memo<Option<EvalToolData>>) -> impl IntoView {
    view! {
        {move || state.with(|state| state.as_ref().map(|state| {
            let tool = state.tool;
            let totals = state.totals.iter().map(|row| {
                let metrics = row.metrics.iter().map(|metric| {
                    let unit = match metric.metric {
                        EvalImportMetric::Spend => row.currency.clone(),
                        _ => compare("units.other", &[]),
                    };
                    format!(
                        "{}: {}",
                        metric_label(metric.metric),
                        display(metric.value.as_deref(), &unit),
                    )
                }).collect::<Vec<_>>().join("; ");
                let line = compare("totalLine", &[
                    ("start", &fmt_date(Some(row.period_start))),
                    ("end", &fmt_date(Some(row.period_end))),
                    ("metrics", &metrics),
                    ("revenue", &display(row.revenue.as_deref(), &row.currency)),
                    ("profit", &display(row.profit.as_deref(), &row.currency)),
                    ("romi", &display(percent(row.romi.as_deref()).as_deref(), "%")),
                ]);
                view! { <p class="text-xs" data-evaluation-total="true">
                    <strong>{compare("total", &[("tool", &tool_name(tool))])}</strong> {" "} {line}
                </p> }
            }).collect_view();
            view! { {totals} }
        }))}
        <For each=move || state.with(|state| {
            state.as_ref().map(|state| state.observations.clone()).unwrap_or_default()
        })
            key=|o| (o.campaign_id, o.period_start, o.period_end)
            children=move |o| {
                let key = (o.campaign_id, o.period_start, o.period_end);
                let observation = latest(move || state.with(|state| {
                    state.as_ref()?.observations.iter()
                        .find(|o| (o.campaign_id, o.period_start, o.period_end) == key)
                        .cloned()
                }));
                view! { <CompareCard observation /> }
            }
        />
        <p class=NOTE>{compare("empty", &[])}</p>
    }
}

#[component]
fn CompareCard(observation: Memo<EvalObservationView>) -> impl IntoView {
    let (campaign, period) = observation.with_untracked(|o| {
        (
            o.campaign_id.to_string(),
            format!("{}:{}", o.period_start, o.period_end),
        )
    });
    let dynamics = format!("plan-fact:{campaign}:{period}");
    let finance = format!("finance:{campaign}:{period}");
    view! {
        <div class=CARD data-evaluation-observation=campaign>
            {move || observation.with(partial_period)}
            {move || observation.with(|o| metric_table(o, true))}
            {move || observation.with(|o| o.selected_goal.is_some().then(|| direct_goal_facts(o, false)))}
            <Disclosure preference=dynamics class_name=DISCLOSURE>
                <summary class=SUMMARY>{compare("dynamics", &[])}</summary>
                <div class="flex flex-col gap-1 border-t border-line px-3 py-2">
                    {move || observation.with(|o| match &o.dynamics {
                        None => view! { <p>{compare("dynamicsNone", &[])}</p> }.into_any(),
                        Some(previous) => {
                            view! {
                                <p>
                                    {fmt_date(Some(previous.period_start))}{" —"}{" "}
                                    {fmt_date(Some(previous.period_end))}
                                </p>
                                {previous.metrics.iter().map(|metric| view! {
                                    <p>{compare("dynamicsLine", &[
                                        ("metric", &metric_label(metric.metric)),
                                        ("absolute", &display(metric.absolute.as_deref(), "")),
                                        ("relative", &display(percent(metric.relative.as_deref()).as_deref(), "%")),
                                    ])}</p>
                                }).collect_view()}
                            }.into_any()
                        }
                    })}
                </div>
            </Disclosure>
            <Disclosure preference=finance class_name=DISCLOSURE>
                <summary class=SUMMARY>{compare("finance", &[])}</summary>
                <div class="flex flex-col gap-1 border-t border-line px-3 py-2">
                    {move || observation.with(|o| {
                        let finance = &o.finance;
                        let money = |value: &Option<String>| display(value.as_deref(), &o.currency);
                        view! {
                            <p>{compare("financeLine1", &[
                                ("revenue", &money(&finance.revenue)),
                                ("orders", &display(finance.orders.as_deref(), &compare("units.other", &[]))),
                                ("gross", &money(&finance.gross)),
                                ("profit", &money(&finance.profit)),
                            ])}</p>
                            <p>{compare("financeLine2", &[
                                ("cpa", &money(&finance.cpa)),
                                ("cac", &money(&finance.cac)),
                                ("roas", &display(finance.roas.as_deref(), &compare("units.times", &[]))),
                                ("drr", &display(percent(finance.drr.as_deref()).as_deref(), "%")),
                                ("romi", &display(percent(finance.romi.as_deref()).as_deref(), "%")),
                            ])}</p>
                            <p class=NOTE>{compare("financeNote", &[])}</p>
                        }
                    })}
                </div>
            </Disclosure>
        </div>
    }
}
