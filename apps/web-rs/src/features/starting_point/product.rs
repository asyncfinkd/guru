//! Gate 0 «Продукт, сегмент и задача клиента · Продукт/Услуга». The block composition, JTBD and
//! the chosen company segments.

use std::collections::HashMap;

use guru_api_client::ApiError;
use guru_contracts::{CompanySegment, ProductJtbd, ProductSegments, ProductSegmentsRequest, Uuid};
use guru_ui::{Alert, Button, ButtonVariant, Popover, PopoverAlign, TextAreaField};
use leptos::{html, prelude::*};

use super::company::{error_message, ta};
use super::company_model::{Draft, SEGMENT_PARTS, Visibility, toggle_visibility, visible_ids};
use super::goals::{act, invalidate, response_ignored};
use super::keywords::KeywordFoundationBlock;
use super::product_model::{JTBD_FIELDS, MAX_JTBD};
use super::product_offers::ProductOffersSection;
use super::product_statements::{
    ProductDescriptionSection, ProductPositioningSection, ProductUspSection,
};
use super::segments::{Chip, SegmentationSkeleton, title_of};
use crate::forms::serial_save::{Serial, conflict_current, field_error, is_conflict};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

fn tj(key: &str) -> String {
    t(&format!("startingPoint.product.jtbd.{key}"))
}

fn tps(key: &str) -> String {
    t(&format!("startingPoint.product.segments.{key}"))
}

/// The blocks of one product; the caller mounts it anew for each product.
#[component]
pub fn ProductBlock(project: Uuid, product: Uuid, name: Signal<String>) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-6">
            <JtbdSection project product />
            <ProductSegmentsSection project product />
            <ProductPositioningSection project product />
            <ProductUspSection project product />
            <ProductOffersSection project product />
            <KeywordFoundationBlock project product=(product, name) />
            <ProductDescriptionSection project product />
        </div>
    }
}

#[component]
fn JtbdSection(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let list = queries
        .jtbd
        .observe(move || cache.product_key(Some(project), Some(product)));
    let queries = StoredValue::new_local(queries);
    let phase = Memo::new(move |_| {
        if list.error().is_some() {
            0
        } else if list.data().is_some() {
            2
        } else {
            1
        }
    });
    let action_error = RwSignal::new(None::<ApiError>);
    (move || match phase.get() {
        0 => view! { <Alert>{move || list.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <SegmentationSkeleton /> }.into_any(),
        _ => {
            let items = Memo::new(move |previous: Option<&Vec<ProductJtbd>>| {
                list.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <JtbdList project product items action_error queries=queries.get_value() /> }.into_any()
        }
    })
    .into_any()
}

#[component]
fn JtbdList(
    project: Uuid,
    product: Uuid,
    items: Memo<Vec<ProductJtbd>>,
    action_error: RwSignal<Option<ApiError>>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let ids = Memo::new(move |_| items.with(|i| i.iter().map(|j| j.id).collect::<Vec<_>>()));
    let full = Memo::new(move |_| ids.with(Vec::len) >= MAX_JTBD);
    let add = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            api.create_jtbd(project, product).await.map(|_| ())
        });
    };
    view! {
        <section class="flex flex-col gap-3">
            <div class="flex flex-wrap items-baseline justify-between gap-2">
                <div>
                    <strong class="text-sm">{tj("title")}</strong>
                    <p class="text-xs text-ink-muted">{tj("hint")}</p>
                </div>
                <small class="text-xs text-ink-muted">
                    {move || ta("startingPoint.product.jtbd.count", &[
                        ("count", &ids.with(Vec::len).to_string()),
                        ("max", &MAX_JTBD.to_string()),
                    ])}
                </small>
            </div>
            <For each=move || ids.get() key=|id| *id let:id>
                <JtbdEntry project id items action_error queries=queries.get_value() />
            </For>
            {move || action_error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <div>
                {move || if full.get() {
                    view! { <small class="text-xs text-ink-muted">{tj("limit")}</small> }.into_any()
                } else {
                    view! { <Button variant=ButtonVariant::Secondary on:click=add>{tj("add")}</Button> }.into_any()
                }}
            </div>
        </section>
    }
}

