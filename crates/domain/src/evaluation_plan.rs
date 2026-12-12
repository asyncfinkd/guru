//! Gate 4 «Оценка и оптимизация» · «План и прогноз» and «План, факт и отклонение» of the active tool
//! (docs/domain/02-gates-3-5.md «Plan, fact and deviation»): the Gate 3 plan lines a tool lists, whether a linked plan
//! is comparable with an observation, the plan / fact / deviation rows, the per-observation finance, the comparable
//! previous period and the totals of compatible slices. Legacy `g5EvalPlan`, `g5EvalDeviation`, `g5EvalCard`,
//! `g5EvalFinance`, `g5EvalDynamics`, `g5EvalTotals`, `g5EvalActivities`.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::evaluation_import::{BASE_METRICS, Metric, Metrics, SalesDefinition};
use crate::evaluation_tools::{Kind, Tool, def_of};
use crate::evaluation_view::{Link, Observation, days, ratio};

/// A Gate 3 campaign card that can be a tool's plan (legacy `gate4Production.campaigns`): «Яндекс Директ / Мастер
/// кампаний · Продукт/Услуга» and «Таргет · VK Реклама · Продукт/Услуга».
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalPlanCard)]
pub enum PlanCard {
    /// «Яндекс Директ / Мастер кампаний»: the card of the Gate 0 channel «Яндекс Директ | РСЯ».
    Master,
    /// «Таргет · VK Реклама»: the card of the Gate 0 channel «VK Реклама».
    VkTarget,
}

impl PlanCard {
    pub const ALL: [PlanCard; 2] = [PlanCard::Master, PlanCard::VkTarget];

    /// The evaluation tool the card's Gate 0 channel maps to (legacy `g5EvalTool(platform channel type)`): the РСЯ
    /// channel → «РСЯ», VK Реклама → «VK Реклама».
    pub fn tool(self) -> Tool {
        match self {
            PlanCard::Master => Tool::YandexRsya,
            PlanCard::VkTarget => Tool::VkAds,
        }
    }

    /// The stored name of the card (`master`, `vk_target`).
    pub fn slug(self) -> &'static str {
        match self {
            PlanCard::Master => "master",
            PlanCard::VkTarget => "vk_target",
        }
    }

    pub fn from_slug(slug: &str) -> Option<PlanCard> {
        PlanCard::ALL.into_iter().find(|c| c.slug() == slug)
    }

    /// The plan id shown as «ID …» and stored by a link: `<card>:<product_id>`.
    pub fn key(self, product_id: &str) -> String {
        format!("{}:{product_id}", self.slug())
    }

    /// The card and product of a plan id.
    pub fn parse_key(key: &str) -> Option<(PlanCard, &str)> {
        let (slug, product) = key.split_once(':')?;
        let card = PlanCard::from_slug(slug)?;
        (!product.is_empty()).then_some((card, product))
    }
}

/// The fields of a Gate 3 card a plan line reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardFields {
    pub campaign_name: String,
    pub objective: String,
    pub launch_status: String,
    pub budget: String,
    pub notes: String,
}

/// A card is a plan line once any of name, budget, objective, launch status or notes is filled (legacy
/// `g5EvalActivities`).
pub fn is_plan_line(f: &CardFields) -> bool {
    [
        &f.campaign_name,
        &f.budget,
        &f.objective,
        &f.launch_status,
        &f.notes,
    ]
    .iter()
    .any(|v| !v.trim().is_empty())
}

/// An approved plan for a period (legacy «Утвердить план» of Gate 3 Search: `tool`, `periodStart`, `periodEnd`,
/// `currency`, `timeZone`, `conversionDefinition`, `impressions`, `clicks`, `conversions`, `spend`). Gate 3 cards hold
/// none yet (the approval is not ported), so every linked plan is «not comparable».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovedPlan {
    pub tool: Option<Tool>,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub currency: String,
    pub time_zone: String,
    pub conversion_definition: String,
    pub metrics: Metrics,
}

/// Why the plan column stays empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalPlanReason)]
pub enum PlanReason {
    /// «Нет подтверждённой связи с планом Gate3 по ID кампании и инструменту.»
    NoLink,
    /// «Период, валюта, часовой пояс или определение не совпадают.»
    Mismatch,
    /// «Область плана не подтверждена для этого места показа. …»
    ScopeUnconfirmed,
}

/// The plan check of an observation: the linked plan id and, unless comparable, why not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanCheck {
    pub key: Option<String>,
    pub comparable: bool,
    pub reason: Option<PlanReason>,
}

