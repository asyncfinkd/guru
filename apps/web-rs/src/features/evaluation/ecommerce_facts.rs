//! Product Ecommerce visits measured by the linked Metrika counter.

use chrono::NaiveDate;
use guru_contracts::{EcommerceTraffic, EcommerceVisitTotals, GateSlug, Uuid};
use leptos::leptos_dom::helpers::event_target_value;
use leptos::prelude::*;
use leptos_router::components::A;

use super::format::fmt_digits;
use crate::features::navigator::open_target::{
    NavTarget, TargetPage, id_selector, use_open_target,
};
use crate::features::starting_point::company::error_message;
use crate::features::traffic::ui::gate_path;
use crate::i18n::{t, ta};
use crate::queries::{EcommerceVisitsKey, EcommerceVisitsParams, use_api_queries};

type Period = Memo<Option<(NaiveDate, NaiveDate)>>;
const CONVERSION: &str = "g2-product-yandex-metrika-conversion";
const TRAFFIC: [EcommerceTraffic; 4] = [
    EcommerceTraffic::All,
    EcommerceTraffic::Search,
    EcommerceTraffic::Network,
    EcommerceTraffic::Organic,
];

fn label(key: &str) -> String {
    t(&format!("traffic.ecommerceEvidence.{key}"))
}

#[component]
pub fn EcommerceEvidence(project: Uuid, product: Uuid, period: Period) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let binding = queries
        .ecommerce_item
        .observe(move || cache.product_key(Some(project), Some(product)));
    let failure = Memo::new(move |_| binding.failure().map(|error| error_message(&error)));
    let items = Memo::new(move |_| {
        let binding = binding.data()?;
        let counter = binding.counter_id.filter(|value| !value.is_empty())?;
        let ids = binding
            .items
            .into_iter()
            .filter(|item| item.current)
            .map(|item| item.item_id)
            .collect::<Vec<_>>();
        (!ids.is_empty()).then_some((counter, ids))
    });
    let bound = Memo::new(move |_| items.with(Option::is_some));
    let bound_period = Memo::new(move |_| period.with(Option::is_some));
    view! {
        <Show when=move || !binding.is_pending()>
            <div class="flex flex-col gap-2 rounded-lg border border-line p-3 text-xs">
                <p class="font-semibold">{label("title")}</p>
                <Show when=move || bound.get() || failure.with(Option::is_none)>
                    <BindingLink project product />
                </Show>
                {move || failure.get().map(|message| view! { <p role="alert">{message}</p> })}
                <Show when=move || bound.get() && failure.with(Option::is_none)>
                    <Show when=move || bound_period.get()
                        fallback=|| view! { <p class="text-ink-muted">{label("periodRequired")}</p> }>
                        <EcommerceReport project product period items />
                    </Show>
                </Show>
            </div>
        </Show>
    }.into_any()
}

#[component]
fn BindingLink(project: Uuid, product: Uuid) -> impl IntoView {
    let open = use_open_target(project);
    let href = format!(
        "{}#{CONVERSION}",
        gate_path(project, GateSlug::TrafficReadiness)
    );
    view! {
        <A href=href attr:class="text-accent underline" on:click=move |event| {
            if event.button() != 0 || event.meta_key() || event.ctrl_key() || event.shift_key() || event.alt_key() {
                return;
            }
            event.prevent_default();
            open.run(NavTarget {
                page: TargetPage::Gate(GateSlug::TrafficReadiness),
                selector: id_selector(CONVERSION),
                hash: Some(CONVERSION.into()),
                parent: None,
                product: Some(product),
            });
        }>{label("bind")}</A>
    }
}

#[component]
fn EcommerceReport(
    project: Uuid,
    product: Uuid,
    period: Period,
    items: Memo<Option<(String, Vec<String>)>>,
) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let traffic = RwSignal::new(EcommerceTraffic::All);
    let visits = queries.ecommerce_visits.observe(move || {
        let (counter, items) = items.get()?;
        let (start, end) = period.get()?;
        Some(EcommerceVisitsKey {
            scope: cache.product_key(Some(project), Some(product))?,
            params: EcommerceVisitsParams {
                counter,
                items,
                start,
                end,
                traffic: traffic.get(),
            },
        })
    });
    let totals = Memo::new(move |_| {
        let value = visits.data()?;
        let (counter, ids) = items.get()?;
        (value.counter_id == counter && value.item_ids == ids).then_some(value)
    });
    view! {
        <label class="flex items-center gap-2">
            {label("traffic.label")}
            <select class="rounded-md border border-line bg-surface px-2 py-1"
                prop:value=move || traffic.get().as_str()
                on:change=move |event| {
                    let chosen = event_target_value(&event);
                    if let Some(chosen) = TRAFFIC.into_iter().find(|mode| mode.as_str() == chosen) {
                        traffic.set(chosen);
                    }
                }>
                {TRAFFIC.into_iter().map(|mode| view! {
                    <option value=mode.as_str()>{label(&format!("traffic.{}", mode.as_str()))}</option>
                }).collect_view()}
            </select>
        </label>
        {move || {
            if let Some(error) = visits.failure() {
                return view! { <p role="alert">{error_message(&error)}</p> }.into_any();
            }
            if visits.is_pending() {
                return view! { <p role="status" class="text-ink-muted">{label("loading")}</p> }.into_any();
            }
            if let Some(totals) = totals.get() {
                return view! { <Totals totals /> }.into_any();
            }
            view! { <p role="status" class="text-ink-muted">{label("bindingChanged")}</p> }.into_any()
        }}
    }.into_any()
}

#[component]
fn Totals(totals: EcommerceVisitTotals) -> impl IntoView {
    let metrics = [
        ("detail", totals.detail_visits),
        ("cart", totals.cart_visits),
        ("order", totals.purchase_visits),
    ];
    let source = ta(
        "traffic.ecommerceEvidence.source",
        &[
            ("counter", &totals.counter_id),
            ("item", &totals.item_ids.join(", ")),
            ("start", &totals.start.to_string()),
            ("end", &totals.end.to_string()),
            ("zone", &totals.time_zone),
        ],
    );
    view! {
        <p class="break-all text-ink-muted">{source}</p>
        {totals.sampled.then(|| view! { <p role="status">{label("sampled")}</p> })}
        {totals.incomplete.then(|| view! { <p role="status">{label("incomplete")}</p> })}
        <dl class="grid grid-cols-[1fr_auto] gap-1">
            {metrics.into_iter().map(|(key, value)| view! {
                <div class="contents">
                    <dt>{label(key)}</dt>
                    <dd class="text-right font-medium tabular-nums">
                        {value.map_or_else(|| label("unknown"), |value| fmt_digits(Some(&value.to_string()), 0))}
                    </dd>
                </div>
            }).collect_view()}
        </dl>
        <p class="text-ink-muted">{label("sequenceUnknown")}</p>
    }
}
