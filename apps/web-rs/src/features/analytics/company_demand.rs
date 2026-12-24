//! Gate 1 «Спрос · Компания» (docs/domain/01-gates-0-2.md): the company
//! keywords with six metrics and the confirmed Wordstat frequency, CSV export,
//! file import and totals. Port of `analytics/company-demand.tsx`.

use std::{collections::HashMap, future::Future};

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{
    CompanyDemand, DemandImportInput, DemandKeywordInput, DemandMetricInput, DemandRemoveInput,
    DemandRow, Metric, Uuid, WordstatInput,
};
use guru_ui::{
    Alert, Button, ButtonVariant, Disclosure, Skeleton, use_auto_grow, use_controlled_select,
};
use js_sys::{Reflect, Uint8Array};
use leptos::{ev::SubmitEvent, html, prelude::*};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use super::demand_sort::use_demand_sort;
use super::demand_view::{DemandSort, demand_csv, demand_file_name, sort_rows};
use super::keyed_rows::KeyedRows;
use super::unit_economics_view::download;
use super::wordstat_frequency::{FrequencyReadout, WordstatEditor, WordstatSave};
use crate::features::starting_point::company::{error_message, ta};
use crate::features::starting_point::keyword_csv::{csv_rows, is_spreadsheet};
use crate::forms::serial_save::{Serial, js_trim};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

const METRICS: [Metric; 6] = [
    Metric::Vol,
    Metric::QueryCount,
    Metric::ForecastClicks,
    Metric::ClickPrice,
    Metric::Bid,
    Metric::ForecastBudget,
];

const GRID: &str =
    "grid grid-cols-[minmax(12rem,2fr)_repeat(6,minmax(7rem,1fr))_2rem] gap-2 items-start";

fn td(key: &str) -> String {
    t(&format!("analytics.demand.{key}"))
}

fn td_args(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("analytics.demand.{key}"), args)
}

/// What React keeps in the block itself: it survives a failed read, which
/// replaces the content with an alert.
#[derive(Clone, Copy)]
struct Block {
    project: Uuid,
    queries: StoredValue<ApiQueries, LocalStorage>,
    serial: Serial,
    copy: RwSignal<String>,
    new_word: RwSignal<String>,
    feedback: RwSignal<String>,
    error: RwSignal<Option<ApiError>>,
}

/// The answer of every write is the whole block; the other blocks refetch.
fn apply(queries: &ApiQueries, project: Uuid, next: CompanyDemand) {
    if let Some(key) = queries.cache.project_key(Some(project)) {
        queries.company_demand_saved(key, next);
    }
}

impl Block {
    /// Queue a write. Its error is shown above the table, never at the control.
    /// The task outlives the block, so it holds no handle that it must read.
    fn run(
        self,
        request: impl Future<Output = Result<CompanyDemand, ApiError>> + 'static,
        done: impl FnOnce() + 'static,
    ) {
        let Self { project, error, .. } = self;
        let queries = self.queries.get_value();
        self.serial.run(async move {
            error.try_set(None);
            match request.await {
                Ok(next) => apply(&queries, project, next),
                Err(failure) => {
                    error.try_set(Some(failure));
                    if let Some(key) = queries.cache.project_key(Some(project)) {
                        queries.invalidate_project(key);
                    }
                }
            }
            done();
        });
    }

    fn save_metric(self, key: String, metric: Metric, value: String) {
        let api = self.queries.get_value().api();
        let request = async move {
            let body = DemandMetricInput { key, metric, value };
            api.set_company_demand_metric(self.project, &body).await
        };
        self.run(request, || ());
    }

    fn save_wordstat(self, key: String, (observation, finish): WordstatSave) {
        let api = self.queries.get_value().api();
        let request = async move {
            let body = WordstatInput {
                key,
                observation: observation?,
            };
            api.set_company_wordstat(self.project, &body).await
        };
        self.run(request, move || {
            finish.try_run(Ok(()));
        });
    }

