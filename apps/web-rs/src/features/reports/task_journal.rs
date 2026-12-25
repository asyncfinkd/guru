//! «Все задачи проекта»: adding a task, PDF and CSV, and the sections «Новые»,
//! «Регулярные задачи», «В работе» and «Готово». Port of `task-journal.tsx`;
//! every write is answered with the whole journal.

use guru_api_client::ApiError;
use guru_contracts::{
    Journal, JournalField, JournalFieldInput, JournalPositionInput, JournalSection, JournalStatus,
    JournalStatusInput, JournalTask, JournalTaskInput, Uuid,
};
use guru_ui::{
    Alert, Button, ButtonVariant, Skeleton, confirm, disclosure_preference, fit_textarea,
    manual_activation, project_disclosure_identity, use_auto_grow, use_controlled_select,
};
use leptos::{ev, html, prelude::*};
use wasm_bindgen::JsCast;

use super::journal_open::{section_open, set_section_open};
use super::print::{open_printable, printable_table, save_file};
use crate::features::starting_point::company::{error_message, ta};
use crate::forms::blur::on_leave;
use crate::i18n::{Options, t, translate};
use crate::queries::{ApiQueries, use_api_queries};

const K: &str = "reports.journal";
const CELL: &str = "rounded-lg border border-line bg-surface px-3 text-sm text-ink placeholder:text-ink-faint focus:border-brand focus:outline-none";

fn tj(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn tja(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("{K}.{key}"), args)
}

enum Edit {
    Field(JournalField, String),
    Status(JournalStatus),
    Position { target: Uuid, after: bool },
    Delete,
}

/// The writes of a section or of a row: the error of the last one is shown.
#[derive(Clone, Copy)]
struct Changes {
    project: Uuid,
    queries: StoredValue<Option<ApiQueries>, LocalStorage>,
    error: RwSignal<Option<ApiError>>,
    attempt: StoredValue<u32>,
}

impl Changes {
    fn new(project: Uuid) -> Self {
        Self {
            project,
            queries: StoredValue::new_local(use_api_queries().ok()),
            error: RwSignal::new(None),
            attempt: StoredValue::new(0),
        }
    }

    fn send(self, task: Uuid, edit: Edit) {
        let Some(queries) = self.queries.get_value() else {
            return;
        };
        let Some(key) = queries.cache.project_key(Some(self.project)) else {
            return;
        };
        let attempt = self.attempt.get_value() + 1;
        self.attempt.set_value(attempt);
        self.error.set(None);
        leptos::task::spawn_local(async move {
            let (api, project) = (queries.api(), key.project_id);
            let answer: Result<Journal, ApiError> = match edit {
                Edit::Field(field, value) => {
                    let body = JournalFieldInput { field, value };
                    api.set_journal_field(project, task, &body).await
                }
                Edit::Status(status) => {
                    let body = JournalStatusInput { status };
                    api.set_journal_status(project, task, &body).await
                }
                Edit::Position { target, after } => {
                    let body = JournalPositionInput { after, target };
                    api.move_journal_task(project, task, &body).await
                }
                Edit::Delete => api.delete_journal_task(project, task).await,
            };
            match answer {
                Ok(journal) if queries.cache.is_current(key.session.epoch) => {
                    queries.journal_saved(key, journal);
                }
                Ok(_) => (),
                Err(error) => {
                    // The row may be gone, or have sent something newer.
                    if self.attempt.try_get_value() == Some(attempt) {
                        self.error.set(Some(error));
                    }
                }
            }
        });
    }

    fn alert(self) -> impl IntoView {
        move || {
            self.error
                .get()
                .map(|error| view! { <Alert>{error_message(&error)}</Alert> })
        }
    }
}

