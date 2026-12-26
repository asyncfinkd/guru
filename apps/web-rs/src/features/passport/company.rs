//! Passport «Компания».

use guru_api_client::ApiError;
use guru_contracts::{ProjectProfile, SaveProfileRequest, UpdateProjectRequest, Uuid};
use guru_ui::{Alert, Card, TextAreaField, TextField};
use leptos::prelude::*;

use super::page::refresh_project;
use crate::features::starting_point::company::error_message;
use crate::forms::serial_save::{
    SaveProgress, SaveState, Serial, field_error, is_conflict, is_field_error, or_null,
};
use crate::i18n::t;
use crate::queries::{ApiQueries, ProjectKey, use_api_queries};

const FIELDS: [&str; 5] = ["name", "niche", "website", "geography", "description"];
const NAME: usize = 0;
type Facts = [String; 5];

fn tp(key: &str) -> String {
    t(&format!("startingPoint.passport.{key}"))
}

#[component]
pub(super) fn CompanySection(project: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let Some(key) = cache.project_key(Some(project)) else {
        return ().into_any();
    };
    let info = queries.project.observe(move || Some(key));
    let profile = queries.profile.observe(move || Some(key));
    let queries = StoredValue::new_local(queries);
    let failure = Memo::new(move |_| {
        info.error()
            .or_else(|| profile.error())
            .map(|error| error_message(&error))
    });
    let ready = Memo::new(move |_| info.data().is_some() && profile.data().is_some());
    let conflict = RwSignal::new(false);
    let generation = RwSignal::new(0_u32);
    (move || {
        if let Some(message) = failure.get() {
            return Some(view! { <Alert>{message}</Alert> }.into_any());
        }
        ready.get().then(|| {
            view! {
                <Card class_name="p-6">
                    <h2 class="mb-4 text-lg font-semibold">{tp("company")}</h2>
                    {move || conflict.get().then(|| view! {
                        <div class="mb-4"><Alert>{tp("conflict")}</Alert></div>
                    })}
                    <For each=move || [generation.get()] key=|generation| *generation let:_generation>
                        {
                            let name = untrack(|| info.data()).map(|project| project.name).unwrap_or_default();
                            untrack(|| profile.data()).map(|profile| view! {
                                <CompanyForm project_key=key name profile queries=queries.get_value() conflict generation />
                            })
                        }
                    </For>
                </Card>
            }
            .into_any()
        })
    })
    .into_any()
}

fn profile_fields(profile: &ProjectProfile) -> [Option<String>; 4] {
    [
        profile.niche.clone(),
        profile.website.clone(),
        profile.geography.clone(),
        profile.description.clone(),
    ]
}

async fn save_field(
    queries: &ApiQueries,
    key: ProjectKey,
    field: usize,
    value: &str,
    initial: &ProjectProfile,
) -> Result<Option<String>, ApiError> {
    let api = queries.api();
    let project = key.project_id;
    if field == NAME {
        let Some(record) = queries.project.fetch(key).await else {
            return Ok(None); // the session has ended
        };
        let current = match (record.error, record.data) {
            (Some(error), _) => return Err(error),
            (None, Some(current)) => current,
            (None, None) => return Ok(None),
        };
        let body = UpdateProjectRequest {
            lifecycle_status: None,
            name: Some(value.to_owned()),
        };
        let next = api.update_project(project, current.version, &body).await?;
        let name = next.name.clone();
        queries.project.set_saved(key, next);
        return Ok(Some(name));
    }
    let current = queries
        .profile
        .cached(&key)
        .and_then(|record| record.data)
        .unwrap_or_else(|| initial.clone());
    let index = field - 1;
    let mut fields = profile_fields(&current);
    fields[index] = or_null(value);
    let [niche, website, geography, description] = fields;
    let body = SaveProfileRequest {
        niche,
        website,
        geography,
        description,
        timezone: Some(current.timezone),
    };
    let next = api.save_profile(project, current.version, &body).await?;
    let value = profile_fields(&next)[index].clone().unwrap_or_default();
    queries.profile.set_saved(key, next);
    Ok(Some(value))
}

