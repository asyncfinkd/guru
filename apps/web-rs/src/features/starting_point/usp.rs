//! Gate 0 «УТП · Компания», an optional block. Port of `usp.tsx`: four parts
//! and the unified wording saved serially on blur, «Удалить УТП» and the list
//! of saved variants.

use guru_contracts::{CompanyUsp, UspState, Uuid};
use guru_ui::{Alert, Button, ButtonVariant, Disclosure, TextAreaField, confirm};
use leptos::prelude::*;

use super::company::error_message;
use super::company_model::{Draft, USP_FIELDS, USP_PARTS, variant_text};
use super::goals::invalidate;
use super::statements::StatementSkeleton;
use crate::forms::serial_save::{
    SaveState, Serial, conflict_current, field_error, is_conflict, is_field_error,
};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

fn tu(key: &str) -> String {
    t(&format!("startingPoint.usp.{key}"))
}

#[component]
pub fn UspBlock(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let usp = queries
        .usp
        .observe(move || cache.project_key(Some(project)));
    let queries = StoredValue::new_local(queries);
    let phase = Memo::new(move |_| {
        if usp.error().is_some() {
            0
        } else if usp.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || usp.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <StatementSkeleton fields=4 /> }.into_any(),
        _ => {
            let data = Memo::new(move |previous: Option<&UspState>| {
                usp.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            let history_length = Memo::new(move |_| data.with(|d| d.history.len()));
            let history = Memo::new(move |_| {
                data.with(|d| {
                    d.history
                        .iter()
                        .map(variant_text)
                        .filter(|text| !text.is_empty())
                        .collect::<Vec<_>>()
                })
            });
            view! {
                <div class="flex flex-col gap-4">
                    <small class="text-xs text-ink-muted">{tu("optional")}</small>
                    // A fresh form after «Удалить УТП»: the history grows by one.
                    {move || {
                        // Read, not only tracked: a never read memo counts as changed once.
                        history_length.with(|_| ());
                        let initial = data.with_untracked(|d| d.current.clone());
                        view! { <UspForm project initial queries=queries.get_value() /> }
                    }}
                    {move || {
                        let items = history.get();
                        (!items.is_empty()).then(|| view! {
                            <Disclosure preference="usp:UspBlock" class_name="rounded-lg border border-line">
                                <summary class="cursor-pointer px-4 py-2 text-sm font-medium">{tu("history")}</summary>
                                <ul class="divide-y divide-line border-t border-line">
                                    {items.into_iter().map(|text| view! { <li class="px-4 py-2 text-sm">{text}</li> }).collect_view()}
                                </ul>
                            </Disclosure>
                        })
                    }}
                </div>
            }
            .into_any()
        }
    })
    .into_any()
}

#[component]
fn UspForm(project: Uuid, initial: CompanyUsp, queries: ApiQueries) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let draft = RwSignal::new(Draft::from_value(USP_FIELDS, Some(&initial)));
    // Reactive, since «Удалить УТП» depends on what is saved.
    let saved = RwSignal::new(draft.get_untracked());
    let version = RwSignal::new(initial.version);
    let state = RwSignal::new(SaveState::Idle);
    let conflict = RwSignal::new(false);
    let serial = Serial::new();
    let on_conflict = move |error: &guru_api_client::ApiError,
                            version: &ArcRwSignal<i64>,
                            saved: &ArcRwSignal<Draft>| {
        let current = conflict_current::<CompanyUsp>(error);
        if let Some(current) = &current {
            version.set(current.version);
        }
        let fresh = Draft::from_value(USP_FIELDS, current.as_ref());
        saved.set(fresh.clone());
        draft.try_set(fresh);
        conflict.try_set(true);
        state.try_set(SaveState::Idle);
    };
    let save = {
        move |_| {
            let Some(next) = draft.try_get_untracked() else {
                return; // blurred by its own removal
            };
            if saved.with_untracked(|saved| *saved == next) {
                return;
            }
            state.set(SaveState::Saving);
            let queries = queries.get_value();
            let (saved, version) = (ArcRwSignal::from(saved), ArcRwSignal::from(version));
            serial.run(async move {
                let current = version.get_untracked();
                match queries
                    .api()
                    .save_usp(project, current, &next.text_body())
                    .await
                {
                    Ok(result) => {
                        version.set(result.version);
                        saved.set(next);
                        state.try_set(SaveState::Saved);
                    }
                    Err(error) if is_conflict(&error) => on_conflict(&error, &version, &saved),
                    Err(error) => {
                        state.try_set(SaveState::Error(error));
                    }
                }
                invalidate(&queries, project);
            });
        }
    };
    let remove = move |_| {
        if !confirm(&tu("removeConfirm")) {
            return;
        }
        let queries = queries.get_value();
        let (saved, version) = (ArcRwSignal::from(saved), ArcRwSignal::from(version));
        serial.run(async move {
            let current = version.get_untracked();
            match queries.api().archive_usp(project, current).await {
                Ok(()) => {}
                Err(error) if is_conflict(&error) => on_conflict(&error, &version, &saved),
                Err(error) => {
                    state.try_set(SaveState::Error(error));
                }
            }
            invalidate(&queries, project);
        });
    };
    let field = move |key: &'static str| {
        view! {
            <TextAreaField
                label=tu(&format!("fields.{key}"))
                hint=tu(&format!("hints.{key}"))
                hint_above=key != "unified"
                attr:placeholder=tu(&format!("placeholders.{key}"))
                value=Signal::derive(move || draft.with(|d| d.get(key)))
                error=Signal::derive(move || state.with(|s| field_error(s.error(), key)).unwrap_or_default())
                on_change=Callback::new(move |text: String| {
                    conflict.set(false);
                    draft.update(|d| *d = d.with(key, text));
                })
                on:blur=save
            />
        }
    };
    // «Удалить УТП» is offered once something is saved.
    let has_content = Memo::new(move |_| version.get() > 0 && saved.with(Draft::any_filled));
    view! {
        <div class="flex flex-col gap-4">
            {move || conflict.get().then(|| view! { <Alert>{tu("conflict")}</Alert> })}
            <div class="flex flex-col gap-1">
                {USP_PARTS.iter().map(|key| view! {
                    {field(key)}
                    <span aria-hidden="true" class="text-center text-ink-faint">"↓"</span>
                }).collect_view()}
            </div>
            <div class="flex flex-col gap-2">
                {field("unified")}
                <p class="text-xs text-ink-faint">{tu("example")}</p>
            </div>
            {move || state.with(|s| s.error().filter(|e| !is_field_error(e)).map(error_message)).map(|m| view! { <Alert>{m}</Alert> })}
            <div class="flex flex-wrap items-center justify-between gap-2">
                <p role="status" class="text-xs text-ink-muted">{move || t(state.with(SaveState::status_key))}</p>
                {move || has_content.get().then(|| view! {
                    <Button variant=ButtonVariant::Ghost class_name="!h-8" on:click=remove>{tu("remove")}</Button>
                })}
            </div>
        </div>
    }
}
