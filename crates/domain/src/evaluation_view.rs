//! Gate 4 «Оценка и оптимизация» · what the imported data says (docs/domain/02-gates-3-5.md «Nine blocks»,
//! «Canonical snapshots», «Granularity», «Before/after», «Decision rule», «Yandex Direct «Search» workspace»): the
//! canonical snapshots, the before / after comparison, the decision per campaign, the finance ratios, the
//! advertising verdicts, a tool's observations and the Search panel facts.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::evaluation_import::{
    ConversionKind, Metric, Metrics, Record, ReportType, SalesDefinition,
};
use crate::evaluation_ledger::family;
use crate::evaluation_tools::Tool;

/// A stored period snapshot with the source settings of its import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub id: String,
    pub campaign_id: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub requested_period_end: Option<NaiveDate>,
    pub report_type: ReportType,
    pub metrics: Metrics,
    pub created_at: DateTime<Utc>,
    pub tool: Tool,
    pub currency: String,
    pub time_zone: String,
    pub conversion_definition: String,
    pub conversion_kind: Option<ConversionKind>,
    pub vat: String,
    pub coverage: String,
    pub attribution: String,
    pub direct_summary: bool,
    pub confirmed: bool,
    /// A Search workspace analysis: shown in its panel only.
    pub company_analysis: bool,
    pub source: String,
}

impl Snapshot {
    pub fn metric(&self, m: Metric) -> Option<Decimal> {
        self.metrics.get(&m).copied()
    }
}

/// A stored business link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub campaign_id: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub orders: Option<Decimal>,
    pub revenue: Option<Decimal>,
    pub margin: Option<Decimal>,
    pub leads: Option<Decimal>,
    pub sales_definition: SalesDefinition,
    pub campaign_total: bool,
    pub created_at: DateTime<Utc>,
    pub tool: Tool,
    pub currency: String,
    pub time_zone: String,
    pub source: String,
}

impl Link {
    /// A business record can use spend from the same registered campaign, placement and exact period.
    pub fn matches_snapshot(&self, snapshot: &Snapshot) -> bool {
        self.campaign_id == snapshot.campaign_id
            && self.period_start == snapshot.period_start
            && self.period_end == snapshot.period_end
            && self.tool == snapshot.tool
            && self.currency == snapshot.currency
            && self.time_zone == snapshot.time_zone
    }
}

/// `a / b` when both are known and `b > 0`.
pub fn ratio(a: Option<Decimal>, b: Option<Decimal>) -> Option<Decimal> {
    match (a, b) {
        (Some(a), Some(b)) if b > Decimal::ZERO => Some(a / b),
        _ => None,
    }
}

fn preferred<'a, K: Ord>(
    snapshots: &[&'a Snapshot],
    key: impl Fn(&'a Snapshot) -> K,
) -> Vec<&'a Snapshot> {
    let mut best = BTreeMap::<K, &Snapshot>::new();
    for &snapshot in snapshots {
        if snapshot.company_analysis || snapshot.period_start > snapshot.period_end {
            continue;
        }
        let rank = |s: &'a Snapshot| {
            (
                s.requested_period_end.is_none(),
                s.report_type.priority(),
                s.created_at,
                s.id.as_str(),
            )
        };
        let entry = best.entry(key(snapshot)).or_insert(snapshot);
        if rank(snapshot) > rank(entry) {
            *entry = snapshot;
        }
    }
    let mut out: Vec<_> = best.into_values().collect();
    out.sort_by_key(|s| (s.period_start, s.period_end));
    out
}

/// One snapshot per campaign and period for consumers that expect a single report.
/// Placement reconciliation uses [`canonical_by_placement`] to retain independent sources.
pub fn canonical(snapshots: &[&Snapshot]) -> Vec<Snapshot> {
    preferred(snapshots, |s| {
        (&s.campaign_id, s.period_start, s.period_end)
    })
    .into_iter()
    .cloned()
    .collect()
}