/// Is a linked plan comparable with an observation (legacy `g5EvalPlan`; 02 «Plan, fact and deviation»)? A link is
/// always per tool (explicit), so the plan's scope is confirmed unless the approved plan names another tool; then
/// period, currency, time zone and conversion definition must all match.
pub fn plan_check(
    link: Option<&str>,
    card_exists: bool,
    approved: Option<&ApprovedPlan>,
    o: &Observation,
) -> PlanCheck {
    let Some(key) = link.filter(|_| card_exists) else {
        return PlanCheck {
            key: link.map(str::to_owned),
            comparable: false,
            reason: Some(PlanReason::NoLink),
        };
    };
    let scope_confirmed = approved.and_then(|p| p.tool).is_none_or(|t| t == o.tool);
    let comparable = o.requested_period_end.is_none()
        && scope_confirmed
        && approved.is_some_and(|p| {
            p.period_start == o.period_start
                && p.period_end == o.period_end
                && p.currency == o.currency
                && p.time_zone == o.time_zone
                && p.conversion_definition == o.conversion_definition
        });
    PlanCheck {
        key: Some(key.to_owned()),
        comparable,
        reason: (!comparable).then_some(if scope_confirmed {
            PlanReason::Mismatch
        } else {
            PlanReason::ScopeUnconfirmed
        }),
    }
}

/// Deviation of a fact from its plan: absolute = fact − plan; relative = (fact − plan) / |plan| when plan ≠ 0
/// (legacy `g5EvalDeviation`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Deviation {
    pub absolute: Option<Decimal>,
    pub relative: Option<Decimal>,
}

pub fn deviation(plan: Option<Decimal>, actual: Option<Decimal>) -> Deviation {
    match (plan, actual) {
        (Some(p), Some(a)) => Deviation {
            absolute: Some(a - p),
            relative: (!p.is_zero()).then(|| (a - p) / p.abs()),
        },
        _ => Deviation::default(),
    }
}

/// The metrics a card's table lists (legacy `g5EvalCard`): every base metric but margin, orders and revenue that is
/// either one of the six traffic metrics of a paid tool, or known, or impressions / clicks of a tool other than email.
pub fn card_metrics(tool: Tool, metrics: &Metrics) -> Vec<Metric> {
    const TRAFFIC: [Metric; 6] = [
        Metric::Impressions,
        Metric::Reach,
        Metric::Clicks,
        Metric::Visits,
        Metric::Conversions,
        Metric::Spend,
    ];
    let paid = def_of(tool).kind == Kind::Paid;
    BASE_METRICS
        .into_iter()
        .filter(|m| !matches!(m, Metric::Margin | Metric::Orders | Metric::ActualRevenue))
        .filter(|m| {
            (paid && TRAFFIC.contains(m))
                || metrics.contains_key(m)
                || (matches!(m, Metric::Impressions | Metric::Clicks) && tool != Tool::Email)
        })
        .collect()
}

/// A row of «Показатель / единица · План · Факт · Отклонение».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanFactRow {
    pub metric: Metric,
    pub plan: Option<Decimal>,
    pub fact: Option<Decimal>,
    pub deviation: Deviation,
}

/// The plan / fact / deviation rows of an observation; the plan column is read only from a comparable plan (spend
/// falls back to nothing: the Gate 3 budget is free text, not a number for the period).
pub fn plan_fact_rows(
    o: &Observation,
    plan: Option<&ApprovedPlan>,
    check: &PlanCheck,
) -> Vec<PlanFactRow> {
    card_metrics(o.tool, &o.metrics)
        .into_iter()
        .map(|m| {
            let planned = plan
                .filter(|_| check.comparable)
                .and_then(|p| p.metrics.get(&m).copied());
            let fact = o.metrics.get(&m).copied();
            PlanFactRow {
                metric: m,
                plan: planned,
                fact,
                deviation: deviation(planned, fact),
            }
        })
        .collect()
}

/// «Финансовая оценка» of one observation (legacy `g5EvalFinance`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ObservationFinance {
    pub revenue: Option<Decimal>,
    /// Paid sales: only from a link whose sales definition is «оплаченные продажи».
    pub orders: Option<Decimal>,
    /// Gross profit = revenue · margin / 100.
    pub gross: Option<Decimal>,
    /// Result after marketing = gross − spend.
    pub profit: Option<Decimal>,
    pub cpa: Option<Decimal>,
    pub cac: Option<Decimal>,
    pub roas: Option<Decimal>,
    pub drr: Option<Decimal>,
    /// ROMI = (gross − spend) / spend.
    pub romi: Option<Decimal>,
}

/// The newest link of the same campaign, period, currency, time zone and tool.
pub fn observation_link<'a>(o: &Observation, links: &[&'a Link]) -> Option<&'a Link> {
    links
        .iter()
        .copied()
        .filter(|l| {
            l.campaign_id == o.campaign_id
                && l.period_start == o.period_start
                && l.period_end == o.period_end
                && l.currency == o.currency
                && l.time_zone == o.time_zone
                && l.tool == o.tool
        })
        .max_by_key(|l| l.created_at)
}

