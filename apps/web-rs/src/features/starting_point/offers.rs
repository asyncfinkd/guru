//! Gate 0 «Оффер и CTA · Компания». Port of `offers.tsx`: up to five offers
//! linked to segments, serial blur saves and CTA previews.

use guru_api_client::ApiError;
use guru_contracts::{CompanyOffer, CompanySegments, Uuid};
use guru_ui::{
    Alert, Button, ButtonVariant, Disclosure, TextAreaField, TextField, use_controlled_select,
};
use leptos::{html, prelude::*};

use super::company::{SaveLine, error_message, ta};
use super::company_model::{Draft, MAX_OFFERS, OFFER_CTAS, OFFER_FIELDS, OFFER_LENSES};
use super::goals::{act, invalidate};
use super::segments::{SegmentationSkeleton, title_of};
use crate::forms::serial_save::{
    SaveState, Serial, conflict_current, field_error, is_conflict, js_trim,
};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

fn to(key: &str) -> String {
    t(&format!("startingPoint.offers.{key}"))
}

fn cta_classes(key: &str) -> &'static str {
    match key {
        "cta_primary" => "bg-brand text-on-brand",
        "cta_secondary" => "border border-brand text-brand",
        _ => "text-brand underline",
    }
}

#[component]
pub fn OffersBlock(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let offers = queries
        .offers
        .observe(move || cache.project_key(Some(project)));
    let segments = queries
        .segments
        .observe(move || cache.project_key(Some(project)));
    let queries = StoredValue::new_local(queries);
    let failure = Memo::new(move |_| offers.error().or_else(|| segments.error()));
    let phase = Memo::new(move |_| {
        if failure.with(Option::is_some) {
            0
        } else if offers.data().is_some() && segments.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || failure.get().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <SegmentationSkeleton /> }.into_any(),
        _ => {
            let offers = Memo::new(move |previous: Option<&Vec<CompanyOffer>>| {
                offers.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            let segments = Memo::new(move |previous: Option<&CompanySegments>| {
                segments.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <Offers project offers segments queries=queries.get_value() /> }.into_any()
        }
    })
    .into_any()
}

#[component]
fn Offers(
    project: Uuid,
    offers: Memo<Vec<CompanyOffer>>,
    segments: Memo<CompanySegments>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let action_error = RwSignal::new(None::<ApiError>);
    let ids = Memo::new(move |_| offers.with(|o| o.iter().map(|o| o.id).collect::<Vec<_>>()));
    let full = Memo::new(move |_| ids.with(|ids| ids.len() >= MAX_OFFERS));
    // Same names as in «Сегментация · Компания».
    let options = Memo::new(move |_| {
        segments.with(|s| {
            s.active
                .iter()
                .map(|segment| (segment.id, title_of(&s.active, segment)))
                .collect::<Vec<_>>()
        })
    });
    let archived =
        Memo::new(move |_| segments.with(|s| s.archived.iter().map(|s| s.id).collect::<Vec<_>>()));
    let add = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            api.create_offer(project).await.map(|_| ())
        });
    };
    view! {
        <div class="flex flex-col gap-4">
            <div>
                <strong class="text-sm">{to("title")}</strong>
                <p class="text-xs text-ink-muted">
                    {move || ta("startingPoint.offers.count", &[("count", &ids.with(Vec::len).to_string())])}
                </p>
            </div>
            <For each=move || ids.get() key=|id| *id let:id>
                <OfferEntry project id offers options archived queries=queries.get_value() />
            </For>
            {move || action_error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <div>
                <Button variant=ButtonVariant::Secondary attr:disabled=move || full.get() on:click=add>
                    {move || if full.get() { to("max") } else { to("add") }}
                </Button>
            </div>
        </div>
    }
}

