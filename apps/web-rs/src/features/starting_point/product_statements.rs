//! «Позиционирование», «УТП» and «Описание» of one product. Port of
//! `ProductPositioningSection` (`product.tsx`), `ProductUspSection`
//! (`product-offers.tsx`) and `product-description.tsx`.

use guru_api_client::ApiError;
use guru_contracts::{
    BlockStatus, CompanyPositioning, ProductDescription, ProductDescriptionRequest, Uuid,
};
use guru_ui::{Alert, Button, ButtonVariant, TextAreaField, confirm};
use leptos::prelude::*;
use serde_json::Value;
use std::{cell::RefCell, rc::Rc};

use super::company::{SaveLine, StatusPill, error_message, ta};
use super::company_model::{Draft, POSITIONING_FIELDS, USP_FIELDS};
use super::goals::invalidate;
use super::statements::{StatementSkeleton, version_of};
use crate::forms::serial_save::{
    SaveState, Serial, conflict_current, field_error, is_conflict, is_field_error, js_trim,
};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

/// A record the product owns, or has not created yet (version 0).
#[derive(Clone, Copy, PartialEq)]
enum Record {
    Positioning,
    Usp,
}

impl Record {
    fn fields(self) -> &'static [&'static str] {
        match self {
            Self::Positioning => POSITIONING_FIELDS,
            Self::Usp => USP_FIELDS,
        }
    }

    /// The company block's texts, shared by the product form.
    fn company(self, key: &str) -> String {
        t(&match self {
            Self::Positioning => format!("startingPoint.positioning.{key}"),
            Self::Usp => format!("startingPoint.usp.{key}"),
        })
    }

    fn product(self, key: &str) -> String {
        t(&match self {
            Self::Positioning => format!("startingPoint.product.positioning.{key}"),
            Self::Usp => format!("startingPoint.product.usp.{key}"),
        })
    }

    fn hint(self, field: &str) -> String {
        let key = format!("hints.{field}");
        match self {
            Self::Positioning => self.product(&key),
            Self::Usp => self.company(&key),
        }
    }

    fn remove_label(self) -> String {
        match self {
            Self::Positioning => self.product("remove"),
            Self::Usp => self.company("remove"),
        }
    }

    async fn save(
        self,
        queries: &ApiQueries,
        (project, product): (Uuid, Uuid),
        version: i64,
        draft: &Draft,
    ) -> Result<i64, ApiError> {
        let api = queries.api();
        match self {
            Self::Positioning => api
                .save_product_positioning(project, product, version, &draft.text_body())
                .await
                .map(|saved| saved.version),
            Self::Usp => api
                .save_product_usp(project, product, version, &draft.text_body())
                .await
                .map(|saved| saved.version),
        }
    }

    async fn delete(
        self,
        queries: &ApiQueries,
        (project, product): (Uuid, Uuid),
        version: i64,
    ) -> Result<(), ApiError> {
        let api = queries.api();
        match self {
            Self::Positioning => {
                api.delete_product_positioning(project, product, version)
                    .await
            }
            Self::Usp => api.delete_product_usp(project, product, version).await,
        }
    }
}

#[component]
pub fn ProductPositioningSection(project: Uuid, product: Uuid) -> impl IntoView {
    view! { <RecordSection project product kind=Record::Positioning /> }
}

/// The product's own УТП, never inherited from the company.
#[component]
pub fn ProductUspSection(project: Uuid, product: Uuid) -> impl IntoView {
    view! { <RecordSection project product kind=Record::Usp /> }
}

#[component]
fn RecordSection(project: Uuid, product: Uuid, kind: Record) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let key = move || cache.product_key(Some(project), Some(product));
    // (own record, company positioning), as JSON like the company statements.
    type Data = Option<(Option<Value>, Option<CompanyPositioning>)>;
    let (data, failure): (Signal<Data>, Signal<Option<ApiError>>) = match kind {
        Record::Positioning => {
            let query = queries.product_positioning.observe(key);
            (
                Signal::derive(move || {
                    query.data().map(|d| {
                        let own = d.own.and_then(|own| serde_json::to_value(own).ok());
                        (own, Some(d.company))
                    })
                }),
                Signal::derive(move || query.error()),
            )
        }
        Record::Usp => {
            let query = queries.product_usp.observe(key);
            (
                Signal::derive(move || query.data().map(|d| (serde_json::to_value(d).ok(), None))),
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
        1 => view! { <StatementSkeleton fields=4 /> }.into_any(),
        _ => {
            let initial = data.get_untracked().and_then(|(own, _)| own);
            let company = Memo::new(move |previous: Option<&Option<CompanyPositioning>>| {
                data.get().map(|(_, company)| company).or_else(|| previous.cloned()).flatten()
            });
            view! { <RecordForm project product kind initial company queries=queries.get_value() /> }.into_any()
        }
    })
    .into_any()
}

