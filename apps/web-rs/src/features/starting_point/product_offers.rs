//! «Оффер и CTA · Продукт/Услуга». Port of `ProductOffersSection` and
//! `CtaPicker` in `product-offers.tsx`: up to three offers, each with its own
//! CTA, which can be copied from the saved ones.

use guru_api_client::ApiError;
use guru_contracts::{ProductOffer, Uuid};
use guru_ui::{Alert, Button, ButtonVariant, Dialog, TextAreaField, TextField};
use leptos::prelude::*;
use std::{cmp::Ordering, collections::HashMap};

use super::company::{SaveLine, error_message, ta};
use super::company_model::{Draft, OFFER_LENSES};
use super::goals::{act, invalidate};
use super::product_model::{
    CtaChoice, CtaRole, MAX_PRODUCT_OFFERS, PRODUCT_OFFER_FIELDS, SavedCta, cta_choices,
};
use super::segments::SegmentationSkeleton;
use crate::forms::serial_save::{
    SaveState, Serial, conflict_current, field_error, is_conflict, js_trim,
};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

fn to(key: &str) -> String {
    t(&format!("startingPoint.offers.{key}"))
}

fn tp(key: &str) -> String {
    t(&format!("startingPoint.product.offers.{key}"))
}

fn offer_title(n: usize) -> String {
    ta("startingPoint.offers.offer", &[("n", &n.to_string())])
}

fn cta_classes(role: CtaRole) -> &'static str {
    match role {
        CtaRole::Primary => "bg-brand text-white",
        CtaRole::Secondary => "border border-brand text-brand",
        CtaRole::Alternative => "text-brand underline",
    }
}

#[component]
pub fn ProductOffersSection(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let offers = queries
        .product_offers
        .observe(move || cache.product_key(Some(project), Some(product)));
    let queries = StoredValue::new_local(queries);
    let phase = Memo::new(move |_| {
        if offers.error().is_some() {
            0
        } else if offers.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || offers.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <SegmentationSkeleton /> }.into_any(),
        _ => {
            let offers = Memo::new(move |previous: Option<&Vec<ProductOffer>>| {
                offers.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <Offers project product offers queries=queries.get_value() /> }.into_any()
        }
    })
    .into_any()
}

#[component]
fn Offers(
    project: Uuid,
    product: Uuid,
    offers: Memo<Vec<ProductOffer>>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let action_error = RwSignal::new(None::<ApiError>);
    let ids = Memo::new(move |_| offers.with(|o| o.iter().map(|o| o.id).collect::<Vec<_>>()));
    let count = Memo::new(move |_| ids.with(Vec::len));
    let full = Memo::new(move |_| count.get() >= MAX_PRODUCT_OFFERS);
    let add = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            api.create_product_offer(project, product).await.map(|_| ())
        });
    };
    view! {
        <section class="flex flex-col gap-4">
            <div>
                <strong class="text-sm">{tp("title")}</strong>
                <p class="text-xs text-ink-muted">{tp("hint")}</p>
            </div>
            <For each=move || ids.get() key=|id| *id let:id>
                <OfferEntry project product id offers action_error queries=queries.get_value() />
            </For>
            {move || action_error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            {move || if full.get() {
                view! { <small class="text-xs text-ink-muted">{tp("limit")}</small> }.into_any()
            } else {
                view! {
                    <div class="flex items-center gap-3">
                        <Button variant=ButtonVariant::Secondary on:click=add>{to("add")}</Button>
                        {move || Some(count.get()).filter(|count| *count > 0).map(|count| view! {
                            <small class="text-xs text-ink-muted">
                                {ta("startingPoint.product.offers.count", &[
                                    ("count", &count.to_string()),
                                    ("max", &MAX_PRODUCT_OFFERS.to_string()),
                                ])}
                            </small>
                        })}
                    </div>
                }.into_any()
            }}
        </section>
    }
}

