//! The manual confirmation forms for the typed business ledger.

use chrono::NaiveDate;
use guru_contracts::{
    BusinessCosts, BusinessLead, BusinessOrder, BusinessOrderItem, BusinessPayment, BusinessPeriod,
    BusinessRecordKind, BusinessRefund, BusinessSource, OrderStatus, Product, Qualification,
};
use leptos::prelude::*;
use serde::de::DeserializeOwned;
use wasm_bindgen::JsCast;
use web_sys::{FormData, HtmlFormElement, SubmitEvent};

use super::business_ledger::{CostCategory, LedgerAction, LedgerChange, OrderChange};
use super::business_outcomes::business_text;
use super::format::fmt;

pub(super) const FIELD: &str = "rounded border border-line bg-surface px-2 py-1 text-sm";
const FORM: &str = "grid items-end gap-3 sm:grid-cols-2";
const ID_PATTERN: &str = r"[A-Za-z0-9._:\-]+";
const STATUSES: [OrderStatus; 3] = [
    OrderStatus::AwaitingPayment,
    OrderStatus::Confirmed,
    OrderStatus::Cancelled,
];

pub(super) struct BusinessSubmission {
    pub lead: BusinessLead,
    pub form: HtmlFormElement,
}

pub(super) fn form(event: SubmitEvent) -> Option<(FormData, HtmlFormElement)> {
    event.prevent_default();
    let form: HtmlFormElement = event.target()?.dyn_into().ok()?;
    Some((FormData::new_with_form(&form).ok()?, form))
}

pub(super) fn text(form: &FormData, name: &str) -> String {
    form.get(name)
        .as_string()
        .unwrap_or_default()
        .trim()
        .to_owned()
}

pub(super) fn optional_text(form: &FormData, name: &str) -> Option<String> {
    let value = text(form, name);
    (!value.is_empty()).then_some(value)
}

pub(super) fn choice<T: DeserializeOwned>(form: &FormData, name: &str) -> Option<T> {
    serde_json::from_value(serde_json::Value::String(text(form, name))).ok()
}

fn new_order(id: String, date: NaiveDate, status: OrderStatus) -> BusinessOrder {
    BusinessOrder {
        costs: BusinessCosts::default(),
        date,
        id,
        items: Vec::new(),
        items_complete: false,
        payments: Vec::new(),
        status,
    }
}

#[component]
pub(super) fn Label(name: &'static str, children: Children) -> impl IntoView {
    view! { <label class="flex min-w-0 flex-col gap-1 text-xs">{business_text(name)}{children()}</label> }
}

#[component]
fn IdentityFields(min: NaiveDate, #[prop(optional)] max: Option<NaiveDate>) -> impl IntoView {
    view! {
        <Label name="externalId"><input name="id" class=FIELD required maxlength="64" pattern=ID_PATTERN aria-label=business_text("externalId") /></Label>
        <Label name="date"><input name="date" type="date" class=FIELD required min=min.to_string() max=max.map(|date| date.to_string()) aria-label=business_text("date") /></Label>
    }
}

#[component]
fn QualificationField(#[prop(optional)] value: Option<Qualification>) -> impl IntoView {
    const OPTIONS: [Qualification; 5] = [
        Qualification::Unverified,
        Qualification::Qualified,
        Qualification::Duplicate,
        Qualification::Spam,
        Qualification::Test,
    ];
    view! {
        <Label name="qualification">
            <select name="qualification" class=FIELD>
                {OPTIONS.into_iter().map(|status| view! {
                    <option value=status.as_str() selected=value==Some(status)>{business_text(&format!("qualifications.{}", status.as_str()))}</option>
                }).collect_view()}
            </select>
        </Label>
    }
}

#[component]
fn SaveButton(pending: Signal<bool>) -> impl IntoView {
    view! { <button class="rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50 justify-self-start" type="submit" disabled=move || pending.get()>{business_text("save")}</button> }
}