#[component]
fn JtbdEntry(
    project: Uuid,
    id: Uuid,
    items: Memo<Vec<ProductJtbd>>,
    action_error: RwSignal<Option<ApiError>>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let jtbd = Memo::new(move |previous: Option<&Option<ProductJtbd>>| {
        items
            .with(|i| i.iter().find(|j| j.id == id).cloned())
            .or_else(|| previous.cloned().flatten())
    });
    let initial = jtbd.get_untracked();
    let draft = RwSignal::new(Draft::from_value(JTBD_FIELDS, initial.as_ref()));
    let saved = RwSignal::new(draft.get_untracked());
    // Follows this form's own saves only.
    let sentence = RwSignal::new(
        initial
            .as_ref()
            .map(|j| j.sentence.clone())
            .unwrap_or_default(),
    );
    let latest = RwSignal::new(initial);
    Effect::new(move |_| {
        if let Some(jtbd) = jtbd.get() {
            let newer =
                latest.with_untracked(|l| l.as_ref().is_none_or(|l| jtbd.version > l.version));
            if newer {
                latest.set(Some(jtbd));
            }
        }
    });
    let error = RwSignal::new(None::<ApiError>);
    let serial = Serial::new();
    let save = move |_| {
        let Some(next) = draft.try_get_untracked() else {
            return; // blurred by its own removal
        };
        if saved.with_untracked(|saved| *saved == next) {
            return;
        }
        let queries = queries.get_value();
        let (saved, latest) = (ArcRwSignal::from(saved), ArcRwSignal::from(latest));
        serial.run(async move {
            error.try_set(None);
            let Some(current) = latest.get_untracked() else {
                return;
            };
            match queries
                .api()
                .update_jtbd(project, current.id, current.version, &next.text_body())
                .await
            {
                Ok(jtbd) => {
                    sentence.try_set(jtbd.sentence.clone());
                    latest.set(Some(jtbd));
                    saved.set(next);
                }
                Err(failure) => {
                    let current = is_conflict(&failure)
                        .then(|| conflict_current::<ProductJtbd>(&failure))
                        .flatten();
                    if let Some(current) = current {
                        let fresh = Draft::from_value(JTBD_FIELDS, Some(&current));
                        sentence.try_set(current.sentence.clone());
                        latest.set(Some(current));
                        saved.set(fresh.clone());
                        draft.try_set(fresh);
                    }
                    error.try_set(Some(failure));
                }
            }
            invalidate(&queries, project);
        });
    };
    let remove = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            response_ignored(api.delete_jtbd(project, id).await)
        });
    };
    view! {
        <article id=super::gate::source_anchor("product", &format!("jtbd-{id}"))
            class="relative flex flex-col gap-4 rounded-lg border border-line p-4">
            <Button variant=ButtonVariant::Ghost class_name="!absolute top-2 right-2 !h-7 !px-2" attr:aria-label=tj("remove") on:click=remove>"×"</Button>
            {move || error.with(|e| e.as_ref().is_some_and(is_conflict)).then(|| view! { <Alert>{tj("conflict")}</Alert> })}
            {JTBD_FIELDS.iter().map(|&key| view! {
                <TextAreaField label=tj(&format!("fields.{key}")) hint=tj(&format!("hints.{key}"))
                    attr:placeholder=tj(&format!("placeholders.{key}"))
                    value=Signal::derive(move || draft.with(|d| d.get(key)))
                    error=Signal::derive(move || error.with(|e| field_error(e.as_ref(), key)).unwrap_or_default())
                    on_change=Callback::new(move |text: String| draft.update(|d| *d = d.with(key, text)))
                    on:blur=save />
            }).collect_view()}
            <div class="flex flex-col gap-1 rounded-md bg-canvas p-3">
                <small class="text-xs text-ink-muted">{tj("sentence")}</small>
                <small class="text-xs text-ink-faint">{tj("template")}</small>
                <strong class="text-sm">{move || sentence.get()}</strong>
            </div>
        </article>
    }
}

/// One company segment as the product shows it.
#[derive(Clone, PartialEq)]
struct Shown {
    title: String,
    primary: bool,
    /// (label, value) of every characteristic.
    values: Vec<(String, String)>,
}

fn shown_segment(active: &[CompanySegment], segment: &CompanySegment) -> Shown {
    let fields: Vec<&'static str> = SEGMENT_PARTS.iter().copied().chain(["unified"]).collect();
    let values = Draft::from_value(&fields, Some(segment));
    Shown {
        title: title_of(active, segment),
        primary: segment.is_primary,
        values: fields
            .iter()
            .map(|key| {
                (
                    t(&format!("startingPoint.segments.fields.{key}")),
                    values.get(key),
                )
            })
            .collect(),
    }
}

