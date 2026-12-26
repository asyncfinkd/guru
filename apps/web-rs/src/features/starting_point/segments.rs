//! Gate 0 «Сегментация · Компания». Up to five segments with chip visibility, serial blur saves,
//! primary/delete/restore.

use guru_api_client::ApiError;
use guru_contracts::{CompanySegment, CompanySegments, Uuid};
use guru_ui::{
    Alert, Button, ButtonVariant, Disclosure, Skeleton, TextAreaField, TextField, confirm,
};
use leptos::prelude::*;
use leptos_router::hooks::use_location;
use leptos_router::hooks::use_navigate;

use super::company::{FieldSkeleton, Loading, SaveLine, SaveLineSkeleton, error_message, ta};
use super::company_model::{
    Draft, MAX_SEGMENTS, SEGMENT_FIELDS, SEGMENT_PARTS, Visibility, same_name, toggle_visibility,
    visible_ids,
};
use super::goals::{act, invalidate, response_ignored};
use crate::forms::serial_save::{SaveState, Serial, conflict_current, field_error, is_conflict};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

fn ts(key: &str) -> String {
    t(&format!("startingPoint.segments.{key}"))
}

/// «Дополнительный сегмент N» numbers the non-primary segments in display order.
pub(super) fn title_of(active: &[CompanySegment], segment: &CompanySegment) -> String {
    if let Some(name) = segment.name.as_deref().filter(|name| !name.is_empty()) {
        return name.to_owned();
    }
    if segment.is_primary {
        return ts("primary");
    }
    let n = active
        .iter()
        .filter(|s| !s.is_primary)
        .position(|s| s.id == segment.id)
        .map_or(0, |i| i + 1);
    ta(
        "startingPoint.segments.additional",
        &[("n", &n.to_string())],
    )
}

#[component]
pub fn SegmentationBlock(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let segments = queries
        .segments
        .observe(move || cache.project_key(Some(project)));
    let queries = StoredValue::new_local(queries);
    let phase = Memo::new(move |_| {
        if segments.error().is_some() {
            0
        } else if segments.data().is_some() {
            2
        } else {
            1
        }
    });
    let visibility = RwSignal::new(Visibility::All);
    let hash = use_location().hash;
    Effect::new(move |_| {
        if let Some(id) = hash
            .get()
            .strip_prefix("#gate0-block-segmentation--")
            .and_then(|id| id.parse::<Uuid>().ok())
        {
            // A source link can reveal a segment hidden by the local filter.
            visibility.update(|v| {
                if let Visibility::Selected(ids) = v
                    && !ids.contains(&id)
                {
                    ids.push(id);
                }
            });
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || segments.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <SegmentationSkeleton /> }.into_any(),
        _ => {
            let data = Memo::new(move |previous: Option<&CompanySegments>| {
                segments.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <Segments project data visibility queries=queries.get_value() /> }.into_any()
        }
    })
    .into_any()
}

#[component]
pub(super) fn Chip(
    #[prop(into)] pressed: Signal<bool>,
    on_click: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <button type="button" aria-pressed=move || pressed.get().to_string() on:click=move |_| on_click.run(())
            class="rounded-full border border-line px-3 py-1 text-xs text-ink-muted aria-pressed:border-brand aria-pressed:bg-brand-soft aria-pressed:text-brand">
            {children()}
        </button>
    }
}

