//! «Семантика страницы»: the page's search queries (its SEO «Ключевые слова»).
//! Port of `PageSemanticsSection` and `ImportDialog` in
//! `site-audit-semantics.tsx`. Picking queries of a product comes with the
//! first product page (G01Bf).

use std::{cell::RefCell, rc::Rc, time::Duration};

use guru_contracts::{
    DemandRow, SemanticKeyword, SemanticMetrics, SemanticsFile, SemanticsImport,
    SemanticsImportMode, SemanticsInput, SemanticsPageInput, SemanticsPreview, SiteAudit,
};
use guru_ui::{Alert, Disclosure};
use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};
use leptos::portal::Portal;
use leptos::{ev, html, prelude::*};

use super::state::{Saver, ts, ts_args, use_audit};
use super::view::semantics_file_name;
use crate::features::analytics::company_demand::{read_table, write_clipboard};
use crate::features::analytics::demand_view::demand_csv;
use crate::features::analytics::unit_economics_view::download;
use crate::forms::{blur::on_leave, serial_save::js_trim};

const TOOL: &str = "rounded border border-line px-2 py-1 text-xs hover:bg-surface-muted";
const METRICS: [&str; 7] = [
    "vol",
    "query_count",
    "forecast_clicks",
    "click_price",
    "bid",
    "forecast_budget",
    "traffic_volume",
];

fn tm(key: &str) -> String {
    ts(&format!("semantics.{key}"))
}

fn tm_args(key: &str, args: &[(&str, &str)]) -> String {
    ts_args(&format!("semantics.{key}"), args)
}

/// The values in the order of `METRICS`.
fn metrics(of: Option<&SemanticMetrics>) -> [String; 7] {
    let value = |read: fn(&SemanticMetrics) -> &Option<String>| {
        of.and_then(|of| read(of).clone()).unwrap_or_default()
    };
    [
        value(|m| &m.vol),
        value(|m| &m.query_count),
        value(|m| &m.forecast_clicks),
        value(|m| &m.click_price),
        value(|m| &m.bid),
        value(|m| &m.forecast_budget),
        value(|m| &m.traffic_volume),
    ]
}

fn metrics_line(of: Option<&SemanticMetrics>) -> String {
    let shown = METRICS.iter().zip(metrics(of));
    shown
        .filter(|(_, value)| !js_trim(value).is_empty())
        .map(|(name, value)| format!("{}: {value}", tm(&format!("metrics.{name}"))))
        .collect::<Vec<_>>()
        .join(" · ")
}

#[derive(Clone, Debug, PartialEq)]
struct Row {
    id: u32,
    value: String,
}

struct State {
    rows: Vec<Row>,
    next_id: u32,
    /// A query is being typed in.
    editing: bool,
    /// What the server has.
    confirmed: Vec<String>,
    /// What was typed and is not confirmed yet.
    draft: Option<Vec<String>>,
    writes: u32,
    latest: Option<(u32, Vec<String>)>,
    timer: Option<TimeoutHandle>,
}

/// The queries of one page. Like the Tilda codes, a typed query is also saved
/// when the page has gone before the pause ends.
#[derive(Clone)]
struct Editor {
    page: Rc<str>,
    saver: Saver,
    state: Rc<RefCell<State>>,
    rows: RwSignal<Vec<Row>>,
    failed: RwSignal<bool>,
}

fn saved_values(audit: &SiteAudit, page: &str) -> Vec<String> {
    keywords_of(audit, page)
        .iter()
        .map(|keyword| keyword.value.clone())
        .collect()
}

fn keywords_of<'a>(audit: &'a SiteAudit, page: &str) -> &'a [SemanticKeyword] {
    let of = audit.semantics.iter().find(|entry| entry.page == page);
    of.map_or(&[], |entry| &entry.keywords)
}