/// «Сегментация · Продукт/Услуга»: the company segments the product uses
/// (read-only here, edited in the company block).
#[component]
fn ProductSegmentsSection(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let segments = queries
        .segments
        .observe(move || cache.project_key(Some(project)));
    let chosen = queries
        .product_segments
        .observe(move || cache.product_key(Some(project), Some(product)));
    let queries = StoredValue::new_local(queries);
    let failure = Memo::new(move |_| segments.error().or_else(|| chosen.error()));
    let phase = Memo::new(move |_| {
        if failure.with(Option::is_some) {
            0
        } else if segments.data().is_some() && chosen.data().is_some() {
            2
        } else {
            1
        }
    });
    let state = SegmentsState {
        visibility: RwSignal::new(Visibility::All),
        open: RwSignal::new(false),
        action_error: RwSignal::new(None),
        serial: Serial::new(),
    };
    (move || match phase.get() {
        0 => view! { <Alert>{move || failure.get().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <SegmentationSkeleton /> }.into_any(),
        _ => {
            let company = Memo::new(move |previous: Option<&Vec<CompanySegment>>| {
                segments.data().map(|d| d.active).or_else(|| previous.cloned()).expect("mounted with data")
            });
            let chosen = Memo::new(move |previous: Option<&ProductSegments>| {
                chosen.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <ChosenSegments project product company chosen state queries=queries.get_value() /> }.into_any()
        }
    })
    .into_any()
}

/// Kept while an error or a skeleton replaces the section.
#[derive(Clone, Copy)]
struct SegmentsState {
    visibility: RwSignal<Visibility>,
    open: RwSignal<bool>,
    action_error: RwSignal<Option<ApiError>>,
    serial: Serial,
}

#[component]
fn ChosenSegments(
    project: Uuid,
    product: Uuid,
    company: Memo<Vec<CompanySegment>>,
    chosen: Memo<ProductSegments>,
    state: SegmentsState,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let SegmentsState {
        visibility,
        open,
        action_error,
        serial,
    } = state;
    let company_ids =
        Memo::new(move |_| company.with(|c| c.iter().map(|s| s.id).collect::<Vec<_>>()));
    let selected = Memo::new(move |_| {
        chosen.with(|chosen| {
            company_ids.with(|ids| {
                ids.iter()
                    .copied()
                    .filter(|id| chosen.segment_ids.contains(id))
                    .collect::<Vec<_>>()
            })
        })
    });
    let details = Memo::new(move |_| {
        company.with(|c| {
            c.iter()
                .map(|s| (s.id, shown_segment(c, s)))
                .collect::<HashMap<_, _>>()
        })
    });
    let title = move |id: Uuid| {
        Memo::new(move |previous: Option<&String>| {
            details
                .with(|d| d.get(&id).map(|s| s.title.clone()))
                .or_else(|| previous.cloned())
                .unwrap_or_default()
        })
    };
    let visible = Memo::new(move |_| visibility.with(|v| selected.with(|ids| visible_ids(v, ids))));
    let has_company = Memo::new(move |_| company_ids.with(|ids| !ids.is_empty()));
    let several = Memo::new(move |_| selected.with(Vec::len) > 1);
    let none = Memo::new(move |_| selected.with(Vec::is_empty));
    let choose = move |segment_ids: Option<Vec<Uuid>>| {
        action_error.set(None);
        let version = chosen.with_untracked(|c| c.version);
        let queries = queries.get_value();
        serial.run(async move {
            let result = queries
                .api()
                .save_product_segments(
                    project,
                    product,
                    version,
                    &ProductSegmentsRequest { segment_ids },
                )
                .await;
            if let Err(error) = result
                && !is_conflict(&error)
            {
                action_error.try_set(Some(error));
            }
            visibility.try_set(Visibility::All);
            invalidate(&queries, project);
        });
    };
    let show = move |clicked: Option<Uuid>| {
        let next = visibility
            .with_untracked(|v| selected.with_untracked(|ids| toggle_visibility(v, clicked, ids)));
        visibility.set(next);
    };
    let anchor = NodeRef::<html::Button>::new();
    let option = move |id: Uuid| {
        let title = title(id);
        let checked = Memo::new(move |_| chosen.with(|c| c.segment_ids.contains(&id)));
        view! {
            <label class="flex items-center gap-2 text-sm">
                <input type="checkbox" prop:checked=move || checked.get()
                    on:change=move |event| {
                        // Controlled: the box follows the saved choice only.
                        event_target::<web_sys::HtmlInputElement>(&event).set_checked(checked.get_untracked());
                        let mut next = selected.get_untracked();
                        if next.contains(&id) {
                            next.retain(|x| *x != id);
                        } else {
                            next.push(id);
                        }
                        if !next.is_empty() {
                            choose(Some(next));
                        }
                    } />
                <span>{move || title.get()}</span>
            </label>
        }
    };
    let article = move |id: Uuid| {
        let title = title(id);
        let segment = Memo::new(move |previous: Option<&Option<Shown>>| {
            details
                .with(|d| d.get(&id).cloned())
                .or_else(|| previous.cloned().flatten())
        });
        let primary = Memo::new(move |_| segment.with(|s| s.as_ref().is_some_and(|s| s.primary)));
        let values = Memo::new(move |_| {
            segment.with(|s| s.as_ref().map(|s| s.values.clone()).unwrap_or_default())
        });
        view! {
            <article hidden=move || !visible.with(|v| v.contains(&id)) class="flex flex-col gap-3 rounded-lg border border-line p-4">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <strong class="text-sm">{move || title.get()}</strong>
                    <span class=move || format!("rounded-full px-2 py-0.5 text-xs font-medium {}",
                        if primary.get() { "bg-brand-soft text-brand" } else { "bg-canvas text-ink-muted" })>
                        {move || t(if primary.get() { "startingPoint.segments.primaryBadge" } else { "startingPoint.segments.additionalBadge" })}
                    </span>
                </div>
                <dl class="flex flex-col gap-2 text-sm">
                    {move || values.get().into_iter().map(|(label, value)| {
                        let empty = value.is_empty();
                        view! {
                            <div>
                                <dt class="text-xs text-ink-muted">{label}</dt>
                                <dd class=if empty { "text-ink-faint" } else { "" }>{if empty { "—".to_owned() } else { value }}</dd>
                            </div>
                        }
                    }).collect_view()}
                </dl>
            </article>
        }
    };
    view! {
        <section id=super::gate::source_anchor("product", "segments") class="flex flex-col gap-4">
            <div class="flex flex-wrap items-start justify-between gap-2">
                <div>
                    <strong class="text-sm">{tps("title")}</strong>
                    <p class="text-xs text-ink-muted">
                        {move || ta("startingPoint.product.segments.count", &[
                            ("count", &selected.with(Vec::len).to_string()),
                            ("total", &company_ids.with(Vec::len).to_string()),
                        ])}
                    </p>
                </div>
                {move || has_company.get().then(|| view! {
                    <button node_ref=anchor type="button" aria-expanded=move || open.get().to_string()
                        on:click=move |_| open.update(|o| *o = !*o)
                        class="cursor-pointer rounded-lg border border-line px-3 py-1 text-xs text-ink-muted">
                        {tps("change")}
                    </button>
                    <Popover anchor open on_close=Callback::new(move |()| open.set(false)) align=PopoverAlign::End
                        class_name="flex min-w-56 flex-col gap-2">
                        <Button variant=ButtonVariant::Secondary class_name="!h-8"
                            attr:aria-pressed=move || chosen.with(|c| c.all).to_string() on:click=move |_| choose(None)>
                            {tps("all")}
                        </Button>
                        <For each=move || company_ids.get() key=|id| *id let:id>{option(id)}</For>
                    </Popover>
                })}
            </div>
            {move || several.get().then(|| view! {
                <div class="flex flex-wrap gap-2" role="group" aria-label=tps("title")>
                    <Chip pressed=Signal::derive(move || visibility.with(|v| *v == Visibility::All))
                        on_click=Callback::new(move |()| show(None))>
                        {t("startingPoint.segments.all")}
                    </Chip>
                    <For each=move || selected.get() key=|id| *id let:id>
                        {
                            let title = title(id);
                            view! {
                                <Chip pressed=Signal::derive(move || visibility.with(|v| matches!(v, Visibility::Selected(_))) && visible.with(|v| v.contains(&id)))
                                    on_click=Callback::new(move |()| show(Some(id)))>
                                    {move || title.get()}
                                </Chip>
                            }
                        }
                    </For>
                </div>
            })}
            <For each=move || selected.get() key=|id| *id let:id>{article(id)}</For>
            {move || none.get().then(|| view! {
                <p class="text-sm text-ink-muted">{move || if has_company.get() { tps("choose") } else { tps("none") }}</p>
            })}
            {move || action_error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
        </section>
    }
}
