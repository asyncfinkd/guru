//! «+ Новая задача» in the project sidebar (React `features/reports/quick-task.tsx`,
//! docs/domain/03 «Task journal · Adding»).

use guru_contracts::{JournalSection, JournalTaskInput};
use guru_ui::{Alert, project_disclosure_identity};
use leptos::{html, prelude::*};

use crate::{
    i18n::t,
    queries::{ProjectKey, use_api_queries},
};

fn quick(key: &str) -> String {
    t(&format!("reports.quick.{key}"))
}

/// The journal section list stored by React `journal-open.ts`: sorted, comma-separated.
pub fn open_sections_with(raw: &str, section: JournalSection) -> String {
    let mut sections = raw
        .split(',')
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    sections.push(section.as_str().to_owned());
    sections.sort();
    sections.dedup();
    sections.join(",")
}

#[cfg(target_arch = "wasm32")]
fn open_journal_section(identity: &str, section: JournalSection) {
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    else {
        return;
    };
    let key = format!("guru.journal.open.{identity}");
    let raw = storage.get_item(&key).ok().flatten().unwrap_or_default();
    let _ = storage.set_item(&key, &open_sections_with(&raw, section));
}
#[cfg(not(target_arch = "wasm32"))]
fn open_journal_section(_identity: &str, _section: JournalSection) {}

/// `project` is `None` for an invalid project id: the composer still opens, and
/// saving fails with the generic error, as the rejected request does in React.
#[component]
pub fn QuickTask(project_id: String, project: Option<ProjectKey>) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let queries = StoredValue::new_local(queries);
    let identity = StoredValue::new(project_disclosure_identity().unwrap_or(project_id));
    let open = RwSignal::new(false);
    let text = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    // Like React `add.reset()`: closing detaches the composer from a running
    // save. The save still updates the cache but no longer touches this view.
    let attempt = StoredValue::new(0_u32);
    let input = NodeRef::<html::Textarea>::new();
    let close = move || {
        attempt.update_value(|attempt| *attempt += 1);
        open.set(false);
        text.set(String::new());
        pending.set(false);
        error.set(None);
    };
    let submit = move |task: String| {
        let Some(project) = project else {
            error.set(Some(t("errors.generic")));
            return;
        };
        attempt.update_value(|attempt| *attempt += 1);
        let current = attempt.get_value();
        pending.set(true);
        error.set(None);
        let queries = queries.get_value();
        leptos::task::spawn_local(async move {
            let body = JournalTaskInput {
                section: JournalSection::New,
                task,
            };
            let result = queries
                .api()
                .add_journal_task(project.project_id, &body)
                .await;
            let result = result.map(|created| {
                if queries.cache.is_current(project.session.epoch) {
                    queries.journal_created(project, created);
                }
            });
            // `None` once the shell is unmounted.
            if attempt.try_get_value() != Some(current) {
                return;
            }
            match result {
                Ok(()) => {
                    identity.with_value(|identity| {
                        open_journal_section(identity, JournalSection::New);
                    });
                    close();
                }
                Err(failure) => {
                    pending.set(false);
                    error.set(Some(
                        failure
                            .server_message()
                            .map(str::to_owned)
                            .unwrap_or_else(|| t("errors.generic")),
                    ));
                }
            }
        });
    };
    // React `autoFocus`: the composer receives focus when it mounts.
    Effect::new(move |_| {
        if let Some(element) = input.get() {
            let _ = element.focus();
        }
    });
    let save = move |_| {
        let title = text.get_untracked().trim().to_owned();
        if title.is_empty() {
            if let Some(element) = input.get_untracked() {
                let _ = element.focus();
            }
            return;
        }
        submit(title);
    };
    view! {
        <Show when=move || open.get() fallback=move || view! {
            <button type="button" on:click=move |_| open.set(true)
                class="mb-2 block w-full rounded-lg px-2 py-2 text-left text-sm text-ink-muted hover:bg-canvas hover:text-ink">
                {quick("open")}
            </button>
        }>
            <div class="mb-2 flex flex-col gap-2 rounded-lg border border-line bg-canvas p-2">
                <label for="quick-task-input" class="text-xs font-medium text-ink">{quick("label")}</label>
                <textarea id="quick-task-input" node_ref=input rows="3"
                    prop:value=move || text.get() placeholder=quick("placeholder")
                    on:input=move |event| text.set(event_target_value(&event))
                    class="resize-y rounded-lg border border-line bg-surface px-2 py-1.5 text-sm text-ink placeholder:text-ink-faint focus:border-brand focus:outline-none"></textarea>
                {move || error.get().map(|message| view! { <Alert>{message}</Alert> })}
                <div class="flex gap-2">
                    <button type="button" on:click=save disabled=move || pending.get()
                        class="rounded-md bg-brand px-3 py-1.5 text-xs font-medium text-on-brand hover:bg-brand-hover disabled:opacity-60">
                        {quick("save")}
                    </button>
                    <button type="button" on:click=move |_| close()
                        class="rounded-md border border-line bg-surface px-3 py-1.5 text-xs text-ink hover:bg-canvas">
                        {quick("close")}
                    </button>
                </div>
            </div>
        </Show>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_open_sections_stay_sorted_and_unique() {
        assert_eq!(open_sections_with("", JournalSection::New), "new");
        assert_eq!(
            open_sections_with("work,done", JournalSection::New),
            "done,new,work"
        );
        assert_eq!(open_sections_with("new", JournalSection::New), "new");
    }
}