impl Editor {
    fn new(page: Rc<str>, saver: Saver, saved: Vec<String>) -> Self {
        let editor = Self {
            page,
            saver,
            state: Rc::new(RefCell::new(State {
                rows: Vec::new(),
                next_id: 0,
                editing: false,
                confirmed: saved.clone(),
                draft: None,
                writes: 0,
                latest: None,
                timer: None,
            })),
            rows: RwSignal::new(Vec::new()),
            failed: RwSignal::new(false),
        };
        editor.replace(saved);
        editor
    }

    /// New rows with these values.
    fn replace(&self, values: Vec<String>) {
        let mut state = self.state.borrow_mut();
        let first = state.next_id;
        state.next_id += values.len() as u32;
        let rows = (first..).zip(values);
        state.rows = rows.map(|(id, value)| Row { id, value }).collect();
        let rows = state.rows.clone();
        drop(state);
        self.rows.try_set(rows);
    }

    /// Other saved queries arrived.
    fn saved(&self, values: Vec<String>) {
        let mut state = self.state.borrow_mut();
        state.confirmed = values.clone();
        let busy = state.editing || state.draft.is_some();
        drop(state);
        if !busy {
            self.replace(values);
        }
    }

    fn commit(&self) {
        let mut state = self.state.borrow_mut();
        if let Some(timer) = state.timer.take() {
            timer.clear();
        }
        if state.draft.is_none() {
            return;
        }
        let values: Vec<String> = state.rows.iter().map(|row| row.value.clone()).collect();
        if state
            .latest
            .as_ref()
            .is_some_and(|(_, sent)| *sent == values)
        {
            return;
        }
        if state.latest.is_none() && values == state.confirmed {
            state.draft = None;
            drop(state);
            self.failed.try_set(false);
            return;
        }
        state.draft = Some(values.clone());
        state.writes += 1;
        let write = state.writes;
        state.latest = Some((write, values.clone()));
        drop(state);
        self.failed.try_set(false);
        let body = SemanticsInput {
            keywords: values.clone(),
            page: self.page.to_string(),
        };
        let editor = self.clone();
        self.saver.save_then(
            async move |api, project| api.set_page_semantics(project, &body).await,
            move |answer| {
                let mut state = editor.state.borrow_mut();
                if state.latest.as_ref().is_none_or(|(of, _)| *of != write) {
                    return;
                }
                state.latest = None;
                let Some(audit) = answer else {
                    drop(state);
                    editor.failed.try_set(true);
                    return;
                };
                let saved = saved_values(audit, &editor.page);
                state.confirmed = saved.clone();
                if state.draft.as_ref() == Some(&values) {
                    state.draft = None;
                    let editing = state.editing;
                    drop(state);
                    if !editing {
                        editor.replace(saved);
                    }
                }
            },
        );
    }

    fn change(&self, edit: impl FnOnce(&mut Vec<Row>)) {
        let mut state = self.state.borrow_mut();
        edit(&mut state.rows);
        state.draft = Some(state.rows.iter().map(|row| row.value.clone()).collect());
        let rows = state.rows.clone();
        drop(state);
        self.rows.set(rows);
    }

    fn change_later(&self, id: u32, value: String) {
        self.change(|rows| {
            if let Some(row) = rows.iter_mut().find(|row| row.id == id) {
                row.value = value;
            }
        });
        let editor = self.clone();
        let timer = set_timeout_with_handle(
            move || {
                editor.state.borrow_mut().timer = None;
                editor.commit();
            },
            Duration::from_millis(800),
        );
        if let Some(old) = std::mem::replace(&mut self.state.borrow_mut().timer, timer.ok()) {
            old.clear();
        }
    }

    /// The place of the empty row, which is added if there is none.
    fn blank(&self) -> usize {
        let mut state = self.state.borrow_mut();
        let blank = state
            .rows
            .iter()
            .position(|row| js_trim(&row.value).is_empty());
        if let Some(blank) = blank {
            return blank;
        }
        let id = state.next_id;
        state.next_id += 1;
        state.rows.push(Row {
            id,
            value: String::new(),
        });
        let rows = state.rows.clone();
        drop(state);
        self.rows.set(rows.clone());
        rows.len() - 1
    }
}