/// Choose a report only within one placement and comparable export settings.
/// Campaign IDs here identify registry rows scoped by project and ad account.
pub fn canonical_by_placement<'a>(snapshots: &[&'a Snapshot]) -> Vec<&'a Snapshot> {
    preferred(snapshots, |s| {
        let direct = (family(s.tool) == "yandex_direct").then_some((
            s.direct_summary,
            s.tool,
            &s.currency,
            &s.time_zone,
            &s.vat,
            &s.coverage,
            &s.attribution,
            &s.conversion_definition,
            s.conversion_kind,
        ));
        (&s.campaign_id, s.period_start, s.period_end, direct)
    })
}

/// Direct totals only use one aggregate per overlapping range of a campaign and placement.
/// Every import remains in history, with the tool view's report priority and recency used for totals.
pub fn canonical_totals(snapshots: &[&Snapshot]) -> Vec<Snapshot> {
    let mut list = canonical(snapshots);
    list.sort_by_key(|s| std::cmp::Reverse((s.report_type.priority(), s.created_at)));
    let mut chosen: Vec<Snapshot> = Vec::new();
    for s in list {
        if matches!(s.tool, Tool::YandexSearch | Tool::YandexRsya)
            && chosen.iter().any(|x| {
                s.campaign_id == x.campaign_id
                    && s.tool == x.tool
                    && s.period_start <= x.period_end
                    && s.period_end >= x.period_start
            })
        {
            continue;
        }
        chosen.push(s);
    }
    chosen
}

/// The length class of a period (02 «Granularity»): 1 day = day; ≤ 7 = week; ≤ 31 = month; else period.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalGranularity)]
pub enum Granularity {
    Day,
    Week,
    Month,
    Period,
}

pub fn days(start: NaiveDate, end: NaiveDate) -> i64 {
    (end - start).num_days() + 1
}

pub fn granularity(start: NaiveDate, end: NaiveDate) -> Granularity {
    match days(start, end) {
        1 => Granularity::Day,
        d if d <= 7 => Granularity::Week,
        d if d <= 31 => Granularity::Month,
        _ => Granularity::Period,
    }
}

fn rank(start: NaiveDate, end: NaiveDate) -> i64 {
    match granularity(start, end) {
        Granularity::Day => 1,
        Granularity::Week => 7,
        Granularity::Month => 31,
        Granularity::Period => days(start, end),
    }
}

/// The comparable chain of a campaign (legacy `g5ComparableSnapshotsForCampaign`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chain {
    pub report_type: ReportType,
    pub granularity: Granularity,
    pub snapshots: Vec<Snapshot>,
}

/// Latest snapshot per (report type, start, end), bucketed by (report type, granularity), a greedy chain of
/// non-overlapping snapshots per bucket; a bucket needs ≥ 2. Prefer the finest granularity, then more snapshots,
/// then the latest end (02 «Before/after»).
pub fn comparable(snapshots: &[&Snapshot]) -> Option<Chain> {
    let mut latest: BTreeMap<(ReportType, NaiveDate, NaiveDate), &Snapshot> = BTreeMap::new();
    for s in snapshots.iter().filter(|s| {
        !s.company_analysis && s.requested_period_end.is_none() && s.period_start <= s.period_end
    }) {
        let key = (s.report_type, s.period_start, s.period_end);
        if latest
            .get(&key)
            .is_none_or(|p| s.created_at >= p.created_at)
        {
            latest.insert(key, s);
        }
    }
    let mut buckets: BTreeMap<(ReportType, Granularity), Vec<&Snapshot>> = BTreeMap::new();
    for s in latest.into_values() {
        buckets
            .entry((s.report_type, granularity(s.period_start, s.period_end)))
            .or_default()
            .push(s);
    }
    let mut chains: Vec<Chain> = buckets
        .into_iter()
        .map(|((report_type, granularity), mut list)| {
            list.sort_by_key(|s| s.period_start);
            let mut chain: Vec<Snapshot> = Vec::new();
            for s in list {
                if chain.last().is_none_or(|p| s.period_start > p.period_end) {
                    chain.push(s.clone());
                }
            }
            Chain {
                report_type,
                granularity,
                snapshots: chain,
            }
        })
        .filter(|c| c.snapshots.len() >= 2)
        .collect();
    chains.sort_by(|a, b| {
        let last = |c: &Chain| c.snapshots.last().map(|s| s.period_end);
        let r = |c: &Chain| {
            let s = &c.snapshots[0];
            rank(s.period_start, s.period_end)
        };
        r(a).cmp(&r(b))
            .then(b.snapshots.len().cmp(&a.snapshots.len()))
            .then(last(b).cmp(&last(a)))
    });
    chains.into_iter().next()
}