#[component]
fn OfferEntry(
    project: Uuid,
    id: Uuid,
    offers: Memo<Vec<CompanyOffer>>,
    options: Memo<Vec<(Uuid, String)>>,
    archived: Memo<Vec<Uuid>>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let offer = Memo::new(move |previous: Option<&Option<CompanyOffer>>| {
        offers
            .with(|o| o.iter().find(|o| o.id == id).cloned())
            .or_else(|| previous.cloned().flatten())
    });
    let index = Memo::new(move |previous: Option<&usize>| {
        offers
            .with(|o| o.iter().position(|o| o.id == id))
            .or(previous.copied())
            .unwrap_or(0)
    });
    let segment_unavailable = Memo::new(move |_| {
        offer
            .with(|o| o.as_ref().and_then(|o| o.segment_id))
            .is_some_and(|segment| {
                !options.with(|o| o.iter().any(|(id, _)| *id == segment))
                    && archived.with(|a| a.contains(&segment))
            })
    });
    let initial = offer.get_untracked();
    let draft = RwSignal::new(Draft::from_value(OFFER_FIELDS, initial.as_ref()));
    let saved = RwSignal::new(draft.get_untracked());
    let latest = RwSignal::new(initial);
    Effect::new(move |_| {
        if let Some(offer) = offer.get() {
            let newer =
                latest.with_untracked(|l| l.as_ref().is_none_or(|l| offer.version > l.version));
            if newer {
                latest.set(Some(offer));
            }
        }
    });
    let state = RwSignal::new(SaveState::Idle);
    let conflict = RwSignal::new(false);
    let serial = Serial::new();
    let save = move |next: Draft| {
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
                .update_offer(project, current.id, current.version, &next.text_body())
                .await
            {
                Ok(offer) => {
                    latest.set(Some(offer));
                    saved.set(next);
                    state.try_set(SaveState::Saved);
                }
                Err(error) if is_conflict(&error) => {
                    if let Some(current) = conflict_current::<CompanyOffer>(&error) {
                        let fresh = Draft::from_value(OFFER_FIELDS, Some(&current));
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
    };
    let error_of = move |key: &'static str| {
        Signal::derive(move || {
            state
                .with(|s| field_error(s.error(), key))
                .unwrap_or_default()
        })
    };
    let value = move |key: &'static str| Signal::derive(move || draft.with(|d| d.get(key)));
    let change = move |key: &'static str| {
        Callback::new(move |text: String| {
            conflict.set(false);
            draft.update(|d| *d = d.with(key, text));
        })
    };
    // A field blurred by its own removal has no draft any more.
    let blur = move |_| {
        if let Some(next) = draft.try_get_untracked() {
            save(next);
        }
    };
    let area = move |key: &'static str| {
        view! {
            <TextAreaField label=to(&format!("fields.{key}")) hint=to(&format!("hints.{key}"))
                attr:placeholder=to(&format!("placeholders.{key}")) value=value(key) error=error_of(key)
                on_change=change(key) on:blur=blur />
        }
    };
    let title = move || {
        ta(
            "startingPoint.offers.offer",
            &[("n", &(index.get() + 1).to_string())],
        )
    };
    // The selected segment, or the empty option when it is not offered.
    let selected = Signal::derive(move || {
        let segment = draft.with(|d| d.get("segment_id"));
        let offered = options.with(|o| o.iter().any(|(id, _)| id.to_string() == segment));
        if offered { segment } else { String::new() }
    });
    let select = NodeRef::<html::Select>::new();
    use_controlled_select(select, selected.into());
    let segment_error = error_of("segment_id");
    view! {
        <Disclosure preference=format!("offer:{id}") class_name="rounded-lg border border-line"
            open=Signal::derive(move || index.get() == 0)>
            <summary class="flex cursor-pointer flex-wrap items-center gap-x-4 gap-y-2 px-4 py-3">
                <strong class="text-sm">{title}</strong>
                {move || segment_unavailable.get().then(|| view! {
                    <span class="text-xs text-status-problem">{to("segmentUnavailable")}</span>
                })}
                <label class="ml-auto flex items-center gap-2 text-xs text-ink-muted">
                    <span>{to("forSegment")}</span>
                    <select node_ref=select class="h-8 rounded-lg border border-line bg-surface px-2 text-sm text-ink"
                        aria-label=move || format!("{} · {}", to("forSegment"), title())
                        disabled=move || options.with(Vec::is_empty)
                        prop:value=move || selected.get()
                        on:change=move |event| {
                            let next = draft.get_untracked().with("segment_id", event_target_value(&event));
                            draft.set(next.clone());
                            save(next);
                        }>
                        <option value="">
                            {move || if segment_unavailable.get() { to("chooseOtherSegment") } else { to("chooseSegment") }}
                        </option>
                        <For each=move || options.get() key=|option| option.clone() let:option>
                            <option value=option.0.to_string()>{option.1}</option>
                        </For>
                    </select>
                </label>
            </summary>
            <div class="flex flex-col gap-4 border-t border-line p-4">
                {move || conflict.get().then(|| view! { <Alert>{to("conflict")}</Alert> })}
                {move || Some(segment_error.get()).filter(|e| !e.is_empty()).map(|e| view! { <Alert>{e}</Alert> })}
                <div class="flex flex-col gap-4">
                    {OFFER_LENSES.iter().map(|key| area(key)).collect_view()}
                </div>
                <div class="flex flex-col gap-2">
                    {area("unified")}
                    <p class="text-xs text-ink-faint">{to("example")}</p>
                </div>
                <div class="flex flex-col gap-4">
                    {OFFER_CTAS.iter().map(|&key| view! {
                        <div class="flex flex-col gap-2">
                            <TextField attr:autocomplete="off" attr:maxlength="200" label=to(&format!("fields.{key}"))
                                hint=to(&format!("hints.{key}")) attr:placeholder=to(&format!("placeholders.{key}"))
                                value=value(key) error=error_of(key) on_change=change(key) on:blur=blur />
                            <span class="flex items-center gap-2 text-xs text-ink-muted">
                                {to("preview")}
                                <span aria-hidden="true" class=format!("rounded-lg px-3 py-1 text-xs font-medium {}", cta_classes(key))>
                                    {move || {
                                        let text = draft.with(|d| d.get(key));
                                        let text = js_trim(&text);
                                        if text.is_empty() { to(&format!("placeholders.{key}")) } else { text.to_owned() }
                                    }}
                                </span>
                            </span>
                        </div>
                    }).collect_view()}
                </div>
                <SaveLine state />
            </div>
        </Disclosure>
    }
}