pub fn observation_finance(o: &Observation, link: Option<&Link>) -> ObservationFinance {
    let spend = o.metrics.get(&Metric::Spend).copied();
    let conversions = o.metrics.get(&Metric::Conversions).copied();
    let revenue = link.and_then(|l| l.revenue);
    let orders = link
        .filter(|l| l.sales_definition == SalesDefinition::PaidSales)
        .and_then(|l| l.orders);
    let margin = link.and_then(|l| l.margin);
    let gross = match (revenue, margin) {
        (Some(r), Some(m)) => Some(r * m / Decimal::ONE_HUNDRED),
        _ => None,
    };
    let profit = match (gross, spend) {
        (Some(g), Some(s)) => Some(g - s),
        _ => None,
    };
    ObservationFinance {
        revenue,
        orders,
        gross,
        profit,
        cpa: ratio(spend, conversions),
        cac: ratio(spend, orders),
        roas: ratio(revenue, spend),
        drr: ratio(spend, revenue),
        romi: ratio(profit, spend),
    }
}

/// «Динамика сопоставимого периода»: the latest earlier observation of the same campaign with the same length,
/// currency, time zone, conversion definition and tool, and the deviation of every metric (legacy `g5EvalDynamics`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dynamics {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub metrics: Vec<(Metric, Deviation)>,
}

pub fn dynamics(current: &Observation, all: &[&Observation]) -> Option<Dynamics> {
    if current.requested_period_end.is_some() {
        return None;
    }
    let length = days(current.period_start, current.period_end);
    let previous = all
        .iter()
        .filter(|o| {
            o.requested_period_end.is_none()
                && o.campaign_id == current.campaign_id
                && o.period_end < current.period_start
                && days(o.period_start, o.period_end) == length
                && o.currency == current.currency
                && o.time_zone == current.time_zone
                && o.conversion_definition == current.conversion_definition
                && o.tool == current.tool
        })
        .max_by_key(|o| o.period_end)?;
    Some(Dynamics {
        period_start: previous.period_start,
        period_end: previous.period_end,
        metrics: BASE_METRICS
            .into_iter()
            .map(|m| {
                (
                    m,
                    deviation(
                        previous.metrics.get(&m).copied(),
                        current.metrics.get(&m).copied(),
                    ),
                )
            })
            .collect(),
    })
}

/// The five metrics a total adds up.
pub const TOTAL_METRICS: [Metric; 5] = [
    Metric::Impressions,
    Metric::Clicks,
    Metric::Visits,
    Metric::Conversions,
    Metric::Spend,
];

/// «Совокупно · <инструмент>»: observations of one tool, period, currency, time zone and definition added up once
/// (legacy `g5EvalTotals`). A sum is unknown when any part is unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Total {
    pub tool: Tool,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub currency: String,
    pub time_zone: String,
    pub conversion_definition: String,
    pub metrics: Vec<(Metric, Option<Decimal>)>,
    pub revenue: Option<Decimal>,
    pub profit: Option<Decimal>,
    pub romi: Option<Decimal>,
}

fn sum_all(values: impl IntoIterator<Item = Option<Decimal>>) -> Option<Decimal> {
    values
        .into_iter()
        .try_fold(Decimal::ZERO, |acc, v| v.map(|v| acc + v))
}

/// The slice a total adds up: tool, period, currency, time zone and conversion definition.
type Slice = (Tool, NaiveDate, NaiveDate, String, String, String);

pub fn totals(observations: &[(&Observation, ObservationFinance)]) -> Vec<Total> {
    let mut groups: BTreeMap<Slice, Vec<usize>> = BTreeMap::new();
    let mut order: Vec<Slice> = Vec::new();
    for (n, (o, _)) in observations.iter().enumerate() {
        let key = (
            o.tool,
            o.period_start,
            o.period_end,
            o.currency.clone(),
            o.time_zone.clone(),
            o.conversion_definition.clone(),
        );
        let entry = groups.entry(key.clone()).or_default();
        if entry.is_empty() {
            order.push(key);
        }
        entry.push(n);
    }
    order
        .into_iter()
        .map(|key| {
            let members: Vec<&(&Observation, ObservationFinance)> =
                groups[&key].iter().map(|&n| &observations[n]).collect();
            let metrics: Vec<(Metric, Option<Decimal>)> = TOTAL_METRICS
                .into_iter()
                .map(|m| {
                    (
                        m,
                        sum_all(members.iter().map(|(o, _)| o.metrics.get(&m).copied())),
                    )
                })
                .collect();
            let spend = metrics
                .iter()
                .find(|(m, _)| *m == Metric::Spend)
                .and_then(|(_, v)| *v);
            let profit = sum_all(members.iter().map(|(_, f)| f.profit));
            let (tool, period_start, period_end, currency, time_zone, conversion_definition) = key;
            Total {
                tool,
                period_start,
                period_end,
                currency,
                time_zone,
                conversion_definition,
                metrics,
                revenue: sum_all(members.iter().map(|(_, f)| f.revenue)),
                profit,
                romi: ratio(profit, spend),
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "evaluation_plan/tests.rs"]
mod tests;