/// `name` is the page's title.
#[component]
pub fn PageSemantics(#[prop(into)] page: String, name: String) -> impl IntoView {
    let audit = use_audit();
    let page = StoredValue::new(page);
    let name = StoredValue::new(name);
    let keywords = audit.pick(move |data| page.with_value(|page| keywords_of(data, page).to_vec()));
    let values = Memo::new(move |_| {
        keywords.with(|all| all.iter().map(|kw| kw.value.clone()).collect::<Vec<_>>())
    });
    let editor = StoredValue::new_local(Editor::new(
        page.get_value().into(),
        audit.saver(),
        values.get_untracked(),
    ));
    let editor = move || editor.get_value();
    Effect::new(move |mounted: Option<()>| {
        let values = values.get();
        if mounted.is_some() {
            editor().saved(values);
        }
    });
    let rows = editor().rows;
    let failed = editor().failed;
    let notice = RwSignal::new(String::new());
    let pending = RwSignal::new(None::<(Vec<Vec<String>>, SemanticsPreview)>);
    let list = NodeRef::<html::Div>::new();
    let file = NodeRef::<html::Input>::new();

    let analyze = move |_| {
        let page = page.get_value();
        audit.saver().save(async move |api, project| {
            let body = SemanticsPageInput { page };
            api.analyze_page_semantics(project, &body).await
        });
    };
    let add = move |_| {
        let index = editor().blank();
        request_animation_frame(move || {
            let inputs = list
                .try_get_untracked()
                .flatten()
                .and_then(|list| list.query_selector_all("input").ok());
            if let Some(input) = inputs.and_then(|inputs| inputs.get(index as u32)) {
                use leptos::wasm_bindgen::JsCast;
                let _ = input.unchecked_into::<web_sys::HtmlElement>().focus();
            }
        });
    };
    let read = move |event: ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let file = input.files().and_then(|files| files.get(0));
        input.set_value("");
        let Some(file) = file else { return };
        notice.set(String::new());
        let saver = audit.saver();
        leptos::task::spawn_local(async move {
            let Ok(rows) = read_table(&saver.api(), &file).await else {
                notice.try_set(tm("readFailed"));
                return;
            };
            saver.report(None);
            let body = SemanticsFile { rows };
            let answer = saver
                .api()
                .preview_page_semantics_import(saver.project, &body)
                .await;
            match answer {
                Ok(preview) if preview.count == 0 => {
                    notice.try_set(tm("emptyFile"));
                }
                Ok(preview) => {
                    pending.try_set(Some((body.rows, preview)));
                }
                Err(error) => saver.report(Some(error)),
            }
        });
    };
    let export = move |_| {
        let mut headers = vec![tm("csv.phrase")];
        headers.extend(METRICS.iter().map(|name| tm(&format!("csv.{name}"))));
        let rows: Vec<DemandRow> = keywords.with_untracked(|all| {
            let row = |kw: &SemanticKeyword| DemandRow {
                frequency: None,
                intent: None,
                key: kw.key.clone(),
                phrase: kw.value.clone(),
                relevance: None,
                values: metrics(kw.metrics.as_ref()).to_vec(),
            };
            all.iter().map(row).collect()
        });
        let text = format!(
            "\u{feff}{}",
            demand_csv(&headers, rows.iter().map(|row| (&row.phrase, &row.values)))
        );
        let file = name.with_value(|name| semantics_file_name(name));
        let _ = download(&file, &text, "text/csv;charset=utf-8");
    };
    let copy = move |_| {
        let values = values.get_untracked();
        leptos::task::spawn_local(async move {
            notice.try_set(if write_clipboard(&values.join("\n")).await {
                tm_args("copied", &[("count", &values.len().to_string())])
            } else {
                tm("copyFailed")
            });
        });
    };
    let apply = move |mode: SemanticsImportMode| {
        let Some((rows, _)) = pending.get_untracked() else {
            return;
        };
        pending.set(None);
        editor().state.borrow_mut().editing = false;
        let page = page.get_value();
        audit.saver().save(async move |api, project| {
            let body = SemanticsImport { mode, page, rows };
            api.import_page_semantics(project, &body).await
        });
    };

    let ids = Memo::new(move |_| rows.with(|rows| rows.iter().map(|r| r.id).collect::<Vec<_>>()));
    let row = move |id: u32| {
        let value = Memo::new(move |previous: Option<&String>| {
            rows.with(|rows| {
                rows.iter()
                    .find(|row| row.id == id)
                    .map(|r| r.value.clone())
            })
            .or_else(|| previous.cloned())
            .unwrap_or_default()
        });
        let number = move || {
            ids.with(|ids| ids.iter().position(|of| *of == id))
                .map_or(0, |at| at + 1)
        };
        let keyword = Memo::new(move |_| {
            let value = value.get();
            keywords.with(|all| all.iter().find(|kw| kw.value == value).cloned())
        });
        let anchor = move || {
            keyword.with(|keyword| {
                let key = &keyword.as_ref()?.key;
                Some(page.with_value(|page| format!("semantics:{page}:{key}")))
            })
        };
        let detail = Memo::new(move |_| {
            keyword.with(|kw| metrics_line(kw.as_ref().and_then(|kw| kw.metrics.as_ref())))
        });
        let blur = move |event| {
            // A removed row keeps `editing`, as React ignores its blur.
            on_leave(&event, move |_| {
                let editor = editor();
                editor.state.borrow_mut().editing = false;
                editor.commit();
            });
        };
        let remove = move |_| {
            let editor = editor();
            editor.change(|rows| rows.retain(|row| row.id != id));
            editor.commit();
        };
        view! {
            <div id=anchor class="flex items-start gap-2">
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <input type="text" class="rounded-lg border border-line bg-surface px-2 py-1.5"
                        aria-label=move || tm_args("query", &[("n", &number().to_string())])
                        placeholder=tm("placeholder") maxlength="200" prop:value=value
                        on:focus=move |_| editor().state.borrow_mut().editing = true
                        on:input=move |event| editor().change_later(id, event_target_value(&event))
                        on:blur=blur />
                    {move || Some(detail.get()).filter(|detail| !detail.is_empty())
                        .map(|detail| view! { <small class="text-xs text-ink-faint">{detail}</small> })}
                </div>
                <button type="button" class="rounded border border-line px-1.5 py-1 text-ink-muted hover:text-ink"
                    aria-label=move || tm_args("remove", &[("query", &value.get())]) title=tm("removeShort")
                    on:click=remove>
                    "×"
                </button>
            </div>
        }
    };
    let empty = Memo::new(move |_| ids.with(Vec::is_empty));

    view! {
        <Disclosure preference=format!("semantics:{}:{}", page.get_value(), name.get_value())
            class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer items-center gap-3 px-3 py-2">
                <span class="font-medium">{tm("title")}</span>
                <span class="ml-auto rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted">
                    {move || values.with(Vec::len)}
                </span>
            </summary>
            <div class="flex flex-col gap-3 border-t border-line p-3">
                {move || failed.get().then(|| view! {
                    <Alert>
                        <p>{tm("saveFailed")}</p>
                        <button type="button" class=TOOL on:click=move |_| editor().commit()>{tm("retrySave")}</button>
                    </Alert>
                })}
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <div class="flex flex-wrap items-center gap-2">
                        <button type="button" class=TOOL on:click=analyze>{tm("analyze")}</button>
                    </div>
                    <div class="flex flex-wrap items-center gap-2">
                        <button type="button" class="rounded border border-line px-2 py-0.5 text-sm text-ink-muted hover:text-ink"
                            aria-label=tm("add") title=tm("add") on:click=add>
                            "+"
                        </button>
                        <button type="button" class=TOOL on:click=move |_| {
                            if let Some(file) = file.get_untracked() {
                                file.click();
                            }
                        }>{tm("import")}</button>
                        <button type="button" class=TOOL on:click=export>{tm("export")}</button>
                        <button type="button" class=TOOL on:click=copy>{tm("copy")}</button>
                        <input node_ref=file type="file" hidden aria-label=tm("file") on:change=read
                            accept=".csv,.xls,.xlsx,text/csv,application/vnd.ms-excel,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" />
                    </div>
                </div>
                <div node_ref=list class="flex flex-col gap-2">
                    <For each=move || ids.get() key=|id| *id children=row />
                </div>
                {move || empty.get().then(|| view! { <p class="text-xs text-ink-muted">{tm("empty")}</p> })}
                <span role="status" aria-live="polite" class="text-xs text-ink-muted">{notice}</span>
            </div>
        </Disclosure>
        {move || pending.with(|pending| pending.as_ref().map(|(_, preview)| preview.clone())).map(|preview| view! {
            <Portal>
                <ImportDialog name=name.get_value() preview=preview.clone()
                    on_cancel=Callback::new(move |()| pending.set(None)) on_pick=Callback::new(apply) />
            </Portal>
        })}
    }
}