/// The company text an unfilled product positioning shows as inherited.
fn inherited_text(company: &CompanyPositioning) -> Option<String> {
    let parts = [
        &company.category,
        &company.key_difference,
        &company.basis,
        &company.unified,
    ]
    .map(|part| part.clone().unwrap_or_default());
    if parts.iter().all(|part| js_trim(part).is_empty()) {
        return None;
    }
    if !parts[3].is_empty() {
        return Some(parts[3].clone());
    }
    let filled: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    Some(filled.join(" · "))
}

#[component]
fn RecordForm(
    project: Uuid,
    product: Uuid,
    kind: Record,
    initial: Option<Value>,
    company: Memo<Option<CompanyPositioning>>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let fields = kind.fields();
    let draft = RwSignal::new(Draft::from_value(fields, initial.as_ref()));
    let saved = ArcRwSignal::new(draft.get_untracked());
    let saved_version = ArcRwSignal::new(initial.as_ref().and_then(version_of).unwrap_or_default());
    let version = RwSignal::from(saved_version.clone());
    let state = RwSignal::new(SaveState::Idle);
    let conflict = RwSignal::new(false);
    let serial = Serial::new();
    // Saves a draft, or deletes the record (`None`).
    let submit = {
        let saved = saved.clone();
        move |next: Option<Draft>| {
            state.set(SaveState::Saving);
            let queries = queries.get_value();
            let (saved, version) = (saved.clone(), saved_version.clone());
            serial.run(async move {
                let path = (project, product);
                let current = version.get_untracked();
                let result = match &next {
                    Some(next) => kind.save(&queries, path, current, next).await,
                    None => kind.delete(&queries, path, current).await.map(|()| 0),
                };
                match (result, next) {
                    (Ok(result), Some(next)) => {
                        version.set(result);
                        saved.set(next);
                        state.try_set(SaveState::Saved);
                    }
                    (Ok(_), None) => {
                        let empty = Draft::from_value::<Value>(fields, None);
                        version.set(0);
                        saved.set(empty.clone());
                        draft.try_set(empty);
                        state.try_set(SaveState::Idle);
                    }
                    (Err(error), _) if is_conflict(&error) => {
                        let current = conflict_current::<Value>(&error);
                        let fresh = Draft::from_value(fields, current.as_ref());
                        version.set(current.as_ref().and_then(version_of).unwrap_or_default());
                        saved.set(fresh.clone());
                        draft.try_set(fresh);
                        conflict.try_set(true);
                        state.try_set(SaveState::Idle);
                    }
                    (Err(error), _) => {
                        state.try_set(SaveState::Error(error));
                    }
                }
                invalidate(&queries, project);
            });
        }
    };
    let submit = StoredValue::new_local(submit);
    let save = StoredValue::new_local(move || {
        let Some(next) = draft.try_get_untracked() else {
            return; // blurred by its own removal
        };
        // An untouched draft creates nothing: the product keeps inheriting.
        let untouched = version.get_untracked() == 0 && !next.any_filled();
        if saved.with_untracked(|saved| *saved == next) || untouched {
            return;
        }
        submit.with_value(|submit| submit(Some(next)));
    });
    let replace = move |_| {
        let next = company.with_untracked(|c| Draft::from_value(fields, c.as_ref()));
        draft.set(next.clone());
        submit.with_value(|submit| submit(Some(next)));
    };
    let remove = move |_| submit.with_value(|submit| submit(None));
    let own = Memo::new(move |_| version.get() > 0);
    let inherited = Memo::new(move |_| {
        (!own.get())
            .then(|| company.with(|c| c.as_ref().and_then(inherited_text)))
            .flatten()
    });
    let has_inherited = Memo::new(move |_| inherited.with(Option::is_some));
    let field = move |key: &'static str| {
        view! {
            <TextAreaField label=kind.company(&format!("fields.{key}")) hint=kind.hint(key)
                attr:placeholder=kind.company(&format!("placeholders.{key}"))
                value=Signal::derive(move || draft.with(|d| d.get(key)))
                error=Signal::derive(move || state.with(|s| field_error(s.error(), key)).unwrap_or_default())
                on_change=Callback::new(move |text: String| {
                    conflict.set(false);
                    draft.update(|d| *d = d.with(key, text));
                })
                on:blur=move |_| { save.try_with_value(|save| save()); } />
        }
    };
    let content = match kind {
        Record::Positioning => view! {
            <div class="flex flex-col gap-4">{fields.iter().map(|key| field(key)).collect_view()}</div>
            <p class="text-xs text-ink-faint">{kind.product("example")}</p>
        }
        .into_any(),
        Record::Usp => view! {
            <div class="flex flex-col gap-4">
                {fields.iter().map(|&key| view! {
                    <div class="flex flex-col gap-2">
                        {field(key)}
                        {(key == "unified").then(|| view! { <p class="text-xs text-ink-faint">{kind.company("example")}</p> })}
                    </div>
                }).collect_view()}
            </div>
        }
        .into_any(),
    };
    view! {
        <section class="flex flex-col gap-4">
            <div class="flex items-start justify-between gap-2">
                <div>
                    <strong class="text-sm">{kind.product("title")}</strong>
                    <p class="text-xs text-ink-muted">{kind.product("hint")}</p>
                </div>
                {move || own.get().then(|| view! {
                    <Button variant=ButtonVariant::Ghost class_name="!h-8" attr:aria-label=kind.remove_label() on:click=remove>"×"</Button>
                })}
            </div>
            {move || has_inherited.get().then(|| view! {
                <div class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-line bg-canvas p-4">
                    <div class="flex flex-col gap-1 text-sm">
                        <strong>{kind.product("inherited")}</strong>
                        <span>{move || inherited.get()}</span>
                        <small class="text-xs text-ink-muted">{kind.product("projectValue")}</small>
                    </div>
                    <Button variant=ButtonVariant::Secondary class_name="!h-8" on:click=replace>{kind.product("override")}</Button>
                </div>
            })}
            {move || conflict.get().then(|| view! { <Alert>{kind.company("conflict")}</Alert> })}
            {content}
            <SaveLine state />
        </section>
    }
}

