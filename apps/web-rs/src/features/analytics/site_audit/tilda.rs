//! «Блоки Tilda · <block>»: rows of codes saved as they change, reordered by the
//! handle (drag or ↑ / ↓). Port of `TildaDialog` in `site-audit-parts.tsx`.

use std::{cell::RefCell, rc::Rc, time::Duration};

use guru_contracts::{SiteAudit, TildaInput};
use guru_ui::Alert;
use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};
use leptos::{ev, html, prelude::*};

use super::state::{Saver, ts, ts_args, use_audit};
use super::view::tilda_codes;
use crate::features::analytics::keyed_rows::KeyedRows;

#[derive(Clone, Debug, PartialEq)]
struct Row {
    id: String,
    value: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Idle,
    Saving,
    Saved,
    Failed,
}

#[derive(Clone, Debug, PartialEq)]
struct Feedback {
    status: Status,
    invalid: Option<String>,
}

type Waiters = Rc<RefCell<Vec<Box<dyn FnOnce(bool)>>>>;

struct Pending {
    save: u32,
    codes: Vec<String>,
    waiters: Waiters,
}

struct State {
    rows: Vec<Row>,
    /// Counts the changes of `rows`.
    revision: u32,
    next_id: usize,
    saves: u32,
    /// The codes the server has, and the first invalid one of them.
    confirmed: (Vec<String>, Option<String>),
    pending: Option<Pending>,
    timer: Option<TimeoutHandle>,
}

/// The editor of one block. It outlives the dialog: a save that waits for the
/// typing to end is sent even when the page has gone.
#[derive(Clone)]
struct Editor {
    block: Rc<str>,
    saver: Saver,
    state: Rc<RefCell<State>>,
    rows: RwSignal<Vec<Row>>,
    feedback: RwSignal<Feedback>,
}

fn codes(rows: &[Row]) -> Vec<String> {
    rows.iter().map(|row| row.value.clone()).collect()
}

fn invalid_code(audit: &SiteAudit, block: &str) -> Option<String> {
    audit
        .tilda
        .iter()
        .find(|entry| entry.block == block)?
        .invalid
        .clone()
        .filter(|code| !code.is_empty())
}

impl Editor {
    fn say(&self, status: Status, invalid: Option<String>) {
        self.feedback.try_set(Feedback { status, invalid });
    }

    /// Save the current rows; `done` hears whether the server has them.
    fn commit(&self, done: impl FnOnce(bool) + 'static) {
        let mut state = self.state.borrow_mut();
        if let Some(timer) = state.timer.take() {
            timer.clear();
        }
        let next = codes(&state.rows);
        if let Some(pending) = &state.pending
            && pending.codes == next
        {
            pending.waiters.borrow_mut().push(Box::new(done));
            return;
        }
        if state.pending.is_none() && next == state.confirmed.0 {
            let invalid = state.confirmed.1.clone();
            drop(state);
            if self.feedback.try_with_untracked(|f| f.status) != Some(Status::Saved) {
                self.say(Status::Idle, invalid);
            }
            // React answers with a resolved promise.
            leptos::task::spawn_local(async move { done(true) });
            return;
        }
        let waiters: Waiters = Rc::new(RefCell::new(vec![Box::new(done)]));
        state.saves += 1;
        let save = state.saves;
        state.pending = Some(Pending {
            save,
            codes: next.clone(),
            waiters: waiters.clone(),
        });
        drop(state);
        self.say(Status::Saving, None);
        let body = TildaInput {
            block: self.block.to_string(),
            rows: next.clone(),
        };
        let editor = self.clone();
        self.saver.save_then(
            async move |api, project| api.set_site_tilda_codes(project, &body).await,
            move |answer| {
                let ok = answer.is_some();
                let invalid = answer.and_then(|audit| invalid_code(audit, &editor.block));
                let mut state = editor.state.borrow_mut();
                if ok {
                    state.confirmed = (next.clone(), invalid.clone());
                }
                let latest = state.pending.as_ref().is_some_and(|p| p.save == save);
                if latest {
                    state.pending = None;
                }
                let unchanged = codes(&state.rows) == next;
                drop(state);
                if latest && unchanged {
                    editor.say(if ok { Status::Saved } else { Status::Failed }, invalid);
                }
                for waiter in waiters.take() {
                    waiter(ok);
                }
            },
        );
    }

    fn update(&self, next: Vec<Row>) {
        let mut state = self.state.borrow_mut();
        state.rows = next.clone();
        state.revision += 1;
        drop(state);
        self.rows.set(next);
        self.say(Status::Idle, None);
    }

    fn change_now(&self, next: Vec<Row>) {
        self.update(next);
        self.commit(|_| ());
    }

    fn change_later(&self, next: Vec<Row>) {
        self.update(next);
        let editor = self.clone();
        let timer = set_timeout_with_handle(
            move || {
                editor.state.borrow_mut().timer = None;
                editor.commit(|_| ());
            },
            Duration::from_millis(800),
        );
        if let Some(old) = std::mem::replace(&mut self.state.borrow_mut().timer, timer.ok()) {
            old.clear();
        }
    }

