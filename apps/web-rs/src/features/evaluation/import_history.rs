//! What the active card shows of its imports: «Последняя загрузка»,
//! «Дополнительный импорт и история» and «История импортов». Port of the import
//! parts of `active-card.tsx` and of `DirectGoalHistory`.

use guru_contracts::{EvalHistoryItem, EvaluationDataView, EvaluationTool, Uuid};
use guru_ui::{Disclosure, StatusKind, StatusPill};
use leptos::prelude::*;

use super::format::{fmt, fmt_date, fmt_date_time};
use super::import_flow::{BUTTON, ImportFlow, NOTE, Shown, Trigger};
use super::import_text::{history_type, ti};
use super::links::report_fact_hash;
use crate::i18n::{Options, t, ta, translate, translate_value};
use crate::queries::use_api_queries;

const CELL: &str = "px-2 py-1.5";

/// The imported data of the card's scope, once it has been read.
pub type Data = Memo<Option<EvaluationDataView>>;

fn status(item: &EvalHistoryItem) -> String {
    ti(&format!("status.{}", item.status.as_str()), &[])
}

/// «Импортировать отчёт» of the tool.
#[component]
pub fn ToolImport(shown: Shown, tool: EvaluationTool) -> impl IntoView {
    let trigger = Callback::new(move |trigger: Trigger| {
        view! {
            <button type="button" class=BUTTON disabled=move || trigger.busy.get()
                on:click=move |_| trigger.pick.run(()) data-evaluation-import=tool.as_str()>
                {t("evaluation.import")}
            </button>
        }
        .into_any()
    });
    view! { <ImportFlow shown entry=Some(tool) trigger /> }
}

#[component]
pub fn LastLoad(data: Data, tool: EvaluationTool) -> impl IntoView {
    let at = Memo::new(move |_| {
        data.with(|data| {
            let mut tools = data.as_ref()?.tools.iter();
            let own = tools.find(|own| own.tool == tool)?;
            own.last_import_at.filter(|_| own.loaded)
        })
    });
    move || {
        at.get().map(|at| {
            view! {
                <p class="flex flex-wrap items-center gap-2 text-xs" data-evaluation-loaded="true">
                    <StatusPill status=StatusKind::Ready label=ti("loaded", &[]) />
                    {ti("lastLoad", &[("at", &fmt_date_time(&at))])}
                </p>
            }
        })
    }
}

/// The shared import and the last 12 imports of the scope.
#[component]
pub fn ExtraImport(shown: Shown, data: Data) -> impl IntoView {
    let te = |key: &str| t(&format!("evaluation.active.extraImport.{key}"));
    let heads = translate_value(
        "evaluation.active.extraImport.columns",
        Options::default(),
    );
    let heads: Vec<_> = heads.as_array().into_iter().flatten().collect();
    let heads: Vec<String> = heads
        .into_iter()
        .filter_map(|head| head.as_str().map(str::to_owned))
        .collect();
    let columns = heads.len();
    let rows = Memo::new(move |_| {
        data.with(|data| {
            let history = data.iter().flat_map(|data| &data.history);
            history.take(12).cloned().collect::<Vec<_>>()
        })
    });
    let empty = Memo::new(move |_| rows.with(Vec::is_empty));
    let trigger = Callback::new(move |trigger: Trigger| {
        let named = move || {
            if trigger.file_name.with(Option::is_some) {
                StatusKind::Ready
            } else {
                StatusKind::NotStarted
            }
        };
        let label = move || {
            let name = trigger.file_name.get();
            name.unwrap_or_else(|| te("noFile"))
        };
        view! {
            <div class="flex flex-wrap items-end gap-3">
                <span class="flex flex-col gap-1 text-xs font-medium uppercase">
                    {te("file")}
                    <button type="button" class=BUTTON disabled=move || trigger.busy.get()
                        on:click=move |_| trigger.pick.run(())>{te("choose")}</button>
                </span>
                <StatusPill status=Signal::derive(named) label />
            </div>
        }
        .into_any()
    });
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-line px-4 py-3"
            data-evaluation-extra-import="true">
            <h5 class="text-sm font-semibold">{te("title")}</h5>
            <p class=NOTE>{te("lead")}</p>
            <ImportFlow shown entry=None::<EvaluationTool> trigger />
            <p class=NOTE>{te("note")}</p>
            <div class="overflow-x-auto">
                <table class="w-full text-left text-xs">
                    <thead>
                        <tr class="border-b border-line text-ink-muted uppercase">
                            {heads.into_iter().map(|head| view! {
                                <th scope="col" class="px-2 py-1.5 font-medium">{head}</th>
                            }).collect_view()}
                        </tr>
                    </thead>
                    <tbody>
                        <Show when=move || empty.get()>
                            <tr>
                                <td colspan=columns.to_string() class="px-2 py-1.5 text-ink-muted">{te("empty")}</td>
                            </tr>
                        </Show>
                        // A changed row keeps its place: the key is its content.
                        <For each=move || rows.get() key=|row| (row.id, row.status, row.campaigns.clone()) let:row>
                            <HistoryRow project=shown.project row />
                        </For>
                    </tbody>
                </table>
            </div>
        </section>
    }
}