/// «Лучше / Хуже / Без изменений / Недостаточно данных».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalCompareConclusion)]
pub enum Conclusion {
    Better,
    Worse,
    Same,
    NotEnough,
}

/// Leads of a snapshot: its conversions.
pub fn leads(s: &Snapshot) -> Option<Decimal> {
    s.metric(Metric::Conversions)
}

/// CPA of a snapshot: spend / conversions.
pub fn cpa(s: &Snapshot) -> Option<Decimal> {
    ratio(s.metric(Metric::Spend), leads(s))
}

/// The before / after of a campaign: the last two of its chain, compared on CPA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compared {
    pub chain: Chain,
    pub before: Snapshot,
    pub after: Snapshot,
    pub before_cpa: Option<Decimal>,
    pub after_cpa: Option<Decimal>,
    /// |after − before| / before.
    pub change: Option<Decimal>,
    pub conclusion: Conclusion,
}

pub fn compare(snapshots: &[&Snapshot]) -> Option<Compared> {
    let chain = comparable(snapshots)?;
    let n = chain.snapshots.len();
    let before = chain.snapshots[n - 2].clone();
    let after = chain.snapshots[n - 1].clone();
    let (b, a) = (cpa(&before), cpa(&after));
    let (change, conclusion) = match (b, a) {
        (Some(b), Some(a)) if b > Decimal::ZERO && a > Decimal::ZERO => (
            Some(((a - b) / b).abs()),
            if a < b {
                Conclusion::Better
            } else if a > b {
                Conclusion::Worse
            } else {
                Conclusion::Same
            },
        ),
        _ => (None, Conclusion::NotEnough),
    };
    Some(Compared {
        chain,
        before,
        after,
        before_cpa: b,
        after_cpa: a,
        change,
        conclusion,
    })
}

/// «Рекомендуемое действие» (02 «Decision rule»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalRecommendation)]
pub enum Recommendation {
    /// «Проверить».
    Check,
    /// «Минусовать слабые запросы».
    NegativeWeakQueries,
    /// «Масштабировать».
    Scale,
    /// «Остановить / проверить».
    Stop,
    /// «Продолжить».
    Continue,
}

/// A campaign's decision on its latest canonical snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub latest: Snapshot,
    pub spend: Option<Decimal>,
    pub cpa: Option<Decimal>,
    pub recommendation: Recommendation,
}

/// No spend or no leads → Проверить; query rows with spend and no conversions → Минусовать слабые запросы;
/// ROI > 0 → Масштабировать; ROI < 0 → Остановить / проверить; else Продолжить. The link is the newest one with the
/// latest snapshot's period end; ROI = (revenue · margin − spend) / spend when orders, revenue, margin and
/// spend are known.
pub fn decide(
    snapshots: &[&Snapshot],
    links: &[&Link],
    query_rows: &[&Record],
) -> Option<Decision> {
    let latest = canonical(snapshots).pop()?;
    let spend = latest.metric(Metric::Spend);
    let leads = leads(&latest);
    let link = links
        .iter()
        .filter(|l| l.period_end == latest.period_end)
        .max_by_key(|l| l.created_at);
    let positive = |v: Option<Decimal>| v.filter(|v| *v > Decimal::ZERO);
    let roi = finance(
        spend.unwrap_or_default(),
        leads.unwrap_or_default(),
        link.copied(),
    )
    .roi;
    let weak = query_rows.iter().any(|r| {
        r.date
            .is_none_or(|d| d >= latest.period_start && d <= latest.period_end)
            && r.metric(Metric::Spend).is_some_and(|s| s > Decimal::ZERO)
            && r.metric(Metric::Conversions) == Some(Decimal::ZERO)
    });
    let recommendation = if latest.requested_period_end.is_some()
        || positive(spend).is_none()
        || positive(leads).is_none()
    {
        Recommendation::Check
    } else if weak {
        Recommendation::NegativeWeakQueries
    } else if link.is_some_and(|l| l.margin.is_none()) {
        Recommendation::Check
    } else if roi.is_some_and(|r| r > Decimal::ZERO) {
        Recommendation::Scale
    } else if roi.is_some_and(|r| r < Decimal::ZERO) {
        Recommendation::Stop
    } else {
        Recommendation::Continue
    };
    Some(Decision {
        cpa: ratio(spend, leads),
        spend,
        latest,
        recommendation,
    })
}