    fn remove(self, key: String) {
        let api = self.queries.get_value().api();
        let request = async move {
            let body = DemandRemoveInput { key };
            api.remove_company_demand_keyword(self.project, &body).await
        };
        self.run(request, || ());
    }

    /// «+ Добавить слово» reports its result, also an error, beside the button.
    fn add(self) {
        let Self {
            project,
            new_word,
            feedback,
            error,
            ..
        } = self;
        let value = js_trim(&new_word.get_untracked()).to_owned();
        feedback.set(String::new());
        let queries = self.queries.get_value();
        self.serial.run(async move {
            error.try_set(None);
            let body = DemandKeywordInput { value };
            match queries
                .api()
                .add_company_demand_keyword(project, &body)
                .await
            {
                Ok(next) => {
                    apply(&queries, project, next);
                    new_word.try_set(String::new());
                    feedback.try_set(td_args("added", &[("phrase", &body.value)]));
                }
                Err(failure) => {
                    feedback.try_set(error_message(&failure));
                }
            }
        });
    }

    fn import(self, file: web_sys::File) {
        let api = self.queries.get_value().api();
        let request = async move {
            let file_name = file.name();
            let rows = read_table(&api, &file).await?;
            let body = DemandImportInput { file_name, rows };
            api.import_company_demand(self.project, &body).await
        };
        self.run(request, || ());
    }

    fn copy_all(self, words: Vec<String>) {
        let copy = self.copy;
        leptos::task::spawn_local(async move {
            copy.try_set(if write_clipboard(&words.join("\n")).await {
                td_args("copied", &[("count", &words.len().to_string())])
            } else {
                td("copyFailed")
            });
        });
    }
}

/// The rows of a CSV file, or of the first sheet of an XLS or XLSX file.
pub(super) async fn read_table(
    api: &ApiClient,
    file: &web_sys::File,
) -> Result<Vec<Vec<String>>, ApiError> {
    if is_spreadsheet(&file.name()) {
        let bytes = JsFuture::from(file.array_buffer())
            .await
            .map_err(unreadable)?;
        let table = api.spreadsheet_rows(Uint8Array::new(&bytes).to_vec());
        Ok(table.await?.rows)
    } else {
        let text = JsFuture::from(file.text()).await.map_err(unreadable)?;
        Ok(csv_rows(&text.as_string().unwrap_or_default()))
    }
}

/// A file the browser cannot read shows the generic text.
fn unreadable(_: JsValue) -> ApiError {
    ApiError::Transport {
        message: "file".into(),
    }
}

pub(super) async fn write_clipboard(text: &str) -> bool {
    // Outside a secure context the browser has no clipboard at all.
    let clipboard = Reflect::get(&window().navigator(), &"clipboard".into())
        .ok()
        .and_then(|clipboard| clipboard.dyn_into::<web_sys::Clipboard>().ok());
    match clipboard {
        Some(clipboard) => JsFuture::from(clipboard.write_text(text)).await.is_ok(),
        None => false,
    }
}

#[component]
pub fn CompanyDemandBlock(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let demand = queries
        .company_demand
        .observe(move || cache.project_key(Some(project)));
    let project_query = queries
        .project
        .observe(move || cache.project_key(Some(project)));
    let name = Signal::derive(move || project_query.data().map(|p| p.name).unwrap_or_default());
    let block = Block {
        project,
        queries: StoredValue::new_local(queries),
        serial: Serial::new(),
        copy: RwSignal::default(),
        new_word: RwSignal::default(),
        feedback: RwSignal::default(),
        error: RwSignal::new(None),
    };
    let phase = Memo::new(move |_| {
        if demand.error().is_some() {
            0
        } else if demand.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || demand.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <Skeleton class_name="h-40 w-full" /> }.into_any(),
        _ => {
            let data = Memo::new(move |previous: Option<&CompanyDemand>| {
                demand.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <Demand block name data /> }.into_any()
        }
    })
    .into_any()
}