#[component]
fn OfferEntry(
    project: Uuid,
    product: Uuid,
    id: Uuid,
    offers: Memo<Vec<ProductOffer>>,
    action_error: RwSignal<Option<ApiError>>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let offer = Memo::new(move |previous: Option<&Option<ProductOffer>>| {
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
    let initial = offer.get_untracked();
    let draft = RwSignal::new(Draft::from_value(PRODUCT_OFFER_FIELDS, initial.as_ref()));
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
    let picker = RwSignal::new(None::<CtaRole>);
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
                .update_product_offer(project, current.id, current.version, &next.text_body())
                .await
            {
                Ok(offer) => {
                    latest.set(Some(offer));
                    saved.set(next);
                    state.try_set(SaveState::Saved);
                }
                Err(error) if is_conflict(&error) => {
                    if let Some(current) = conflict_current::<ProductOffer>(&error) {
                        let fresh = Draft::from_value(PRODUCT_OFFER_FIELDS, Some(&current));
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
    let remove = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            api.delete_product_offer(project, id).await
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
    let area = move |key: &'static str, label: String| {
        view! {
            <TextAreaField label hint=to(&format!("hints.{key}")) attr:placeholder=to(&format!("placeholders.{key}"))
                value=value(key) error=error_of(key) on_change=change(key) on:blur=blur />
        }
    };
    let cta = move |role: CtaRole| {
        let key = role.field();
        let title = to(&format!("fields.{key}"));
        let shown = Memo::new(move |_| picker.get() == Some(role));
        let current = Memo::new(move |_| draft.with(|d| js_trim(&d.get(key)).to_owned()));
        let pick = Callback::new(move |text: String| {
            let next = draft.get_untracked().with(key, text);
            draft.set(next.clone());
            picker.set(None);
            save(next);
        });
        view! {
            <div class="flex flex-col gap-2">
                <div class="relative">
                    <Button variant=ButtonVariant::Secondary class_name="absolute right-0 top-0 !h-7 text-xs"
                        attr:aria-expanded=move || shown.get().to_string()
                        attr:aria-label=ta("startingPoint.product.offers.reuseLabel", &[("title", &title)])
                        on:click=move |_| picker.update(|p| *p = if *p == Some(role) { None } else { Some(role) })>
                        {tp("reuse")}
                    </Button>
                    <TextField label=title attr:autocomplete="off" attr:maxlength="200"
                        hint=to(&format!("hints.{key}")) attr:placeholder=to(&format!("placeholders.{key}"))
                        value=value(key) error=error_of(key) on_change=change(key) on:blur=blur />
                </div>
                {move || shown.get().then(|| view! {
                    <CtaPicker project product offer=id role current on_pick=pick
                        on_close=Callback::new(move |()| picker.set(None)) queries=queries.get_value() />
                })}
                <span class="flex items-center gap-2 text-xs text-ink-muted">
                    {to("preview")}
                    <span aria-hidden="true" class=format!("rounded-lg px-3 py-1 text-xs font-medium {}", cta_classes(role))>
                        {move || current.with(|text| if text.is_empty() { to(&format!("placeholders.{key}")) } else { text.clone() })}
                    </span>
                </span>
            </div>
        }
    };
    view! {
        <article class="flex flex-col gap-4 rounded-lg border border-line p-4">
            <div class="flex items-center justify-between gap-2">
                <strong class="text-sm">{move || offer_title(index.get() + 1)}</strong>
                <Button variant=ButtonVariant::Ghost class_name="!h-8" attr:aria-label=tp("remove") on:click=remove>"×"</Button>
            </div>
            {move || conflict.get().then(|| view! { <Alert>{to("conflict")}</Alert> })}
            {OFFER_LENSES.iter().map(|key| area(key, to(&format!("fields.{key}")))).collect_view()}
            <div class="flex flex-col gap-2">
                {area("unified", tp("unified"))}
                <p class="text-xs text-ink-faint">{to("example")}</p>
            </div>
            {CtaRole::ALL.into_iter().map(cta).collect_view()}
            <SaveLine state />
        </article>
    }
}

/// `a.localeCompare(b, 'ru')`.
fn compare_ru(a: &str, b: &str) -> Ordering {
    js_sys::JsString::from(a)
        .locale_compare(b, &js_sys::Array::of1(&"ru".into()), &js_sys::Object::new())
        .cmp(&0)
}

/// «Из существующих»: replaces one CTA with a saved one of the same level.
#[component]
fn CtaPicker(
    project: Uuid,
    product: Uuid,
    offer: Uuid,
    role: CtaRole,
    current: Memo<String>,
    on_close: Callback<()>,
    on_pick: Callback<String>,
    queries: ApiQueries,
) -> impl IntoView {
    let cache = queries.cache;
    let key = move || cache.project_key(Some(project));
    let company = queries.offers.observe(key);
    let products = queries.project_product_offers.observe(key);
    let catalog = queries.catalog.observe(key);
    let failure = Memo::new(move |_| {
        company
            .error()
            .or_else(|| products.error())
            .or_else(|| catalog.error())
    });
    let choices = Memo::new(move |_| {
        let (company, products, catalog) = (company.data()?, products.data()?, catalog.data()?);
        let names: HashMap<Uuid, String> = catalog
            .products
            .into_iter()
            .map(|p| (p.id, p.name))
            .collect();
        let saved: Vec<SavedCta> = company
            .iter()
            .map(|o| SavedCta {
                offer: o.id,
                product: None,
                value: role.of_company(o),
            })
            .chain(products.iter().map(|o| SavedCta {
                offer: o.id,
                product: Some(o.product_id),
                value: role.of_product(o),
            }))
            .collect();
        Some(cta_choices(
            (offer, product),
            &saved,
            &t("startingPoint.gate.company"),
            |id| names.get(&id).cloned(),
            compare_ru,
        ))
    });
    let search = RwSignal::new(String::new());
    let query = Memo::new(move |_| search.with(|s| js_trim(s).to_lowercase()));
    let visible = Memo::new(move |_| {
        query.with(|query| {
            choices.with(|choices| {
                choices
                    .iter()
                    .flatten()
                    .filter(|c| {
                        format!("{} {} {}", c.value, c.name, offer_title(c.ordinal))
                            .to_lowercase()
                            .contains(query.as_str())
                    })
                    .cloned()
                    .collect::<Vec<CtaChoice>>()
            })
        })
    });
    let ready = Memo::new(move |_| choices.with(Option::is_some));
    let none = Memo::new(move |_| visible.with(Vec::is_empty));
    let searching = Memo::new(move |_| query.with(|q| !q.is_empty()));
    let title = ta(
        "startingPoint.product.offers.pickerTitle",
        &[("title", &to(&format!("fields.{}", role.field())))],
    );
    let search_id = format!("cta-search-{offer}-{}", role.field());
    // React `autoFocus`: focused with the mount, not a frame later, so that the
    // first key or blur is not lost.
    let focus_id = search_id.clone();
    Effect::new(move |_| {
        use wasm_bindgen::JsCast;
        if let Some(input) = document()
            .get_element_by_id(&focus_id)
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = input.focus();
        }
    });
    let group = move |company: bool| {
        let items = Memo::new(move |_| {
            visible.with(|v| {
                v.iter()
                    .filter(|c| c.company == company)
                    .cloned()
                    .collect::<Vec<_>>()
            })
        });
        let shown = Memo::new(move |_| items.with(|items| !items.is_empty()));
        move || {
            shown.get().then(|| view! {
                <section class="flex flex-col gap-1">
                    <h3 class="text-xs font-medium text-ink-muted">
                        {if company { tp("groupCompany") } else { tp("groupProducts") }}
                    </h3>
                    <For each=move || items.get() key=|choice| choice.clone() let:choice>
                        {
                            let CtaChoice { value, name, ordinal, .. } = choice;
                            let (own, picked) = (value.clone(), value.clone());
                            let same = Memo::new(move |_| current.with(|current| *current == own));
                            view! {
                                <button type="button" disabled=move || same.get() on:click=move |_| on_pick.run(picked.clone())
                                    class="flex flex-col rounded-lg border border-line px-3 py-2 text-left text-sm hover:border-brand disabled:opacity-60">
                                    <strong>{value}</strong>
                                    <small class="text-xs text-ink-muted">
                                        {name}" · "{offer_title(ordinal)}
                                        {move || same.get().then(|| format!(" · {}", tp("alreadyIn")))}
                                    </small>
                                </button>
                            }
                        }
                    </For>
                </section>
            })
        }
    };
    let heading = title.clone();
    view! {
        <Dialog modal=false on_cancel=on_close attr:aria-label=title
            class_name="relative m-0 flex w-full max-w-none flex-col gap-3 rounded-lg border border-line bg-surface p-3">
            <div class="flex items-center justify-between gap-2">
                <strong class="text-sm">{heading}</strong>
                <Button variant=ButtonVariant::Ghost class_name="!h-7 text-xs" on:click=move |_| on_close.run(())>{tp("close")}</Button>
            </div>
            <p class="text-xs text-ink-muted">{tp("pickerLead")}</p>
            <TextField id=search_id input_type="search" label=tp("search") attr:placeholder=tp("searchPlaceholder")
                attr:autocomplete="off" value=Signal::derive(move || search.get())
                on_change=Callback::new(move |text| search.set(text)) />
            {move || failure.get().map(|e| view! { <Alert>{error_message(&e)}</Alert> })}
            {move || ready.get().then(|| view! {
                {group(false)}
                {group(true)}
                {move || none.get().then(|| view! {
                    <p class="text-xs text-ink-muted">
                        {move || if searching.get() { tp("notFound") } else { tp("noChoices") }}
                    </p>
                })}
            })}
            <span role="status" class="text-xs text-ink-muted">
                {move || ta("startingPoint.product.offers.choices", &[("count", &visible.with(Vec::len).to_string())])}
            </span>
        </Dialog>
    }
}
