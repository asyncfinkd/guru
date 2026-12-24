//! «Изменить» of a company service: the compact list of steps, the step form and
//! the fields a step got from it. Port of `step-editor.tsx`.

use std::time::Duration;

use guru_contracts::{
    ServiceStep, StepResult, StepState, TrafficCustomField, TrafficFieldInput, TrafficFieldKind,
    TrafficLayout, TrafficLayoutInput, TrafficReadiness, TrafficService, TrafficStepEdit,
    TrafficStepRestore, Uuid,
};
use guru_ui::Alert;
use leptos::leptos_dom::helpers::set_timeout_with_handle;
use leptos::{html, prelude::*};

use super::save::Save;
use super::service::latest;
use super::step_editor_view::{
    Draft, edit_groups, field_names, form_of, has_data, remove_step, save_step,
};
use crate::features::starting_point::company::{error_message, ta};
use crate::forms::blur::on_leave;
use crate::forms::{serial_save::js_trim, uncontrolled::DefaultInput};
use crate::i18n::t;

const TEXT_BUTTON: &str = "text-sm font-semibold hover:underline disabled:opacity-50";
const DELETE_BUTTON: &str =
    "text-sm font-semibold hover:underline disabled:opacity-50 text-status-problem";
const INPUT: &str = "w-full rounded-md border border-line bg-surface px-3 py-2 text-sm font-normal text-ink focus:outline-none focus:ring-2 focus:ring-ink/20";
const AREA: &str = "w-full rounded-md border border-line bg-surface px-3 py-2 text-sm font-normal text-ink focus:outline-none focus:ring-2 focus:ring-ink/20 resize-y";
const LABEL: &str = "flex flex-col gap-1 text-xs font-bold text-ink-muted";
/// How long «Шаг удалён · Отменить» stays.
const UNDO: Duration = Duration::from_secs(6);

fn te(key: &str) -> String {
    t(&format!("traffic.editor.{key}"))
}

fn new_id(prefix: &str) -> String {
    let uuid = window().crypto().expect("crypto").random_uuid();
    format!("{prefix}_{}", uuid.replace('-', ""))
}

/// The open form of the page and its service: only one can be open at a time. It
/// outlives the editor, so «Изменить» shows an open form again.
#[derive(Clone, Copy)]
struct ActiveForm(RwSignal<Option<(String, Draft)>>);

pub fn provide_active_form() {
    provide_context(ActiveForm(RwSignal::new(None)));
}

/// The removed step kept for «Отменить».
#[derive(Clone)]
struct Undo {
    layout: TrafficLayout,
    step: String,
    result: Option<StepResult>,
    values: std::collections::BTreeMap<String, String>,
}

/// What the rows of one editor share.
#[derive(Clone, Copy)]
struct Editor {
    project: Uuid,
    id: StoredValue<String>,
    data: Memo<TrafficReadiness>,
    service: Memo<TrafficService>,
    active: ActiveForm,
    confirming: RwSignal<String>,
    undo: RwSignal<Option<Undo>>,
    save: Save,
}

impl Editor {
    /// The open form of this service.
    fn draft(self) -> Option<Draft> {
        self.active.0.with(|active| {
            let (service, draft) = active.as_ref()?;
            self.id
                .with_value(|id| id == service)
                .then(|| draft.clone())
        })
    }
    fn open(self, draft: Draft) {
        self.active.0.set(Some((self.id.get_value(), draft)));
        self.confirming.set(String::new());
    }
    fn close(self) {
        if untrack(|| self.draft()).is_some() {
            self.active.0.set(None);
        }
        self.confirming.set(String::new());
    }
    fn layout(self) -> Option<TrafficLayout> {
        self.service
            .with_untracked(|service| service.layout.clone())
    }
    fn put(
        self,
        layout: TrafficLayout,
        restore: Option<TrafficStepRestore>,
        saved: impl FnOnce() + 'static,
    ) {
        let (project, service) = (self.project, self.id.get_value());
        let body = TrafficLayoutInput { layout, restore };
        self.save.run(
            async move |api| api.set_service_layout(project, &service, &body).await,
            saved,
        );
    }
    fn remove(self, step: &ServiceStep) {
        let Some(layout) = self.layout() else { return };
        let undo = Undo {
            layout: layout.clone(),
            step: step.id.clone(),
            result: step.result,
            values: step
                .fields
                .iter()
                .map(|field| (field.id.clone(), field.value.clone()))
                .collect(),
        };
        self.put(remove_step(layout, &step.id), None, move || {
            self.close();
            self.undo.set(Some(undo));
        });
    }
    fn save_form(self, target: &Draft, form: &TrafficStepEdit, system_fields: bool) {
        if let Some(layout) = self.layout() {
            let next = save_step(layout, target, form, system_fields);
            self.put(next, None, move || self.close());
        }
    }
}