/// «5. Финансовая оценка» of a scope (legacy `g5Finance`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Finance {
    pub spend: Decimal,
    pub leads: Decimal,
    pub orders: Decimal,
    pub revenue: Decimal,
    /// Spend, orders and revenue are all known and above zero.
    pub ready: bool,
    /// CPA / CPL = spend / conversions.
    pub cpa: Option<Decimal>,
    /// CAC = spend / orders.
    pub cac: Option<Decimal>,
    /// ROAS = revenue / spend.
    pub roas: Option<Decimal>,
    /// DRR = spend / revenue.
    pub drr: Option<Decimal>,
    /// ROI = (revenue · margin − spend) / spend; without a margin `None` (02 «Nine blocks» 5).
    pub roi: Option<Decimal>,
}

/// Finance from the scope's ad spend and conversions and its latest business link.
pub fn finance(spend: Decimal, leads: Decimal, link: Option<&Link>) -> Finance {
    let revenue = link.and_then(|l| l.revenue).unwrap_or_default();
    let orders = link.and_then(|l| l.orders).unwrap_or_default();
    let margin = link.and_then(|l| l.margin);
    let ready = link.is_some()
        && orders > Decimal::ZERO
        && revenue > Decimal::ZERO
        && spend > Decimal::ZERO;
    let some = |v: Decimal| (v > Decimal::ZERO).then_some(v);
    Finance {
        spend,
        leads,
        orders,
        revenue,
        ready,
        cpa: ratio(some(spend), some(leads)),
        cac: if ready {
            ratio(Some(spend), Some(orders))
        } else {
            None
        },
        roas: if ready {
            ratio(Some(revenue), Some(spend))
        } else {
            None
        },
        drr: if ready {
            ratio(Some(spend), Some(revenue))
        } else {
            None
        },
        roi: match (ready, margin) {
            (true, Some(m)) => ratio(
                Some(revenue * m / Decimal::ONE_HUNDRED - spend),
                Some(spend),
            ),
            _ => None,
        },
    }
}

/// «Статус» of a campaign row in «3. Рекламная оценка» (legacy `g5AdRowStatus` without a CPA goal).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalAdStatus)]
pub enum AdStatus {
    /// Conversions → «Готово».
    Ready,
    /// Spend without conversions → «Нужна проверка».
    NeedsReview,
    /// «В работе».
    InProgress,
}

pub fn ad_status(spend: Decimal, conversions: Decimal) -> AdStatus {
    if conversions > Decimal::ZERO {
        AdStatus::Ready
    } else if spend > Decimal::ZERO {
        AdStatus::NeedsReview
    } else {
        AdStatus::InProgress
    }
}

/// «Автовывод» of a query / condition / placement row (02 «Nine blocks» 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalRowVerdict)]
pub enum Verdict {
    /// «Оставить».
    Keep,
    /// «Минусовать / отключить».
    Negative,
    /// «Проверить».
    Check,
    /// «Усилить».
    Boost,
}

/// Spend without conversions → Минусовать / отключить (a query or condition) or Проверить; conversions with CTR ≥ 5%
/// → Усилить; 0 < CTR < 1% → Проверить; else Оставить. CTR is the row's own, else clicks / impressions · 100.
pub fn verdict(r: &Record) -> Verdict {
    let zero = Decimal::ZERO;
    let spend = r.metric(Metric::Spend).unwrap_or(zero);
    let Some(conv) = r.metric(Metric::Conversions) else {
        return Verdict::Check;
    };
    let ctr = r.ctr.filter(|c| *c > zero).unwrap_or_else(|| {
        ratio(r.metric(Metric::Clicks), r.metric(Metric::Impressions))
            .map(|v| v * Decimal::ONE_HUNDRED)
            .unwrap_or(zero)
    });
    if spend > zero && conv == zero {
        if !r.query.is_empty() || !r.condition_name.is_empty() {
            Verdict::Negative
        } else {
            Verdict::Check
        }
    } else if conv > zero && ctr >= Decimal::from(5) {
        Verdict::Boost
    } else if ctr > zero && ctr < Decimal::ONE {
        Verdict::Check
    } else {
        Verdict::Keep
    }
}