#[component]
pub fn TaskJournal(project: Uuid, gate_label: String) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let view = queries
        .journal
        .observe(move || cache.project_key(Some(project)));
    let queries = StoredValue::new_local(queries);
    let identity =
        StoredValue::new(project_disclosure_identity().unwrap_or_else(|| project.to_string()));
    let data = Memo::new(move |_| view.data());
    let failure = Memo::new(move |_| view.failure());
    let pending = Memo::new(move |_| view.is_pending());
    let missing = Memo::new(move |_| data.with(Option::is_none));
    let adding = RwSignal::new(false);
    let add_error = RwSignal::new(None::<ApiError>);
    let problem = RwSignal::new(None::<String>);
    let focus = RwSignal::new(None::<Uuid>);

    let add = move |section: JournalSection| {
        let queries = queries.get_value();
        let Some(key) = queries.cache.project_key(Some(project)) else {
            return;
        };
        adding.set(true);
        add_error.set(None);
        leptos::task::spawn_local(async move {
            let body = JournalTaskInput {
                section,
                task: String::new(),
            };
            let answer = queries.api().add_journal_task(key.project_id, &body).await;
            let answer = answer.map(|created| {
                let id = created.id;
                if queries.cache.is_current(key.session.epoch) {
                    queries.journal_created(key, created);
                }
                id
            });
            // Nothing is left to open once the journal is gone.
            if adding.try_set(false).is_some() {
                return;
            }
            match answer {
                Ok(id) => {
                    identity.with_value(|identity| set_section_open(identity, section, true));
                    focus.set(Some(id));
                }
                Err(error) => add_error.set(Some(error)),
            }
        });
    };
    let print = move |_| {
        let Some(export) =
            data.with_untracked(|data| data.as_ref().map(|data| data.export.clone()))
        else {
            return;
        };
        let gate = [("gate", gate_label.as_str())];
        let columns =
            ["title", "date", "status", "result"].map(|key| tj(&format!("columns.{key}")));
        let rows = export
            .into_iter()
            .map(|row| {
                let status = tj(&format!("exportStatus.{}", row.status.as_str()));
                vec![row.task, row.date, status, row.result]
            })
            .collect::<Vec<_>>();
        let html = printable_table(
            &tja("pdf.title", &gate),
            &tja("pdf.heading", &gate),
            &columns,
            &rows,
        );
        let opened = open_printable(&html);
        problem.set((!opened).then(|| tj("popupBlocked")));
    };
    let csv = move |_| {
        problem.set(None);
        let queries = queries.get_value();
        leptos::task::spawn_local(async move {
            match queries.api().export_journal_csv(project).await {
                Ok(file) => save_file(&file, "guru-tasks.csv"),
                Err(error) => {
                    problem.try_set(Some(error_message(&error)));
                }
            }
        });
    };
    let total = move || {
        let stats = data.with(|data| {
            data.as_ref()
                .map(|data| (data.stats.total, data.stats.percent))
        });
        stats.map(|(total, percent)| {
            let text = translate(
                &format!("{K}.total"),
                Options {
                    count: Some(f64::from(total)),
                    args: &[("percent", &percent.to_string())],
                    ..Default::default()
                },
            );
            view! { <span class="text-sm text-ink-muted">{text}</span> }
        })
    };
    let names = Memo::new(move |_| {
        data.with(|data| {
            let sections = data.as_ref().map(|data| data.sections.as_slice());
            let sections = sections.unwrap_or_default().iter();
            sections.map(|view| view.section).collect::<Vec<_>>()
        })
    });
    let alert = |error: ApiError| view! { <Alert>{error_message(&error)}</Alert> };
    view! {
        <div class="flex flex-col gap-3">
            <h3 class="text-base font-semibold">{tj("title")}</h3>
            <div class="flex flex-wrap items-center gap-3">
                <Button on:click=move |_| add(JournalSection::New)
                    attr:disabled=move || missing.get() || adding.get()>
                    {tj("add")}
                </Button>
                {total}
                <span class="flex-1"></span>
                <Button variant=ButtonVariant::Secondary on:click=print attr:disabled=move || missing.get()>
                    {tj("pdf.button")}
                </Button>
                <Button variant=ButtonVariant::Secondary on:click=csv attr:disabled=move || missing.get()>
                    {tj("csv")}
                </Button>
            </div>
            {move || problem.get().map(|message| view! { <Alert>{message}</Alert> })}
            {move || add_error.get().map(alert)}
            {move || failure.get().map(alert)}
            {move || pending.get().then(|| view! { <Skeleton class_name="h-40" /> })}
            {move || (!missing.get()).then(|| view! {
                <div class="flex flex-col gap-2">
                    <For each=move || names.get() key=|section| *section let:section>
                        <Section project section data identity adding focus
                            on_add_regular=Callback::new(move |()| add(JournalSection::Regular)) />
                    </For>
                </div>
            })}
        </div>
    }
    .into_any()
}

