//! Gate 1 «Целевая аудитория · Компания» (docs/domain/01-gates-0-2.md): the
//! portraits, their link to Gate 0 segments and the approval of offer wordings.
//! Port of `analytics/target-audience.tsx` and its card in `gate1-page.tsx`.

use std::{future::Future, time::Duration};

use guru_api_client::ApiError;
use guru_contracts::{
    AudienceAddInput, AudienceApproveInput, AudienceField, AudienceLinkInput, AudienceSegment,
    AudienceUpdateInput, BlockStatus, OfferWording, TargetAudience, Uuid,
};
use guru_ui::{Alert, Skeleton};
use leptos::leptos_dom::helpers::set_timeout_with_handle;
use leptos::{html, prelude::*};

use super::comparison_controls::item;
use crate::features::starting_point::company::{LazyDetails, StatusPill, error_message, ta};
use crate::forms::serial_save::Serial;
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

mod approve;
mod icon;
mod panel;
mod row;

use panel::Panel;

/// DOM id of the block, for the Gate 0 «Открыть связанный портрет» link.
const ANCHOR: &str = "gate1-target-audience";
const PENDING_KEY: &str = "guru:audience-portrait";
const ICON_BUTTON: &str = "inline-flex h-7 w-7 items-center justify-center rounded-md text-ink-muted hover:bg-canvas hover:text-ink";

fn tu(key: &str) -> String {
    t(&format!("analytics.audience.{key}"))
}

fn tu_args(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("analytics.audience.{key}"), args)
}

/// The portrait chosen in Gate 0, once.
fn take_pending_portrait(project: Uuid) -> Option<String> {
    let storage = window().session_storage().ok()??;
    let value = storage.get_item(PENDING_KEY).ok()??;
    let portrait = value.strip_prefix(&format!("{project}:"))?.to_owned();
    storage.remove_item(PENDING_KEY).ok()?;
    Some(portrait)
}

#[component]
pub fn AudienceCard(project: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let audience = queries
        .target_audience
        .observe(move || cache.project_key(Some(project)));
    let progress = Memo::new(move |_| audience.data().map(|d| (d.status, d.filled, d.total)));
    let known = Memo::new(move |_| progress.get().is_some());
    let status = move || progress.get().map_or(BlockStatus::NotStarted, |p| p.0);
    let summary = ViewFn::from(move || {
        view! {
            <summary class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
                <span class="flex flex-col gap-0.5">
                    <span class="text-sm font-medium">{t("analytics.blocks.target-audience")}</span>
                    <small class="text-xs text-ink-muted">{tu("lead")}</small>
                </span>
                {move || known.get().then(|| view! {
                    <span class="flex items-center gap-2">
                        <StatusPill status=Signal::derive(status) />
                        <small class="text-xs text-ink-muted">
                            {move || progress.get().map(|p| p.1)}"/"{move || progress.get().map(|p| p.2)}
                        </small>
                    </span>
                })}
            </summary>
        }
    });
    view! {
        <LazyDetails id=ANCHOR storage_key=format!("{project}:analytics:target-audience")
            class_name="rounded-xl border border-line bg-surface" body_class="border-t border-line px-5 py-4" summary>
            <TargetAudienceBlock project />
        </LazyDetails>
    }
    .into_any()
}

/// What React keeps in the block itself: it survives a failed read, which
/// replaces the block with an alert.
#[derive(Clone, Copy)]
struct Editor {
    project: Uuid,
    queries: StoredValue<ApiQueries, LocalStorage>,
    serial: Serial,
    active: RwSignal<Option<String>>,
    error: RwSignal<Option<ApiError>>,
}

/// Every write answers with the whole block; Gate 0 offers and statuses are
/// read again.
fn saved(queries: &ApiQueries, project: Uuid, next: TargetAudience) {
    if let Some(key) = queries.cache.project_key(Some(project)) {
        queries.target_audience_saved(key, next);
    }
}

