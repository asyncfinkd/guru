//! Read-only ledgers with the order, payment and refund history of a cohort.

use guru_contracts::{
    BusinessLead, BusinessPeriod, BusinessRecordKind, BusinessRevision, Product, Uuid,
};
use leptos::prelude::*;

use super::business_outcomes::{business_text, product_name};
use super::format::fmt;

const FIELD: &str = "rounded border border-line bg-surface px-2 py-1 text-sm";

pub(super) fn record_key(record: &BusinessRevision) -> String {
    format!("{}:{}", record.lead.source.as_str(), record.lead.lead_id)
}

pub(super) fn record_title(record: &BusinessRevision) -> String {
    let lead = &record.lead;
    let outcome = if lead.record_kind == BusinessRecordKind::DirectOrder {
        business_text("directOrder")
    } else {
        business_text(&format!("qualifications.{}", lead.qualification.as_str()))
    };
    format!(
        "{} · {} · {} · {outcome}",
        business_text(&format!("sources.{}", lead.source.as_str())),
        lead.lead_id,
        lead.date
    )
}

#[component]
pub(super) fn ReadOnlyEvents(
    period: Memo<Option<BusinessPeriod>>,
    products: Memo<Vec<Product>>,
    product: Option<Uuid>,
) -> impl IntoView {
    let picked = RwSignal::new(String::new());
    let records = Memo::new(move |_| {
        period.with(|period| {
            period
                .as_ref()
                .map(|period| {
                    period
                        .records
                        .iter()
                        .filter(|record| {
                            product.is_none_or(|product| {
                                period.context.product_id == Some(product)
                                    || record.lead.orders.iter().any(|order| {
                                        order.items.iter().any(|item| item.product_id == product)
                                    })
                            })
                        })
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    });
    let current = Memo::new(move |_| {
        let picked = picked.get();
        records.with(|records| {
            records
                .iter()
                .find(|row| record_key(row) == picked)
                .or_else(|| records.first())
                .cloned()
        })
    });
    let currency = Memo::new(move |_| {
        period.with(|period| {
            period
                .as_ref()
                .map(|period| period.context.currency.clone())
                .unwrap_or_default()
        })
    });
    view! {
        <Show when=move || current.with(Option::is_some)>
            <details class="border-t border-line pt-3">
                <summary class="cursor-pointer font-medium">{business_text("eventHistory")}</summary>
                <div class="mt-3 space-y-3">
                    <label class="flex min-w-0 flex-col gap-1 text-xs">
                        {business_text("record")}
                        <select class=FIELD prop:value=move || current.with(|current| current.as_ref().map(record_key).unwrap_or_default())
                            on:change=move |event| picked.set(event_target_value(&event))>
                            <For each=move || records.get() key=|record| (record_key(record), record.version) children=move |record| {
                                view! { <option value=record_key(&record)>{record_title(&record)}</option> }
                            } />
                        </select>
                    </label>
                    {move || current.get().map(|record| view! { <RecordHistory lead=record.lead currency=currency.get() products=products.get() /> })}
                </div>
            </details>
        </Show>
    }
}

#[component]
pub fn RecordHistory(
    lead: BusinessLead,
    currency: String,
    products: Vec<Product>,
) -> impl IntoView {
    view! {
        <ul class="space-y-2">
            {lead.closed_without_sale.then(|| view! { <li>{business_text("closedOutcome")}</li> })}
            {lead.orders.into_iter().map(|order| {
                let date = order.date.to_string();
                let status = business_text(&format!("statuses.{}", order.status.as_str()));
                let complete = business_text(if order.items_complete { "itemsComplete" } else { "itemsIncomplete" });
                view! {
                    <li>
                        {business_text("order")}" "{order.id}" · "{date}" ·"{" "}{status}
                        <ul class="space-y-1 pl-4 text-xs text-ink-muted">
                            <li>{complete}</li>
                            {order.items.into_iter().map(|item| {
                                let product = product_name(&products, item.product_id);
                                let quantity = fmt(Some(&item.quantity));
                                let amount = fmt(item.amount.as_deref());
                                let currency = currency.clone();
                                let received = item.received.map(|received| {
                                    let currency = currency.clone();
                                    let received = fmt(Some(&received));
                                    view! { {" "}"· "{business_text("received")}" "{received}" "{currency} }
                                });
                                view! {
                                    <li>{item.id}" ·"{" "}{product}{" "}"· "{quantity}" ·"{" "}{amount}" "{currency}{received}</li>
                                }
                            }).collect_view()}
                            {order.payments.into_iter().map(|payment| {
                                let date = payment.date.to_string();
                                let amount = fmt(Some(&payment.amount));
                                let currency_text = currency.clone();
                                view! {
                                    <li>
                                        {business_text("payment")}" "{payment.id}" · "{date}" ·"{" "}{amount}" "{currency_text}
                                        {payment.refunds.into_iter().map(|refund| {
                                            let date = refund.date.to_string();
                                            let amount = fmt(Some(&refund.amount));
                                            view! {
                                                <div class="pl-4">{business_text("refund")}" "{refund.id}" · "{date}" ·"{" "}{amount}" "{currency.clone()}</div>
                                            }
                                        }).collect_view()}
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                    </li>
                }
            }).collect_view()}
        </ul>
    }
}