/// The row a dragged one is over, and whether it is on its lower half.
type Drop = Option<(Uuid, bool)>;

#[component]
fn Section(
    project: Uuid,
    section: JournalSection,
    data: Memo<Option<Journal>>,
    identity: StoredValue<String>,
    adding: RwSignal<bool>,
    focus: RwSignal<Option<Uuid>>,
    on_add_regular: Callback<()>,
) -> impl IntoView {
    let name = section.as_str();
    let tasks = Memo::new(move |_| {
        data.with(|data| {
            let sections = data.as_ref().map(|data| data.sections.as_slice());
            let mut sections = sections.unwrap_or_default().iter();
            let view = sections.find(|view| view.section == section);
            view.map(|view| view.tasks.clone()).unwrap_or_default()
        })
    });
    let ids = Memo::new(move |_| {
        tasks.with(|tasks| tasks.iter().map(|task| task.id).collect::<Vec<_>>())
    });
    let empty = Memo::new(move |_| ids.with(Vec::is_empty));
    let change = Changes::new(project);
    let dragged = RwSignal::new(None::<Uuid>);
    let drop = RwSignal::new(None::<(Uuid, bool)>);

    // Opening by a sidebar step is not remembered; a click is.
    let details = NodeRef::<html::Details>::new();
    let manual = StoredValue::new(None::<bool>);
    let temporary = RwSignal::new(None::<bool>);
    let visible = Memo::new(move |_| {
        let open = identity.with_value(|identity| section_open(identity, section));
        temporary.get().unwrap_or(open)
    });
    let click = move |event: ev::MouseEvent| {
        if let Some(details) = details.get_untracked()
            && manual_activation(&event, &details)
        {
            manual.set_value(Some(!details.open()));
        }
    };
    let toggle = move |_| {
        let Some(details) = details.get_untracked() else {
            return;
        };
        let next = details.open();
        if manual.get_value() == Some(next) {
            temporary.set(None);
            identity.with_value(|identity| set_section_open(identity, section, next));
        } else if next != visible.get_untracked() {
            temporary.set(Some(next));
        }
        manual.set_value(None);
    };
    let count = move || {
        let count = ids.with(Vec::len).to_string();
        tja(
            if visible.get() { "close" } else { "open" },
            &[("count", &count)],
        )
    };
    let row = move |id: Uuid| {
        view! { <DropRow id dragged drop change><TaskRow project id tasks focus dragged drop /></DropRow> }
    };
    let list = move || {
        if empty.get() {
            let section = tj(&format!("sections.{name}.name"));
            return view! {
                <p class="text-sm text-ink-muted">{tja("empty", &[("section", &section)])}</p>
            }
            .into_any();
        }
        view! {
            <div>
                <div aria-hidden="true"
                    class="hidden grid-cols-[2rem_minmax(0,1fr)_10rem_9rem_auto_2rem] gap-2 px-1 pb-1 text-xs text-ink-faint md:grid">
                    <span></span>
                    <span>{tj("columns.title")}</span>
                    <span>{tj("columns.date")}</span>
                    <span>{tj("columns.status")}</span>
                    <span></span>
                    <span></span>
                </div>
                <ul class="flex flex-col gap-2">
                    <For each=move || ids.get() key=|id| *id children=row />
                </ul>
            </div>
        }
        .into_any()
    };
    view! {
        <details id=format!("journal-section-{name}") node_ref=details open=move || visible.get()
            on:click=click on:toggle=toggle class="rounded-xl border border-line bg-surface">
            <summary class="flex cursor-pointer flex-wrap items-start justify-between gap-3 px-5 py-4">
                <span class="flex flex-col gap-0.5">
                    <b class="text-sm font-semibold">{tj(&format!("sections.{name}.title"))}</b>
                    <em class="text-xs text-ink-muted not-italic">{tj(&format!("sections.{name}.hint"))}</em>
                </span>
                <span class="text-xs text-ink-muted">{count}</span>
            </summary>
            {move || visible.get().then(|| view! {
                <div class="flex flex-col gap-3 border-t border-line px-5 py-4">
                    {change.alert()}
                    {list}
                    {(section == JournalSection::Regular).then(|| view! {
                        <div>
                            <Button variant=ButtonVariant::Secondary on:click=move |_| on_add_regular.run(())
                                attr:disabled=move || adding.get()>
                                {tj("addRegular")}
                            </Button>
                        </div>
                    })}
                </div>
            })}
        </details>
    }
}