/// An observation of a tool (legacy `g5EvalObservations`): a campaign's chosen snapshot, or a business link
/// without one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub campaign_id: String,
    pub tool: Tool,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub requested_period_end: Option<NaiveDate>,
    pub currency: String,
    pub time_zone: String,
    pub conversion_definition: String,
    pub metrics: Metrics,
    pub source: String,
}

/// The observations of one campaign for a selected tool: per source stream (tool, currency, time zone, conversion
/// definition and kind) the canonical snapshots, by priority then newest, without overlapping periods; then the
/// business links of periods without a snapshot.
pub fn observations(
    campaign_id: &str,
    snapshots: &[&Snapshot],
    links: &[&Link],
    selected: Tool,
) -> Vec<Observation> {
    let matches = |t: Tool| t == selected;
    let mut streams: BTreeMap<String, Vec<&Snapshot>> = BTreeMap::new();
    for s in snapshots.iter().filter(|s| {
        !s.company_analysis && !s.direct_summary && s.campaign_id == campaign_id && matches(s.tool)
    }) {
        let key = serde_json::json!([
            family(s.tool),
            s.tool,
            s.currency,
            s.time_zone,
            s.conversion_definition,
            s.conversion_kind
        ])
        .to_string();
        streams.entry(key).or_default().push(s);
    }
    let mut out: Vec<Observation> = Vec::new();
    for stream in streams.values() {
        let mut list = canonical(stream);
        list.sort_by(|a, b| {
            b.report_type
                .priority()
                .cmp(&a.report_type.priority())
                .then(b.created_at.cmp(&a.created_at))
        });
        let mut chosen: Vec<Snapshot> = Vec::new();
        for s in list {
            if chosen
                .iter()
                .any(|x| s.period_start <= x.period_end && s.period_end >= x.period_start)
            {
                continue;
            }
            chosen.push(s);
        }
        out.extend(chosen.into_iter().map(|s| Observation {
            campaign_id: s.campaign_id.clone(),
            tool: s.tool,
            period_start: s.period_start,
            period_end: s.period_end,
            requested_period_end: s.requested_period_end,
            currency: s.currency.clone(),
            time_zone: s.time_zone.clone(),
            conversion_definition: s.conversion_definition.clone(),
            metrics: s.metrics.clone(),
            source: s.source.clone(),
        }));
    }
    for l in links
        .iter()
        .filter(|l| l.campaign_id == campaign_id && matches(l.tool))
    {
        let covered = out.iter().any(|o| {
            o.period_start == l.period_start
                && o.period_end == l.period_end
                && o.currency == l.currency
                && o.time_zone == l.time_zone
        });
        let newer = links.iter().any(|x| {
            !std::ptr::eq(*x, *l)
                && x.campaign_id == l.campaign_id
                && x.period_start == l.period_start
                && x.period_end == l.period_end
                && x.tool == l.tool
                && x.created_at > l.created_at
        });
        if covered || newer {
            continue;
        }
        let mut metrics = Metrics::new();
        for (m, v) in [
            (Metric::Orders, l.orders),
            (Metric::ActualRevenue, l.revenue),
            (Metric::Margin, l.margin),
            (Metric::Conversions, l.leads),
        ] {
            if let Some(v) = v {
                metrics.insert(m, v);
            }
        }
        out.push(Observation {
            campaign_id: l.campaign_id.clone(),
            tool: l.tool,
            period_start: l.period_start,
            period_end: l.period_end,
            requested_period_end: None,
            currency: l.currency.clone(),
            time_zone: l.time_zone.clone(),
            conversion_definition: String::new(),
            metrics,
            source: l.source.clone(),
        });
    }
    out.sort_by_key(|o| (o.period_start, o.period_end));
    out
}

