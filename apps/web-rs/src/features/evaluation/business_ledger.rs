//! Mutations of the draft ledger in the confirmed business form. The API
//! persists the full versioned confirmation and recalculates financial facts.

use guru_contracts::{
    BusinessCosts, BusinessLead, BusinessOrder, BusinessOrderItem, BusinessPayment,
    BusinessRecordKind, BusinessRefund, OrderStatus, Qualification,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LedgerAction {
    Qualification,
    Outcome,
    Order,
    Payment,
    Refund,
    Cost,
    Item,
    ItemsComplete,
}

impl LedgerAction {
    pub const ALL: [Self; 8] = [
        Self::Qualification,
        Self::Outcome,
        Self::Order,
        Self::Payment,
        Self::Refund,
        Self::Cost,
        Self::Item,
        Self::ItemsComplete,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Qualification => "qualification",
            Self::Outcome => "outcome",
            Self::Order => "order",
            Self::Payment => "payment",
            Self::Refund => "refund",
            Self::Cost => "cost",
            Self::Item => "item",
            Self::ItemsComplete => "itemsComplete",
        }
    }

    pub fn applies(self, lead: &BusinessLead) -> bool {
        let has_orders = !lead.orders.is_empty();
        let is_lead = lead.record_kind == BusinessRecordKind::Lead;
        match self {
            Self::Qualification => is_lead,
            Self::Outcome => {
                is_lead && lead.qualification == Qualification::Qualified && all_cancelled(lead)
            }
            Self::Refund => lead.orders.iter().any(|order| !order.payments.is_empty()),
            Self::Payment | Self::Cost | Self::Item | Self::ItemsComplete => has_orders,
            Self::Order => true,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CostCategory {
    Goods,
    Packaging,
    Commission,
    SellerShipping,
    Fixed,
    Taxes,
    Other,
}

impl CostCategory {
    pub const ALL: [Self; 7] = [
        Self::Goods,
        Self::Packaging,
        Self::Commission,
        Self::SellerShipping,
        Self::Fixed,
        Self::Taxes,
        Self::Other,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Goods => "goods",
            Self::Packaging => "packaging",
            Self::Commission => "commission",
            Self::SellerShipping => "seller_shipping",
            Self::Fixed => "fixed",
            Self::Taxes => "taxes",
            Self::Other => "other",
        }
    }

    pub fn amount(self, costs: &BusinessCosts) -> Option<&str> {
        match self {
            Self::Goods => costs.goods.as_deref(),
            Self::Packaging => costs.packaging.as_deref(),
            Self::Commission => costs.commission.as_deref(),
            Self::SellerShipping => costs.seller_shipping.as_deref(),
            Self::Fixed => costs.fixed.as_deref(),
            Self::Taxes => costs.taxes.as_deref(),
            Self::Other => costs.other.as_deref(),
        }
    }

    fn write(self, costs: &mut BusinessCosts, amount: Option<String>) {
        *match self {
            Self::Goods => &mut costs.goods,
            Self::Packaging => &mut costs.packaging,
            Self::Commission => &mut costs.commission,
            Self::SellerShipping => &mut costs.seller_shipping,
            Self::Fixed => &mut costs.fixed,
            Self::Taxes => &mut costs.taxes,
            Self::Other => &mut costs.other,
        } = amount;
    }
}

pub enum LedgerChange {
    Qualification(Qualification),
    CloseWithoutSale(bool),
    AddOrder(BusinessOrder),
    Order { id: String, change: OrderChange },
}

pub enum OrderChange {
    Status(OrderStatus),
    Payment(BusinessPayment),
    Refund {
        payment_id: String,
        refund: BusinessRefund,
    },
    Cost {
        category: CostCategory,
        amount: Option<String>,
    },
    Item(BusinessOrderItem),
    ItemsComplete(bool),
}

fn all_cancelled(lead: &BusinessLead) -> bool {
    lead.orders
        .iter()
        .all(|order| order.status == OrderStatus::Cancelled)
}

impl LedgerChange {
    pub fn apply(self, mut lead: BusinessLead) -> BusinessLead {
        match self {
            Self::Qualification(qualification) => {
                lead.qualification = qualification;
                lead.closed_without_sale &= qualification == Qualification::Qualified;
            }
            Self::CloseWithoutSale(closed) => lead.closed_without_sale = closed,
            Self::AddOrder(order) => {
                lead.orders.push(order);
                lead.closed_without_sale = false;
            }
            Self::Order { id, change } => {
                if let Some(order) = lead.orders.iter_mut().find(|order| order.id == id) {
                    change.apply(order);
                }
                lead.closed_without_sale = lead.closed_without_sale && all_cancelled(&lead);
            }
        }
        lead
    }
}

impl OrderChange {
    fn apply(self, order: &mut BusinessOrder) {
        match self {
            Self::Status(status) => order.status = status,
            Self::Item(item) => {
                order.items.retain(|existing| existing.id != item.id);
                order.items.push(item);
                order.items_complete = false;
            }
            Self::ItemsComplete(complete) => order.items_complete = complete,
            Self::Cost { category, amount } => category.write(&mut order.costs, amount),
            Self::Payment(payment) => {
                if order.status != OrderStatus::Cancelled {
                    order.status = OrderStatus::Confirmed;
                }
                if !order.payments.iter().any(|existing| {
                    existing.id == payment.id
                        && existing.date == payment.date
                        && existing.amount == payment.amount
                }) {
                    order.payments.push(payment);
                }
            }
            Self::Refund { payment_id, refund } => {
                if let Some(payment) = order
                    .payments
                    .iter_mut()
                    .find(|payment| payment.id == payment_id)
                    && !payment.refunds.contains(&refund)
                {
                    payment.refunds.push(refund);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use guru_contracts::BusinessSource;

    use super::*;

    fn date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()
    }

    fn lead() -> BusinessLead {
        BusinessLead {
            closed_without_sale: false,
            customer_link: None,
            date: date(),
            lead_id: "application".into(),
            orders: vec![BusinessOrder {
                costs: BusinessCosts::default(),
                date: date(),
                id: "order".into(),
                items: Vec::new(),
                items_complete: true,
                payments: Vec::new(),
                status: OrderStatus::AwaitingPayment,
            }],
            qualification: Qualification::Qualified,
            record_kind: BusinessRecordKind::Lead,
            source: BusinessSource::Workshop,
        }
    }

    #[test]
    fn retrying_a_payment_and_refund_preserves_single_operations() {
        let payment = BusinessPayment {
            id: "payment".into(),
            date: date(),
            amount: "12000".into(),
            refunds: vec![],
        };
        let refund = BusinessRefund {
            id: "refund".into(),
            date: date(),
            amount: "500".into(),
        };
        let mut lead = lead();
        for _ in 0..2 {
            lead = LedgerChange::Order {
                id: "order".into(),
                change: OrderChange::Payment(payment.clone()),
            }
            .apply(lead);
            lead = LedgerChange::Order {
                id: "order".into(),
                change: OrderChange::Refund {
                    payment_id: "payment".into(),
                    refund: refund.clone(),
                },
            }
            .apply(lead);
        }
        assert_eq!(lead.orders[0].status, OrderStatus::Confirmed);
        assert_eq!(lead.orders[0].payments.len(), 1);
        assert_eq!(lead.orders[0].payments[0].refunds, vec![refund]);
    }

    #[test]
    fn changing_qualification_clears_the_closed_outcome() {
        let mut lead = lead();
        assert!(!LedgerAction::Outcome.applies(&lead));
        lead.orders[0].status = OrderStatus::Cancelled;
        assert!(LedgerAction::Outcome.applies(&lead));
        let lead = LedgerChange::CloseWithoutSale(true).apply(lead);
        let lead = LedgerChange::Qualification(Qualification::Duplicate).apply(lead);
        assert!(!lead.closed_without_sale);
        assert!(!LedgerAction::Outcome.applies(&lead));
    }
}