/// The place of a row: a dragged row of the same section is dropped before or
/// after it.
#[component]
fn DropRow(
    id: Uuid,
    dragged: RwSignal<Option<Uuid>>,
    drop: RwSignal<Drop>,
    change: Changes,
    children: Children,
) -> impl IntoView {
    let over = move |event: ev::DragEvent| {
        if dragged.get_untracked().is_none_or(|dragged| dragged == id) {
            return;
        }
        event.prevent_default();
        if let Some(transfer) = event.data_transfer() {
            transfer.set_drop_effect("move");
        }
        let Some(row) = event.current_target() else {
            return;
        };
        let place = row
            .unchecked_into::<web_sys::Element>()
            .get_bounding_client_rect();
        let after = f64::from(event.client_y()) > place.top() + place.height() / 2.0;
        drop.set(Some((id, after)));
    };
    let leave = move |_| {
        if drop.get_untracked().is_some_and(|(over, _)| over == id) {
            drop.set(None);
        }
    };
    let dropped = move |event: ev::DragEvent| {
        event.prevent_default();
        if let (Some(task), Some((target, after))) = (dragged.get_untracked(), drop.get_untracked())
        {
            change.send(task, Edit::Position { target, after });
        }
        dragged.set(None);
        drop.set(None);
    };
    let class = move || {
        let faded = if dragged.get() == Some(id) {
            "opacity-50"
        } else {
            ""
        };
        let edge = match drop.get() {
            Some((over, true)) if over == id => "shadow-[0_2px_0_0_var(--color-brand)]",
            Some((over, false)) if over == id => "shadow-[0_-2px_0_0_var(--color-brand)]",
            _ => "",
        };
        format!("rounded-lg {faded} {edge}")
    };
    view! {
        <li id=format!("journal-task-{id}") on:dragover=over on:dragleave=leave on:drop=dropped class=class>
            {children()}
        </li>
    }
}