fn td(key: &str) -> String {
    t(&format!("startingPoint.product.description.{key}"))
}

/// «Описание продукта/услуги»: a draft synthesised from the product analysis,
/// edited and approved once for every channel.
#[component]
pub fn ProductDescriptionSection(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .product_description
        .observe(move || cache.product_key(Some(project), Some(product)));
    let queries = StoredValue::new_local(queries);
    let phase = Memo::new(move |_| {
        if query.error().is_some() {
            0
        } else if query.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || query.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <StatementSkeleton fields=4 /> }.into_any(),
        _ => {
            let data = Memo::new(move |previous: Option<&ProductDescription>| {
                query.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <DescriptionForm project product data queries=queries.get_value() /> }.into_any()
        }
    })
    .into_any()
}

type DescriptionResult = Result<ProductDescription, ApiError>;

#[component]
fn DescriptionForm(
    project: Uuid,
    product: Uuid,
    data: Memo<ProductDescription>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let server = RwSignal::new(data.get_untracked());
    let text = RwSignal::new(server.with_untracked(|s| s.draft.clone()));
    let error = RwSignal::new(None::<ApiError>);
    let conflict = RwSignal::new(false);
    let version = Rc::new(RefCell::new(server.with_untracked(|s| s.version)));
    // A refetch (sources changed elsewhere) replaces the text only while it is
    // not being edited.
    let newest = version.clone();
    Effect::new(move |seen: Option<ProductDescription>| {
        let data = data.get();
        if seen.is_some_and(|seen| seen != data) {
            let pristine = server.with_untracked(|s| text.with_untracked(|t| *t == s.draft));
            server.set(data.clone());
            if pristine {
                text.set(data.draft.clone());
            }
            let mut newest = newest.borrow_mut();
            *newest = data.version.max(*newest);
        }
        data
    });
    let serial = Serial::new();
    // Saves the text, or approves it.
    let run = StoredValue::new_local(move |body: String, approve: bool| {
        error.set(None);
        let queries = queries.get_value();
        let version = version.clone();
        serial.run(async move {
            let current = *version.borrow();
            let body = ProductDescriptionRequest { text: body };
            let api = queries.api();
            let result: DescriptionResult = if approve {
                api.approve_product_description(project, product, current, &body)
                    .await
            } else {
                api.save_product_description(project, product, current, &body)
                    .await
            };
            let adopt = |next: ProductDescription, replace: bool| {
                *version.borrow_mut() = next.version;
                if replace {
                    text.try_set(next.draft.clone());
                }
                server.try_set(next);
            };
            match result {
                Ok(next) => adopt(next, approve),
                Err(failure) if is_conflict(&failure) => {
                    if let Some(current) = conflict_current(&failure) {
                        adopt(current, true);
                    }
                    conflict.try_set(true);
                }
                Err(failure) => {
                    error.try_set(Some(failure));
                }
            }
            invalidate(&queries, project);
        });
    });
    let save = move |next: String| {
        let unchanged =
            server.with_untracked(|s| next == s.draft && (s.version > 0 || next == s.proposal));
        if !unchanged {
            run.with_value(|run| run(next, false));
        }
    };
    let approve = move |_| run.with_value(|run| run(text.get_untracked(), true));
    let generate = move |_| {
        let (proposal, approved) =
            server.with_untracked(|s| (s.proposal.clone(), s.approved.clone().unwrap_or_default()));
        if proposal.is_empty() {
            return;
        }
        let current = text.with_untracked(|text| js_trim(text).to_owned());
        if !current.is_empty()
            && current != proposal
            && current != approved
            && !confirm(&td("replace"))
        {
            return;
        }
        conflict.set(false);
        text.set(proposal.clone());
        save(proposal);
    };
    let dirty = Memo::new(move |_| server.with(|s| text.with(|t| *t != s.draft)));
    let filled = Memo::new(move |_| text.with(|t| !js_trim(t).is_empty()));
    let approved =
        Memo::new(move |_| server.with(|s| s.approved.as_ref().is_some_and(|a| !a.is_empty())));
    let status = Signal::derive(move || match (dirty.get(), filled.get()) {
        (true, true) => BlockStatus::InProgress,
        (true, false) => BlockStatus::NotStarted,
        _ => server.with(|s| s.status),
    });
    let note = move || match (dirty.get(), approved.get()) {
        (true, true) => td("notes.edited"),
        (true, false) => td("notes.typed"),
        _ => server.with(|s| td(&format!("notes.{}", s.note))),
    };
    let can_approve =
        Memo::new(move |_| filled.get() && (dirty.get() || server.with(|s| s.needs_approval)));
    let no_sources = Memo::new(move |_| server.with(|s| s.sources.is_empty()));
    view! {
        <section class="flex flex-col gap-3">
            <div class="flex items-start justify-between gap-2">
                <div>
                    <strong class="text-sm">{td("title")}</strong>
                    <p class="text-xs text-ink-muted">{td("hint")}</p>
                </div>
                <StatusPill status />
            </div>
            <p class="text-xs text-ink-faint">
                {move || if no_sources.get() {
                    td("noSources")
                } else {
                    ta("startingPoint.product.description.from", &[("sources", &server.with(|s| s.sources.join(" · ")))])
                }}
            </p>
            {move || conflict.get().then(|| view! { <Alert>{td("conflict")}</Alert> })}
            <div class="flex flex-col gap-1">
                <TextAreaField label=td("label") attr:placeholder=td("placeholder")
                    value=Signal::derive(move || text.get())
                    error=Signal::derive(move || error.with(|e| field_error(e.as_ref(), "text")).unwrap_or_default())
                    on_change=Callback::new(move |next: String| {
                        conflict.set(false);
                        text.set(next);
                    })
                    on:blur=move |_| if let Some(text) = text.try_get_untracked() { save(text) } />
                <p class="text-xs text-ink-faint" aria-hidden="true">
                    {move || ta("startingPoint.product.description.meter", &[("count", &text.with(|t| t.chars().count()).to_string())])}
                </p>
            </div>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <p class="text-xs text-ink-muted" aria-live="polite">{note}</p>
                <div class="flex gap-2">
                    <Button variant=ButtonVariant::Secondary class_name="!h-8" attr:disabled=move || no_sources.get() on:click=generate>
                        {td("generate")}
                    </Button>
                    <Button class_name="!h-8" attr:disabled=move || !can_approve.get() on:click=approve>
                        {move || if approved.get() && !can_approve.get() { td("approved") } else { td("approve") }}
                    </Button>
                </div>
            </div>
            {move || error.get().filter(|e| !is_field_error(e)).map(|e| view! { <Alert>{error_message(&e)}</Alert> })}
        </section>
    }
}
