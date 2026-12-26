//! The visits of Metrika's Ecommerce events for the confirmed items of a
//! product. Port of `EcommerceEvidence` in `ecommerce-evidence.tsx`.

use chrono::NaiveDate;
use guru_contracts::{EcommerceTraffic, EcommerceVisitTotals, GateSlug, Uuid};
use guru_ui::use_controlled_select;
use leptos::{ev::MouseEvent, html, prelude::*};
use leptos_router::components::A;

use super::service::latest;
use super::ui::gate_path;
use crate::features::analytics::unit_economics_view::amount;
use crate::features::navigator::open_target::{
    NavTarget, TargetPage, id_selector, use_open_target,
};
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::t;
use crate::queries::{EcommerceVisitsKey, EcommerceVisitsParams, use_api_queries};

const CONVERSION: &str = "g2-product-yandex-metrika-conversion";
const TRAFFIC: [EcommerceTraffic; 4] = [
    EcommerceTraffic::All,
    EcommerceTraffic::Search,
    EcommerceTraffic::Network,
    EcommerceTraffic::Organic,
];

type Period = (NaiveDate, NaiveDate);

fn te(key: &str) -> String {
    t(&format!("traffic.ecommerceEvidence.{key}"))
}

#[component]
pub fn EcommerceEvidence(
    project: Uuid,
    product: Uuid,
    period: Memo<Option<Period>>,
) -> impl IntoView {
    let queries = use_api_queries().ok()?;
    let cache = queries.cache;
    let binding = queries
        .ecommerce_item
        .observe(move || cache.product_key(Some(project), Some(product)));
    let pending = Memo::new(move |_| binding.is_pending());
    let failure = Memo::new(move |_| binding.failure().map(|error| error_message(&error)));
    // The counter with its confirmed items.
    let bound = Memo::new(move |_| {
        let data = binding.data()?;
        let current = data.items.iter().filter(|item| item.current);
        let items: Vec<_> = current.map(|item| item.item_id.clone()).collect();
        let counter = data.counter_id.filter(|counter| !counter.is_empty())?;
        (!items.is_empty()).then_some((counter, items))
    });
    let has_binding = Memo::new(move |_| bound.with(Option::is_some));
    let has_period = Memo::new(move |_| period.with(Option::is_some));
    let link = move || view! { <BindingLink project product /> };
    let body = move || {
        if let Some(message) = failure.get() {
            return view! { <p role="alert">{message}</p> }.into_any();
        }
        if !has_binding.get() {
            return link().into_any();
        }
        if !has_period.get() {
            return view! { <p class="text-ink-muted">{te("periodRequired")}</p> }.into_any();
        }
        let (bound, period) = (latest(move || bound.get()), latest(move || period.get()));
        view! { <Report project product bound period /> }.into_any()
    };
    Some(view! {
        <Show when=move || !pending.get()>
            <div class="flex flex-col gap-2 rounded-lg border border-line p-3 text-xs">
                <p class="font-semibold">{te("title")}</p>
                <Show when=move || has_binding.get()>{link()}</Show>
                {body}
            </div>
        </Show>
    })
}

#[component]
fn BindingLink(project: Uuid, product: Uuid) -> impl IntoView {
    let open = use_open_target(project);
    let click = move |event: MouseEvent| {
        let modified = event.meta_key() || event.ctrl_key() || event.shift_key() || event.alt_key();
        if event.button() != 0 || modified {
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
    };
    let href = gate_path(project, GateSlug::TrafficReadiness);
    view! {
        <A href=format!("{href}#{CONVERSION}") attr:class="text-accent underline" on:click=click>
            {te("bind")}
        </A>
    }
}

#[component]
fn Report(
    project: Uuid,
    product: Uuid,
    bound: Memo<(String, Vec<String>)>,
    period: Memo<Period>,
) -> impl IntoView {
    let queries = use_api_queries().ok()?;
    let cache = queries.cache;
    let traffic = RwSignal::new(EcommerceTraffic::All);
    let query = queries.ecommerce_visits.observe(move || {
        let (counter, items) = bound.get();
        let (start, end) = period.get();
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
    let select = NodeRef::<html::Select>::new();
    use_controlled_select(select, (move || traffic.get().as_str().to_owned()).into());
    let status =
        |key: &str| view! { <p role="status" class="text-ink-muted">{te(key)}</p> }.into_any();
    let shown = Memo::new(move |_| {
        let failure = query.failure().map(|error| error_message(&error));
        (failure, query.data())
    });
    let result = move || {
        shown.with(|(failure, data)| match (failure, data) {
            (Some(message), _) => view! { <p role="alert">{message.clone()}</p> }.into_any(),
            (None, None) => status("loading"),
            (None, Some(data)) => {
                let same = bound.with(|(counter, items)| {
                    data.counter_id == *counter && data.item_ids == *items
                });
                if same {
                    totals(data).into_any()
                } else {
                    status("bindingChanged")
                }
            }
        })
    };
    Some(view! {
        <label class="flex items-center gap-2">
            {te("traffic.label")}
            <select node_ref=select class="rounded-md border border-line bg-surface px-2 py-1"
                on:change=move |event| {
                    let value = event_target_value(&event);
                    if let Some(next) = TRAFFIC.into_iter().find(|option| option.as_str() == value) {
                        traffic.set(next);
                    }
                }>
                {TRAFFIC.map(|option| view! {
                    <option value=option.as_str()>{te(&format!("traffic.{}", option.as_str()))}</option>
                }).collect_view()}
            </select>
        </label>
        {result}
    })
}

fn totals(data: &EcommerceVisitTotals) -> impl IntoView + use<> {
    let source = ta(
        "traffic.ecommerceEvidence.source",
        &[
            ("counter", &data.counter_id),
            ("item", &data.item_ids.join(", ")),
            ("start", &data.start.to_string()),
            ("end", &data.end.to_string()),
            ("zone", &data.time_zone),
        ],
    );
    let rows = [
        ("detail", data.detail_visits),
        ("cart", data.cart_visits),
        ("order", data.purchase_visits),
    ];
    let rows = rows.map(|(key, value)| {
        let value = value.and_then(|value| amount(Some(value as f64)));
        view! {
            <div class="contents">
                <dt>{te(key)}</dt>
                <dd class="text-right font-medium tabular-nums">{value.unwrap_or_else(|| te("unknown"))}</dd>
            </div>
        }
    });
    view! {
        <p class="break-all text-ink-muted">{source}</p>
        {data.sampled.then(|| view! { <p role="status">{te("sampled")}</p> })}
        {data.incomplete.then(|| view! { <p role="status">{te("incomplete")}</p> })}
        <dl class="grid grid-cols-[1fr_auto] gap-1">{rows.collect_view()}</dl>
        <p class="text-ink-muted">{te("sequenceUnknown")}</p>
    }
}
