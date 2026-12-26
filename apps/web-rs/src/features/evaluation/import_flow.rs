//! The import of a report from a tool card or from «Дополнительный импорт и
//! история»: the file is read and recognised, «Проверка источника и
//! принадлежности» lets the user correct and confirm what was detected, then the
//! import is written. Port of `import-dialog.tsx`.

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{
    EvalImportEntryInput, EvalImportInput, EvalImportMeta, EvalImportMode, EvalImportPreview,
    EvalImportResult, EvalImportSheetInput, EvaluationTool, Uuid,
};
use guru_ui::Alert;
use js_sys::Uint8Array;
use leptos::{html, prelude::*};
use wasm_bindgen_futures::JsFuture;

use super::import_form::ReportForm;
use super::import_text::{failure_messages, kind, ti};
use crate::features::starting_point::company::error_message;
use crate::features::starting_point::keyword_csv::{csv_rows, csv_rows_with, is_spreadsheet};
use crate::i18n::{Options, translate};
use crate::queries::{ApiQueries, CompanyProductKey, use_api_queries};

pub(super) const BUTTON: &str =
    "self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50";
pub(super) const PRIMARY: &str =
    "rounded-lg bg-ink px-3 py-1.5 text-xs text-surface disabled:opacity-50";
pub(super) const NOTE: &str = "text-xs text-ink-muted";

/// The result line of an import: an error alert, else a polite status.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub error: bool,
    pub lines: Vec<String>,
}

impl Message {
    fn error(line: String) -> Self {
        Self {
            error: true,
            lines: vec![line],
        }
    }
}

#[component]
pub fn Notice(message: Message) -> impl IntoView {
    let body = message
        .lines
        .into_iter()
        .map(|line| view! { <span class="block">{line}</span> })
        .collect_view();
    if message.error {
        view! { <Alert>{body}</Alert> }.into_any()
    } else {
        view! {
            <p role="status" class="rounded-lg border border-line px-3 py-2 text-sm" data-evaluation-notice="true">
                {body}
            </p>
        }
        .into_any()
    }
}

/// The sheets of an uploaded file: XLSX and XLS through the server, text here.
pub(super) async fn read_import_file(
    api: &ApiClient,
    file: &web_sys::File,
) -> Result<Vec<EvalImportSheetInput>, ApiError> {
    let name = file.name();
    if is_spreadsheet(&name) {
        let bytes = JsFuture::from(file.array_buffer())
            .await
            .map_err(file_error)?;
        let bytes = Uint8Array::new(&bytes).to_vec();
        let sheets = api.spreadsheet_rows(bytes).await?.sheets.into_iter();
        let sheet = |sheet: guru_contracts::SpreadsheetSheet| EvalImportSheetInput {
            name: sheet.name,
            rows: sheet.rows,
        };
        return Ok(sheets.map(sheet).collect());
    }
    let text = JsFuture::from(file.text())
        .await
        .map_err(file_error)?
        .as_string()
        .unwrap_or_default();
    let rows = if name.to_lowercase().ends_with(".tsv") {
        csv_rows_with(&text, '\t')
    } else {
        csv_rows(&text)
    };
    Ok(vec![EvalImportSheetInput { name, rows }])
}

fn file_error(error: wasm_bindgen::JsValue) -> ApiError {
    ApiError::Transport {
        message: error.as_string().unwrap_or_default(),
    }
}

/// A read file with what was recognised in it.
#[derive(Clone, PartialEq)]
struct Pending {
    file_name: String,
    sheets: Vec<EvalImportSheetInput>,
    preview: EvalImportPreview,
}

/// What the control that picks a file needs.
#[derive(Clone, Copy)]
pub struct Trigger {
    pub pick: Callback<()>,
    pub busy: Signal<bool>,
    pub file_name: Signal<Option<String>>,
}

/// The scopes whose facts an import refreshes before it ends.
#[derive(Clone, Copy)]
pub struct Shown {
    pub project: Uuid,
    /// The company or the product of the card.
    pub product: Option<Uuid>,
    /// The product that the page shows.
    pub selected: Signal<Option<Uuid>>,
}

impl Shown {
    /// React waits for the refreshed answers before it reports the result.
    pub(super) async fn refreshed(self, queries: &ApiQueries) {
        let Some(project) = queries.cache.project_key(Some(self.project)) else {
            return;
        };
        let scope = |product_id| CompanyProductKey {
            project,
            product_id,
        };
        let data = queries.evaluation_data.fetch(scope(self.product));
        let selected = self.selected.try_get_untracked().flatten();
        let tools = queries.evaluation_tools.fetch(scope(selected));
        futures::join!(data, tools);
    }
}