// ---------- Search workspace panel (legacy `g5SearchFacts`, `g5SearchTrend`) ----------

/// The additive Search metrics (a row sum, or the official «Итого»).
pub const SEARCH_ADDITIVE: [Metric; 7] = [
    Metric::Impressions,
    Metric::Clicks,
    Metric::Spend,
    Metric::Conversions,
    Metric::DirectRevenue,
    Metric::DirectOrders,
    Metric::DirectProfit,
];

/// A Search panel metric.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalSearchMetric)]
pub enum SearchMetric {
    Impressions,
    Clicks,
    Spend,
    Ctr,
    Cpc,
    Conversions,
    Cr,
    Cpa,
    BounceRate,
    DirectRevenue,
    DirectOrders,
    DirectProfit,
    DirectRoi,
    DirectDrr,
}

/// In display order («Все показатели»).
pub const SEARCH_METRICS: [SearchMetric; 14] = [
    SearchMetric::Impressions,
    SearchMetric::Clicks,
    SearchMetric::Spend,
    SearchMetric::Ctr,
    SearchMetric::Cpc,
    SearchMetric::Conversions,
    SearchMetric::Cr,
    SearchMetric::Cpa,
    SearchMetric::BounceRate,
    SearchMetric::DirectRevenue,
    SearchMetric::DirectOrders,
    SearchMetric::DirectProfit,
    SearchMetric::DirectRoi,
    SearchMetric::DirectDrr,
];

impl SearchMetric {
    /// Percentage points: the change of a rate is not relative.
    pub fn rate(self) -> bool {
        matches!(
            self,
            Self::Ctr | Self::Cr | Self::BounceRate | Self::DirectRoi | Self::DirectDrr
        )
    }
    fn additive(self) -> Option<Metric> {
        Some(match self {
            Self::Impressions => Metric::Impressions,
            Self::Clicks => Metric::Clicks,
            Self::Spend => Metric::Spend,
            Self::Conversions => Metric::Conversions,
            Self::DirectRevenue => Metric::DirectRevenue,
            Self::DirectOrders => Metric::DirectOrders,
            Self::DirectProfit => Metric::DirectProfit,
            _ => return None,
        })
    }
}

/// What a Search panel shows for a report (or one group of it).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchFacts {
    pub metrics: BTreeMap<SearchMetric, Decimal>,
    /// Row sums of the additive metrics.
    pub detail: BTreeMap<Metric, Decimal>,
    /// Row sum − «Итого», where both are known.
    pub delta: BTreeMap<Metric, Decimal>,
    /// The official «Итого» row was used.
    pub total_used: bool,
}

/// The facts of a report's rows; the whole-campaign view (no group, no product filter) takes additive values from
/// the single «Итого» row when it has them; ratios follow from the result; ROI / ДРР / Отказы only from «Итого» or a
/// single row.
pub fn search_facts(rows: &[&Record], total: Option<&Record>) -> SearchFacts {
    let mut detail = BTreeMap::new();
    for m in SEARCH_ADDITIVE {
        if !rows.is_empty()
            && let Some(v) = crate::evaluation_ledger::sum(rows, m)
        {
            detail.insert(m, v);
        }
    }
    let mut additive = detail.clone();
    if let Some(t) = total {
        for m in SEARCH_ADDITIVE {
            if let Some(v) = t.metric(m) {
                additive.insert(m, v);
            }
        }
    }
    let mut metrics = BTreeMap::new();
    for sm in SEARCH_METRICS {
        if let Some(m) = sm.additive()
            && let Some(v) = additive.get(&m)
        {
            metrics.insert(sm, *v);
        }
    }
    let get = |m: Metric| additive.get(&m).copied();
    let hundred = Decimal::ONE_HUNDRED;
    for (sm, v) in [
        (
            SearchMetric::Ctr,
            ratio(get(Metric::Clicks), get(Metric::Impressions)).map(|v| v * hundred),
        ),
        (
            SearchMetric::Cpc,
            ratio(get(Metric::Spend), get(Metric::Clicks)),
        ),
        (
            SearchMetric::Cr,
            ratio(get(Metric::Conversions), get(Metric::Clicks)).map(|v| v * hundred),
        ),
        (
            SearchMetric::Cpa,
            ratio(get(Metric::Spend), get(Metric::Conversions)),
        ),
    ] {
        if let Some(v) = v {
            metrics.insert(sm, v);
        }
    }
    let single = total.or(if rows.len() == 1 { Some(rows[0]) } else { None });
    for (sm, m) in [
        (SearchMetric::DirectRoi, Metric::DirectRoi),
        (SearchMetric::DirectDrr, Metric::DirectDrr),
        (SearchMetric::BounceRate, Metric::BounceRate),
    ] {
        if let Some(v) = single.and_then(|r| r.metric(m))
            && (sm != SearchMetric::BounceRate || v <= hundred)
        {
            metrics.insert(sm, v);
        }
    }
    let delta = match total {
        Some(t) => SEARCH_ADDITIVE
            .iter()
            .filter_map(|m| Some((*m, detail.get(m)? - t.metric(*m)?)))
            .collect(),
        None => BTreeMap::new(),
    };
    SearchFacts {
        metrics,
        detail,
        delta,
        total_used: total.is_some(),
    }
}

