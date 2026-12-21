//! Gate 1 research and observed customer lifecycle from explicitly linked business outcomes.
use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{evaluation_tools::Tool, market::MarketConfidence, money::valid_money};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ResearchKind {
    Study,
    Interview,
    OrderHistory,
    Hypothesis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Relationship {
    OneTime,
    Periodic,
    Seasonal,
    AdditionalOffer,
    Maintenance,
    Subscription,
    Referral,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DayRange {
    pub min: u32,
    pub max: u32,
}

impl DayRange {
    fn valid(self) -> bool {
        self.min <= self.max && self.max <= 3650
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct FollowUp {
    pub relationship: Relationship,
    pub trigger: String,
    pub period: Option<DayRange>,
    pub date: Option<NaiveDate>,
    pub offer: String,
    pub channel: String,
    pub economic_goal: String,
    pub restriction: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct LifecycleResearch {
    pub segment_id: Uuid,
    pub jtbd_id: Option<Uuid>,
    pub trigger: String,
    pub need_to_purchase: Option<DayRange>,
    pub contact_to_purchase: Option<DayRange>,
    pub accelerators: String,
    pub barriers: String,
    pub season_or_deadline: String,
    pub source: String,
    pub source_date: NaiveDate,
    pub kind: ResearchKind,
    pub confidence: MarketConfidence,
    pub actions: Vec<FollowUp>,
    /// A separately selected measurement cohort and repeat observation horizon.
    pub cohort_start: NaiveDate,
    pub cohort_end: NaiveDate,
    pub horizon_days: u32,
    pub forecast: Option<LifecycleForecastAssumptions>,
}

/// Explicitly supplied assumptions; projected value stays distinct from observed revenue and profit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct LifecycleForecastAssumptions {
    pub expected_orders: Decimal,
    pub expected_net_revenue_per_order: Decimal,
    pub expected_contribution_per_order: Option<Decimal>,
    pub acquisition_cost: Option<Decimal>,
    pub followup_cost: Option<Decimal>,
    pub source: String,
    pub source_date: NaiveDate,
    pub confidence: MarketConfidence,
}

impl LifecycleForecastAssumptions {
    fn valid(&self, today: NaiveDate) -> bool {
        self.expected_orders >= Decimal::ZERO
            && self.expected_orders <= Decimal::from(10000)
            && valid_money(self.expected_net_revenue_per_order)
            && [self.acquisition_cost, self.followup_cost]
                .into_iter()
                .flatten()
                .all(valid_money)
            && self.expected_contribution_per_order.is_none_or(|value| {
                valid_money(value.abs()) && value <= self.expected_net_revenue_per_order
            })
            && text(&self.source)
            && self.source_date <= today
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct LifecycleForecast {
    pub horizon_days: u32,
    pub expected_revenue: Decimal,
    pub expected_contribution: Option<Decimal>,
}

pub fn forecast(research: &LifecycleResearch) -> Option<LifecycleForecast> {
    let input = research.forecast.as_ref()?;
    Some(LifecycleForecast {
        horizon_days: research.horizon_days,
        expected_revenue: input.expected_orders * input.expected_net_revenue_per_order,
        expected_contribution: input
            .expected_contribution_per_order
            .zip(input.acquisition_cost)
            .zip(input.followup_cost)
            .map(|((margin, acquisition), followup)| {
                input.expected_orders * margin - acquisition - followup
            }),
    })
}

fn text(value: &str) -> bool {
    !value.trim().is_empty() && value.chars().count() <= 4000
}

impl LifecycleResearch {
    pub fn valid(&self, today: NaiveDate) -> bool {
        text(&self.trigger)
            && text(&self.source)
            && self.source_date <= today
            && [&self.accelerators, &self.barriers, &self.season_or_deadline]
                .iter()
                .all(|value| value.chars().count() <= 4000)
            && [self.need_to_purchase, self.contact_to_purchase]
                .into_iter()
                .flatten()
                .all(DayRange::valid)
            && self.cohort_start <= self.cohort_end
            && self.cohort_end <= today
            && (1..=3650).contains(&self.horizon_days)
            && self
                .forecast
                .as_ref()
                .is_none_or(|forecast| forecast.valid(today))
            && self.actions.len() <= 20
            && self
                .actions
                .iter()
                .enumerate()
                .all(|(index, action)| !self.actions[..index].contains(action))
            && self.actions.iter().all(|action| {
                text(&action.trigger)
                    && text(&action.offer)
                    && text(&action.channel)
                    && text(&action.economic_goal)
                    && text(&action.restriction)
                    && action.period.is_none_or(DayRange::valid)
                    && !(action.period.is_some() && action.date.is_some())
            })
    }
}

/// Operator-confirmed, pseudonymous customer relationship. No automatic joining by visit identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CustomerLink {
    pub anonymous_id: String,
    #[serde(default)]
    pub jtbd_id: Option<Uuid>,
    pub first_contact_at: DateTime<Utc>,
    pub first_channel: Tool,
    pub segment_id: Uuid,
    pub source: String,
    pub observed_through: Option<NaiveDate>,
    pub contact_count: Option<u32>,
    /// Confirmed costs for this customer over the observation horizon, counted once.
    pub acquisition_cost: Option<Decimal>,
    pub followup_cost: Option<Decimal>,
}

impl CustomerLink {
    pub fn valid(&self, today: NaiveDate, record_date: NaiveDate) -> bool {
        (1..=64).contains(&self.anonymous_id.len())
            && self.anonymous_id.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b':' | b'.')
            })
            && text(&self.source)
            && self.first_contact_at.date_naive() <= record_date.succ_opt().unwrap_or(record_date)
            && self
                .observed_through
                .is_none_or(|date| date >= record_date && date <= today)
            && self.contact_count.is_none_or(|count| count > 0)
            && [self.acquisition_cost, self.followup_cost]
                .into_iter()
                .flatten()
                .all(valid_money)
    }
}

/// Already-confirmed order values from #138, with exact sold scope resolved by the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifecycleOrder {
    pub id: String,
    pub date: NaiveDate,
    pub paid_date: Option<NaiveDate>,
    pub received: Option<Decimal>,
    pub net_events: Option<Vec<(NaiveDate, Decimal)>>,
    pub last_financial_event: Option<NaiveDate>,
    pub contribution_before_customer_costs: Option<Decimal>,
}

impl LifecycleOrder {
    fn received_at(&self, end: NaiveDate) -> Option<Decimal> {
        if self.last_financial_event.is_some_and(|date| date > end) {
            self.net_events.as_ref().map(|events| {
                events
                    .iter()
                    .filter(|(date, _)| *date <= end)
                    .map(|(_, amount)| *amount)
                    .sum::<Decimal>()
            })
        } else {
            self.received
        }
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleRecord {
    pub record_id: String,
    pub currency: String,
    pub first_contact_day: NaiveDate,
    pub link: CustomerLink,
    pub lead_date: Option<NaiveDate>,
    pub pending: bool,
    pub scope_complete: bool,
    pub customer_cost_scope_complete: bool,
    pub orders: Vec<LifecycleOrder>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Distribution {
    pub p50_days: Option<Decimal>,
    pub p75_days: Option<Decimal>,
    pub sample_size: usize,
    pub same_day: usize,
    pub days_1_to_3: usize,
    pub days_4_to_7: usize,
    pub days_8_to_30: usize,
    pub over_30: usize,
}

fn distribution(mut days: Vec<i64>) -> Distribution {
    days.sort_unstable();
    let n = days.len();
    let median = if n == 0 {
        None
    } else if n.is_multiple_of(2) {
        Some((Decimal::from(days[n / 2 - 1]) + Decimal::from(days[n / 2])) / Decimal::from(2))
    } else {
        Some(Decimal::from(days[n / 2]))
    };
    // P75 is withheld until at least ten linked, completed observations.
    let p75 = (n >= 10).then(|| Decimal::from(days[(3 * n).div_ceil(4) - 1]));
    let count = |min: i64, max: i64| days.iter().filter(|day| (min..=max).contains(*day)).count();
    Distribution {
        p50_days: median,
        p75_days: p75,
        sample_size: n,
        same_day: count(0, 0),
        days_1_to_3: count(1, 3),
        days_4_to_7: count(4, 7),
        days_8_to_30: count(8, 30),
        over_30: count(31, i64::MAX),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct LifecycleMeasurement {
    pub channel: Tool,
    pub segment_id: Uuid,
    pub cohort_start: NaiveDate,
    pub cohort_end: NaiveDate,
    pub horizon_days: u32,
    pub linked_customers: usize,
    pub incomplete_customers: usize,
    pub pending_customers: usize,
    pub oldest_pending_days: Option<u32>,
    pub latest_first_paid: Option<NaiveDate>,
    pub first_contact_to_lead: Distribution,
    pub first_contact_to_order: Distribution,
    pub first_contact_to_payment: Distribution,
    pub first_to_repeat: Distribution,
    pub contacts_per_customer: Option<Decimal>,
    pub observed_customers: usize,
    pub currency: Option<String>,
    pub repeat_customers: usize,
    pub repeat_rate: Option<Decimal>,
    pub historical_revenue_ltv: Option<Decimal>,
    pub historical_contribution_ltv: Option<Decimal>,
    pub source_labels: Vec<String>,
}

/// Compute each source/channel/segment cohort once. The caller supplies only orders
/// whose sold-product scope and confirmed payment evidence are known.
pub fn measure(
    records: &[LifecycleRecord],
    research: &LifecycleResearch,
    channel: Tool,
    today: NaiveDate,
) -> LifecycleMeasurement {
    let mut all_groups: BTreeMap<&str, Vec<&LifecycleRecord>> = BTreeMap::new();
    let mut owners: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for record in records {
        let customer = record.link.anonymous_id.as_str();
        let group = all_groups.entry(customer).or_default();
        if !group
            .iter()
            .any(|existing| existing.record_id == record.record_id)
        {
            group.push(record);
        }
        for order in &record.orders {
            owners
                .entry(order.id.as_str())
                .or_default()
                .insert(customer);
        }
    }
    let groups = all_groups
        .into_iter()
        .filter(|(_, group)| {
            group.iter().any(|record| {
                record.link.first_channel == channel
                    && record.link.segment_id == research.segment_id
                    && research
                        .jtbd_id
                        .is_none_or(|id| record.link.jtbd_id == Some(id))
                    && (research.cohort_start..=research.cohort_end)
                        .contains(&record.first_contact_day)
            })
        })
        .collect::<BTreeMap<_, _>>();
    let mut first_lead = Vec::new();
    let mut first_order = Vec::new();
    let mut first_payment = Vec::new();
    let mut repeat = Vec::new();
    let mut incomplete = 0;
    let mut pending = 0;
    let mut oldest_pending_days = None;
    let mut latest_first_paid = None;
    let mut observed = 0;
    let mut repeats = 0;
    let mut repeat_unknown = false;
    let mut revenue = Some(Decimal::ZERO);
    let mut contribution = Some(Decimal::ZERO);
    let mut contacts = Some(Decimal::ZERO);
    let mut sources = BTreeSet::new();
    let mut currencies = BTreeSet::new();
    for group in groups.values() {
        let first = &group[0].link;
        let start = group[0].first_contact_day;
        if group.iter().any(|row| {
            row.first_contact_day != start
                || row.link.first_contact_at != first.first_contact_at
                || row.link.segment_id != first.segment_id
                || research
                    .jtbd_id
                    .is_some_and(|id| row.link.jtbd_id != Some(id))
                || row.link.first_channel != first.first_channel
        }) {
            incomplete += 1;
            contacts = None;
            continue;
        }
        sources.extend(group.iter().map(|record| record.link.source.clone()));
        let mut orders: BTreeMap<_, _> = BTreeMap::new();
        for order in group.iter().flat_map(|record| &record.orders) {
            orders.entry(&order.id).or_insert(order);
        }
        if orders.keys().any(|id| {
            owners
                .get(id.as_str())
                .is_some_and(|customers| customers.len() != 1)
        }) {
            incomplete += 1;
            contacts = None;
            continue;
        }
        let mut paid: Vec<_> = orders
            .values()
            .filter_map(|order| order.paid_date.map(|date| (date, *order)))
            .filter(|(date, _)| *date >= start && *date <= today)
            .collect();
        paid.sort_by_key(|(date, _)| *date);
        if let Some(date) = group
            .iter()
            .filter_map(|record| record.lead_date)
            .filter(|date| *date >= start)
            .min()
        {
            first_lead.push((date - start).num_days());
        }
        if group.iter().any(|row| row.pending) {
            pending += 1;
            if paid.is_empty() {
                let age = u32::try_from((today - start).num_days()).unwrap_or_default();
                oldest_pending_days =
                    Some(oldest_pending_days.map_or(age, |oldest: u32| oldest.max(age)));
            }
        }
        let counts: BTreeSet<_> = group
            .iter()
            .filter_map(|record| record.link.contact_count)
            .collect();
        let count = (counts.len() == 1)
            .then(|| counts.into_iter().next())
            .flatten();
        contacts = contacts
            .zip(count)
            .map(|(sum, count)| sum + Decimal::from(count));
        if group.iter().any(|row| !row.scope_complete) {
            incomplete += 1;
            continue;
        }
        if let Some(date) = orders
            .values()
            .map(|order| order.date)
            .filter(|date| *date >= start)
            .min()
        {
            first_order.push((date - start).num_days());
        }
        if let Some((date, _)) = paid.first() {
            first_payment.push((*date - start).num_days());
        }
        let Some((first_paid, _)) = paid.first() else {
            continue;
        };
        if paid
            .iter()
            .any(|(_, order)| order.received.is_some_and(|amount| amount > Decimal::ZERO))
        {
            latest_first_paid = Some(
                latest_first_paid.map_or(*first_paid, |latest: NaiveDate| latest.max(*first_paid)),
            );
        }
        let Some(end) =
            first_paid.checked_add_days(chrono::Days::new(u64::from(research.horizon_days)))
        else {
            continue;
        };
        let complete = today >= end
            && group
                .iter()
                .filter_map(|record| record.link.observed_through)
                .max()
                .is_some_and(|date| date >= end);
        if !complete {
            incomplete += 1;
            continue;
        }
        observed += 1;
        currencies.extend(group.iter().map(|record| record.currency.clone()));
        let included: Vec<_> = paid.iter().filter(|(date, _)| *date <= end).collect();
        let retained: Vec<_> = included
            .iter()
            .filter(|(_, order)| {
                order
                    .received_at(end)
                    .is_some_and(|amount| amount > Decimal::ZERO)
            })
            .collect();
        if included
            .iter()
            .any(|(_, order)| order.received_at(end).is_none())
        {
            repeat_unknown = true;
        }
        if let Some((next, _)) = retained.get(1) {
            repeats += 1;
            repeat.push((*next - *first_paid).num_days());
        }
        for (_, order) in included {
            let later_event = order.last_financial_event.is_some_and(|date| date > end);
            let received = order.received_at(end);
            revenue = revenue.zip(received).map(|(sum, value)| sum + value);
            contribution = contribution
                .zip(
                    order
                        .contribution_before_customer_costs
                        .filter(|_| !later_event),
                )
                .map(|(sum, value)| sum + value);
        }
        let agreed = |get: fn(&CustomerLink) -> Option<Decimal>| {
            let values: BTreeSet<_> = group
                .iter()
                .filter(|row| row.link.observed_through == Some(end))
                .filter_map(|row| get(&row.link))
                .collect();
            (values.len() == 1)
                .then(|| values.into_iter().next())
                .flatten()
        };
        if group.iter().any(|row| !row.customer_cost_scope_complete) {
            contribution = None;
        }
        contribution = contribution
            .zip(agreed(|link| link.acquisition_cost))
            .zip(agreed(|link| link.followup_cost))
            .map(|((sum, acquisition), followup)| sum - acquisition - followup);
    }
    let average = |sum: Option<Decimal>, count: usize| {
        sum.filter(|_| count > 0)
            .map(|sum| sum / Decimal::from(count))
    };
    let currency = (currencies.len() == 1)
        .then(|| currencies.into_iter().next())
        .flatten();
    if currency.is_none() {
        revenue = None;
        contribution = None;
    }
    LifecycleMeasurement {
        channel,
        segment_id: research.segment_id,
        cohort_start: research.cohort_start,
        cohort_end: research.cohort_end,
        horizon_days: research.horizon_days,
        linked_customers: groups.len(),
        incomplete_customers: incomplete,
        pending_customers: pending,
        oldest_pending_days,
        latest_first_paid,
        first_contact_to_lead: distribution(first_lead),
        first_contact_to_order: distribution(first_order),
        first_contact_to_payment: distribution(first_payment),
        first_to_repeat: distribution(repeat),
        contacts_per_customer: average(contacts, groups.len()),
        observed_customers: observed,
        currency,
        repeat_customers: repeats,
        repeat_rate: average(
            (!repeat_unknown).then_some(Decimal::from(repeats)),
            observed,
        ),
        historical_revenue_ltv: average(revenue, observed),
        historical_contribution_ltv: average(contribution, observed),
        source_labels: sources.into_iter().collect(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleAdviceKind {
    VerifyEvidence,
    DecisionWindow,
    PrepareFollowup,
}

/// Review timing from one explicitly sourced segment/cohort. No automatic follow-up or sale assumption.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct LifecycleAdvice {
    pub kind: LifecycleAdviceKind,
    pub review_on: NaiveDate,
    pub sample_size: usize,
    pub source: String,
    pub segment_id: Uuid,
    pub followup: Option<FollowUp>,
}

pub fn advise(
    research: &LifecycleResearch,
    measurement: Option<&LifecycleMeasurement>,
    today: NaiveDate,
) -> LifecycleAdvice {
    let mut advice = LifecycleAdvice {
        kind: LifecycleAdviceKind::VerifyEvidence,
        review_on: today,
        sample_size: measurement.map_or(0, |measurement| {
            measurement.first_contact_to_payment.sample_size
        }),
        source: research.source.clone(),
        segment_id: research.segment_id,
        followup: None,
    };
    if let Some(measurement) = measurement {
        if let Some(age) = measurement.oldest_pending_days {
            use rust_decimal::prelude::ToPrimitive;
            if let Some(days) = measurement
                .first_contact_to_payment
                .p50_days
                .and_then(|days| days.ceil().to_u32())
            {
                advice.kind = LifecycleAdviceKind::DecisionWindow;
                advice.review_on = today
                    .checked_add_days(chrono::Days::new(u64::from(days.saturating_sub(age))))
                    .unwrap_or(today);
                advice.source = measurement.source_labels.join(" · ");
                return advice;
            }
        }
        if let Some(first_paid) = measurement.latest_first_paid {
            let candidates: Vec<_> = research
                .actions
                .iter()
                .filter_map(|action| {
                    if action.relationship == Relationship::OneTime {
                        return None;
                    }
                    let due = action.date.or_else(|| {
                        action.period.and_then(|period| {
                            first_paid.checked_add_days(chrono::Days::new(u64::from(period.min)))
                        })
                    })?;
                    Some((due, action))
                })
                .collect();
            if candidates.len() == 1 {
                let (due, action) = candidates[0];
                advice.kind = LifecycleAdviceKind::PrepareFollowup;
                advice.review_on = due.max(today);
                advice.followup = Some(action.clone());
            }
        }
    }
    advice
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decision_distribution_keeps_small_sample_p75_unknown() {
        let measured = distribution(vec![0, 1, 3, 7, 10]);
        assert_eq!(measured.p50_days, Some(Decimal::from(3)));
        assert_eq!(measured.p75_days, None);
        assert_eq!(
            (
                measured.same_day,
                measured.days_1_to_3,
                measured.days_4_to_7,
                measured.days_8_to_30
            ),
            (1, 2, 1, 1)
        );
        let larger = distribution((0..10).collect());
        assert_eq!(larger.p75_days, Some(Decimal::from(7)));
        assert_eq!(distribution(Vec::new()).p50_days, None);
    }

    #[test]
    fn cohort_uses_confirmed_customer_and_full_observation_horizon() {
        let day = |day| NaiveDate::from_ymd_opt(2026, 8, day).unwrap();
        let segment_id = Uuid::from_u128(1);
        let research = LifecycleResearch {
            segment_id,
            jtbd_id: None,
            trigger: "Confirmed need".into(),
            need_to_purchase: None,
            contact_to_purchase: None,
            accelerators: String::new(),
            barriers: String::new(),
            season_or_deadline: String::new(),
            source: "Study".into(),
            source_date: day(1),
            kind: ResearchKind::Study,
            confidence: MarketConfidence::High,
            actions: vec![],
            cohort_start: day(1),
            cohort_end: day(5),
            horizon_days: 10,
            forecast: None,
        };
        let link = CustomerLink {
            anonymous_id: "anonymous-1".into(),
            jtbd_id: None,
            first_contact_at: day(1).and_hms_opt(12, 0, 0).unwrap().and_utc(),
            first_channel: Tool::YandexSearch,
            segment_id,
            source: "Confirmed order history".into(),
            observed_through: Some(day(13)),
            contact_count: Some(3),
            acquisition_cost: Some(Decimal::from(20)),
            followup_cost: Some(Decimal::from(5)),
        };
        let order = |id: &str, date| LifecycleOrder {
            id: id.into(),
            date,
            paid_date: Some(date),
            received: Some(Decimal::from(100)),
            net_events: None,
            last_financial_event: Some(date),
            contribution_before_customer_costs: Some(Decimal::from(40)),
        };
        let record = LifecycleRecord {
            record_id: "first".into(),
            currency: "RUB".into(),
            first_contact_day: day(1),
            link: link.clone(),
            lead_date: Some(day(2)),
            pending: false,
            scope_complete: true,
            customer_cost_scope_complete: true,
            orders: vec![order("order-1", day(3)), order("order-2", day(7))],
        };
        let result = measure(
            &[record.clone(), record.clone()],
            &research,
            Tool::YandexSearch,
            day(24),
        );
        assert_eq!(result.linked_customers, 1);
        assert_eq!(
            result.first_contact_to_payment.p50_days,
            Some(Decimal::from(2))
        );
        assert_eq!(result.repeat_rate, Some(Decimal::ONE));
        assert_eq!(result.historical_revenue_ltv, Some(Decimal::from(200)));
        assert_eq!(result.historical_contribution_ltv, Some(Decimal::from(55)));
        assert_eq!(
            advise(&research, None, day(24)).kind,
            LifecycleAdviceKind::VerifyEvidence
        );
        let mut followup_research = research.clone();
        followup_research.actions.push(FollowUp {
            relationship: Relationship::Maintenance,
            trigger: "Contract".into(),
            period: Some(DayRange { min: 30, max: 30 }),
            date: None,
            offer: "Maintenance".into(),
            channel: "Email".into(),
            economic_goal: "Renewal".into(),
            restriction: "Consent".into(),
        });
        let advice = advise(&followup_research, Some(&result), day(24));
        assert_eq!(advice.kind, LifecycleAdviceKind::PrepareFollowup);
        assert_eq!(
            advice.review_on,
            day(3).checked_add_days(chrono::Days::new(30)).unwrap()
        );
        let mut pending = record.clone();
        pending.record_id = "pending".into();
        pending.link.anonymous_id = "anonymous-pending".into();
        pending.orders.clear();
        pending.pending = true;
        let result = measure(
            &[record.clone(), pending],
            &research,
            Tool::YandexSearch,
            day(24),
        );
        assert_eq!(result.pending_customers, 1);
        assert_eq!(result.first_contact_to_payment.sample_size, 1);
        assert_eq!(
            advise(&research, Some(&result), day(24)).kind,
            LifecycleAdviceKind::DecisionWindow
        );
        let mut refunded = record.clone();
        refunded.orders[0].received = Some(Decimal::ZERO);
        refunded.orders[0].net_events = Some(vec![
            (day(3), Decimal::from(100)),
            (day(20), Decimal::from(-100)),
        ]);
        refunded.orders[0].last_financial_event = Some(day(20));
        let result = measure(&[refunded], &research, Tool::YandexSearch, day(24));
        assert_eq!(result.historical_revenue_ltv, Some(Decimal::from(200)));
        assert_eq!(result.repeat_rate, Some(Decimal::ONE));
        assert_eq!(result.historical_contribution_ltv, None);
        let mut unknown_scope = record.clone();
        unknown_scope.scope_complete = false;
        unknown_scope.pending = true;
        unknown_scope.orders.clear();
        let mut complete_contacts = record.clone();
        complete_contacts.link.contact_count = Some(4);
        unknown_scope.record_id = "unknown-scope".into();
        unknown_scope.link.anonymous_id = "unknown-scope".into();
        unknown_scope.link.contact_count = None;
        let mixed = measure(
            &[complete_contacts, unknown_scope.clone()],
            &research,
            Tool::YandexSearch,
            day(24),
        );
        assert_eq!(mixed.linked_customers, 2);
        assert_eq!(mixed.contacts_per_customer, None);
        let result = measure(&[unknown_scope], &research, Tool::YandexSearch, day(24));
        assert_eq!(result.pending_customers, 1);
        assert_eq!(result.first_contact_to_lead.sample_size, 1);
        assert_eq!(result.historical_revenue_ltv, None);
        let mut incomplete = record.clone();
        incomplete.link.observed_through = None;
        let result = measure(&[incomplete], &research, Tool::YandexSearch, day(24));
        assert_eq!(result.repeat_rate, None);
        assert_eq!(result.historical_revenue_ltv, None);
        let mut duplicate = record.clone();
        duplicate.link.anonymous_id = "anonymous-2".into();
        let result = measure(&[record, duplicate], &research, Tool::YandexSearch, day(24));
        assert_eq!(result.first_contact_to_payment.sample_size, 0);
        assert_eq!(result.incomplete_customers, 2);
    }
}