#[derive(Clone, Copy)]
struct Flow {
    shown: Shown,
    entry: Option<EvaluationTool>,
    queries: StoredValue<ApiQueries, LocalStorage>,
    busy: RwSignal<Option<String>>,
    pending: RwSignal<Option<Pending>>,
    meta: RwSignal<Option<EvalImportMeta>>,
    mode: RwSignal<EvalImportMode>,
    message: RwSignal<Option<Message>>,
    file_name: RwSignal<Option<String>>,
}

impl Flow {
    fn body(self, file_name: String, sheets: Vec<EvalImportSheetInput>) -> EvalImportInput {
        let entry = |tool| EvalImportEntryInput {
            tool,
            product_id: self.shown.product,
        };
        EvalImportInput {
            entry: self.entry.map(entry),
            file_name,
            meta: None,
            mode: EvalImportMode::Skip,
            placement_confirmed: false,
            revision_confirmed: false,
            search_kind: None,
            sheets,
        }
    }

    /// The read file with the corrected fields.
    fn corrected(self) -> Option<EvalImportInput> {
        let pending = self.pending.get_untracked()?;
        Some(EvalImportInput {
            meta: self.meta.get_untracked(),
            mode: self.mode.get_untracked(),
            ..self.body(pending.file_name, pending.sheets)
        })
    }

    fn fail(self, error: &ApiError) {
        let message = Message::error(error_message(error));
        self.message.try_set(Some(message));
    }

    async fn commit(self, queries: ApiQueries, body: EvalImportInput) {
        self.busy.try_set(Some(ti("saving", &[])));
        let project = self.shown.project;
        let result = queries.api().commit_evaluation_import(project, &body).await;
        match result {
            Ok(result) => {
                if let Some(key) = queries.cache.project_key(Some(project)) {
                    queries.evaluation_imported(key, &result);
                }
                self.shown.refreshed(&queries).await;
                if let Some(message) = outcome(&body.file_name, &result) {
                    self.message.try_set(Some(message));
                }
                self.pending.try_set(None);
                self.meta.try_set(None);
            }
            Err(error) => self.fail(&error),
        }
        self.busy.try_set(None);
    }

    fn import(self) {
        if let Some(body) = self.corrected() {
            let queries = self.queries.get_value();
            leptos::task::spawn_local(self.commit(queries, body));
        }
    }

    fn open(self, file: web_sys::File) {
        self.message.set(None);
        self.pending.set(None);
        self.file_name.set(Some(file.name()));
        self.busy.set(Some(ti("reading", &[])));
        let mode = self.mode.get_untracked();
        let queries = self.queries.get_value();
        leptos::task::spawn_local(async move {
            let api = queries.api();
            let Ok(sheets) = read_import_file(&api, &file).await else {
                let message = Message::error(ti("unreadable", &[]));
                self.message.try_set(Some(message));
                self.busy.try_set(None);
                return;
            };
            let body = self.body(file.name(), sheets);
            match api
                .preview_evaluation_import(self.shown.project, &body)
                .await
            {
                // Recorded in the history as «Ошибка импорта».
                Ok(preview) if preview.failure.is_some() => {
                    self.commit(queries, EvalImportInput { mode, ..body }).await;
                }
                Ok(preview) => {
                    let meta = preview.report.as_ref().map(|report| report.meta.clone());
                    self.meta.try_set(meta);
                    self.mode.try_set(EvalImportMode::Skip);
                    self.pending.try_set(Some(Pending {
                        file_name: body.file_name,
                        sheets: body.sheets,
                        preview,
                    }));
                    self.busy.try_set(None);
                }
                Err(error) => {
                    self.fail(&error);
                    self.busy.try_set(None);
                }
            }
        });
    }

    fn recheck(self) {
        let Some(body) = self.corrected() else { return };
        self.busy.set(Some(ti("reading", &[])));
        let api = self.queries.get_value().api();
        leptos::task::spawn_local(async move {
            let project = self.shown.project;
            match api.preview_evaluation_import(project, &body).await {
                // As in React, a preview that was cancelled meanwhile comes back.
                Ok(preview) => {
                    self.pending.try_set(Some(Pending {
                        file_name: body.file_name,
                        sheets: body.sheets,
                        preview,
                    }));
                }
                Err(error) => self.fail(&error),
            }
            self.busy.try_set(None);
        });
    }
}