/// A row: the drag handle, title, date, status, «Результат» and «×». A text is
/// saved when it loses the focus.
#[component]
fn TaskRow(
    project: Uuid,
    id: Uuid,
    tasks: Memo<Vec<JournalTask>>,
    focus: RwSignal<Option<Uuid>>,
    dragged: RwSignal<Option<Uuid>>,
    drop: RwSignal<Drop>,
) -> impl IntoView {
    let change = Changes::new(project);
    let part = move |read: fn(&JournalTask) -> String| {
        Memo::new(move |shown: Option<&String>| {
            tasks
                .with(|tasks| tasks.iter().find(|task| task.id == id).map(read))
                .or_else(|| shown.cloned())
                .unwrap_or_default()
        })
    };
    let saved_title = part(|task| task.task.clone());
    let saved_result = part(|task| task.result.clone());
    let date = part(|task| task.date.clone());
    let status = part(|task| task.status.as_str().to_owned());
    let recurring = move || {
        tasks.with_untracked(|tasks| tasks.iter().any(|task| task.id == id && task.recurring))
    };
    let options = Memo::new(move |shown: Option<&Vec<JournalStatus>>| {
        tasks
            .with(|tasks| {
                let task = tasks.iter().find(|task| task.id == id);
                task.map(|task| task.options.clone())
            })
            .or_else(|| shown.cloned())
            .unwrap_or_default()
    });

    let title = RwSignal::new(saved_title.get_untracked());
    let result = RwSignal::new(saved_result.get_untracked());
    Effect::new(move |_| title.set(saved_title.get()));
    Effect::new(move |_| result.set(saved_result.get()));
    let title_node = NodeRef::<html::Textarea>::new();
    use_auto_grow(title_node, Signal::derive(move || title.get()).into());
    Effect::new(move |_| {
        if focus.get() == Some(id)
            && let Some(field) = title_node.get()
        {
            let options = web_sys::FocusOptions::new();
            options.set_prevent_scroll(true);
            let _ = field.focus_with_options(&options);
            focus.set(None);
        }
    });

    let save = move |field: JournalField, value: String, saved: Memo<String>| {
        if value != saved.get_untracked() {
            change.send(id, Edit::Field(field, value));
        }
    };
    let drag_start = move |event: ev::DragEvent| {
        if let Some(transfer) = event.data_transfer() {
            transfer.set_effect_allowed("move");
            let _ = transfer.set_data("text/plain", &id.to_string());
        }
        dragged.set(Some(id));
    };
    let drag_end = move |_| {
        dragged.set(None);
        drop.set(None);
    };
    // Both controls show what is saved until the answer comes.
    let edit_date = move |event: ev::Event| {
        let value = event_target_value(&event);
        let saved = date.get_untracked();
        if value == saved {
            return;
        }
        event_target::<web_sys::HtmlInputElement>(&event).set_value(&saved);
        change.send(id, Edit::Field(JournalField::Date, value));
    };
    let select = NodeRef::<html::Select>::new();
    use_controlled_select(select, Signal::derive(move || status.get()).into());
    let edit_status = move |event: ev::Event| {
        let value = event_target_value(&event);
        event_target::<web_sys::HtmlSelectElement>(&event).set_value(&status.get_untracked());
        let chosen = options.with_untracked(|options| {
            let mut options = options.iter();
            options.find(|option| option.as_str() == value).copied()
        });
        if let Some(chosen) = chosen {
            change.send(id, Edit::Status(chosen));
        }
    };
    let remove = move |_| {
        let question = if recurring() {
            "deleteRegularConfirm"
        } else {
            "deleteConfirm"
        };
        if confirm(&tj(question)) {
            change.send(id, Edit::Delete);
        }
    };

    let remembered = StoredValue::new(disclosure_preference::<bool>(Some(&format!(
        "journal-task-result:{id}"
    ))));
    let show_result = Memo::new(move |_| {
        remembered
            .with_value(|remembered| remembered.get())
            .unwrap_or(false)
    });
    let toggle_result = move |_| {
        let next = !show_result.get_untracked();
        remembered.with_value(|remembered| remembered.set(next));
    };
    // As in React, only a result shown with its row is fitted at once; one
    // opened later is fitted when its text changes.
    let shown_with_row = StoredValue::new(show_result.get_untracked());
    let result_field = move || {
        let node = NodeRef::<html::Textarea>::new();
        if shown_with_row.get_value() {
            use_auto_grow(node, Signal::derive(move || result.get()).into());
        } else {
            Effect::new(move |before: Option<String>| {
                let text = result.get();
                if before.is_some_and(|before| before != text) {
                    request_animation_frame(move || {
                        if let Some(field) = node.try_get_untracked().flatten() {
                            fit_textarea(&field);
                        }
                    });
                }
                text
            });
        }
        view! {
            <div class="ml-10 flex flex-col gap-2">
                <label class="flex flex-col gap-1.5">
                    <span class="text-sm font-medium text-ink">{tj("result")}</span>
                    <textarea node_ref=node rows="2" placeholder=tj("resultPlaceholder")
                        prop:value=move || result.get()
                        on:input=move |event| result.set(event_target_value(&event))
                        on:blur=move |event| on_leave(&event, move |value| save(JournalField::Result, value, saved_result))
                        class=format!("{CELL} min-h-16 resize-none overflow-hidden py-[9px] leading-5")></textarea>
                </label>
                <MeasuredResult />
            </div>
        }
    };
    Effect::new(move |_| {
        if !show_result.get() {
            shown_with_row.set_value(false);
        }
    });
    let result_label = move || {
        tj(if saved_result.with(String::is_empty) {
            "result"
        } else {
            "resultDone"
        })
    };
    let dots = [2, 8, 14].into_iter().flat_map(|cy| {
        [2, 8].map(|cx| view! { <circle cx=cx.to_string() cy=cy.to_string() r="1.5"></circle> })
    });
    view! {
        <div class="flex flex-col gap-2">
            <div class="grid grid-cols-[2rem_minmax(0,1fr)] items-start gap-2 md:grid-cols-[2rem_minmax(0,1fr)_10rem_9rem_auto_2rem]">
                <button type="button" draggable="true" on:dragstart=drag_start on:dragend=drag_end
                    title=tj("drag") aria-label=tj("drag")
                    class="flex h-10 w-8 cursor-grab items-center justify-center rounded-md text-ink-faint hover:bg-canvas hover:text-ink">
                    <svg viewBox="0 0 10 16" width="10" height="16" aria-hidden="true" fill="currentColor">
                        {dots.collect_view()}
                    </svg>
                </button>
                <label class="flex flex-col gap-1">
                    <span class="sr-only">{tj("columns.title")}</span>
                    <textarea node_ref=title_node rows="1" placeholder=tj("titlePlaceholder")
                        prop:value=move || title.get()
                        on:input=move |event| title.set(event_target_value(&event))
                        on:blur=move |event| on_leave(&event, move |value| save(JournalField::Task, value, saved_title))
                        class=format!("{CELL} min-h-10 resize-none overflow-hidden py-[9px] leading-5")></textarea>
                </label>
                <label class="col-start-2 flex flex-col gap-1 md:col-start-auto">
                    <span class="sr-only">{tj("columns.date")}</span>
                    <input type="date" prop:value=move || date.get() on:input=edit_date class=format!("{CELL} h-10") />
                </label>
                <select node_ref=select aria-label=tj("statusLabel") title=tj("statusTitle") on:change=edit_status
                    class=format!("{CELL} col-start-2 h-10 md:col-start-auto")>
                    {move || options.get().into_iter().map(|option| view! {
                        <option value=option.as_str()>{tj(&format!("status.{}", option.as_str()))}</option>
                    }).collect_view()}
                </select>
                <Button variant=ButtonVariant::Secondary class_name="col-start-2 md:col-start-auto"
                    attr:aria-expanded=move || show_result.get().to_string() on:click=toggle_result>
                    {result_label}{" "}{move || if show_result.get() { "↑" } else { "↓" }}
                </Button>
                <button type="button" on:click=remove title=tj("delete") aria-label=tj("delete")
                    class="col-start-2 flex h-10 w-8 items-center justify-center rounded-md text-lg text-ink-faint hover:bg-canvas hover:text-status-problem md:col-start-auto">
                    "×"
                </button>
            </div>
            {move || show_result.get().then(result_field)}
            {change.alert()}
        </div>
    }
}

/// «Источник измеренного результата»: no confirmed report can be linked yet.
#[component]
fn MeasuredResult() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1.5 text-sm">
            <label class="flex flex-col gap-1.5">
                <span class="font-medium text-ink">{tj("measured.label")}</span>
                <select class=format!("{CELL} h-10 max-w-md")>
                    <option value="">{tj("measured.none")}</option>
                </select>
            </label>
            <p class="text-ink-muted">{tj("measured.unlinked")}</p>
            <p class="text-ink-muted">
                {tj("measured.source")}{" · "}{t("reports.baseline.source.unset")}
            </p>
        </div>
    }
}