impl Editor {
    /// Queue a write. `done` gets its answer, or nothing when it failed. The
    /// task outlives the block, so it holds no handle that it must read.
    fn run(
        self,
        request: impl Future<Output = Result<TargetAudience, ApiError>> + 'static,
        done: impl FnOnce(Option<&TargetAudience>) + 'static,
    ) {
        let Self { project, error, .. } = self;
        let queries = self.queries.get_value();
        self.serial.run(async move {
            error.try_set(None);
            match request.await {
                Ok(next) => {
                    saved(&queries, project, next.clone());
                    done(Some(&next));
                }
                Err(failure) => {
                    error.try_set(Some(failure));
                    done(None);
                }
            }
        });
    }

    fn show(self, segment: Option<&AudienceSegment>) {
        self.active.try_set(segment.map(|s| s.id.to_string()));
    }

    fn add(self, company_segment_id: Option<Uuid>) {
        let api = self.queries.get_value().api();
        let project = self.project;
        let body = AudienceAddInput { company_segment_id };
        self.run(
            async move { api.add_audience_segment(project, &body).await },
            move |next| {
                let created = next.and_then(|next| match company_segment_id {
                    Some(_) => next
                        .segments
                        .iter()
                        .find(|s| s.company_segment_id == company_segment_id),
                    None => next.segments.last(),
                });
                if created.is_some() {
                    self.show(created);
                }
            },
        );
    }

    fn set_field(self, segment: Uuid, field: AudienceField, value: String) {
        let api = self.queries.get_value().api();
        let project = self.project;
        let body = AudienceUpdateInput { field, value };
        self.run(
            async move { api.update_audience_segment(project, segment, &body).await },
            |_| (),
        );
    }

    fn link(self, segment: Uuid, company_segment_id: Option<Uuid>, open: RwSignal<bool>) {
        let api = self.queries.get_value().api();
        let project = self.project;
        let body = AudienceLinkInput { company_segment_id };
        self.run(
            async move { api.link_audience_segment(project, segment, &body).await },
            move |next| {
                if next.is_some() {
                    open.try_set(false);
                }
            },
        );
    }

    fn duplicate(self, segment: Uuid) {
        let api = self.queries.get_value().api();
        let project = self.project;
        self.run(
            async move { api.duplicate_audience_segment(project, segment).await },
            move |next| {
                let copy = next.and_then(|next| {
                    let index = next.segments.iter().position(|s| s.id == segment)?;
                    next.segments.get(index + 1)
                });
                if copy.is_some() {
                    self.show(copy);
                }
            },
        );
    }

    fn remove(self, segment: Uuid) {
        let api = self.queries.get_value().api();
        let project = self.project;
        self.run(
            async move { api.remove_audience_segment(project, segment).await },
            move |next| {
                if let Some(next) = next {
                    self.show(next.segments.first());
                }
            },
        );
    }

    /// Not queued and without the block's alert: the form shows its own error.
    fn approve(
        self,
        segment: Uuid,
        field: OfferWording,
        value: String,
        reason: String,
        done: impl FnOnce(Result<(), ApiError>) + 'static,
    ) {
        let queries = self.queries.get_value();
        let project = self.project;
        let body = AudienceApproveInput {
            field,
            reason,
            value,
        };
        leptos::task::spawn_local(async move {
            let result = queries
                .api()
                .approve_audience_offer(project, segment, &body)
                .await;
            done(result.map(|next| saved(&queries, project, next)));
        });
    }
}

#[component]
fn TargetAudienceBlock(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .target_audience
        .observe(move || cache.project_key(Some(project)));
    let editor = Editor {
        project,
        queries: StoredValue::new_local(queries),
        serial: Serial::new(),
        active: RwSignal::new(take_pending_portrait(project)),
        error: RwSignal::new(None),
    };
    let loaded = Memo::new(move |_| query.data());
    let panel = NodeRef::<html::Article>::new();
    scroll_once(editor.active, loaded, panel);
    let phase = Memo::new(move |_| {
        if query.error().is_some() {
            0
        } else if loaded.with(Option::is_some) {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || query.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <Skeleton class_name="h-40 w-full" /> }.into_any(),
        _ => {
            let data = item(move || loaded.get());
            view! { <Block editor data panel /> }.into_any()
        }
    })
    .into_any()
}

