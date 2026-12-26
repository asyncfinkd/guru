//! XLSX preview and confirmation for «Поисковые запросы» and «Эффективность».

use guru_contracts::{
    EvalImportInput, EvalImportMode, EvalImportOutcome, EvalImportReportPreview,
    EvalImportSearchKind, EvalImportSearchProof,
};
use guru_ui::Alert;
use leptos::{html, prelude::*};

use super::format::fmt_date;
use super::import_flow::{BUTTON, Message, NOTE, Notice, PRIMARY, Shown, read_import_file};
use super::import_text::{failure_messages, ti};
use crate::features::starting_point::company::error_message;
use crate::i18n::{t, ta};
use crate::queries::{ApiQueries, use_api_queries};

fn search_text(key: &str) -> String {
    t(&format!("evaluation.search.{key}"))
}

#[derive(Clone, PartialEq)]
struct Pending {
    body: EvalImportInput,
    report: EvalImportReportPreview,
}

#[derive(Clone, Copy)]
struct Import {
    shown: Shown,
    kind: EvalImportSearchKind,
    queries: StoredValue<ApiQueries, LocalStorage>,
    busy: RwSignal<Option<&'static str>>,
    pending: RwSignal<Option<Pending>>,
    placement: RwSignal<bool>,
    revision: RwSignal<bool>,
    message: RwSignal<Option<Message>>,
}

impl Import {
    fn fail(self, name: &str, errors: impl IntoIterator<Item = String>) {
        let lines = errors
            .into_iter()
            .map(|error| format!("{name} — {error}"))
            .chain(std::iter::once(search_text("checkParams")))
            .collect();
        self.message.try_set(Some(Message { error: true, lines }));
    }

    fn open(self, file: web_sys::File) {
        self.message.set(None);
        self.pending.set(None);
        let name = file.name();
        if !name.to_ascii_lowercase().ends_with(".xlsx") {
            self.fail(&name, [ti("search.not_xlsx", &[])]);
            return;
        }
        let queries = self.queries.get_value();
        let Some(project) = queries.cache.project_key(Some(self.shown.project)) else {
            return;
        };
        self.busy.set(Some("checking"));
        leptos::task::spawn_local(async move {
            let api = queries.api();
            let sheets = read_import_file(&api, &file).await;
            if !queries.cache.is_current(project.session.epoch) {
                self.busy.try_set(None);
                return;
            }
            match sheets {
                Err(error) => self.fail(&name, [error_message(&error)]),
                Ok(sheets) => {
                    let body = EvalImportInput {
                        entry: None,
                        file_name: name,
                        meta: None,
                        mode: EvalImportMode::Skip,
                        placement_confirmed: false,
                        revision_confirmed: false,
                        search_kind: Some(self.kind),
                        sheets,
                    };
                    let result = api
                        .preview_evaluation_import(project.project_id, &body)
                        .await;
                    if queries.cache.is_current(project.session.epoch) {
                        match result {
                            Ok(preview) => {
                                if let Some(failure) = preview.failure {
                                    self.fail(&body.file_name, failure_messages(&failure));
                                } else if let Some(report) = preview.report {
                                    self.placement.try_set(false);
                                    self.revision.try_set(false);
                                    self.pending.try_set(Some(Pending { body, report }));
                                }
                            }
                            Err(error) => self.fail(&body.file_name, [error_message(&error)]),
                        }
                    }
                }
            }
            self.busy.try_set(None);
        });
    }