    fn new_row(&self) -> Row {
        let mut state = self.state.borrow_mut();
        state.next_id += 1;
        Row {
            id: (state.next_id - 1).to_string(),
            value: String::new(),
        }
    }

    fn position(&self, id: &str) -> Option<usize> {
        self.state.borrow().rows.iter().position(|row| row.id == id)
    }

    fn moved(&self, from: usize, to: usize) -> Vec<Row> {
        let mut next = self.state.borrow().rows.clone();
        let row = next.remove(from);
        next.insert(to, row);
        next
    }

    fn close(&self, on_close: Callback<()>) {
        let revision = self.state.borrow().revision;
        let editor = self.clone();
        self.commit(move |saved| {
            if saved && editor.state.borrow().revision == revision {
                on_close.try_run(());
            }
        });
    }
}

/// `tilda` is the template's label; its codes are the first choice.
#[component]
pub fn TildaDialog(
    block: String,
    title: String,
    tilda: String,
    on_close: Callback<()>,
) -> impl IntoView {
    let audit = use_audit();
    let (initial, invalid) = audit.data.with_untracked(|data| {
        let saved = data.tilda.iter().find(|entry| entry.block == block);
        let codes = saved
            .and_then(|saved| saved.draft.clone().or_else(|| saved.codes.clone()))
            .unwrap_or_else(|| tilda_codes(&tilda));
        (codes, invalid_code(data, &block))
    });
    let initial = if initial.is_empty() {
        vec![String::new()]
    } else {
        initial
    };
    let first: Vec<Row> = initial
        .iter()
        .enumerate()
        .map(|(i, value)| Row {
            id: i.to_string(),
            value: value.clone(),
        })
        .collect();
    let count = first.len();
    let rows = RwSignal::new(first.clone());
    let feedback = RwSignal::new(Feedback {
        status: Status::Idle,
        invalid: invalid.clone(),
    });
    let label_id = format!("tilda-{block}");
    let labelled_by = label_id.clone();
    let editor = StoredValue::new_local(Editor {
        block: block.into(),
        saver: audit.saver(),
        state: Rc::new(RefCell::new(State {
            rows: first,
            revision: 0,
            next_id: count,
            saves: 0,
            confirmed: (initial, invalid),
            pending: None,
            timer: None,
        })),
        rows,
        feedback,
    });
    let editor = move || editor.get_value();
    let close = move || editor().close(on_close);

    let order = Memo::new(move |_| {
        rows.with(|rows| rows.iter().map(|row| row.id.clone()).collect::<Vec<_>>())
    });
    let keyed = KeyedRows::new(order);
    let movable = Memo::new(move |_| order.with(|order| order.len() > 1));
    let drag = RwSignal::new(None::<usize>);
    let row = move |id: String| {
        let id = StoredValue::new(id);
        let value = Memo::new(move |previous: Option<&String>| {
            id.with_value(|id| {
                rows.with(|rows| {
                    rows.iter()
                        .find(|row| row.id == *id)
                        .map(|r| r.value.clone())
                })
            })
            .or_else(|| previous.cloned())
            .unwrap_or_default()
        });
        let position = move || id.with_value(|id| editor().position(id));
        let dragged = move || {
            order.with(|order| {
                drag.get()
                    .is_some_and(|drag| id.with_value(|id| order.get(drag) == Some(id)))
            })
        };
        let move_by_key = move |event: ev::KeyboardEvent| {
            let up = match event.key().as_str() {
                "ArrowUp" => true,
                "ArrowDown" => false,
                _ => return,
            };
            event.prevent_default();
            let Some(from) = position() else { return };
            let to = if up {
                from.checked_sub(1)
            } else {
                Some(from + 1)
            };
            if let Some(to) = to.filter(|to| *to < rows.with_untracked(Vec::len)) {
                let editor = editor();
                editor.change_now(editor.moved(from, to));
            }
        };
        let drag_over = move |event: ev::DragEvent| {
            let (Some(from), Some(to)) = (drag.get_untracked(), position()) else {
                return;
            };
            if from == to {
                return;
            }
            event.prevent_default();
            let editor = editor();
            editor.update(editor.moved(from, to));
            drag.set(Some(to));
        };
        let edit = move |event| {
            let editor = editor();
            let mut next = editor.state.borrow().rows.clone();
            if let Some(row) = next
                .iter_mut()
                .find(|row| id.with_value(|id| row.id == *id))
            {
                row.value = event_target_value(&event);
            }
            editor.change_later(next);
        };
        let remove = move |_| {
            let editor = editor();
            let mut next = editor.state.borrow().rows.clone();
            next.retain(|row| id.with_value(|id| row.id != *id));
            if next.is_empty() {
                next.push(editor.new_row());
            }
            editor.change_now(next);
        };
        let row_node = keyed.row::<html::Div>(id.get_value());
        let input = NodeRef::<html::Input>::new();
        // React's `autoFocus`: the first field of an open dialog. The browser
        // itself focuses the close button when the dialog opens.
        let created = id.with_value(|id| id.parse::<usize>().unwrap_or_default());
        if created >= count && position() == Some(0) {
            input.on_load(|input| {
                let _ = input.focus();
            });
        }
        let handle = [3, 9, 15].into_iter().flat_map(|cy| {
            [3, 9]
                .map(|cx| view! { <circle cx=cx.to_string() cy=cy.to_string() r="1.25"></circle> })
        });
        view! {
            <div node_ref=row_node
                class=move || format!("flex items-center gap-2 {}", if dragged() { "opacity-60" } else { "" })
                on:dragover=drag_over on:drop=move |event| event.prevent_default()>
                <button type="button" draggable=move || if movable.get() { "true" } else { "false" }
                    class="cursor-grab px-1 text-ink-faint" title=ts("tildaEditor.reorderHint")
                    aria-label=move || {
                        let value = value.get();
                        let code = if value.is_empty() { "Tilda" } else { &value };
                        ts_args("tildaEditor.reorder", &[("code", code)])
                    }
                    on:dragstart=move |_| drag.set(position())
                    on:dragend=move |_| {
                        drag.set(None);
                        editor().commit(|_| ());
                    }
                    on:keydown=move_by_key>
                    <svg viewBox="0 0 12 18" width="12" height="18" aria-hidden="true" fill="currentColor">
                        {handle.collect_view()}
                    </svg>
                </button>
                <input node_ref=input type="text" maxlength="32" autocomplete="off" spellcheck="false"
                    class="min-w-0 flex-1 rounded-lg border border-line bg-surface px-2 py-1.5"
                    aria-label=ts("tildaEditor.code") placeholder=ts("tildaEditor.placeholder")
                    prop:value=value on:input=edit
                    on:blur=move |_| {
                        if id.try_with_value(|id| keyed.editable(id)) == Some(true) {
                            editor().commit(|_| ());
                        }
                    } />
                <button type="button" class="rounded border border-line px-1.5 text-ink-muted hover:text-ink"
                    aria-label=ts("tildaEditor.remove") title=ts("tildaEditor.remove") on:click=remove>
                    "×"
                </button>
            </div>
        }
    };

    let node = NodeRef::<html::Dialog>::new();
    node.on_load(|dialog| {
        if !dialog.open() {
            let _ = dialog.show_modal();
        }
    });
    let status = move || {
        feedback.with(|feedback| match feedback.status {
            Status::Saving => ts("tildaEditor.saving"),
            Status::Saved if feedback.invalid.is_none() => ts("tildaEditor.written"),
            _ => String::new(),
        })
    };
    let invalid = Memo::new(move |_| feedback.with(|feedback| feedback.invalid.clone()));
    let failed = Memo::new(move |_| feedback.with(|feedback| feedback.status == Status::Failed));
    view! {
        <dialog node_ref=node aria-labelledby=labelled_by
            class="m-auto w-full max-w-md cursor-default rounded-xl border border-line bg-surface p-5 text-ink backdrop:bg-black/30"
            on:cancel=move |event: ev::Event| {
                event.prevent_default();
                close();
            }>
            <header class="flex items-start justify-between gap-3">
                <div>
                    <small class="text-xs font-medium tracking-wide text-ink-muted uppercase">{ts("tildaEditor.eyebrow")}</small>
                    <h2 id=label_id class="text-base font-semibold">{title}</h2>
                </div>
                <button type="button" class="px-1 text-ink-muted hover:text-ink" aria-label=ts("tildaEditor.close")
                    on:click=move |_| close()>
                    "×"
                </button>
            </header>
            <p class="mt-2 text-xs text-ink-muted">{ts("tildaEditor.note")}</p>
            <div class="mt-3 flex flex-col gap-2">
                <For each=move || keyed.mounted() key=|id| id.clone() children=row />
            </div>
            <span role="status" aria-live="polite" class="mt-2 block text-xs text-ink-muted">{status}</span>
            <button type="button" class="mt-2 rounded border border-line px-2 py-1 text-xs"
                on:click=move |_| {
                    let editor = editor();
                    let mut next = editor.state.borrow().rows.clone();
                    next.push(editor.new_row());
                    editor.update(next);
                }>
                {ts("tildaEditor.add")}
            </button>
            {move || invalid.get().map(|code| view! {
                <p role="alert" class="mt-2 text-xs text-danger">{ts_args("tildaEditor.invalid", &[("code", &code)])}</p>
            })}
            {move || failed.get().then(|| view! {
                <div class="mt-2">
                    <Alert>
                        <p>{ts("tildaEditor.saveFailed")}</p>
                        <button type="button" class="mt-2 rounded border border-line px-2 py-1 text-xs"
                            on:click=move |_| editor().commit(|_| ())>
                            {ts("tildaEditor.retrySave")}
                        </button>
                    </Alert>
                </div>
            })}
            <footer class="mt-4 flex justify-end">
                <button type="button" class="rounded border border-line px-3 py-1 text-sm" on:click=move |_| close()>
                    {ts("tildaEditor.close")}
                </button>
            </footer>
        </dialog>
    }
}