#[component]
pub(super) fn NewLeadForm(
    period: BusinessPeriod,
    pending: Signal<bool>,
    save: Callback<BusinessSubmission>,
) -> impl IntoView {
    let direct = RwSignal::new(false);
    let submit = move |event| {
        let Some((form, node)) = form(event) else {
            return;
        };
        let id = text(&form, "id");
        let (Some(source), Ok(date)) = (choice(&form, "source"), text(&form, "date").parse())
        else {
            return;
        };
        let direct = direct.get_untracked();
        let qualification = if direct {
            Qualification::Unverified
        } else {
            let Some(qualification) = choice(&form, "qualification") else {
                return;
            };
            qualification
        };
        save.run(BusinessSubmission {
            form: node,
            lead: BusinessLead {
                closed_without_sale: false,
                customer_link: None,
                date,
                lead_id: id.clone(),
                orders: direct
                    .then(|| new_order(id, date, OrderStatus::AwaitingPayment))
                    .into_iter()
                    .collect(),
                qualification,
                record_kind: if direct {
                    BusinessRecordKind::DirectOrder
                } else {
                    BusinessRecordKind::Lead
                },
                source,
            },
        });
    };
    view! {
        <form class=FORM on:submit=submit>
            <Label name="source"><select class=FIELD name="source">
                {[BusinessSource::Tilda, BusinessSource::Workshop, BusinessSource::Crm].into_iter().map(|source| view! {
                    <option value=source.as_str()>{business_text(&format!("sources.{}", source.as_str()))}</option>
                }).collect_view()}
            </select></Label>
            <IdentityFields min=period.context.period_start max=period.context.period_end />
            <Label name="recordKind">
                <select class=FIELD prop:value=move || if direct.get() { "direct" } else { "lead" }
                    on:change=move |event| direct.set(event_target_value(&event) == "direct")>
                    <option value="lead">{business_text("newLead")}</option>
                    <option value="direct">{business_text("directOrder")}</option>
                </select>
            </Label>
            <Show when=move || !direct.get()><QualificationField /></Show>
            <label class="flex items-start gap-2 text-xs sm:col-span-2"><input class="mt-0.5" type="checkbox" required />{business_text("confirmLink")}</label>
            <SaveButton pending />
        </form>
    }
}

fn parse_change(action: LedgerAction, form: &FormData) -> Option<LedgerChange> {
    let id = text(form, "id");
    let order = text(form, "order");
    let date = || text(form, "date").parse().ok();
    let change = match action {
        LedgerAction::Qualification => {
            return Some(LedgerChange::Qualification(choice(form, "qualification")?));
        }
        LedgerAction::Outcome => {
            return Some(LedgerChange::CloseWithoutSale(
                text(form, "outcome") == "closed",
            ));
        }
        LedgerAction::Order if order.is_empty() => {
            return Some(LedgerChange::AddOrder(new_order(
                id,
                date()?,
                choice(form, "status")?,
            )));
        }
        LedgerAction::Order => OrderChange::Status(choice(form, "status")?),
        LedgerAction::Item => OrderChange::Item(BusinessOrderItem {
            id,
            product_id: text(form, "product").parse().ok()?,
            quantity: text(form, "quantity"),
            amount: optional_text(form, "amount"),
            received: optional_text(form, "received"),
        }),
        LedgerAction::ItemsComplete => OrderChange::ItemsComplete(text(form, "complete") == "yes"),
        LedgerAction::Cost => {
            let category = text(form, "category");
            OrderChange::Cost {
                category: CostCategory::ALL
                    .into_iter()
                    .find(|value| value.as_str() == category)?,
                amount: optional_text(form, "amount"),
            }
        }
        LedgerAction::Payment => OrderChange::Payment(BusinessPayment {
            id,
            date: date()?,
            amount: text(form, "amount"),
            refunds: Vec::new(),
        }),
        LedgerAction::Refund => OrderChange::Refund {
            payment_id: text(form, "payment"),
            refund: BusinessRefund {
                id,
                date: date()?,
                amount: text(form, "amount"),
            },
        },
    };
    Some(LedgerChange::Order { id: order, change })
}