    fn save(self) {
        let Some(pending) = self.pending.get_untracked() else {
            return;
        };
        let placement = self.placement.get_untracked();
        if self.busy.get_untracked().is_some()
            || (pending.report.search_proof == Some(EvalImportSearchProof::Confirmation)
                && !placement)
        {
            return;
        }
        let queries = self.queries.get_value();
        let Some(project) = queries.cache.project_key(Some(self.shown.project)) else {
            return;
        };
        let body = EvalImportInput {
            placement_confirmed: placement,
            revision_confirmed: self.revision.get_untracked(),
            ..pending.body
        };
        self.busy.set(Some("saving"));
        leptos::task::spawn_local(async move {
            let result = queries
                .api()
                .commit_evaluation_import(project.project_id, &body)
                .await;
            if queries.cache.is_current(project.session.epoch) {
                match result {
                    Ok(result) => {
                        queries.evaluation_imported(project, &result);
                        self.shown.refreshed(&queries).await;
                        if queries.cache.is_current(project.session.epoch) {
                            if let Some(failure) = result.failure {
                                self.fail(&body.file_name, failure_messages(&failure));
                            } else {
                                let key = match result.outcome {
                                    Some(
                                        EvalImportOutcome::Unchanged | EvalImportOutcome::Skipped,
                                    ) => "duplicate",
                                    _ => "saved",
                                };
                                self.message.try_set(Some(Message {
                                    error: false,
                                    lines: vec![search_text(key)],
                                }));
                            }
                            self.pending.try_set(None);
                        }
                    }
                    Err(error) => self.fail(&body.file_name, [error_message(&error)]),
                }
            }
            self.busy.try_set(None);
        });
    }
}

#[component]
pub(super) fn SearchReportImport(shown: Shown, kind: EvalImportSearchKind) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let flow = Import {
        shown,
        kind,
        queries: StoredValue::new_local(queries),
        busy: RwSignal::new(None),
        pending: RwSignal::new(None),
        placement: RwSignal::new(false),
        revision: RwSignal::new(false),
        message: RwSignal::new(None),
    };
    let input = NodeRef::<html::Input>::new();
    let pick = move |_| {
        if let Some(input) = input.get_untracked() {
            let file = input.files().and_then(|files| files.get(0));
            input.set_value("");
            if let Some(file) = file {
                flow.open(file);
            }
        }
    };
    view! {
        <input type="file" hidden accept=".xlsx" node_ref=input on:change=pick />
        <button
            type="button" class=BUTTON
            disabled=move || flow.busy.with(Option::is_some)
            on:click=move |_| {
                if let Some(input) = input.get_untracked() {
                    input.click();
                }
            }
        >{search_text("upload")}</button>
        {move || flow.busy.get().map(|key| view! {
            <p role="status" class=NOTE>{search_text(key)}</p>
        })}
        {move || flow.message.get().map(|message| view! { <Notice message /> })}
        {move || flow.pending.get().map(|pending| {
            let report = pending.report;
            let needs_placement = report.search_proof == Some(EvalImportSearchProof::Confirmation);
            let line = ta("evaluation.search.previewLine", &[
                ("file", &pending.body.file_name),
                ("id", report.entity_ids.first().map_or("", String::as_str)),
                ("from", &fmt_date(report.meta.period_start)),
                ("to", &fmt_date(report.meta.period_end)),
                ("count", &report.rows.to_string()),
            ]);
            view! {
                <section
                    class="flex flex-col gap-2 rounded-md border border-line px-3 py-2"
                    data-search-preview="true"
                >
                    <h5 class="text-sm font-medium">{search_text("previewTitle")}</h5>
                    <p class="text-xs">{line}</p>
                    {needs_placement.then(|| view! {
                        <label class="flex items-start gap-2 text-xs">
                            <input type="checkbox" prop:checked=move || flow.placement.get()
                                on:change=move |event| flow.placement.set(event_target_checked(&event)) />
                            {search_text("placementConfirm")}
                        </label>
                    })}
                    {(report.duplicates > 0).then(|| view! {
                        <label class="flex items-start gap-2 text-xs">
                            <input type="checkbox" prop:checked=move || flow.revision.get()
                                on:change=move |event| flow.revision.set(event_target_checked(&event)) />
                            {search_text("revisionConfirm")}
                        </label>
                    })}
                    <span class="flex gap-2">
                        <button type="button" class=PRIMARY
                            disabled=move || flow.busy.with(Option::is_some)
                                || (needs_placement && !flow.placement.get())
                            on:click=move |_| flow.save()
                        >{search_text("importReport")}</button>
                        <button type="button" class=BUTTON on:click=move |_| flow.pending.set(None)>
                            {search_text("cancel")}
                        </button>
                    </span>
                </section>
            }
        })}
    }.into_any()
}