#[component]
fn Segments(
    project: Uuid,
    data: Memo<CompanySegments>,
    visibility: RwSignal<Visibility>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let action_error = RwSignal::new(None::<ApiError>);
    let ids = Memo::new(move |_| data.with(|d| d.active.iter().map(|s| s.id).collect::<Vec<_>>()));
    let shown = Memo::new(move |_| visibility.with(|v| ids.with(|ids| visible_ids(v, ids))));
    let full = Memo::new(move |_| ids.with(|ids| ids.len() >= MAX_SEGMENTS));
    let toggle = move |clicked: Option<Uuid>| {
        let next = visibility
            .with_untracked(|v| ids.with_untracked(|ids| toggle_visibility(v, clicked, ids)));
        visibility.set(next);
    };
    let add = {
        move |_| {
            let api = queries.get_value().api();
            act(queries.get_value(), project, action_error, async move {
                api.create_segment(project, &Draft::from_value::<()>(&[], None).text_body())
                    .await
                    .map(|_| ())
            });
        }
    };
    // (id, unified wording, name taken by an active segment)
    let archived = Memo::new(move |_| {
        data.with(|d| {
            d.archived
                .iter()
                .map(|segment| {
                    let taken = d
                        .active
                        .iter()
                        .any(|a| same_name(a.name.as_deref(), segment.name.as_deref()));
                    let unified = segment.unified.clone().filter(|u| !u.is_empty());
                    (segment.id, unified, taken)
                })
                .collect::<Vec<_>>()
        })
    });
    let has_archived = Memo::new(move |_| archived.with(|a| !a.is_empty()));
    view! {
        <div class="flex flex-col gap-4">
            <p class="text-xs text-ink-muted">
                {move || ta("startingPoint.segments.count", &[("count", &ids.with(Vec::len).to_string())])}
            </p>
            <Show when=move || ids.with(|ids| !ids.is_empty())>
                <div class="flex flex-wrap gap-2" role="group" aria-label=ts("title")>
                    <Chip pressed=Signal::derive(move || visibility.with(|v| *v == Visibility::All))
                        on_click=Callback::new(move |()| toggle(None))>
                        {ts("all")}
                    </Chip>
                    <For each=move || ids.get() key=|id| *id let:id>
                        <Chip pressed=Signal::derive(move || visibility.with(|v| matches!(v, Visibility::Selected(_))) && shown.with(|s| s.contains(&id)))
                            on_click=Callback::new(move |()| toggle(Some(id)))>
                            {move || data.with(|d| d.active.iter().find(|s| s.id == id).map(|s| title_of(&d.active, s)).unwrap_or_default())}
                        </Chip>
                    </For>
                </div>
            </Show>
            <For each=move || ids.get() key=|id| *id let:id>
                <div hidden=move || !shown.with(|s| s.contains(&id))>
                    <SegmentEntry project id data visibility action_error queries=queries.get_value() />
                </div>
            </For>
            {move || action_error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <div>
                <Button variant=ButtonVariant::Secondary attr:disabled=move || full.get() on:click=add>
                    {move || if full.get() { ts("max") } else { ts("add") }}
                </Button>
            </div>
            <Show when=move || has_archived.get()>
                <Disclosure preference="segmentation:SegmentationBlock" class_name="rounded-lg border border-line">
                    <summary class="cursor-pointer px-4 py-2 text-sm font-medium">
                        {move || ta("startingPoint.segments.archived", &[("count", &archived.with(Vec::len).to_string())])}
                    </summary>
                    <ul class="divide-y divide-line border-t border-line">
                        <For each=move || archived.get() key=|row| row.clone() let:row>
                            {
                                let (id, unified, taken) = row;
                                let restore = move |_| {
                                    let api = queries.get_value().api();
                                    act(queries.get_value(), project, action_error, async move {
                                        api.restore_segment(project, id).await.map(|_| ())
                                    });
                                };
                                view! {
                                    <li class="flex items-center justify-between gap-3 px-4 py-2 text-sm">
                                        <span class="flex flex-col">
                                            <span class=if unified.is_some() { "" } else { "text-ink-faint" }>
                                                {unified.clone().unwrap_or_else(|| ts("untitled"))}
                                            </span>
                                            {taken.then(|| view! { <small class="text-status-problem">{ts("nameTaken")}</small> })}
                                        </span>
                                        <Button variant=ButtonVariant::Secondary class_name="!h-8"
                                            attr:disabled=move || full.get() || taken on:click=restore>
                                            {ts("restore")}
                                        </Button>
                                    </li>
                                }
                            }
                        </For>
                    </ul>
                </Disclosure>
            </Show>
        </div>
    }
}

#[component]
fn SegmentEntry(
    project: Uuid,
    id: Uuid,
    data: Memo<CompanySegments>,
    visibility: RwSignal<Visibility>,
    action_error: RwSignal<Option<ApiError>>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let segment = Memo::new(move |previous: Option<&Option<CompanySegment>>| {
        data.with(|d| d.active.iter().find(|s| s.id == id).cloned())
            .or_else(|| previous.cloned().flatten())
    });
    let title = Memo::new(move |_| {
        data.with(|d| {
            segment.with(|s| {
                s.as_ref()
                    .map(|s| title_of(&d.active, s))
                    .unwrap_or_default()
            })
        })
    });
    let is_primary = Memo::new(move |_| segment.with(|s| s.as_ref().is_some_and(|s| s.is_primary)));
    let initial = segment.get_untracked();
    let draft = RwSignal::new(Draft::from_value(SEGMENT_FIELDS, initial.as_ref()));
    let saved = RwSignal::new(draft.get_untracked());
    let latest = RwSignal::new(initial);
    Effect::new(move |_| {
        if let Some(segment) = segment.get() {
            let newer =
                latest.with_untracked(|l| l.as_ref().is_none_or(|l| segment.version > l.version));
            if newer {
                latest.set(Some(segment));
            }
        }
    });
    let state = RwSignal::new(SaveState::Idle);
    let conflict = RwSignal::new(false);
    let serial = Serial::new();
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
            let (saved, latest) = (ArcRwSignal::from(saved), ArcRwSignal::from(latest));
            serial.run(async move {
                let Some(current) = latest.get_untracked() else {
                    return;
                };
                match queries
                    .api()
                    .update_segment(project, current.id, current.version, &next.text_body())
                    .await
                {
                    Ok(segment) => {
                        latest.set(Some(segment));
                        saved.set(next);
                        state.try_set(SaveState::Saved);
                    }
                    Err(error) if is_conflict(&error) => {
                        if let Some(current) = conflict_current::<CompanySegment>(&error) {
                            let fresh = Draft::from_value(SEGMENT_FIELDS, Some(&current));
                            latest.set(Some(current));
                            saved.set(fresh.clone());
                            draft.try_set(fresh);
                        }
                        conflict.try_set(true);
                        state.try_set(SaveState::Idle);
                    }
                    Err(error) => {
                        state.try_set(SaveState::Error(error));
                    }
                }
                invalidate(&queries, project);
            });
        }
    };
    let primary = {
        move |_| {
            let api = queries.get_value().api();
            act(queries.get_value(), project, action_error, async move {
                response_ignored(api.make_segment_primary(project, id).await)
            });
        }
    };
    let delete = move |_| {
        if !confirm(&ta(
            "startingPoint.segments.deleteConfirm",
            &[("name", &title.get_untracked())],
        )) {
            return;
        }
        visibility.set(Visibility::All);
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            response_ignored(api.archive_segment(project, id).await)
        });
    };
    let value = move |key: &'static str| Signal::derive(move || draft.with(|d| d.get(key)));
    let error_of = move |key: &'static str| {
        Signal::derive(move || {
            state
                .with(|s| field_error(s.error(), key))
                .unwrap_or_default()
        })
    };
    let change = move |key: &'static str| {
        Callback::new(move |text: String| {
            conflict.set(false);
            draft.update(|d| *d = d.with(key, text));
        })
    };
    let area = {
        move |key: &'static str| {
            view! {
                <TextAreaField label=ts(&format!("fields.{key}")) hint=ts(&format!("hints.{key}"))
                    attr:placeholder=ts(&format!("placeholders.{key}")) value=value(key) error=error_of(key)
                    on_change=change(key) on:blur=save />
            }
        }
    };
    let name_example = move || {
        if is_primary.get() {
            ts("placeholders.namePrimary")
        } else {
            ts("placeholders.nameAdditional")
        }
    };
    view! {
        <article id=super::gate::source_anchor("segmentation", &id.to_string()) class="flex flex-col gap-4 rounded-lg border border-line p-4">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <strong class="text-sm">{move || title.get()}</strong>
                <span class="flex items-center gap-2">
                    <span class=move || format!("rounded-full px-2 py-0.5 text-xs font-medium {}",
                        if is_primary.get() { "bg-brand-soft text-brand" } else { "bg-canvas text-ink-muted" })>
                        {move || if is_primary.get() { ts("primaryBadge") } else { ts("additionalBadge") }}
                    </span>
                    {move || (!is_primary.get()).then(|| view! {
                        <Button variant=ButtonVariant::Secondary class_name="!h-8" on:click=primary>{ts("makePrimary")}</Button>
                    })}
                    <Button variant=ButtonVariant::Ghost class_name="!h-8" on:click=delete>{ts("delete")}</Button>
                </span>
            </div>
            {move || conflict.get().then(|| view! { <Alert>{ts("conflict")}</Alert> })}
            <TextField label=ts("fields.name")
                hint=Signal::derive(move || ta("startingPoint.segments.hints.name", &[("example", &name_example())]))
                attr:placeholder=name_example attr:autocomplete="off"
                value=value("name") error=error_of("name") on_change=change("name") on:blur=save />
            <PortraitNote project segment=id />
            <div class="flex flex-col gap-4">
                {SEGMENT_PARTS.iter().map(|key| area(key)).collect_view()}
            </div>
            {area("unified")}
            <SaveLine state />
        </article>
    }
}