#[component]
fn HistoryRow(project: Uuid, row: EvalHistoryItem) -> impl IntoView {
    let (id, file) = (row.id, row.file_name.clone());
    let queries = StoredValue::new_local(use_api_queries());
    let remove = move |_| {
        let question = ti("deleteConfirm", &[("file", &file)]);
        let Ok(queries) = queries.get_value() else {
            return;
        };
        if !window()
            .confirm_with_message(&question)
            .unwrap_or(false)
        {
            return;
        }
        // As in React, a refused removal is not shown.
        leptos::task::spawn_local(async move {
            let removed = queries.api().delete_evaluation_import(project, id).await;
            if let (Ok(()), Some(key)) = (removed, queries.cache.project_key(Some(project))) {
                queries.evaluation_changed(key);
            }
        });
    };
    let campaigns = row.campaigns.join(", ");
    view! {
        <tr class="border-b border-line last:border-0" data-evaluation-history=row.status.as_str()>
            <td class=CELL>{fmt_date_time(&row.created_at)}</td>
            <td class=CELL>{row.file_name.clone()}</td>
            <td class=CELL>{history_type(&row)}</td>
            <td class=CELL>{status(&row)}</td>
            <td class=CELL>{if campaigns.is_empty() { "—".to_owned() } else { campaigns }}</td>
            <td class=CELL>{format!("{} / {} / {}", row.groups, row.ads, row.phrases)}</td>
            <td class=CELL>
                <button type="button" class="text-xs underline" on:click=remove>{ti("delete", &[])}</button>
            </td>
        </tr>
    }
}

/// The imports of the tool and those that brought goals of «Директ» for it.
#[component]
pub fn ToolHistory(product: Option<Uuid>, data: Data, tool: EvaluationTool) -> impl IntoView {
    let mine = Memo::new(move |_| {
        data.with(|data| {
            let Some(data) = data else { return vec![] };
            let own = data.tools.iter().find(|own| own.tool == tool);
            let imports = own.map(|own| own.imports.as_slice()).unwrap_or_default();
            let history = data.history.iter().filter(|item| {
                imports.contains(&item.id)
                    || (item.tool == Some(tool) && !item.direct_goals.is_empty())
            });
            history.cloned().collect()
        })
    });
    let title = move || {
        let options = Options {
            count: Some(mine.with(Vec::len) as f64),
            ..Default::default()
        };
        translate("evaluation.active.history.title", options)
    };
    view! {
        <Disclosure id=format!("{}/history", report_fact_hash(tool, product))
            preference="active-card:ActiveCard" class_name="rounded-lg border border-line" open=true>
            <summary class="cursor-pointer px-3 py-2 text-sm font-medium">{title}</summary>
            <div class="border-t border-line px-3 py-2">
                {move || mine.with(|mine| if mine.is_empty() {
                    view! { <p class=NOTE>{t("evaluation.active.history.empty")}</p> }.into_any()
                } else {
                    view! {
                        <ul class="flex flex-col gap-1 text-xs">
                            {mine.iter().map(history_line).collect_view()}
                        </ul>
                    }.into_any()
                })}
            </div>
        </Disclosure>
    }
}

fn history_line(item: &EvalHistoryItem) -> impl IntoView + use<> {
    let line = ti(
        "historyLine",
        &[
            ("file", &item.file_name),
            ("at", &fmt_date_time(&item.created_at)),
            ("status", &status(item)),
        ],
    );
    let period = item.period_start.zip(item.period_end).map(|(start, end)| {
        let (start, end) = (fmt_date(Some(start)), fmt_date(Some(end)));
        ti("historyPeriod", &[("start", &start), ("end", &end)])
    });
    view! { <li>{line}{period}{direct_goal_history(item, "")}</li> }
}

/// The goals of «Директ» that an import brought, of one registered campaign or
/// of every one.
pub fn direct_goal_history(item: &EvalHistoryItem, campaign: &str) -> Option<AnyView> {
    let goals = item.direct_goals.iter();
    let own: Vec<_> = goals
        .filter(|goal| campaign.is_empty() || goal.selection.registry_campaign == campaign)
        .map(|goal| {
            let text = ta(
                "evaluation.directGoal.history",
                &[
                    ("date", &fmt_date_time(&item.created_at)),
                    ("start", &fmt_date(item.period_start)),
                    ("end", &fmt_date(item.period_end)),
                    ("campaign", &goal.selection.campaign),
                    ("goal", &goal.selection.goal_id),
                    ("model", &goal.attribution),
                    ("conversions", &fmt(goal.conversions.as_deref())),
                ],
            );
            view! { <li>{text}</li> }
        })
        .collect();
    (!own.is_empty()).then(|| {
        view! { <ul class="flex flex-col gap-1 text-xs text-ink-muted">{own}</ul> }.into_any()
    })
}