/// Bring the chosen portrait into view once, after the router's scroll reset
/// and the blocks above have settled. As in React this also happens after the
/// first tab the user picks, not only when arriving from Gate 0.
fn scroll_once(
    active: RwSignal<Option<String>>,
    loaded: Memo<Option<TargetAudience>>,
    panel: NodeRef<html::Article>,
) {
    let scrolled = StoredValue::new(false);
    Effect::new(move |_| {
        let ready = active.with(Option::is_some) & loaded.with(Option::is_some);
        if !ready || scrolled.get_value() {
            return;
        }
        let timer = set_timeout_with_handle(
            move || {
                let Some(Some(panel)) = panel.try_get_untracked() else {
                    return;
                };
                scrolled.set_value(true);
                let options = web_sys::ScrollIntoViewOptions::new();
                options.set_behavior(web_sys::ScrollBehavior::Smooth);
                options.set_block(web_sys::ScrollLogicalPosition::Start);
                panel.scroll_into_view_with_scroll_into_view_options(&options);
            },
            Duration::from_millis(600),
        );
        on_cleanup(move || {
            if let Ok(timer) = timer {
                timer.clear();
            }
        });
    });
}

type Data = Memo<TargetAudience>;

#[component]
fn Block(editor: Editor, data: Data, panel: NodeRef<html::Article>) -> impl IntoView {
    // The chosen portrait, else the first one.
    let active = Memo::new(move |_| {
        data.with(|d| {
            let chosen = editor.active.get();
            d.segments
                .iter()
                .find(|s| Some(s.id.to_string()) == chosen)
                .or(d.segments.first())
                .map(|s| s.id)
        })
    });
    let segments =
        Memo::new(move |_| data.with(|d| d.segments.iter().map(|s| s.id).collect::<Vec<_>>()));
    let sources = Memo::new(move |_| {
        data.with(|d| {
            d.sources
                .iter()
                .filter(|source| {
                    !d.segments
                        .iter()
                        .any(|s| s.company_segment_id == Some(source.id))
                })
                .map(|source| source.id)
                .collect::<Vec<_>>()
        })
    });
    let tab = move |id: Uuid| {
        let chosen = Memo::new(move |_| active.get() == Some(id));
        let number = item(move || segments.with(|s| s.iter().position(|s| *s == id)));
        view! {
            <button type="button" aria-current=move || if chosen.get() { "page" } else { "false" }
                class=move || format!(
                    "rounded-full border px-3 py-1 text-xs {}",
                    if chosen.get() { "border-ink bg-ink text-surface" } else { "border-line hover:bg-canvas" }
                )
                on:click=move |_| editor.active.set(Some(id.to_string()))>
                {move || tu_args("tab", &[("n", &(number.get() + 1).to_string())])}
            </button>
        }
    };
    let source = move |id: Uuid| {
        let name = item(move || {
            data.with(|d| {
                d.sources
                    .iter()
                    .find(|s| s.id == id)
                    .map(|s| s.name.clone())
            })
        });
        let label = move || {
            name.with(|name| {
                if name.is_empty() {
                    tu("sourceTabUnnamed")
                } else {
                    tu_args("sourceTab", &[("name", name)])
                }
            })
        };
        view! {
            <button type="button"
                class="rounded-full border border-dashed border-line px-3 py-1 text-xs hover:bg-canvas"
                on:click=move |_| editor.add(Some(id))>
                {label}
            </button>
        }
    };
    view! {
        <div class="flex flex-col gap-4 text-sm">
            <p class="text-ink-muted">{tu("intro")}</p>
            {move || editor.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <nav class="flex flex-wrap gap-2" aria-label=tu("tabs")>
                <For each=move || segments.get() key=|id| *id let:id>{tab(id)}</For>
                <For each=move || sources.get() key=|id| *id let:id>{source(id)}</For>
                <button type="button" class="rounded-full px-3 py-1 text-xs font-medium text-brand hover:underline"
                    on:click=move |_| editor.add(None)>
                    {tu("add")}
                </button>
            </nav>
            // React's `key`: another portrait gets a new panel.
            <For each=move || active.get() key=|id| *id let:id>
                <Panel editor data id node=panel />
            </For>
            {move || active.get().is_none().then(|| view! {
                <div class="rounded-lg border border-dashed border-line p-4 text-ink-muted">{tu("empty")}</div>
            })}
        </div>
    }
}