/// Remember which portrait the Gate 1 block shows after navigation.
fn request_portrait(project: Uuid, portrait: Uuid) {
    let Some(window) = web_sys::window() else {
        return;
    };
    if let Ok(Some(storage)) = window.session_storage() {
        let _ = storage.set_item("guru:audience-portrait", &format!("{project}:{portrait}"));
    }
    if let Ok(Some(storage)) = window.local_storage() {
        let _ = storage.set_item(
            &format!("guru:open:{project}:analytics:target-audience"),
            "1",
        );
    }
}

/// «Портрет ЦА: …» links to this segment's Gate 1 portrait when there is one.
#[component]
fn PortraitNote(project: Uuid, segment: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let audience = queries
        .target_audience
        .observe(move || cache.project_key(Some(project)));
    let portrait = Memo::new(move |_| {
        audience
            .data()?
            .sources
            .into_iter()
            .find(|source| source.id == segment)?
            .portrait_id
    });
    let navigate = StoredValue::new_local(use_navigate());
    let note = move || {
        let Some(portrait) = portrait.get() else {
            return ts("portrait").into_any();
        };
        let text = ts("portraitLinked");
        let (before, rest) = text.split_once("<a>").unwrap_or((&text, ""));
        let (link, after) = rest.split_once("</a>").unwrap_or((rest, ""));
        let open = move |_| {
            request_portrait(project, portrait);
            navigate.with_value(|navigate| {
                navigate(
                    &format!("/projects/{project}/gates/analytics"),
                    Default::default(),
                );
            });
        };
        view! {
            {before.to_owned()}
            <button type="button" class="font-medium text-brand hover:underline" on:click=open>{link.to_owned()}</button>
            {after.to_owned()}
        }
        .into_any()
    };
    view! { <p class="text-xs text-ink-muted">{note}</p> }.into_any()
}