#[component]
pub(super) fn RecordForm(
    lead: BusinessLead,
    products: Vec<Product>,
    pending: Signal<bool>,
    save: Callback<BusinessSubmission>,
) -> impl IntoView {
    let action = RwSignal::new(if lead.record_kind == BusinessRecordKind::DirectOrder {
        LedgerAction::Order
    } else {
        LedgerAction::Qualification
    });
    let choices = LedgerAction::ALL
        .into_iter()
        .filter(|action| action.applies(&lead))
        .collect::<Vec<_>>();
    let original = lead.clone();
    let submit = move |event| {
        if let Some((form, node)) = form(event)
            && let Some(change) = parse_change(action.get_untracked(), &form)
        {
            save.run(BusinessSubmission {
                lead: change.apply(original.clone()),
                form: node,
            });
        }
    };
    view! {
        <form class=FORM on:submit=submit>
            <Label name="operation">
                <select class=FIELD prop:value=move || action.get().as_str() on:change=move |event| {
                    let value = event_target_value(&event);
                    if let Some(choice) = LedgerAction::ALL.into_iter().find(|action| action.as_str() == value) { action.set(choice); }
                }>
                    {choices.into_iter().map(|choice| view! { <option value=choice.as_str()>{business_text(&format!("actions.{}", choice.as_str()))}</option> }).collect_view()}
                </select>
            </Label>
            {move || match action.get() {
                LedgerAction::Qualification => view! { <QualificationField value=lead.qualification /> }.into_any(),
                LedgerAction::Outcome => view! {
                    <Label name="outcome"><select name="outcome" class=FIELD>
                        <option value="pending">{business_text("pendingOutcome")}</option>
                        <option value="closed" selected=lead.closed_without_sale>{business_text("closedOutcome")}</option>
                    </select></Label>
                }.into_any(),
                action => view! { <OrderFields lead=lead.clone() action products=products.clone() /> }.into_any(),
            }}
            <SaveButton pending />
        </form>
    }
}

#[component]
fn OrderFields(lead: BusinessLead, action: LedgerAction, products: Vec<Product>) -> impl IntoView {
    let new = action == LedgerAction::Order && lead.record_kind != BusinessRecordKind::DirectOrder;
    let orders = lead
        .orders
        .into_iter()
        .filter(|order| action != LedgerAction::Refund || !order.payments.is_empty())
        .collect::<Vec<_>>();
    let picked = RwSignal::new(if new {
        String::new()
    } else {
        orders
            .first()
            .map(|order| order.id.clone())
            .unwrap_or_default()
    });
    let options = orders
        .iter()
        .map(|order| order.id.clone())
        .collect::<Vec<_>>();
    view! {
        <Label name="order"><select name="order" class=FIELD prop:value=move || picked.get() on:change=move |event| picked.set(event_target_value(&event))>
            {new.then(|| view! { <option value="">{business_text("newOrder")}</option> })}
            {options.into_iter().map(|id| { let label = id.clone(); view! { <option value=id>{label}</option> } }).collect_view()}
        </select></Label>
        {move || {
            let picked = picked.get();
            let target = orders.iter().find(|order| order.id == picked).cloned();
            view! { <OrderOperation action target lead_date=lead.date products=products.clone() /> }
        }}
    }
}