/// «Семантика страницы · как применить N фраз?»
#[component]
fn ImportDialog(
    name: String,
    preview: SemanticsPreview,
    on_cancel: Callback<()>,
    on_pick: Callback<SemanticsImportMode>,
) -> impl IntoView {
    let node = NodeRef::<html::Dialog>::new();
    node.on_load(|dialog| {
        if !dialog.open() {
            let _ = dialog.show_modal();
        }
    });
    let mode = move |mode: SemanticsImportMode| {
        view! {
            <button type="button" on:click=move |_| on_pick.run(mode)
                class="flex flex-col items-start gap-1 rounded-lg border border-line p-3 text-left hover:bg-surface-muted">
                <strong class="text-sm">{tm(&format!("{}Mode", mode.as_str()))}</strong>
                <small class="text-xs text-ink-muted">{tm(&format!("{}ModeHint", mode.as_str()))}</small>
            </button>
        }
    };
    view! {
        <dialog node_ref=node aria-labelledby="page-semantics-import"
            class="m-auto w-full max-w-lg rounded-xl border border-line bg-surface p-5 text-ink backdrop:bg-black/30"
            on:cancel=move |event: ev::Event| {
                event.prevent_default();
                on_cancel.run(());
            }>
            <header class="flex items-start justify-between gap-3">
                <div>
                    <small class="text-xs font-medium tracking-wide text-ink-muted uppercase">{tm("import")}</small>
                    <h2 id="page-semantics-import" class="text-base font-semibold">
                        {tm_args("importTitle", &[("count", &preview.count.to_string())])}
                    </h2>
                </div>
                <button type="button" class="px-1 text-ink-muted hover:text-ink" aria-label=tm("close")
                    on:click=move |_| on_cancel.run(())>
                    "×"
                </button>
            </header>
            <p class="mt-2 text-sm">{tm(if preview.guru_format { "formatGuru" } else { "formatExternal" })}</p>
            <p class="mt-1 text-xs text-ink-muted">{tm_args("importNote", &[("name", &name)])}</p>
            <div class="mt-3 grid gap-2 sm:grid-cols-2">
                {[SemanticsImportMode::Add, SemanticsImportMode::Replace].map(mode)}
            </div>
            <footer class="mt-4 flex justify-end">
                <button type="button" class="rounded border border-line px-3 py-1 text-sm" on:click=move |_| on_cancel.run(())>
                    {tm("cancel")}
                </button>
            </footer>
        </dialog>
    }
}