#[component]
pub(super) fn SegmentationSkeleton() -> impl IntoView {
    view! {
        <Loading class_name="flex flex-col gap-4">
            <Skeleton class_name="h-4 w-full" />
            <div class="flex flex-col gap-1.5">
                <Skeleton class_name="h-4 w-40" />
                <Skeleton class_name="h-3 w-24" />
            </div>
            <div class="flex flex-wrap gap-2">
                <Skeleton class_name="h-6 w-14 rounded-full" />
                <Skeleton class_name="h-6 w-32 rounded-full" />
            </div>
            <div class="flex flex-col gap-4 rounded-lg border border-line p-4">
                <div class="flex items-center justify-between gap-2">
                    <Skeleton class_name="h-4 w-40" />
                    <span class="flex items-center gap-2">
                        <Skeleton class_name="h-6 w-20 rounded-full" />
                        <Skeleton class_name="h-8 w-20 rounded-lg" />
                    </span>
                </div>
                <FieldSkeleton />
                <Skeleton class_name="h-3 w-56" />
                <div class="flex flex-col gap-4">
                    {(0..5).map(|_| view! { <FieldSkeleton area=true /> }).collect_view()}
                </div>
                <FieldSkeleton area=true />
                <SaveLineSkeleton />
            </div>
            <Skeleton class_name="h-10 w-44 rounded-lg" />
        </Loading>
    }
}