#[component]
fn CompanyForm(
    project_key: ProjectKey,
    name: String,
    profile: ProjectProfile,
    queries: ApiQueries,
    conflict: RwSignal<bool>,
    generation: RwSignal<u32>,
) -> impl IntoView {
    let initial: Facts = [
        name,
        profile.niche.clone().unwrap_or_default(),
        profile.website.clone().unwrap_or_default(),
        profile.geography.clone().unwrap_or_default(),
        profile.description.clone().unwrap_or_default(),
    ];
    let context = StoredValue::new_local((queries, profile));
    let draft = RwSignal::new(initial.clone());
    let saved = RwSignal::new(initial);
    let state = RwSignal::new(SaveState::Idle);
    let serial = Serial::new();
    let progress = StoredValue::new(ArcRwSignal::new(SaveProgress::default()));
    let superseded = StoredValue::new(ArcRwSignal::new(false));
    let own = generation.get_untracked();
    let save = move |field: usize| {
        // Removing the focused field also blurs it. After a conflict a new form
        // replaces this one: what was being typed must not be saved over it.
        if generation.try_get_untracked() != Some(own) {
            return;
        }
        let Some(value) = draft.try_with_untracked(|draft| draft[field].clone()) else {
            return;
        };
        let progress = progress.get_value();
        if !progress.with_untracked(|progress| progress.unconfirmed(field))
            && saved.with_untracked(|saved| saved[field] == value)
        {
            if let Some(Some(next)) =
                progress.try_update(|progress| progress.confirm_current(field))
            {
                state.try_set(next);
            }
            return;
        }
        progress.update_untracked(|progress| progress.begin(field));
        state.set(SaveState::Saving);
        let (queries, profile) = context.get_value();
        let saved = ArcRwSignal::from(saved);
        let superseded = superseded.get_value();
        serial.run(async move {
            if superseded.get_untracked() {
                return;
            }
            let result = save_field(&queries, project_key, field, &value, &profile).await;
            if result.as_ref().is_err_and(is_conflict) {
                superseded.set(true);
                refresh_project(&queries, project_key).await;
                conflict.try_set(true);
                generation.try_update(|generation| *generation += 1);
                return;
            }
            let result = result.map(|value| {
                if let Some(value) = value {
                    saved.update(|saved| saved[field] = value);
                    queries.invalidate_project(project_key);
                }
            });
            let next = progress.try_update(|progress| progress.finish(field, result));
            if let Some(next) = next {
                state.try_set(next);
            }
        });
    };
    let value =
        move |field: usize| Signal::derive(move || draft.with(|draft| draft[field].clone()));
    let error = move |field: usize| {
        Signal::derive(move || {
            state
                .with(|state| field_error(state.error(), FIELDS[field]))
                .unwrap_or_default()
        })
    };
    let change = move |field: usize| {
        Callback::new(move |text: String| {
            conflict.set(false);
            draft.update(|draft| draft[field] = text);
            if let Some(next) =
                progress.with_value(|progress| progress.try_update(|progress| progress.edit(field)))
            {
                state.set(next);
            }
        })
    };
    let failure = Memo::new(move |_| {
        state.with(|state| {
            state
                .error()
                .filter(|error| !is_field_error(error))
                .map(error_message)
        })
    });
    view! {
        <div class="flex flex-col gap-4">
            <TextField label=tp("name") value=value(0) error=error(0) on_change=change(0) on:blur=move |_| save(0) />
            <TextField label=tp("niche") value=value(1) error=error(1) on_change=change(1) on:blur=move |_| save(1) />
            <TextField label=tp("website") input_mode="url" attr:autocomplete="url"
                value=value(2) error=error(2) on_change=change(2) on:blur=move |_| save(2) />
            <TextField label=tp("geography") value=value(3) error=error(3) on_change=change(3) on:blur=move |_| save(3) />
            <TextAreaField label=tp("description") value=value(4) error=error(4) on_change=change(4) on:blur=move |_| save(4) />
            <p role="status" class="text-sm text-ink-muted">{move || t(state.with(SaveState::status_key))}</p>
            {move || failure.get().map(|message| view! { <div><Alert>{message}</Alert></div> })}
        </div>
    }
}