/// The change of a metric between two Search reports: absolute, and relative except for rates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delta {
    pub absolute: Option<Decimal>,
    pub relative: Option<Decimal>,
}

pub fn delta(metric: SearchMetric, before: Option<Decimal>, after: Option<Decimal>) -> Delta {
    match (before, after) {
        (Some(b), Some(a)) => Delta {
            absolute: Some(a - b),
            relative: if metric.rate() || b == Decimal::ZERO {
                None
            } else {
                Some((a - b) / b)
            },
        },
        _ => Delta {
            absolute: None,
            relative: None,
        },
    }
}

/// A Search report as the trend compares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchDoc {
    pub id: String,
    pub campaign_id: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    /// Account, currency, time zone, goal, attribution, VAT, coverage (legacy `g5DirectComparisonKey`).
    pub comparison_key: String,
    /// Coverage, time zone, goal, attribution and VAT are all confirmed.
    pub comparable: bool,
    pub dimensions: Vec<String>,
    pub groups: Vec<String>,
    pub superseded: bool,
}

/// Why there is no trend (legacy `g5SearchTrend`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalSearchTrendReason)]
pub enum TrendReason {
    /// «В источнике не подтверждены охват, часовой пояс, цели, атрибуция или НДС. Сравнение недостоверно.».
    NotConfirmed,
    /// «Нет более раннего сопоставимого периода той же длины без пересечения.».
    NoPrevious,
    /// «Найдено несколько предыдущих срезов с одинаковым окончанием. …».
    Ambiguous,
}

/// The previous comparable report: same campaign, comparison key, period length, dimensions and groups, ending
/// before this one starts; the latest one, unless two end on the same day.
pub fn previous<'a>(
    item: &SearchDoc,
    docs: &'a [SearchDoc],
    group: Option<&str>,
) -> Result<&'a SearchDoc, TrendReason> {
    if !item.comparable {
        return Err(TrendReason::NotConfirmed);
    }
    let signature = |d: &SearchDoc| {
        let groups = match group {
            Some(g) => vec![g.to_owned()],
            None => d.groups.clone(),
        };
        let mut dims = d.dimensions.clone();
        dims.sort();
        (
            d.comparison_key.clone(),
            days(d.period_start, d.period_end),
            dims,
            groups,
        )
    };
    let sig = signature(item);
    let mut candidates: Vec<&SearchDoc> = docs
        .iter()
        .filter(|p| {
            p.campaign_id == item.campaign_id
                && p.comparable
                && !p.superseded
                && p.period_end < item.period_start
                && group.is_none_or(|g| p.groups.iter().any(|x| x == g))
                && signature(p) == sig
        })
        .collect();
    candidates.sort_by_key(|c| std::cmp::Reverse(c.period_end));
    match candidates.as_slice() {
        [] => Err(TrendReason::NoPrevious),
        [a, b, ..] if a.period_end == b.period_end => Err(TrendReason::Ambiguous),
        [a, ..] => Ok(a),
    }
}

#[cfg(test)]
mod tests;