/// What a written import tells.
fn outcome(file: &str, result: &EvalImportResult) -> Option<Message> {
    let done = |key: &str, count: u64| {
        let count = Some(count as f64);
        let options = Options {
            count,
            ..Default::default()
        };
        translate(&format!("evaluation.imports.done.{key}"), options)
    };
    if let Some(failure) = &result.failure {
        let line = |message: String| ti("failed", &[("file", file), ("message", &message)]);
        return Some(Message {
            error: true,
            lines: failure_messages(failure).into_iter().map(line).collect(),
        });
    }
    let line = match (&result.structure, &result.outcome) {
        (Some(structure), _) if structure.unchanged => done("structureUnchanged", 0),
        (Some(structure), _) => done("structure", structure.changes),
        (None, Some(outcome)) => done(&kind(outcome), result.campaigns),
        (None, None) => return None,
    };
    Some(Message {
        error: false,
        lines: vec![line],
    })
}

#[component]
pub fn ImportFlow(
    shown: Shown,
    /// The tool card the import starts from; none for the shared import.
    #[prop(optional)]
    entry: Option<EvaluationTool>,
    /// The control that picks a file.
    trigger: Callback<Trigger, AnyView>,
) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let flow = Flow {
        shown,
        entry,
        queries: StoredValue::new_local(queries),
        busy: RwSignal::new(None),
        pending: RwSignal::new(None),
        meta: RwSignal::new(None),
        mode: RwSignal::new(EvalImportMode::Skip),
        message: RwSignal::new(None),
        file_name: RwSignal::new(None),
    };
    let input = NodeRef::<html::Input>::new();
    let busy = Signal::derive(move || flow.busy.with(Option::is_some));
    let control = trigger.run(Trigger {
        pick: Callback::new(move |()| {
            if let Some(input) = input.get_untracked() {
                input.click();
            }
        }),
        busy,
        file_name: flow.file_name.into(),
    });
    let pick = move |_| {
        let Some(input) = input.get_untracked() else {
            return;
        };
        let file = input.files().and_then(|files| files.get(0));
        input.set_value("");
        if let Some(file) = file {
            flow.open(file);
        }
    };
    let structure = Memo::new(move |_| {
        flow.pending
            .with(|pending| pending.as_ref()?.preview.structure.clone())
    });
    let report = Memo::new(move |_| {
        flow.pending
            .with(|pending| pending.as_ref()?.preview.report.clone())
    });
    let form = Memo::new(move |_| report.with(Option::is_some) && flow.meta.with(Option::is_some));
    view! {
        <div class="flex flex-col gap-2">
            <input node_ref=input type="file" hidden accept=".xlsx,.xls,.csv,.tsv,.txt"
                data-evaluation-file="true" on:change=pick />
            {control}
            {move || flow.busy.get().map(|busy| view! { <p role="status" class=NOTE>{busy}</p> })}
            {move || flow.message.get().map(|message| view! { <Notice message /> })}
            {move || structure.get().map(|structure| {
                let counts = &structure.counts;
                let text = ti("structure", &[
                    ("name", &structure.campaign.name),
                    ("id", &structure.campaign.id),
                    ("groups", &counts.groups.to_string()),
                    ("ads", &counts.ads.to_string()),
                    ("phrases", &counts.phrases.to_string()),
                ]);
                let note = if structure.unchanged { "structureUnchanged" } else { "structureUpdate" };
                view! {
                    <section class="flex flex-col gap-2 rounded-lg border border-line px-4 py-3"
                        data-evaluation-preview="true">
                        <h5 class="text-sm font-semibold">{ti("title", &[])}</h5>
                        <p class="text-xs">{text}</p>
                        <p class=NOTE>{ti(note, &[])}</p>
                        <span class="flex gap-2">
                            <button type="button" class=PRIMARY disabled=move || busy.get()
                                on:click=move |_| flow.import()>{ti("import", &[])}</button>
                            <button type="button" class=BUTTON
                                on:click=move |_| flow.pending.set(None)>{ti("cancel", &[])}</button>
                        </span>
                    </section>
                }
            })}
            <Show when=move || form.get()>
                <ReportForm project=shown.project report meta=flow.meta mode=flow.mode busy
                    recheck=Callback::new(move |()| flow.recheck())
                    import=Callback::new(move |()| flow.import())
                    cancel=Callback::new(move |()| {
                        flow.pending.set(None);
                        flow.meta.set(None);
                    }) />
            </Show>
        </div>
    }
    .into_any()
}