#[component]
fn Demand(block: Block, name: Signal<String>, data: Memo<CompanyDemand>) -> impl IntoView {
    let project = block.project;
    let file = NodeRef::<html::Input>::new();
    let headers = StoredValue::new(
        std::iter::once(td("keyword"))
            .chain(METRICS.map(|metric| td(&format!("metrics.{}", metric.as_str()))))
            .collect::<Vec<_>>(),
    );
    let empty = Memo::new(move |_| data.with(|d| d.rows.is_empty()));
    let last = Memo::new(move |_| data.with(|d| d.last_import.clone()));
    let has_unmatched = Memo::new(move |_| {
        last.with(|last| last.as_ref().is_some_and(|last| !last.unmatched.is_empty()))
    });
    let export = move |_| {
        let csv = headers.with_value(|h| data.with_untracked(|d| demand_csv(h, &d.rows)));
        let file = demand_file_name(&name.get_untracked(), &project.to_string());
        let _ = download(&file, &format!("\u{feff}{csv}"), "text/csv;charset=utf-8");
    };
    let copy_all = move |_| {
        block.copy_all(data.with_untracked(|d| d.rows.iter().map(|r| r.phrase.clone()).collect()))
    };
    let on_file = move |_| {
        let Some(input) = file.get_untracked() else {
            return;
        };
        let chosen = input.files().and_then(|files| files.get(0));
        input.set_value("");
        if let Some(chosen) = chosen {
            block.import(chosen);
        }
    };
    let last_import = move || {
        last.get().map(|last| {
            let applied = last.applied.to_string();
            let text = if last.unmatched.is_empty() {
                td_args("lastImport", &[("applied", &applied)])
            } else {
                let count = last.unmatched.len().to_string();
                td_args(
                    "lastImportUnmatched",
                    &[("applied", &applied), ("count", &count)],
                )
            };
            view! { <small class="text-xs text-ink-muted">{text}</small> }
        })
    };
    let unmatched = move || last.get().map(|last| last.unmatched).unwrap_or_default();
    view! {
        <div class="flex flex-col gap-3 text-sm">
            <div>
                <h3 class="font-medium">{td("title")}</h3>
                <p class="mt-1 text-xs text-ink-muted">{td("noteList")}</p>
                <p class="text-xs text-ink-muted">{td("noteReady")}</p>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <Button variant=ButtonVariant::Secondary attr:disabled=move || empty.get() on:click=export>{td("export")}</Button>
                <Button variant=ButtonVariant::Secondary on:click=move |_| {
                    if let Some(input) = file.get_untracked() { input.click(); }
                }>{td("import")}</Button>
                <Button variant=ButtonVariant::Secondary attr:disabled=move || empty.get() on:click=copy_all>{td("copy")}</Button>
                <input node_ref=file type="file" accept=".csv,.xls,.xlsx,text/csv,text/plain" hidden on:change=on_file />
                {move || Some(block.copy.get()).filter(|copy| !copy.is_empty())
                    .map(|copy| view! { <small class="text-xs text-ink-muted">{copy}</small> })}
                {last_import}
            </div>
            {move || block.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            {move || has_unmatched.get().then(|| view! {
                <Disclosure preference="company-demand:CompanyDemandBlock" class_name="rounded-lg border border-line px-3 py-2 text-xs">
                    <summary class="cursor-pointer">
                        {move || td_args("unmatched", &[("count", &unmatched().len().to_string())])}
                    </summary>
                    <div class="mt-2 flex flex-wrap gap-1">
                        {move || unmatched().into_iter().map(|u| {
                            let row = if u.row == 0 { "—".to_owned() } else { u.row.to_string() };
                            view! {
                                <span class="rounded border border-line px-2 py-0.5">
                                    {if u.phrase.is_empty() { td_args("unmatchedRow", &[("row", &row)]) } else { u.phrase }}
                                </span>
                            }
                        }).collect_view()}
                    </div>
                    <p class="mt-2 text-ink-muted">{td("unmatchedNote")}</p>
                </Disclosure>
            })}
            {move || data.with(|d| (!d.duplicates.is_empty()).then(|| d.duplicates.join(", "))).map(|list| view! {
                <p class="text-xs text-ink-muted">{td_args("duplicates", &[("list", &list)])}</p>
            })}
            <Rows block headers data />
            <form class="flex flex-wrap items-end gap-2" on:submit=move |event: SubmitEvent| {
                event.prevent_default();
                block.add();
            }>
                <label class="flex flex-col gap-1 text-xs text-ink-muted">
                    {td("newKeyword")}
                    <input class="h-10 w-72 rounded-lg border border-line bg-surface px-3 text-sm text-ink"
                        autocomplete="off" placeholder=td("newPlaceholder")
                        prop:value=move || block.new_word.get()
                        on:input=move |event| block.new_word.set(event_target_value(&event)) />
                </label>
                <Button variant=ButtonVariant::Secondary attr:r#type="submit">{td("add")}</Button>
                <small role="status" class="text-xs text-ink-muted">{move || block.feedback.get()}</small>
            </form>
            <div class="overflow-x-auto">
                <div class=format!("{GRID} min-w-[60rem] rounded-lg bg-canvas px-3 py-2 font-medium")>
                    <span>{td("total")}</span>
                    {move || data.with(|d| d.totals.clone()).into_iter().map(|total| {
                        let class = if total.label == "—" { "text-ink-faint" } else { "" };
                        view! { <span class=class>{total.label}</span> }
                    }).collect_view()}
                    <span></span>
                </div>
            </div>
        </div>
    }
}

#[component]
fn Rows(
    block: Block,
    headers: StoredValue<Vec<String>>,
    data: Memo<CompanyDemand>,
) -> impl IntoView {
    let (sort, set_sort) = use_demand_sort(block.project);
    let select = NodeRef::<html::Select>::new();
    use_controlled_select(
        select,
        Signal::derive(move || sort.get().as_str().to_owned()).into(),
    );
    let by_key = Memo::new(move |_| {
        data.with(|d| {
            d.rows
                .iter()
                .map(|row| (row.key.clone(), row.clone()))
                .collect::<HashMap<_, _>>()
        })
    });
    let order = Memo::new(move |_| {
        data.with(|d| {
            sort_rows(&d.rows, sort.get())
                .into_iter()
                .map(|row| row.key.clone())
                .collect::<Vec<_>>()
        })
    });
    let empty = Memo::new(move |_| order.with(Vec::is_empty));
    let rows = KeyedRows::new(order);
    view! {
        <Disclosure preference="company-demand:CompanyDemandRows" class_name="rounded-lg border border-line">
            <summary class="cursor-pointer px-3 py-2 font-medium">
                {move || td_args("showRows", &[("count", &order.with(Vec::len).to_string())])}
            </summary>
            <div class="border-t border-line px-3 py-3">
                <label class="mb-3 flex flex-col gap-1 text-xs text-ink-muted sm:w-96">
                    {td("sort")}
                    <select node_ref=select class="h-9 rounded-lg border border-line bg-surface px-2 text-sm text-ink"
                        on:change=move |event| set_sort.run(DemandSort::parse(&event_target_value(&event)))>
                        <option value="none">{td("sortNone")}</option>
                        <option value="desc">{td("sortDesc")}</option>
                        <option value="asc">{td("sortAsc")}</option>
                    </select>
                </label>
                <div class="overflow-x-auto">
                    <div class="min-w-[60rem]">
                        <div class=format!("{GRID} pb-2 text-xs text-ink-muted")>
                            {headers.get_value().into_iter().map(|header| view! { <span>{header}</span> }).collect_view()}
                            <span></span>
                        </div>
                        <For each=move || rows.mounted() key=|key| key.clone() let:key>
                            <Row block headers by_key rows key />
                        </For>
                        {move || empty.get().then(|| view! { <p class="py-2 text-ink-muted">{td("empty")}</p> })}
                    </div>
                </div>
            </div>
        </Disclosure>
    }
}

#[component]
fn Row(
    block: Block,
    headers: StoredValue<Vec<String>>,
    by_key: Memo<HashMap<String, DemandRow>>,
    rows: KeyedRows,
    key: String,
) -> impl IntoView {
    let id = key.clone();
    let row = Memo::new(move |previous: Option<&Option<DemandRow>>| {
        by_key
            .with(|rows| rows.get(&id).cloned())
            .or_else(|| previous.cloned().flatten())
    });
    let phrase = Memo::new(move |_| {
        row.with(|row| row.as_ref().map(|r| r.phrase.clone()).unwrap_or_default())
    });
    let frequency = Memo::new(move |_| row.with(|r| r.as_ref().and_then(|r| r.frequency.clone())));
    let node = rows.row(key.clone());
    let key = StoredValue::new(key);
    let cells = METRICS
        .into_iter()
        .enumerate()
        .map(|(i, metric)| {
            let value = Memo::new(move |_| {
                row.with(|row| {
                    row.as_ref()
                        .and_then(|row| row.values.get(i).cloned())
                        .unwrap_or_default()
                })
            });
            let header = headers.with_value(|headers| headers[i + 1].clone());
            let save = move |value: String| {
                let key = key.get_value();
                if rows.editable(&key) {
                    block.save_metric(key, metric, value);
                }
            };
            view! { <MetricCell label=Signal::derive(move || format!("{} · {header}", phrase.get())) value save=Callback::new(save) /> }
        })
        .collect_view();
    let remove = move || td_args("remove", &[("phrase", &phrase.get())]);
    view! {
        <div node_ref=node class=format!("{GRID} border-t border-line py-2")>
            <div class="py-2 break-words">
                <span>{move || phrase.get()}</span>
                <FrequencyReadout frequency
                    intent=Signal::derive(move || row.with(|r| r.as_ref().and_then(|r| r.intent)))
                    relevance=Signal::derive(move || row.with(|r| r.as_ref().and_then(|r| r.relevance))) />
                <WordstatEditor phrase_key=key.get_value() frequency
                    save=Callback::new(move |save| block.save_wordstat(key.get_value(), save)) />
            </div>
            {cells}
            <button type="button" class="mt-1 h-8 w-8 rounded-lg text-ink-muted hover:bg-canvas hover:text-ink"
                aria-label=remove title=remove on:click=move |_| block.remove(key.get_value())>
                "×"
            </button>
        </div>
    }
}

/// One metric value; saved on blur when it changed. Only a new server value
/// replaces what was typed.
#[component]
fn MetricCell(
    #[prop(into)] label: Signal<String>,
    value: Memo<String>,
    save: Callback<String>,
) -> impl IntoView {
    let draft = RwSignal::new(value.get_untracked());
    Effect::watch(
        move || value.get(),
        move |value, _, _| draft.set(value.clone()),
        false,
    );
    let node = NodeRef::<html::Textarea>::new();
    use_auto_grow(node, Signal::derive(move || draft.get()).into());
    let blur = move |_| {
        // A cell blurred by its own removal has no value any more.
        if let (Some(next), Some(value)) = (draft.try_get_untracked(), value.try_get_untracked())
            && next != value
        {
            save.run(next);
        }
    };
    view! {
        <textarea node_ref=node rows="1" aria-label=move || label.get() maxlength="64"
            class="min-h-10 w-full resize-none overflow-hidden rounded-lg border border-line bg-surface px-2 py-2 text-sm"
            prop:value=move || draft.get()
            on:input=move |event| draft.set(event_target_value(&event))
            on:blur=blur />
    }
}
