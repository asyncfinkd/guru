//! Gate 4 «Связка с бизнесом»: manually verified commercial outcomes.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::money::valid_money;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum BusinessSource {
    Tilda,
    Workshop,
    Crm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Qualification {
    Unverified,
    Qualified,
    Duplicate,
    Spam,
    Test,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    AwaitingPayment,
    Confirmed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum BusinessRecordKind {
    #[default]
    Lead,
    DirectOrder,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BusinessLead {
    #[serde(default)]
    pub record_kind: BusinessRecordKind,
    pub source: BusinessSource,
    pub lead_id: String,
    pub date: NaiveDate,
    pub qualification: Qualification,
    #[serde(default)]
    pub closed_without_sale: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_link: Option<crate::customer_lifecycle::CustomerLink>,
    pub orders: Vec<BusinessOrder>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BusinessOrder {
    pub id: String,
    pub date: NaiveDate,
    pub status: OrderStatus,
    pub payments: Vec<BusinessPayment>,
    pub costs: BusinessCosts,
    #[serde(default)]
    pub items: Vec<BusinessOrderItem>,
    #[serde(default)]
    pub items_complete: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BusinessOrderItem {
    pub id: String,
    pub product_id: Uuid,
    pub quantity: Decimal,
    pub amount: Option<Decimal>,
    pub received: Option<Decimal>,
}

impl BusinessOrder {
    pub fn net_received(&self) -> Decimal {
        self.payments
            .iter()
            .map(|payment| {
                payment.amount
                    - payment
                        .refunds
                        .iter()
                        .map(|refund| refund.amount)
                        .sum::<Decimal>()
            })
            .sum()
    }

    fn first_payment_date(&self) -> Option<NaiveDate> {
        self.payments
            .iter()
            .filter(|payment| payment.amount > Decimal::ZERO)
            .map(|payment| payment.date)
            .min()
    }

    pub fn financial_event_dates(&self) -> impl Iterator<Item = NaiveDate> + '_ {
        self.payments.iter().flat_map(|payment| {
            std::iter::once(payment.date).chain(payment.refunds.iter().map(|refund| refund.date))
        })
    }

    /// Confirmed order count and dated net cash for a Passport comparison window.
    /// A mixed order can be allocated only when the ledger proves the net amount
    /// at both ends. A refund or later payment cannot create a second sale.
    pub fn passport_outcome(
        &self,
        start: NaiveDate,
        end: NaiveDate,
        sold_products: Option<&BTreeSet<Uuid>>,
    ) -> Option<(Option<u64>, Option<Decimal>)> {
        if !self
            .financial_event_dates()
            .any(|day| (start..=end).contains(&day))
        {
            return None;
        }
        if let Some(products) = sold_products {
            if !self.items_complete {
                return Some((None, None));
            }
            if !self
                .items
                .iter()
                .any(|item| products.contains(&item.product_id))
            {
                return None;
            }
        }
        let at = |includes: &dyn Fn(NaiveDate) -> bool| {
            let mut order = self.clone();
            order.payments.retain(|payment| includes(payment.date));
            for payment in &mut order.payments {
                payment.refunds.retain(|refund| includes(refund.date));
            }
            order
        };
        let before = at(&|day| day < start);
        let after = at(&|day| day <= end);
        let paid = after.net_received() > Decimal::ZERO;
        let sales = if self.status == OrderStatus::Cancelled && paid {
            None
        } else {
            Some(u64::from(
                paid && self
                    .first_payment_date()
                    .is_some_and(|day| (start..=end).contains(&day)),
            ))
        };
        let amount = |order: &Self| match sold_products {
            None => Some(order.net_received()),
            Some(_) if order.net_received().is_zero() => Some(Decimal::ZERO),
            Some(products) => {
                let selected: BTreeSet<_> = order
                    .items
                    .iter()
                    .map(|item| item.product_id)
                    .filter(|id| products.contains(id))
                    .collect();
                if order
                    .items
                    .iter()
                    .all(|item| products.contains(&item.product_id))
                {
                    Some(order.net_received())
                } else {
                    selected.into_iter().try_fold(Decimal::ZERO, |total, id| {
                        Some(total + order.product_received(id)?)
                    })
                }
            }
        };
        let revenue = if sold_products.is_some() && self.status == OrderStatus::Cancelled && paid {
            None
        } else {
            amount(&after)
                .zip(amount(&before))
                .map(|(after, before)| after - before)
        };
        Some((sales, revenue))
    }

    fn is_paid(&self) -> bool {
        self.status == OrderStatus::Confirmed && self.net_received() > Decimal::ZERO
    }

    fn contains_product(&self, product_id: Uuid) -> bool {
        self.items.iter().any(|item| item.product_id == product_id)
    }

    fn product_received(&self, product_id: Uuid) -> Option<Decimal> {
        if !self.items_complete {
            return None;
        }
        let net = self.net_received();
        if self.items.iter().all(|item| item.product_id == product_id) {
            return Some(net);
        }
        let allocations = if self.items.iter().any(|item| item.received.is_some()) {
            self.items
                .iter()
                .map(|item| item.received)
                .collect::<Option<Vec<_>>>()
        } else if self
            .payments
            .iter()
            .all(|payment| payment.refunds.is_empty())
        {
            self.items
                .iter()
                .map(|item| item.amount)
                .collect::<Option<Vec<_>>>()
        } else {
            None
        }?;
        if allocations.iter().sum::<Decimal>() == net {
            return Some(
                self.items
                    .iter()
                    .zip(allocations)
                    .filter(|(item, _)| item.product_id == product_id)
                    .map(|(_, amount)| amount)
                    .sum(),
            );
        }
        None
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BusinessCosts {
    pub goods: Option<Decimal>,
    pub packaging: Option<Decimal>,
    pub commission: Option<Decimal>,
    pub seller_shipping: Option<Decimal>,
    pub fixed: Option<Decimal>,
    pub taxes: Option<Decimal>,
    pub other: Option<Decimal>,
}

impl BusinessCosts {
    fn amounts(&self) -> [Option<Decimal>; 7] {
        [
            self.goods,
            self.packaging,
            self.commission,
            self.seller_shipping,
            self.fixed,
            self.taxes,
            self.other,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BusinessPayment {
    pub id: String,
    pub date: NaiveDate,
    pub amount: Decimal,
    pub refunds: Vec<BusinessRefund>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BusinessRefund {
    pub id: String,
    pub date: NaiveDate,
    pub amount: Decimal,
}

fn external_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
}

fn positive_money(amount: Decimal) -> bool {
    amount > Decimal::ZERO && valid_money(amount)
}

impl BusinessLead {
    pub fn valid(&self, today: NaiveDate) -> bool {
        if !external_id(&self.lead_id)
            || self.date > today
            || self.orders.len() > 100
            || self
                .customer_link
                .as_ref()
                .is_some_and(|link| !link.valid(today, self.date))
        {
            return false;
        }
        if self.record_kind == BusinessRecordKind::DirectOrder
            && (self.qualification != Qualification::Unverified
                || self.closed_without_sale
                || self.orders.len() != 1
                || self.orders[0].id != self.lead_id
                || self.orders[0].date != self.date)
        {
            return false;
        }
        if self.closed_without_sale
            && (self.qualification != Qualification::Qualified
                || self
                    .orders
                    .iter()
                    .any(|order| order.status != OrderStatus::Cancelled))
        {
            return false;
        }
        let mut orders = BTreeSet::new();
        let mut payments = BTreeSet::new();
        let mut refunds = BTreeSet::new();
        self.orders.iter().all(|order| {
            let mut item_ids = BTreeSet::new();
            external_id(&order.id)
                && orders.insert(&order.id)
                && (self.date..=today).contains(&order.date)
                && order.items.len() <= 100
                && (!order.items_complete || !order.items.is_empty())
                && order.items.iter().all(|item| {
                    external_id(&item.id)
                        && item_ids.insert(&item.id)
                        && positive_money(item.quantity)
                        && item.amount.is_none_or(valid_money)
                        && item.received.is_none_or(valid_money)
                })
                && order.payments.len() <= 100
                && order.costs.amounts().into_iter().flatten().all(valid_money)
                && (order.status != OrderStatus::AwaitingPayment || order.payments.is_empty())
                && order.payments.iter().all(|payment| {
                    external_id(&payment.id)
                        && payments.insert(&payment.id)
                        && (order.date..=today).contains(&payment.date)
                        && positive_money(payment.amount)
                        && payment.refunds.len() <= 100
                        && payment.refunds.iter().all(|refund| {
                            external_id(&refund.id)
                                && refunds.insert(&refund.id)
                                && (payment.date..=today).contains(&refund.date)
                                && positive_money(refund.amount)
                        })
                        && payment
                            .refunds
                            .iter()
                            .map(|refund| refund.amount)
                            .sum::<Decimal>()
                            <= payment.amount
                })
        })
    }

    /// Keep confirmed monetary events intact. Qualification, order state and costs can be revised.
    pub fn preserves_events(&self, previous: &Self) -> bool {
        self.record_kind == previous.record_kind
            && self.date == previous.date
            && previous.orders.iter().all(|before| {
                self.orders.iter().any(|order| {
                    order.id == before.id
                        && order.date == before.date
                        && before
                            .items
                            .iter()
                            .all(|item| order.items.iter().any(|current| current.id == item.id))
                        && before.payments.iter().all(|paid| {
                            order.payments.iter().any(|payment| {
                                payment.id == paid.id
                                    && payment.date == paid.date
                                    && payment.amount == paid.amount
                                    && paid
                                        .refunds
                                        .iter()
                                        .all(|refund| payment.refunds.contains(refund))
                            })
                        })
                })
            })
    }

    pub fn financially_equal(&self, previous: &Self) -> bool {
        self.record_kind == previous.record_kind
            && self.date == previous.date
            && self.qualification == previous.qualification
            && self.closed_without_sale == previous.closed_without_sale
            && self.orders.len() == previous.orders.len()
            && self
                .orders
                .iter()
                .zip(&previous.orders)
                .all(|(order, before)| {
                    order.id == before.id
                        && order.date == before.date
                        && order.status == before.status
                        && order.payments == before.payments
                        && order.costs == before.costs
                })
    }

    pub fn lifecycle_record(
        &self,
        product: Option<Uuid>,
        currency: &str,
        time_zone: chrono_tz::Tz,
    ) -> Option<crate::customer_lifecycle::LifecycleRecord> {
        use crate::customer_lifecycle::{LifecycleOrder, LifecycleRecord};
        let link = self.customer_link.clone()?;
        if !self.has_confirmed_outcome() && self.qualification != Qualification::Unverified {
            return None;
        }
        // A cancelled order has no dated cancellation event in the business ledger.
        let history_known = self
            .orders
            .iter()
            .all(|order| order.status != OrderStatus::Cancelled || order.payments.is_empty());
        let scope_complete = history_known
            && (product.is_none()
                || self.orders.iter().all(|order| {
                    order.items_complete
                        || order.payments.is_empty()
                        || order.status == OrderStatus::Cancelled
                }));
        let orders: Vec<_> = self
            .orders
            .iter()
            .filter(|_| self.has_confirmed_outcome())
            .filter(|order| {
                product
                    .is_none_or(|product| order.items_complete && order.contains_product(product))
            })
            .map(|order| {
                let paid_date = (order.status == OrderStatus::Confirmed)
                    .then(|| order.first_payment_date())
                    .flatten();
                let received = paid_date.and_then(|_| {
                    product.map_or_else(
                        || Some(order.net_received()),
                        |product| order.product_received(product),
                    )
                });
                let full_order_cost = order
                    .costs
                    .amounts()
                    .into_iter()
                    .collect::<Option<Vec<_>>>()
                    .map(|costs| costs.into_iter().sum::<Decimal>());
                let contribution_before_customer_costs = received
                    .zip(full_order_cost)
                    .filter(|_| {
                        product.is_none_or(|product| {
                            order.items.iter().all(|item| item.product_id == product)
                        })
                    })
                    .map(|(received, cost)| received - cost);
                let events: Vec<_> = order
                    .payments
                    .iter()
                    .flat_map(|payment| {
                        std::iter::once((payment.date, payment.amount)).chain(
                            payment
                                .refunds
                                .iter()
                                .map(|refund| (refund.date, -refund.amount)),
                        )
                    })
                    .collect();
                let last_financial_event = events.iter().map(|(date, _)| *date).max();
                let net_events = product
                    .is_none_or(|product| order.items.iter().all(|item| item.product_id == product))
                    .then_some(events);
                LifecycleOrder {
                    id: order.id.clone(),
                    date: order.date,
                    paid_date,
                    received,
                    net_events,
                    last_financial_event,
                    contribution_before_customer_costs,
                }
            })
            .collect();
        let lead_date = (self.record_kind == BusinessRecordKind::Lead).then_some(self.date);
        let pending = !self.closed_without_sale
            && if self.record_kind == BusinessRecordKind::DirectOrder {
                self.orders
                    .iter()
                    .any(|order| order.status == OrderStatus::AwaitingPayment)
            } else {
                self.qualification == Qualification::Unverified
                    || self
                        .orders
                        .iter()
                        .any(|order| order.status == OrderStatus::AwaitingPayment)
                    || self.orders.is_empty()
            };
        Some(LifecycleRecord {
            record_id: format!("{:?}:{}", self.source, self.lead_id),
            currency: currency.to_owned(),
            first_contact_day: link.first_contact_at.with_timezone(&time_zone).date_naive(),
            link,
            lead_date,
            pending,
            scope_complete,
            customer_cost_scope_complete: product.is_none_or(|product| {
                self.orders
                    .iter()
                    .filter(|order| order.is_paid())
                    .all(|order| {
                        order.items_complete
                            && order.items.iter().all(|item| item.product_id == product)
                    })
            }),
            orders,
        })
    }

    pub fn has_confirmed_outcome(&self) -> bool {
        self.record_kind == BusinessRecordKind::DirectOrder
            || self.qualification == Qualification::Qualified
    }

    pub fn shares_events(&self, other: &Self) -> bool {
        let orders: BTreeSet<_> = other.orders.iter().map(|order| &order.id).collect();
        let payments: BTreeSet<_> = other
            .orders
            .iter()
            .flat_map(|order| &order.payments)
            .map(|payment| &payment.id)
            .collect();
        let refunds: BTreeSet<_> = other
            .orders
            .iter()
            .flat_map(|order| &order.payments)
            .flat_map(|payment| &payment.refunds)
            .map(|refund| &refund.id)
            .collect();
        self.orders.iter().any(|order| {
            orders.contains(&order.id)
                || order.payments.iter().any(|payment| {
                    payments.contains(&payment.id)
                        || payment
                            .refunds
                            .iter()
                            .any(|refund| refunds.contains(&refund.id))
                })
        })
    }
}

#[derive(Debug, Default, Serialize, ToSchema)]
pub struct BusinessMetrics {
    pub qualified_leads: Option<u64>,
    pub excluded_leads: u64,
    pub unverified_leads: u64,
    pub paid_orders: Option<u64>,
    pub orders: Option<u64>,
    pub payment_events: Option<u64>,
    pub refund_events: Option<u64>,
    pub payments: Option<Decimal>,
    pub refunds: Option<Decimal>,
    pub received: Option<Decimal>,
    pub verified_costs: Option<Decimal>,
    pub qualified_cpl: Option<Decimal>,
    pub paid_order_cost: Option<Decimal>,
}

/// All qualified leads in the same finished cohort must have a final outcome.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ConfirmedConversion {
    pub qualified: u64,
    pub paid: u64,
    pub pending: u64,
    pub multiple_orders: u64,
    pub unverified: u64,
    pub ratio: Option<Decimal>,
}

pub fn confirmed_conversion<'a>(
    leads: impl Iterator<Item = &'a BusinessLead>,
) -> ConfirmedConversion {
    confirmed_conversion_for_product(leads, None)
}

pub fn confirmed_conversion_for_product<'a>(
    leads: impl Iterator<Item = &'a BusinessLead>,
    product_id: Option<Uuid>,
) -> ConfirmedConversion {
    let mut result = ConfirmedConversion::default();
    for lead in leads {
        if lead.record_kind == BusinessRecordKind::DirectOrder {
            continue;
        }
        if lead.qualification == Qualification::Unverified {
            result.unverified += 1;
        }
        if lead.qualification != Qualification::Qualified {
            continue;
        }
        result.qualified += 1;
        let paid = lead.orders.iter().filter(|order| order.is_paid()).count();
        let sold = lead
            .orders
            .iter()
            .any(|order| order.is_paid() && product_id.is_none_or(|id| order.contains_product(id)));
        let confirmed_other_product = product_id.is_some()
            && paid == 1
            && lead
                .orders
                .iter()
                .all(|order| !order.is_paid() || order.items_complete);
        if lead.orders.len() > 1 {
            result.multiple_orders += 1;
        }
        if sold && paid == 1 && lead.orders.len() == 1 {
            result.paid += 1;
        } else if !lead.closed_without_sale && !confirmed_other_product {
            result.pending += 1;
        }
    }
    if result.qualified > 0
        && result.pending == 0
        && result.multiple_orders == 0
        && result.unverified == 0
    {
        result.ratio = Some(Decimal::from(result.paid) / Decimal::from(result.qualified));
    }
    result
}

/// Compare verified commercial results to the same order-based economic limits.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct EconomicComparison {
    pub allowed_cpl: Option<Decimal>,
    pub allowed_cpc: Option<Decimal>,
    pub cpa_difference: Option<Decimal>,
    pub cpl_difference: Option<Decimal>,
    pub over_limit: bool,
}

pub fn economic_comparison(
    cpa: Option<Decimal>,
    conversion: Option<Decimal>,
    spend: Option<Decimal>,
    qualified_leads: Option<u64>,
    paid_orders: Option<u64>,
    clicks: Option<Decimal>,
) -> EconomicComparison {
    let allowed_cpl = cpa.zip(conversion).map(|(cpa, ratio)| cpa * ratio);
    let actual = |count: Option<u64>| {
        spend
            .zip(count.filter(|count| *count > 0))
            .map(|(spend, count)| spend / Decimal::from(count))
    };
    let cpa_difference = actual(paid_orders)
        .zip(cpa)
        .map(|(actual, limit)| actual - limit);
    let cpl_difference = actual(qualified_leads)
        .zip(allowed_cpl)
        .map(|(actual, limit)| actual - limit);
    let allowed_cpc = cpa
        .zip(paid_orders)
        .zip(clicks.filter(|clicks| *clicks > Decimal::ZERO))
        .map(|((limit, paid), clicks)| limit * Decimal::from(paid) / clicks);
    let over_limit = [cpa_difference, cpl_difference]
        .into_iter()
        .flatten()
        .any(|delta| delta > Decimal::ZERO)
        || cpa.is_some_and(|limit| limit <= Decimal::ZERO);
    EconomicComparison {
        allowed_cpl,
        allowed_cpc,
        cpa_difference,
        cpl_difference,
        over_limit,
    }
}

pub fn metrics<'a>(
    leads: impl Iterator<Item = &'a BusinessLead>,
    spend: Option<Decimal>,
) -> BusinessMetrics {
    let mut result = BusinessMetrics::default();
    for lead in leads {
        if lead.record_kind == BusinessRecordKind::Lead {
            match lead.qualification {
                Qualification::Qualified => *result.qualified_leads.get_or_insert(0) += 1,
                Qualification::Unverified => result.unverified_leads += 1,
                _ => result.excluded_leads += 1,
            }
        }
        if !lead.has_confirmed_outcome() {
            continue;
        }
        for order in &lead.orders {
            *result.orders.get_or_insert(0) += 1;
            *result.payment_events.get_or_insert(0) += order.payments.len() as u64;
            *result.refund_events.get_or_insert(0) += order
                .payments
                .iter()
                .map(|payment| payment.refunds.len() as u64)
                .sum::<u64>();
            let paid: Decimal = order.payments.iter().map(|payment| payment.amount).sum();
            let refunds: Decimal = order
                .payments
                .iter()
                .flat_map(|p| &p.refunds)
                .map(|refund| refund.amount)
                .sum();
            if paid > Decimal::ZERO {
                *result.payments.get_or_insert(Decimal::ZERO) += paid;
                *result.refunds.get_or_insert(Decimal::ZERO) += refunds;
                *result.received.get_or_insert(Decimal::ZERO) += paid - refunds;
                if order.status != OrderStatus::Cancelled && paid > refunds {
                    *result.paid_orders.get_or_insert(0) += 1;
                }
            }
            for amount in order.costs.amounts().into_iter().flatten() {
                *result.verified_costs.get_or_insert(Decimal::ZERO) += amount;
            }
        }
    }
    let per = |count: Option<u64>| {
        spend
            .zip(count.filter(|count| *count > 0))
            .map(|(spend, count)| (spend / Decimal::from(count)).round_dp(2))
    };
    result.qualified_cpl = per(result.qualified_leads);
    result.paid_order_cost = per(result.paid_orders);
    result
}

/// Sold products are independent of the product that attracted the original visit.
#[derive(Debug, Default, Serialize, ToSchema)]
pub struct ProductSalesMetrics {
    pub paid_orders: Option<u64>,
    pub received: Option<Decimal>,
    pub quantity: Option<Decimal>,
    pub paid_order_cost: Option<Decimal>,
    pub unallocated_paid_orders: u64,
    pub unknown_composition_orders: u64,
}

impl ProductSalesMetrics {
    pub fn exact_paid_orders(&self) -> Option<u64> {
        self.paid_orders
            .filter(|_| self.unknown_composition_orders == 0)
    }
}

pub fn product_sales<'a>(
    leads: impl Iterator<Item = &'a BusinessLead>,
    product_id: Uuid,
    acquisition_spend: Option<Decimal>,
) -> ProductSalesMetrics {
    let mut result = ProductSalesMetrics::default();
    let mut quantity = Decimal::ZERO;
    let mut received = Some(Decimal::ZERO);
    let mut paid_orders = 0;
    let mut has_sale_evidence = false;
    let mut has_receipts = false;
    for order in leads
        .filter(|lead| lead.has_confirmed_outcome())
        .flat_map(|lead| &lead.orders)
        .filter(|order| {
            order.net_received() > Decimal::ZERO
                || (order.status == OrderStatus::Cancelled
                    && order.items_complete
                    && !order.payments.is_empty())
        })
    {
        let paid = order.is_paid();
        has_sale_evidence |= paid || order.items_complete;
        has_receipts = true;
        if !order.contains_product(product_id) {
            if !order.items_complete {
                received = None;
                result.unallocated_paid_orders += 1;
                if paid {
                    result.unknown_composition_orders += 1;
                }
            }
            continue;
        }
        if paid {
            paid_orders += 1;
            quantity += order
                .items
                .iter()
                .filter(|item| item.product_id == product_id)
                .map(|item| item.quantity)
                .sum::<Decimal>();
        }
        // Cancellation changes the sale outcome, while only dated payments and
        // refunds change the known amount received for a confirmed product.
        let allocation = if order.items_complete && order.net_received().is_zero() {
            Some(Decimal::ZERO)
        } else {
            order.product_received(product_id)
        };
        if allocation.is_none() {
            result.unallocated_paid_orders += 1;
        }
        received = received
            .zip(allocation)
            .map(|(total, allocation)| total + allocation);
    }
    if paid_orders > 0 || (has_sale_evidence && result.unknown_composition_orders == 0) {
        result.paid_orders = Some(paid_orders);
        result.quantity = Some(quantity);
    }
    if has_receipts {
        result.received = received;
    }
    result.paid_order_cost = acquisition_spend
        .zip(result.exact_paid_orders().filter(|count| *count > 0))
        .map(|(spend, count)| (spend / Decimal::from(count)).round_dp(2));
    result
}

/// The operator separately confirms that the period's receipts, refunds and expenses are complete.
pub fn net_profit<'a>(
    mut leads: impl Iterator<Item = &'a BusinessLead>,
    metrics: &BusinessMetrics,
    spend: Option<Decimal>,
    period_costs: Decimal,
) -> Option<Decimal> {
    if !valid_money(period_costs)
        || leads.any(|lead| {
            (lead.record_kind == BusinessRecordKind::Lead
                && lead.qualification == Qualification::Unverified)
                || (lead.has_confirmed_outcome()
                    && lead
                        .orders
                        .iter()
                        .any(|order| order.costs.amounts().contains(&None)))
        })
    {
        return None;
    }
    Some(
        metrics.received.unwrap_or_default()
            - metrics.verified_costs.unwrap_or_default()
            - spend?
            - period_costs,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelled_sold_product_keeps_dated_receipts_but_no_sale() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let goat = Uuid::from_u128(1);
        let hat = Uuid::from_u128(2);
        let mut lead: BusinessLead = serde_json::from_value(serde_json::json!({
            "source":"workshop", "lead_id":"L1", "date":date, "qualification":"qualified",
            "orders":[{"id":"O1","date":date,"status":"confirmed","costs":{},
                "items_complete":true,"items":[{"id":"I1","product_id":hat,"quantity":"1","amount":"2000"}],
                "payments":[{"id":"P1","date":date,"amount":"2000","refunds":[]}]}]
        }))
        .unwrap();
        let spend = Some(Decimal::from(100));
        let before = product_sales(std::iter::once(&lead), hat, None);
        assert_eq!(before.paid_orders, Some(1));
        assert_eq!(before.received, Some(2000.into()));
        lead.orders[0].status = OrderStatus::Cancelled;
        let cancelled = product_sales(std::iter::once(&lead), hat, None);
        assert_eq!(cancelled.paid_orders, Some(0));
        assert_eq!(cancelled.quantity, Some(Decimal::ZERO));
        assert_eq!(cancelled.received, Some(2000.into()));
        assert_eq!(cancelled.paid_order_cost, None);
        assert_eq!(
            metrics(std::iter::once(&lead), spend).received,
            Some(2000.into())
        );
        lead.orders[0].payments[0].refunds.push(BusinessRefund {
            id: "R1".into(),
            date,
            amount: 300.into(),
        });
        let refunded = product_sales(std::iter::once(&lead), hat, None);
        assert_eq!(refunded.paid_orders, Some(0));
        assert_eq!(refunded.received, Some(1700.into()));
        assert_eq!(refunded.paid_order_cost, None);
        let acquired = product_sales(std::iter::once(&lead), goat, spend);
        assert_eq!(acquired.received, Some(Decimal::ZERO));
        assert_eq!(acquired.paid_order_cost, None);
        assert_eq!(
            metrics(std::iter::once(&lead), spend).received,
            Some(1700.into())
        );
        lead.orders[0].items_complete = false;
        assert_eq!(
            product_sales(std::iter::once(&lead), hat, None).received,
            None
        );
        assert_eq!(
            product_sales(std::iter::once(&lead), goat, spend).received,
            None
        );
        lead.orders[0].items_complete = true;
        lead.orders[0].items.push(BusinessOrderItem {
            id: "I2".into(),
            product_id: goat,
            quantity: Decimal::ONE,
            amount: None,
            received: None,
        });
        assert_eq!(
            product_sales(std::iter::once(&lead), hat, None).received,
            None
        );
        lead.orders[0].items[0].received = Some(1200.into());
        lead.orders[0].items[1].received = Some(500.into());
        assert_eq!(
            product_sales(std::iter::once(&lead), hat, None).received,
            Some(1200.into())
        );
        assert_eq!(
            product_sales(std::iter::once(&lead), goat, spend).received,
            Some(500.into())
        );
    }

    #[test]
    fn sold_products_and_direct_orders_keep_acquisition_finance_separate() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let goat = Uuid::from_u128(1);
        let hat = Uuid::from_u128(2);
        let mut lead: BusinessLead = serde_json::from_value(serde_json::json!({
            "source":"workshop", "lead_id":"L1", "date":date, "qualification":"qualified",
            "orders":[{"id":"O1","date":date,"status":"confirmed","costs":{},
                "payments":[{"id":"P1","date":date,"amount":"100","refunds":[]}]}]
        }))
        .unwrap();
        let spend = Some(Decimal::from(30));
        assert_eq!(
            product_sales(std::iter::once(&lead), goat, spend).paid_orders,
            None
        );
        let before = lead.clone();
        lead.orders[0].items = vec![BusinessOrderItem {
            id: "I1".into(),
            product_id: hat,
            quantity: Decimal::ONE,
            amount: Some(Decimal::from(100)),
            received: None,
        }];
        lead.orders[0].items_complete = true;
        assert!(lead.valid(date));
        assert!(lead.financially_equal(&before));
        let goat_sales = product_sales(std::iter::once(&lead), goat, spend);
        assert_eq!(goat_sales.paid_orders, Some(0));
        assert_eq!(goat_sales.paid_order_cost, None);
        let hat_sales = product_sales(std::iter::once(&lead), hat, None);
        assert_eq!(hat_sales.paid_orders, Some(1));
        assert_eq!(hat_sales.received, Some(Decimal::from(100)));
        assert_eq!(hat_sales.paid_order_cost, None);
        let mut legacy = before.clone();
        legacy.lead_id = "L0".into();
        legacy.orders[0].id = "O0".into();
        legacy.orders[0].payments[0].id = "P0".into();
        let mixed = product_sales([&legacy, &lead].into_iter(), hat, spend);
        assert_eq!(mixed.paid_orders, Some(1));
        assert_eq!(mixed.exact_paid_orders(), None);
        assert_eq!(mixed.unknown_composition_orders, 1);
        assert_eq!(mixed.paid_order_cost, None);
        assert_eq!(
            confirmed_conversion_for_product(std::iter::once(&lead), Some(goat)).ratio,
            Some(Decimal::ZERO)
        );
        assert_eq!(
            metrics(std::iter::once(&lead), spend).paid_order_cost,
            spend
        );
        lead.orders[0].items.push(BusinessOrderItem {
            id: "I2".into(),
            product_id: goat,
            quantity: Decimal::ONE,
            amount: None,
            received: None,
        });
        assert_eq!(
            product_sales(std::iter::once(&lead), hat, None).received,
            None
        );
        lead.orders[0].items[0].amount = Some(Decimal::from(70));
        lead.orders[0].items[1].amount = Some(Decimal::from(30));
        assert_eq!(
            product_sales(std::iter::once(&lead), hat, None).received,
            Some(Decimal::from(70))
        );
        assert_eq!(
            product_sales(std::iter::once(&lead), goat, spend).paid_order_cost,
            spend
        );
        assert_eq!(metrics(std::iter::once(&lead), spend).paid_orders, Some(1));
        lead.orders[0].payments[0].refunds.push(BusinessRefund {
            id: "R1".into(),
            date,
            amount: Decimal::from(20),
        });
        assert_eq!(
            product_sales(std::iter::once(&lead), hat, None).received,
            None
        );
        assert_eq!(
            metrics(std::iter::once(&lead), spend).received,
            Some(Decimal::from(80))
        );
        lead.record_kind = BusinessRecordKind::DirectOrder;
        lead.lead_id = "O1".into();
        lead.qualification = Qualification::Unverified;
        assert!(lead.valid(date));
        let direct = metrics(std::iter::once(&lead), spend);
        assert_eq!(direct.qualified_leads, None);
        assert_eq!(direct.unverified_leads, 0);
        assert_eq!(direct.paid_orders, Some(1));
        assert_eq!(direct.payment_events, Some(1));
        assert_eq!(direct.refund_events, Some(1));
        assert_eq!(confirmed_conversion(std::iter::once(&lead)).qualified, 0);
    }

    #[test]
    fn economic_comparison_blocks_scaling_with_positive_roi_but_excessive_cpa() {
        let comparison = economic_comparison(
            Some(Decimal::from(800)),
            Some(Decimal::new(25, 2)),
            Some(Decimal::from(1800)),
            Some(8),
            Some(2),
            Some(Decimal::from(100)),
        );
        assert_eq!(comparison.allowed_cpl, Some(Decimal::from(200)));
        assert_eq!(comparison.allowed_cpc, Some(Decimal::from(16)));
        assert_eq!(comparison.cpa_difference, Some(Decimal::from(100)));
        assert_eq!(comparison.cpl_difference, Some(Decimal::from(25)));
        assert!(comparison.over_limit);
        let unknown = economic_comparison(
            Some(Decimal::from(800)),
            None,
            Some(Decimal::from(0)),
            None,
            None,
            Some(Decimal::ZERO),
        );
        assert_eq!(unknown.allowed_cpl, None);
        assert_eq!(unknown.allowed_cpc, None);
        assert_eq!(unknown.cpa_difference, None);
    }

    #[test]
    fn confirmed_conversion_waits_for_every_qualified_lead() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let mut leads: Vec<_> = (0..20)
            .map(|id| BusinessLead {
                record_kind: BusinessRecordKind::Lead,
                source: BusinessSource::Tilda,
                lead_id: format!("L{id}"),
                date,
                qualification: Qualification::Qualified,
                closed_without_sale: false,
                customer_link: None,
                orders: Vec::new(),
            })
            .collect();
        for (index, lead) in leads.iter_mut().take(5).enumerate() {
            lead.orders.push(BusinessOrder {
                id: format!("O{index}"),
                date,
                status: OrderStatus::Confirmed,
                payments: vec![BusinessPayment {
                    id: format!("P{index}"),
                    date,
                    amount: Decimal::from(100),
                    refunds: vec![],
                }],
                costs: BusinessCosts::default(),
                items: vec![],
                items_complete: false,
            });
        }
        assert_eq!(confirmed_conversion(leads.iter()).ratio, None);
        assert_eq!(confirmed_conversion(leads.iter()).pending, 15);
        for lead in leads.iter_mut().skip(5) {
            lead.closed_without_sale = true;
        }
        let confirmed = confirmed_conversion(leads.iter());
        assert_eq!(confirmed.ratio, Some(Decimal::new(25, 2)));
        assert_eq!(
            confirmed.ratio.unwrap() * Decimal::from(800),
            Decimal::from(200)
        );
        leads[0].closed_without_sale = true;
        assert!(!leads[0].valid(date));
        leads[0].closed_without_sale = false;
        let second_order = leads[0].orders[0].clone();
        leads[0].orders.push(second_order);
        assert_eq!(confirmed_conversion(leads.iter()).ratio, None);
    }

    #[test]
    fn business_link_counts_unique_orders_and_deducts_partial_refunds_once() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let mut lead = BusinessLead {
            record_kind: BusinessRecordKind::Lead,
            source: BusinessSource::Tilda,
            lead_id: "L1".into(),
            date,
            qualification: Qualification::Qualified,
            closed_without_sale: false,
            customer_link: None,
            orders: vec![BusinessOrder {
                id: "O1".into(),
                date,
                status: OrderStatus::AwaitingPayment,
                payments: vec![],
                costs: BusinessCosts::default(),
                items: vec![],
                items_complete: false,
            }],
        };
        let calculate =
            |lead: &BusinessLead| metrics(std::iter::once(lead), Some(Decimal::from(30)));
        let pending = calculate(&lead);
        assert_eq!(pending.qualified_cpl, Some(Decimal::from(30)));
        assert_eq!(pending.paid_order_cost, None);
        assert_eq!(pending.received, None);

        lead.orders[0].status = OrderStatus::Confirmed;
        lead.orders[0].payments.push(BusinessPayment {
            id: "P1".into(),
            date,
            amount: Decimal::from(100),
            refunds: vec![BusinessRefund {
                id: "R1".into(),
                date,
                amount: Decimal::from(20),
            }],
        });
        assert!(lead.valid(date));
        let paid = calculate(&lead);
        assert_eq!(paid.paid_orders, Some(1));
        assert_eq!(paid.paid_order_cost, Some(Decimal::from(30)));
        assert_eq!(paid.received, Some(Decimal::from(80)));
        assert_eq!(paid.verified_costs, None);
        let spend = Some(Decimal::from(30));
        assert_eq!(
            net_profit(std::iter::once(&lead), &paid, spend, Decimal::ZERO),
            None
        );
        lead.orders[0].costs = BusinessCosts {
            goods: Some(Decimal::from(20)),
            packaging: Some(Decimal::ZERO),
            commission: Some(Decimal::ZERO),
            seller_shipping: Some(Decimal::ZERO),
            fixed: Some(Decimal::ZERO),
            taxes: Some(Decimal::from(10)),
            other: Some(Decimal::ZERO),
        };
        let with_costs = calculate(&lead);
        assert_eq!(
            net_profit(std::iter::once(&lead), &with_costs, spend, Decimal::from(5)),
            Some(Decimal::from(15))
        );
        assert_eq!(
            net_profit(std::iter::once(&lead), &with_costs, None, Decimal::ZERO),
            None
        );

        let previous = lead.clone();
        lead.orders[0].payments[0].refunds[0].amount = Decimal::from(101);
        assert!(!lead.preserves_events(&previous));
        assert!(!lead.valid(date));
    }
}