#[component]
fn OrderOperation(
    action: LedgerAction,
    target: Option<BusinessOrder>,
    lead_date: NaiveDate,
    products: Vec<Product>,
) -> impl IntoView {
    match action {
        LedgerAction::Item => view! { <ItemFields products target /> }.into_any(),
        LedgerAction::ItemsComplete => view! {
            <Label name="itemsComplete"><select name="complete" class=FIELD>
                <option value="no">{business_text("itemsIncomplete")}</option>
                <option value="yes" selected=target.as_ref().is_some_and(|order| order.items_complete)
                    disabled=target.as_ref().is_none_or(|order| order.items.is_empty())>{business_text("itemsComplete")}</option>
            </select></Label>
        }.into_any(),
        LedgerAction::Order => {
            let status = target.as_ref().map(|order| order.status);
            let has_payment = target.as_ref().is_some_and(|order| !order.payments.is_empty());
            view! {
                {target.is_none().then(|| view! { <IdentityFields min=lead_date /> })}
                <Label name="orderStatus"><select name="status" class=FIELD>
                    {STATUSES.into_iter().filter(|status| !has_payment || *status != OrderStatus::AwaitingPayment).map(|value| view! {
                        <option value=value.as_str() selected=status==Some(value)>{business_text(&format!("statuses.{}", value.as_str()))}</option>
                    }).collect_view()}
                </select></Label>
            }.into_any()
        }
        LedgerAction::Cost => view! {
            <Label name="category"><select name="category" class=FIELD>
                {CostCategory::ALL.into_iter().map(|category| {
                    let name = business_text(&format!("costs.{}", category.as_str()));
                    let value = target.as_ref().and_then(|order| category.amount(&order.costs));
                    let label = value.map_or(name.clone(), |value| format!("{name} · {}", fmt(Some(value))));
                    view! { <option value=category.as_str()>{label}</option> }
                }).collect_view()}
            </select></Label>
            <AmountField />
        }.into_any(),
        LedgerAction::Payment | LedgerAction::Refund => {
            let minimum = target.as_ref().map_or(lead_date, |order| order.date);
            view! {
                {(action == LedgerAction::Refund).then(|| view! {
                    <Label name="payment"><select name="payment" class=FIELD>
                        {target.into_iter().flat_map(|order| order.payments).map(|payment| view! {
                            <option value=payment.id.clone()>{format!("{} · {}", payment.id, payment.date)}</option>
                        }).collect_view()}
                    </select></Label>
                })}
                <IdentityFields min=minimum />
                <AmountField required=true />
            }.into_any()
        }
        LedgerAction::Qualification | LedgerAction::Outcome => ().into_any(),
    }
}

#[component]
fn ItemFields(products: Vec<Product>, target: Option<BusinessOrder>) -> impl IntoView {
    let picked = RwSignal::new(String::new());
    let items = target.map(|order| order.items).unwrap_or_default();
    let ids = items.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
    view! {
        <Label name="item"><select class=FIELD on:change=move |event| picked.set(event_target_value(&event))>
            <option value="">{business_text("newItem")}</option>
            {ids.into_iter().map(|id| { let label = id.clone(); view! { <option value=id>{label}</option> } }).collect_view()}
        </select></Label>
        {move || {
            let selected = picked.get();
            let item = items.iter().find(|item| item.id == selected);
            let product = item.map(|item| item.product_id);
            let product_options = products.iter().map(|item| {
                let name = item.name.clone();
                view! { <option value=item.id.to_string() selected=product==Some(item.id)>{name}</option> }
            }).collect_view();
            let id = item.map(|item| item.id.clone()).unwrap_or_default();
            let existing = item.is_some();
            let quantity = item.map(|item| item.quantity.clone()).unwrap_or_else(|| "1".to_owned());
            let amount = item.and_then(|item| item.amount.clone()).unwrap_or_default();
            let received = item.and_then(|item| item.received.clone()).unwrap_or_default();
            view! {
                <div class="contents">
                    <Label name="externalId"><input name="id" aria-label=business_text("externalId") class=FIELD value=id
                        pattern=ID_PATTERN maxlength="64" required readonly=existing /></Label>
                    <Label name="soldProduct"><select name="product" aria-label=business_text("soldProduct") class=FIELD required>
                        <option value="" disabled selected=product.is_none()>{business_text("selectProduct")}</option>
                        {product_options}
                    </select></Label>
                    <Label name="quantity"><input name="quantity" aria-label=business_text("quantity") class=FIELD type="number" min="0.01" step="0.01"
                        value=quantity required /></Label>
                    <Label name="itemAmount"><input name="amount" aria-label=business_text("itemAmount") class=FIELD type="number" min="0" step="0.01"
                        value=amount /></Label>
                    <Label name="itemReceived"><input name="received" aria-label=business_text("itemReceived") class=FIELD type="number" min="0" step="0.01"
                        value=received /></Label>
                </div>
            }
        }}
    }
}

#[component]
fn AmountField(#[prop(optional)] required: bool) -> impl IntoView {
    view! { <Label name="amount"><input name="amount" type="number" class=FIELD required min=if required { "0.01" } else { "0" } step="0.01" aria-label=business_text("amount") /></Label> }
}
