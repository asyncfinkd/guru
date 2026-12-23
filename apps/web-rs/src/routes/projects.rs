//! Projects list, creation, and versioned row mutations backed by shared queries.
use guru_contracts::{CreateProjectRequest, Project, ProjectLifecycle, UpdateProjectRequest, Uuid};
use guru_ui::{Alert, Button, ButtonVariant, Card};
use leptos::prelude::*;
use leptos_router::components::A;

use super::{auth::error_message, header::AppHeader};
use crate::{
    AppConfig, BUILD_ID,
    i18n::{Options, t, translate},
    queries::{Invalidation, QueryFamily, QueryView, use_api_queries},
};

#[cfg(target_arch = "wasm32")]
fn updated_text(project: &Project) -> String {
    use js_sys::{Array, Date, Intl::DateTimeFormat, Object, Reflect};
    use wasm_bindgen::JsValue;
    let locales = Array::of1(&JsValue::from_str("ru"));
    let options = Object::new();
    let _ = Reflect::set(&options, &"dateStyle".into(), &"medium".into());
    let _ = Reflect::set(&options, &"timeStyle".into(), &"short".into());
    let formatter = DateTimeFormat::new(&locales, &options);
    let date = Date::new(&JsValue::from_f64(
        project.updated_at.timestamp_millis() as f64
    ));
    let formatted = formatter
        .format()
        .call1(&JsValue::UNDEFINED, &date)
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default();
    translate(
        "projects.updated",
        Options {
            args: &[("date", &formatted)],
            ..Default::default()
        },
    )
}
#[cfg(not(target_arch = "wasm32"))]
fn updated_text(project: &Project) -> String {
    translate(
        "projects.updated",
        Options {
            args: &[("date", &project.updated_at.to_string())],
            ..Default::default()
        },
    )
}

