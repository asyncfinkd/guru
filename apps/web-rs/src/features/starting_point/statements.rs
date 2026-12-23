//! Gate 0 «Цель бренда · Компания» and «Позиционирование · Компания». Port of
//! `brand-purpose.tsx` and `positioning.tsx`: one versioned document each,
//! saved serially on blur, reloaded from the server on a version conflict.

use guru_api_client::ApiError;
use guru_contracts::Uuid;
use guru_ui::{Alert, TextAreaField};
use leptos::prelude::*;
use serde_json::Value;

use super::company::{
    FieldSkeleton, Loading, SaveLine, SaveLineSkeleton, ScopeSkeleton, error_message,
};
use super::company_model::{BRAND_FIELDS, Draft, POSITIONING_FIELDS};
use super::goals::invalidate;
use crate::forms::serial_save::{SaveState, Serial, conflict_current, field_error, is_conflict};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

#[derive(Clone, Copy, PartialEq)]
enum Statement {
    Brand,
    Positioning,
}

impl Statement {
    fn prefix(self) -> &'static str {
        match self {
            Self::Brand => "startingPoint.brand",
            Self::Positioning => "startingPoint.positioning",
        }
    }

    fn fields(self) -> &'static [&'static str] {
        match self {
            Self::Brand => BRAND_FIELDS,
            Self::Positioning => POSITIONING_FIELDS,
        }
    }

    fn hint_above(self, field: &str) -> bool {
        self == Self::Brand || field != "unified"
    }

    async fn save(
        self,
        queries: &ApiQueries,
        project: Uuid,
        version: i64,
        draft: &Draft,
    ) -> Result<i64, ApiError> {
        let api = queries.api();
        match self {
            Self::Brand => api
                .save_brand_purpose(project, version, &draft.text_body())
                .await
                .map(|saved| saved.version),
            Self::Positioning => api
                .save_positioning(project, version, &draft.text_body())
                .await
                .map(|saved| saved.version),
        }
    }
}

#[component]
pub fn BrandPurposeBlock(project: Uuid) -> impl IntoView {
    view! { <StatementBlock project kind=Statement::Brand /> }
}

#[component]
pub fn PositioningBlock(project: Uuid) -> impl IntoView {
    view! { <StatementBlock project kind=Statement::Positioning /> }
}

#[component]
fn StatementBlock(project: Uuid, kind: Statement) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let key = move || cache.project_key(Some(project));
    // Both documents arrive as their JSON form: the fields and the version.
    let (data, failure): (Signal<Option<Value>>, Signal<Option<ApiError>>) = match kind {
        Statement::Brand => {
            let query = queries.brand_purpose.observe(key);
            (
                Signal::derive(move || query.data().and_then(|d| serde_json::to_value(d).ok())),
                Signal::derive(move || query.error()),
            )
        }
        Statement::Positioning => {
            let query = queries.positioning.observe(key);
            (
                Signal::derive(move || query.data().and_then(|d| serde_json::to_value(d).ok())),
                Signal::derive(move || query.error()),
            )
        }
    };
    let queries = StoredValue::new_local(queries);
    let phase = Memo::new(move |_| {
        if failure.with(Option::is_some) {
            0
        } else if data.with(Option::is_some) {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || failure.get().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <StatementSkeleton fields=kind.fields().len() /> }.into_any(),
        _ => {
            let initial = data.get_untracked().expect("mounted with data");
            view! { <StatementForm project kind initial queries=queries.get_value() /> }.into_any()
        }
    })
    .into_any()
}

pub(super) fn version_of(value: &Value) -> Option<i64> {
    value.get("version").and_then(Value::as_i64)
}

#[component]
fn StatementForm(
    project: Uuid,
    kind: Statement,
    initial: Value,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let fields = kind.fields();
    let draft = RwSignal::new(Draft::from_value(fields, Some(&initial)));
    let saved = RwSignal::new(draft.get_untracked());
    let version = RwSignal::new(version_of(&initial).unwrap_or(0));
    let state = RwSignal::new(SaveState::Idle);
    let conflict = RwSignal::new(false);
    let serial = Serial::new();
    let save = move |_| {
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
            match kind.save(&queries, project, current, &next).await {
                Ok(result) => {
                    version.set(result);
                    saved.set(next);
                    state.try_set(SaveState::Saved);
                }
                Err(error) if is_conflict(&error) => {
                    let current = conflict_current::<Value>(&error);
                    if let Some(next) = current.as_ref().and_then(version_of) {
                        version.set(next);
                    }
                    let fresh = Draft::from_value(fields, current.as_ref());
                    saved.set(fresh.clone());
                    draft.try_set(fresh);
                    conflict.try_set(true);
                    state.try_set(SaveState::Idle);
                }
                Err(error) => {
                    state.try_set(SaveState::Error(error));
                }
            }
            invalidate(&queries, project);
        });
    };
    let prefix = kind.prefix();
    let field = move |key: &'static str| {
        view! {
            <TextAreaField
                label=t(&format!("{prefix}.fields.{key}"))
                attr:data-field=key
                hint=t(&format!("{prefix}.hints.{key}"))
                hint_above=kind.hint_above(key)
                attr:placeholder=t(&format!("{prefix}.placeholders.{key}"))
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
    let (grid, parts) = match kind {
        Statement::Brand => ("grid gap-4 md:grid-cols-2", &fields[..2]),
        Statement::Positioning => ("grid gap-4 md:grid-cols-3", &fields[..3]),
    };
    view! {
        <div class="flex flex-col gap-4">
            <div><strong class="text-sm">{t(&format!("{prefix}.scope"))}</strong></div>
            {move || conflict.get().then(|| view! { <Alert>{t(&format!("{prefix}.conflict"))}</Alert> })}
            <div class="flex flex-col gap-4">
                <div class=grid>{parts.iter().map(|key| field(key)).collect_view()}</div>
                {field("unified")}
            </div>
            <SaveLine state />
        </div>
    }
}

/// `BrandPurposeSkeleton` (three fields) and `PositioningSkeleton` (four).
#[component]
pub(super) fn StatementSkeleton(fields: usize) -> impl IntoView {
    view! {
        <Loading class_name="flex flex-col gap-4">
            <ScopeSkeleton />
            <div class="flex flex-col gap-4">
                {(0..fields).map(|_| view! { <FieldSkeleton area=true /> }).collect_view()}
            </div>
            <SaveLineSkeleton />
        </Loading>
    }
}