#[component]
pub fn StepEditor(
    project: Uuid,
    id: StoredValue<String>,
    data: Memo<TrafficReadiness>,
    service: Memo<TrafficService>,
) -> impl IntoView {
    let editor = Editor {
        project,
        id,
        data,
        service,
        active: expect_context(),
        confirming: RwSignal::new(String::new()),
        undo: RwSignal::new(None),
        save: Save::new(project),
    };
    Effect::new(move |_| {
        if editor.undo.with(Option::is_none) {
            return;
        }
        let expire = move || {
            editor.undo.try_set(None);
        };
        if let Ok(timer) = set_timeout_with_handle(expire, UNDO) {
            on_cleanup(move || timer.clear());
        }
    });
    let groups = Memo::new(move |_| service.with(|s| edit_groups(s).len()));
    let toast = move || {
        editor.undo.get().map(|undo| {
            let restore = move |_| {
                let undo = undo.clone();
                editor.undo.set(None);
                let restore = TrafficStepRestore {
                    result: undo.result,
                    step_id: undo.step,
                    values: undo.values,
                };
                editor.put(undo.layout, Some(restore), || {});
            };
            view! {
                <div role="status" class="fixed bottom-5 left-1/2 z-50 flex -translate-x-1/2 items-center gap-1.5 rounded-md border border-line bg-surface px-4 py-2.5 text-sm whitespace-nowrap shadow-lg">
                    {te("deleted")}
                    <button type="button" class="font-semibold underline" on:click=restore>{te("undo")}</button>
                </div>
            }
        })
    };
    view! {
        <div class="flex flex-col gap-4" on:keydown=move |event| {
            let busy = untrack(|| editor.draft()).is_some()
                || editor.confirming.with_untracked(|id| !id.is_empty());
            if event.key() == "Escape" && busy {
                event.prevent_default();
                editor.close();
            }
        }>
            {move || editor.save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <For each=move || 0..groups.get() key=|at| *at let:at><Group editor at /></For>
            {toast}
        </div>
    }
}

#[component]
fn Group(editor: Editor, at: usize) -> impl IntoView {
    let service = editor.service;
    let group = latest(move || service.with(|s| edit_groups(s).into_iter().nth(at)));
    let title = Memo::new(move |_| group.with(|g| g.title.clone()));
    let steps = Memo::new(move |_| {
        group.with(|g| {
            g.steps
                .iter()
                .map(|step| step.id.clone())
                .collect::<Vec<_>>()
        })
    });
    // The form of a new step stays while «+ Добавить шаг» gives it another id.
    let adding =
        Memo::new(move |_| matches!(editor.draft(), Some(Draft::New { group, .. }) if group == at));
    let save_new = move |form: TrafficStepEdit| {
        if let Some(draft) = untrack(|| editor.draft()) {
            editor.save_form(&draft, &form, false);
        }
    };
    view! {
        <section class="flex flex-col">
            {move || Some(title.get()).filter(|title| !title.is_empty()).map(|title| view! {
                <h4 class="text-sm font-semibold">{title}</h4>
            })}
            <ol class="flex flex-col">
                <For each=move || steps.get() key=|id| id.clone() let:id>
                    <Row editor group id at />
                </For>
                {move || adding.get().then(|| view! {
                    <li class="border-b border-line py-4 sm:pl-[72px]">
                        <StepForm title=te("newTitle") editor step=None on_save=save_new />
                    </li>
                })}
            </ol>
            {move || (steps.with(Vec::is_empty) && !adding.get()).then(|| view! {
                <p class="mt-3 text-xs text-ink-muted sm:ml-[72px]">{te("empty")}</p>
            })}
            <button type="button"
                class="text-sm font-semibold hover:underline disabled:opacity-50 mt-2 self-start sm:ml-[72px]"
                on:click=move |_| editor.open(Draft::New { group: at, id: new_id("custom") })>
                {te("addStep")}
            </button>
        </section>
    }
}

/// A compact row, or the form of its step.
#[component]
fn Row(
    editor: Editor,
    group: Memo<super::step_editor_view::EditGroup>,
    id: String,
    at: usize,
) -> impl IntoView {
    let id = StoredValue::new(id);
    let is = move |other: &str| id.with_value(|id| id == other);
    let step = latest(move || group.with(|g| g.steps.iter().find(|step| is(&step.id)).cloned()));
    let number = Memo::new(move |_| {
        let before: usize = editor
            .service
            .with(|s| edit_groups(s).iter().take(at).map(|g| g.steps.len()).sum());
        let index = group.with(|g| g.steps.iter().position(|step| is(&step.id)));
        format!("{:02}", before + index.unwrap_or_default() + 1)
    });
    let editing =
        Memo::new(move |_| matches!(editor.draft(), Some(Draft::Edit(edited)) if is(&edited)));
    let confirming = Memo::new(move |_| editor.confirming.with(|confirming| is(confirming)));
    let what = Memo::new(move |_| step.with(|s| s.what.clone()));
    let circle = move || {
        step.with(|s| match s.state {
            StepState::Ready => "✓",
            StepState::Problem => "!",
            _ => "",
        })
    };
    let fields = move || {
        let names = step.with(field_names);
        if names.is_empty() {
            te("noFields")
        } else {
            ta("traffic.editor.fields", &[("names", &names.join(", "))])
        }
    };
    let pending = editor.save.pending;
    let remove = move || editor.remove(&step.get_untracked());
    let ask = move |_| {
        let data = editor.data;
        let asks =
            data.with_untracked(|d| step.with_untracked(|step| has_data(step, &d.website, &d.crm)));
        if asks {
            editor.active.0.set(None);
            editor.confirming.set(id.get_value());
        } else {
            remove();
        }
    };
    let save = move |form: TrafficStepEdit| {
        let system = step.with_untracked(|step| !step.system_fields.is_empty());
        editor.save_form(&Draft::Edit(id.get_value()), &form, system);
    };
    let row = move || {
        view! {
            <div class="grid grid-cols-[28px_32px_minmax(0,1fr)] items-center gap-3 py-3 sm:grid-cols-[28px_32px_minmax(0,1fr)_auto]">
                <span class="text-xs font-semibold text-ink-muted">{number}</span>
                <span aria-hidden="true"
                    class="flex h-6 w-6 items-center justify-center rounded-full border border-line text-xs opacity-70">
                    {circle}
                </span>
                <span class="flex min-w-0 flex-col gap-0.5">
                    <strong class="text-sm font-semibold break-words">{what}</strong>
                    <small class="text-xs text-ink-muted">{fields}</small>
                </span>
                <span class="col-start-3 flex flex-wrap items-center gap-3 sm:col-start-auto">
                    <button type="button" class=TEXT_BUTTON
                        on:click=move |_| editor.open(Draft::Edit(id.get_value()))>{te("edit")}</button>
                    <button type="button" class=DELETE_BUTTON disabled=pending on:click=ask>{te("delete")}</button>
                </span>
            </div>
            {move || confirming.get().then(|| {
                let cancel = NodeRef::<html::Button>::new();
                cancel.on_load(|button| {
                    let _ = button.focus();
                });
                view! {
                    <div class="flex flex-wrap items-center justify-between gap-3 border-t border-line py-3 text-sm sm:pl-[72px]">
                        <span>{move || ta("traffic.editor.confirmDelete", &[("title", &what.get())])}</span>
                        <span class="flex gap-3">
                            <button type="button" node_ref=cancel class=TEXT_BUTTON
                                on:click=move |_| editor.confirming.set(String::new())>{te("cancel")}</button>
                            <button type="button" class=DELETE_BUTTON disabled=pending
                                on:click=move |_| remove()>{te("delete")}</button>
                        </span>
                    </div>
                }
            })}
        }
    };
    view! {
        <li class=move || if editing.get() { "border-b border-line py-4 sm:pl-[72px]" } else { "border-b border-line" }>
            {move || if editing.get() {
                let step = Some(step.get_untracked());
                view! { <StepForm title=te("editTitle") editor step on_save=save /> }.into_any()
            } else {
                row().into_any()
            }}
        </li>
    }
}

/// «Изменить шаг» / «Новый шаг».
#[component]
fn StepForm(
    title: String,
    editor: Editor,
    step: Option<ServiceStep>,
    #[prop(into)] on_save: Callback<TrafficStepEdit>,
) -> impl IntoView {
    type Get = fn(&TrafficStepEdit) -> &String;
    type Set = fn(&mut TrafficStepEdit) -> &mut String;
    let form = RwSignal::new(form_of(step.as_ref()));
    let system = step.map(|step| step.system_fields).unwrap_or_default();
    let failed = RwSignal::new(false);
    let what = NodeRef::<html::Textarea>::new();
    let focus = move || {
        if let Some(what) = what.get_untracked() {
            let _ = what.focus();
        }
    };
    what.on_load(move |_| focus());
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if form.with_untracked(|form| js_trim(&form.what).is_empty()) {
            failed.set(true);
            focus();
            return;
        }
        on_save.run(form.get_untracked());
    };
    let area = move |key: &str, get: Get, set: Set| {
        view! {
            <label class=LABEL>
                <span>{te(key)}</span>
                <textarea rows="1" class=AREA prop:value=move || form.with(|form| get(form).clone())
                    on:input=move |event| form.update(|form| *set(form) = event_target_value(&event))></textarea>
            </label>
        }
    };
    let fields = if system.is_empty() {
        view! { <FormFields form /> }.into_any()
    } else {
        let names = system.join(", ");
        view! {
            <p class="text-xs text-ink-muted">{ta("traffic.editor.systemFields", &[("names", &names)])}</p>
        }
        .into_any()
    };
    view! {
        <form class="flex w-full max-w-[780px] flex-col gap-4" on:submit=submit>
            <h5 class="text-sm font-semibold">{title}</h5>
            <label class=LABEL>
                <span>{te("what")}</span>
                <textarea node_ref=what rows="2" required class=AREA
                    prop:value=move || form.with(|form| form.what.clone())
                    on:input=move |event| form.update(|form| form.what = event_target_value(&event))></textarea>
            </label>
            {move || failed.get().then(|| view! {
                <small class="text-xs font-bold">{te("whatRequired")}</small>
            })}
            <div class="flex flex-col gap-3">
                {area("where", |f| &f.r#where, |f| &mut f.r#where)}
                {area("check", |f| &f.check, |f| &mut f.check)}
                {area("troubleshooting", |f| &f.troubleshooting, |f| &mut f.troubleshooting)}
                {area("reconciliation", |f| &f.reconciliation, |f| &mut f.reconciliation)}
                <label class=LABEL>
                    <span>{te("source")}</span>
                    <input type="url" class=INPUT prop:value=move || form.with(|form| form.source_url.clone())
                        on:input=move |event| form.update(|form| form.source_url = event_target_value(&event)) />
                </label>
            </div>
            <div class="flex flex-col gap-2.5">
                <strong class="text-sm font-semibold">{te("stepFields")}</strong>
                {fields}
            </div>
            <div class="flex justify-end gap-3">
                <button type="button" class=TEXT_BUTTON on:click=move |_| editor.close()>{te("cancel")}</button>
                <button type="submit" class="text-sm font-semibold hover:underline disabled:opacity-50 font-bold"
                    disabled=editor.save.pending>{te("save")}</button>
            </div>
        </form>
    }
}

/// The step's own fields in the form.
#[component]
fn FormFields(form: RwSignal<TrafficStepEdit>) -> impl IntoView {
    let ids = Memo::new(move |_| {
        form.with(|form| form.fields.iter().map(|f| f.id.clone()).collect::<Vec<_>>())
    });
    let row = move |id: String| {
        let id = StoredValue::new(id);
        let field = latest(move || {
            form.with(|form| {
                let mut fields = form.fields.iter();
                id.with_value(|id| fields.find(|f| f.id == *id).cloned())
            })
        });
        let edit = move |change: &dyn Fn(&mut TrafficCustomField)| {
            form.update(|form| {
                let mut fields = form.fields.iter_mut();
                if let Some(field) = id.with_value(|id| fields.find(|f| f.id == *id)) {
                    change(field);
                }
            });
        };
        let kinds = [
            TrafficFieldKind::Text,
            TrafficFieldKind::Digits,
            TrafficFieldKind::Url,
        ];
        view! {
            <div class="grid grid-cols-[minmax(0,1fr)_minmax(110px,40%)] items-end gap-2.5 sm:grid-cols-[minmax(0,1fr)_minmax(120px,180px)_auto]">
                <label class=LABEL>
                    <span>{te("fieldName")}</span>
                    <input class=INPUT prop:value=move || field.with(|f| f.label.clone())
                        on:input=move |event| {
                            let label = event_target_value(&event);
                            edit(&|field| field.label = label.clone());
                        } />
                </label>
                <label class=LABEL>
                    <span>{te("fieldType")}</span>
                    <select class=INPUT on:change=move |event| {
                        let value = event_target_value(&event);
                        if let Some(kind) = kinds.into_iter().find(|kind| kind.as_str() == value) {
                            edit(&|field| field.kind = kind);
                        }
                    }>
                        {kinds.map(|kind| view! {
                            <option value=kind.as_str() prop:selected=move || field.with(|f| f.kind == kind)>
                                {te(&format!("kinds.{}", kind.as_str()))}
                            </option>
                        }).collect_view()}
                    </select>
                </label>
                <button type="button"
                    class="text-sm font-semibold hover:underline disabled:opacity-50 justify-self-start text-status-problem"
                    on:click=move |_| form.update(|form| id.with_value(|id| form.fields.retain(|f| f.id != *id)))>
                    {te("removeField")}
                </button>
            </div>
        }
    };
    let add = move |_| {
        form.update(|form| {
            form.fields.push(TrafficCustomField {
                id: new_id("field"),
                kind: TrafficFieldKind::Text,
                label: String::new(),
            });
        });
    };
    view! {
        <For each=move || ids.get() key=|id| id.clone() children=row />
        <button type="button" class="text-sm font-semibold hover:underline disabled:opacity-50 self-start"
            on:click=add>{te("addField")}</button>
    }
}

/// The fields the user gave a step, in the normal view; saved on blur. React
/// shows no error here.
#[component]
pub fn StepFieldInputs(
    project: Uuid,
    service: StoredValue<String>,
    step: Memo<ServiceStep>,
) -> impl IntoView {
    let save = Save::new(project);
    let fields = Memo::new(move |_| {
        step.with(|step| {
            let field = |f: &guru_contracts::TrafficStepField| (f.id.clone(), f.kind);
            step.fields.iter().map(field).collect::<Vec<_>>()
        })
    });
    let input = move |(id, kind): (String, TrafficFieldKind)| {
        let id = StoredValue::new(id);
        let field = latest(move || {
            step.with(|step| {
                let mut fields = step.fields.iter();
                id.with_value(|id| fields.find(|f| f.id == *id).cloned())
            })
        });
        let value = Signal::derive(move || field.with(|f| f.value.clone()));
        let digits = kind == TrafficFieldKind::Digits;
        let leave = move |value: String| {
            if field.with_untracked(|f| f.value == value) {
                return;
            }
            let (service, step) = (service.get_value(), step.with_untracked(|s| s.id.clone()));
            let (field, body) = (id.get_value(), TrafficFieldInput { value });
            save.run(
                async move |api| {
                    api.set_step_field(project, &service, &step, &field, &body)
                        .await
                },
                || {},
            );
        };
        view! {
            <label class=if digits {
                "flex flex-col gap-1 text-xs font-bold text-ink-muted max-w-[180px]"
            } else {
                LABEL
            }>
                <span>{move || field.with(|f| f.label.clone())}</span>
                <DefaultInput name="" input_type=if kind == TrafficFieldKind::Url { "url" } else { "text" }
                    value class=INPUT attr:inputmode=digits.then_some("numeric")
                    attr:pattern=digits.then_some("[0-9]*") on:blur=move |event| on_leave(&event, leave) />
            </label>
        }
    };
    let any = Memo::new(move |_| fields.with(|fields| !fields.is_empty()));
    move || {
        any.get().then(|| view! {
            <div class="flex w-full max-w-[420px] flex-col gap-2.5">
                <For each=move || fields.get() key=|(id, kind)| (id.clone(), kind.as_str()) children=input />
            </div>
        })
    }
}