#[component]
pub fn ProjectsPage() -> impl IntoView {
    let config = expect_context::<AppConfig>();
    let queries = use_api_queries().expect("authenticated API context");
    let cache = queries.cache;
    let show_archived = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let projects = queries
        .projects
        .observe(move || cache.projects_key(show_archived.get()));
    let create = Action::new_local(move |body: &CreateProjectRequest| {
        let queries = queries.clone();
        let body = body.clone();
        async move {
            let epoch = queries.cache.auth_epoch();
            let result = queries.api().create_project(&body).await;
            if result.is_ok() && queries.cache.is_current(epoch) {
                let _ = name.try_set(String::new());
                queries
                    .cache
                    .mutation_succeeded(epoch, &[Invalidation::Family(QueryFamily::Projects)]);
            }
            result
        }
    });
    let pending = create.pending();
    view! {
        <div class="min-h-screen" data-route="projects" data-build-id=BUILD_ID data-api-origin=config.api_origin>
            <AppHeader />
            <main class="mx-auto max-w-3xl px-6 py-10">
                <div class="mb-6 flex items-end justify-between gap-4">
                    <h1 class="text-2xl font-semibold">{t("projects.title")}</h1>
                    <label class="flex items-center gap-2 text-sm text-ink-muted">
                        <input type="checkbox" prop:checked=move || show_archived.get() on:change=move |event| show_archived.set(event_target_checked(&event)) class="accent-brand" />
                        {t("projects.showArchived")}
                    </label>
                </div>
                <form class="mb-6 flex gap-2" on:submit=move |event| {
                    event.prevent_default();
                    let value = name.get_untracked();
                    if !value.trim().is_empty() && !pending.get_untracked() { create.dispatch_local(CreateProjectRequest { name: value }); }
                }>
                    <input aria-label=t("projects.newPlaceholder") placeholder=t("projects.newPlaceholder") prop:value=move || name.get() on:input=move |event| name.set(event_target_value(&event))
                        class="h-10 flex-1 rounded-lg border border-line bg-surface px-3 text-sm placeholder:text-ink-faint focus:border-brand focus:outline-none" />
                    <Button button_type="submit" attr:disabled=move || pending.get() || name.get().trim().is_empty()>{t("projects.create")}</Button>
                </form>
                {move || (!pending.get()).then(|| create.value().get().and_then(Result::err)).flatten().map(|error| view! {
                    <div class="mb-4"><Alert>{error_message(&error)}</Alert></div>
                })}
                {move || projects.error().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                <Show when=move || projects.data().is_some_and(|items| items.is_empty())>
                    <Card class_name="px-6 py-12 text-center text-sm text-ink-muted">{t("projects.empty")}</Card>
                </Show>
                <Show when=move || projects.data().is_some_and(|items| !items.is_empty())>
                    <Card>
                        <ul class="divide-y divide-line">
                            <For each={move || projects.data().unwrap_or_default().into_iter().map(|project| project.id).collect::<Vec<_>>()} key=|id| *id
                                children={move |id| view! { <ProjectRow id=id projects=projects /> }} />
                        </ul>
                    </Card>
                </Show>
            </main>
        </div>
    }
}

#[component]
fn ProjectRow(id: Uuid, projects: QueryView<Vec<Project>>) -> impl IntoView {
    let project = Signal::derive_local(move || {
        projects
            .data()
            .and_then(|items| items.into_iter().find(|project| project.id == id))
    });
    let initial = project.get_untracked().expect("listed project");
    let editing = RwSignal::new(false);
    let draft = RwSignal::new(initial.name);
    let rename_input = NodeRef::<leptos::html::Input>::new();
    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        if editing.get()
            && let Some(input) = rename_input.get()
        {
            let _ = input.focus();
            // Focus immediately as in the reference. The horizontal scroll
            // needs the mounted value and layout, which are ready next frame.
            let end = input.value().encode_utf16().count() as u32;
            let _ = input.set_selection_range(end, end);
            request_animation_frame(move || {
                if input.is_connected() && input.scroll_width() > input.client_width() {
                    input.set_scroll_left(input.scroll_width());
                }
            });
        }
    });
    let queries = use_api_queries().expect("authenticated API context");
    let update = Action::new_local(move |(version, body): &(i64, UpdateProjectRequest)| {
        let queries = queries.clone();
        let version = *version;
        let body = body.clone();
        async move {
            let epoch = queries.cache.auth_epoch();
            let result = queries.api().update_project(id, version, &body).await;
            if queries.cache.is_current(epoch) {
                if let Ok(saved) = &result {
                    let _ = editing.try_set(false);
                    if let Some(key) = queries.cache.project_key(Some(id)) {
                        queries.project.set_saved(key, saved.clone());
                    }
                    queries
                        .cache
                        .mutation_succeeded(epoch, &[Invalidation::Family(QueryFamily::Projects)]);
                } else {
                    queries
                        .cache
                        .invalidate(&[Invalidation::Family(QueryFamily::Projects)]);
                }
            }
            result
        }
    });
    let pending = update.pending();
    let name = move || {
        project
            .get()
            .map(|project| project.name)
            .unwrap_or_default()
    };
    let archived = move || {
        project
            .get()
            .is_some_and(|project| project.lifecycle_status == ProjectLifecycle::Archived)
    };
    view! {
        <li class="flex flex-col gap-2 px-5 py-4">
            <div class="flex items-center gap-4">
                <div class="min-w-0 flex-1">
                    <Show when=move || editing.get() fallback=move || view! {
                        <A href=format!("/projects/{id}") attr:class="font-medium text-ink hover:text-brand">{name}</A>
                        <p class="mt-0.5 text-xs text-ink-muted">
                            <Show when=archived><span class="mr-2 rounded bg-canvas px-1.5 py-0.5">{t("projects.archived")}</span></Show>
                            {move || project.get().map(|project| updated_text(&project)).unwrap_or_default()}
                        </p>
                    }>
                        <form class="flex gap-2" on:submit=move |event| {
                            event.prevent_default();
                            if let Some(project) = project.get_untracked() && !pending.get_untracked() {
                                update.dispatch_local((project.version, UpdateProjectRequest { name: Some(draft.get_untracked()), ..Default::default() }));
                            }
                        }>
                            <input node_ref=rename_input aria-label=t("projects.rename") prop:value=move || draft.get() on:input=move |event| draft.set(event_target_value(&event))
                                class="h-9 flex-1 rounded-lg border border-line px-3 text-sm focus:border-brand focus:outline-none" />
                            <Button button_type="submit" attr:disabled=move || pending.get() class_name="h-9">{t("projects.save")}</Button>
                            <Button variant=ButtonVariant::Ghost class_name="h-9" on:click=move |_| { editing.set(false); draft.set(name()); }>{t("projects.cancel")}</Button>
                        </form>
                    </Show>
                </div>
                <Show when=move || !editing.get()>
                    <div class="flex shrink-0 gap-1">
                        <Button variant=ButtonVariant::Ghost class_name="h-8 px-3" on:click=move |_| editing.set(true)>{t("projects.rename")}</Button>
                        <Button variant=ButtonVariant::Ghost class_name="h-8 px-3" attr:disabled=move || pending.get() on:click=move |_| {
                            if let Some(project) = project.get_untracked() && !pending.get_untracked() {
                                let lifecycle_status = if project.lifecycle_status == ProjectLifecycle::Archived { ProjectLifecycle::Active } else { ProjectLifecycle::Archived };
                                update.dispatch_local((project.version, UpdateProjectRequest { lifecycle_status: Some(lifecycle_status), ..Default::default() }));
                            }
                        }>{move || t(if archived() { "projects.restore" } else { "projects.archive" })}</Button>
                    </div>
                </Show>
            </div>
            {move || (!pending.get()).then(|| update.value().get().and_then(Result::err)).flatten().map(|error| view! {
                <Alert>{error_message(&error)}</Alert>
            })}
        </li>
    }
}
