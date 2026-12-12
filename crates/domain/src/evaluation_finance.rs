//! Reconcile campaign spend before combining it with business results in Gate 4.

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;

use crate::evaluation_import::{Metric, Metrics, ReportType, SalesDefinition};
use crate::evaluation_ledger::family;
use crate::evaluation_tools::Tool;
use crate::evaluation_view::{self as view, Link, Snapshot};

pub type Period = (NaiveDate, NaiveDate);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Coverage {
    All,
    Search,
    Network,
}

/// Coverage labels recorded by the Direct API importer or explicitly confirmed on an export.
/// An arbitrary or missing filter description cannot prove complete coverage.
fn coverage(value: &str) -> Option<Coverage> {
    match value.trim().to_lowercase().as_str() {
        "без фильтров"
        | "нет фильтров"
        | "все размещения"
        | "все типы площадок"
        | "все кампании кабинета"
        | "all placements"
        | "no filters" => Some(Coverage::All),
        "api директа, все кампании кабинета, тип площадки = поиск"
        | "тип площадки = поиск"
        | "тип площадки: поиск"
        | "adnetworktype = search" => Some(Coverage::Search),
        "api директа, все кампании кабинета, тип площадки = сети"
        | "тип площадки = сети"
        | "тип площадки: сети"
        | "тип площадки = рся"
        | "adnetworktype = ad_network" => Some(Coverage::Network),
        _ => None,
    }
}

pub fn whole_campaign_coverage(value: &str) -> bool {
    coverage(value) == Some(Coverage::All)
}

fn money_key(s: &Snapshot) -> (&str, &str, &str) {
    (&s.currency, &s.time_zone, &s.vat)
}

fn same_goal(a: &Snapshot, b: &Snapshot) -> bool {
    !a.conversion_definition.is_empty()
        && a.conversion_definition == b.conversion_definition
        && a.conversion_kind == b.conversion_kind
        && a.attribution == b.attribution
}

fn best<'a>(items: impl Iterator<Item = &'a Snapshot>) -> Option<&'a Snapshot> {
    items.max_by_key(|s| (s.report_type.priority(), s.created_at, s.id.as_str()))
}

fn combined_metrics(search: &Snapshot, network: &Snapshot) -> Metrics {
    [
        Metric::Spend,
        Metric::Impressions,
        Metric::Clicks,
        Metric::Conversions,
    ]
    .into_iter()
    .filter(|m| *m != Metric::Conversions || same_goal(search, network))
    .filter_map(|m| Some((m, search.metric(m)? + network.metric(m)?)))
    .collect()
}

#[derive(Debug)]
pub struct CampaignPeriod<'a> {
    pub campaign: &'a str,
    pub period: Period,
    pub search: Option<Decimal>,
    pub network: Option<Decimal>,
    pub difference: Option<Decimal>,
    pub spend: Option<Decimal>,
    /// A snapshot with confirmed campaign-wide totals or two complementary, complete placements.
    pub total: Option<Snapshot>,
    /// Placement reports to match with business records when no campaign-wide record was imported.
    placements: Vec<&'a Snapshot>,
    full_report: bool,
}

impl CampaignPeriod<'_> {
    pub fn metric(&self, metric: Metric) -> Option<Decimal> {
        self.total.as_ref().and_then(|s| s.metric(metric))
    }

    fn matches_campaign_link(&self, link: &Link) -> bool {
        link.campaign_total
            && self.total.as_ref().is_some_and(|s| {
                family(s.tool) == "yandex_direct"
                    && family(link.tool) == family(s.tool)
                    && link.campaign_id == self.campaign
                    && (link.period_start, link.period_end) == self.period
                    && link.currency == s.currency
                    && link.time_zone == s.time_zone
            })
    }

    pub fn business_spend(&self, link: &Link) -> Option<Decimal> {
        if link.campaign_total {
            return self
                .matches_campaign_link(link)
                .then_some(self.spend)
                .flatten();
        }
        self.placements
            .iter()
            .find(|s| link.matches_snapshot(s))
            .and_then(|s| s.metric(Metric::Spend))
    }
}

pub fn campaign_periods<'a>(snapshots: &[&'a Snapshot]) -> Vec<CampaignPeriod<'a>> {
    let mut groups: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for &s in snapshots {
        if !s.company_analysis && s.period_start <= s.period_end {
            groups
                .entry((s.campaign_id.as_str(), (s.period_start, s.period_end)))
                .or_default()
                .push(s);
        }
    }
    groups
        .into_iter()
        .map(|((campaign, period), reports)| reconcile(campaign, period, &reports))
        .collect()
}

fn reconcile<'a>(
    campaign: &'a str,
    period: Period,
    reports: &[&'a Snapshot],
) -> CampaignPeriod<'a> {
    let candidates = view::canonical_by_placement(reports);
    let mut result = CampaignPeriod {
        campaign,
        period,
        search: None,
        network: None,
        difference: None,
        spend: None,
        total: None,
        placements: Vec::new(),
        full_report: false,
    };
    let reporting = reports
        .iter()
        .copied()
        .filter(|s| s.report_type != ReportType::Query && s.metric(Metric::Spend).is_some());
    let head = best(reporting.clone());
    let Some(head) = head else { return result };
    if family(head.tool) != "yandex_direct" {
        result.spend = head.metric(Metric::Spend);
        if reporting.clone().all(|s| money_key(s) == money_key(head)) {
            result.total = Some(head.clone());
            result.placements.push(head);
        }
        return result;
    }

    let trusted = |s: &&Snapshot| {
        s.confirmed
            && !s.currency.is_empty()
            && !s.time_zone.is_empty()
            && !s.vat.is_empty()
            && matches!(
                s.report_type,
                ReportType::Perf | ReportType::SearchPlacement
            )
    };
    let whole = |s: &&Snapshot| {
        s.direct_summary
            && s.report_type == ReportType::Perf
            && whole_campaign_coverage(&s.coverage)
    };
    let whole_reports: Vec<_> = reporting.clone().filter(trusted).filter(whole).collect();
    let mut money = whole_reports
        .iter()
        .map(|s| money_key(s))
        .collect::<BTreeSet<_>>();
    let complete_search = |s: &&Snapshot| {
        !s.direct_summary
            && s.tool == Tool::YandexSearch
            && coverage(&s.coverage) == Some(Coverage::Search)
    };
    let complete_network = |s: &&Snapshot| {
        !s.direct_summary
            && s.tool == Tool::YandexRsya
            && coverage(&s.coverage) == Some(Coverage::Network)
    };
    if whole_reports.is_empty() {
        money.extend(
            reporting
                .clone()
                .filter(trusted)
                .filter(|s| complete_search(s) || complete_network(s))
                .map(money_key),
        );
    }
    let display = |tool| {
        best(candidates.iter().copied().filter(|s| {
            s.tool == tool
                && !s.direct_summary
                && s.report_type != ReportType::Query
                && s.metric(Metric::Spend).is_some()
        }))
        .and_then(|s| s.metric(Metric::Spend))
    };
    result.search = display(Tool::YandexSearch);
    result.network = display(Tool::YandexRsya);
    if money.len() != 1 {
        return result;
    }
    let key = money.pop_first().expect("one monetary definition");
    let comparable = reporting
        .clone()
        .filter(trusted)
        .filter(|s| money_key(s) == key);
    let search = best(comparable.clone().filter(complete_search));
    let network = best(comparable.filter(complete_network));
    if let Some(s) = search {
        result.search = s.metric(Metric::Spend);
    }
    if let Some(s) = network {
        result.network = s.metric(Metric::Spend);
    }
    result.placements = [search, network].into_iter().flatten().collect();
    let split = search.zip(network).map(|(a, b)| combined_metrics(a, b));
    if let Some(full) = best(whole_reports.into_iter()) {
        result.full_report = true;
        result.spend = full.metric(Metric::Spend);
        result.difference = result
            .spend
            .zip(split.as_ref().and_then(|m| m.get(&Metric::Spend).copied()))
            .map(|(total, parts)| total - parts);
        result.total = Some(full.clone());
    } else if !reports.iter().any(|s| s.direct_summary)
        && let (Some((search, network)), Some(metrics)) = (search.zip(network), split)
    {
        let mut total = search.clone();
        if !same_goal(search, network) {
            total.conversion_definition.clear();
        }
        result.spend = metrics.get(&Metric::Spend).copied();
        total.metrics = metrics;
        result.total = Some(total);
    }
    result
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalFinanceGap)]
pub enum Gap {
    MissingAdvertising,
    UnconfirmedSpend,
    MissingBusiness,
    IncompatibleMoney,
}

#[derive(Debug, Default, Clone)]
pub struct FinanceResult {
    pub spend: Option<Decimal>,
    pub leads: Option<Decimal>,
    pub orders: Option<Decimal>,
    pub revenue: Option<Decimal>,
    pub gross: Option<Decimal>,
    pub gap: Option<Gap>,
}

impl FinanceResult {
    pub fn cpa(&self) -> Option<Decimal> {
        view::ratio(self.spend, self.leads)
    }
    pub fn cac(&self) -> Option<Decimal> {
        view::ratio(self.spend, self.orders)
    }
    pub fn roas(&self) -> Option<Decimal> {
        view::ratio(self.revenue, self.spend)
    }
    pub fn drr(&self) -> Option<Decimal> {
        view::ratio(self.spend, self.revenue)
    }
    pub fn roi(&self) -> Option<Decimal> {
        let spend = self.spend?;
        view::ratio(Some(self.gross? - spend), Some(spend))
    }
}

fn known_sum<T>(rows: &[T], value: impl Fn(&T) -> Option<Decimal>) -> Option<Decimal> {
    if rows.is_empty() {
        return None;
    }
    rows.iter().map(value).sum()
}

pub fn campaign_finance(period: &CampaignPeriod, links: &[&Link]) -> FinanceResult {
    let mut f = FinanceResult {
        spend: period.spend,
        leads: period.total.as_ref().and_then(view::leads),
        ..Default::default()
    };
    if period.total.is_none() {
        f.gap = Some(Gap::UnconfirmedSpend);
        return f;
    }
    let latest = |predicate: &dyn Fn(&Link) -> bool| {
        links
            .iter()
            .copied()
            .filter(|l| predicate(l))
            .max_by_key(|l| (l.created_at, l.source.as_str()))
    };
    let whole = latest(&|link| period.matches_campaign_link(link));
    let matched: Option<Vec<_>> = if let Some(link) = whole {
        Some(vec![link])
    } else if period.full_report && period.placements.len() != 2 {
        None
    } else {
        period
            .placements
            .iter()
            .map(|s| latest(&|l| !l.campaign_total && l.matches_snapshot(s)))
            .collect()
    };
    let Some(matched) = matched.filter(|rows| {
        !rows.is_empty()
            && rows
                .iter()
                .all(|l| l.sales_definition == SalesDefinition::PaidSales)
    }) else {
        f.gap = Some(Gap::MissingBusiness);
        return f;
    };
    f.orders = known_sum(&matched, |l| l.orders);
    f.revenue = known_sum(&matched, |l| l.revenue);
    f.gross = known_sum(&matched, |l| {
        Some(l.revenue? * l.margin? / Decimal::ONE_HUNDRED)
    });
    if f.orders.is_none() || f.revenue.is_none() {
        f.gap = Some(Gap::MissingBusiness);
    }
    f
}

#[derive(Debug)]
pub struct FinancePeriod<'a> {
    pub period: Period,
    pub total: FinanceResult,
    pub campaigns: Vec<(&'a str, FinanceResult)>,
}

pub fn finance_periods<'a>(
    reports: &[CampaignPeriod<'a>],
    links: &[&'a Link],
) -> Vec<FinancePeriod<'a>> {
    let mut campaigns = BTreeSet::new();
    let mut by_period: BTreeMap<_, BTreeMap<_, _>> = BTreeMap::new();
    for report in reports {
        campaigns.insert(report.campaign);
        by_period
            .entry((report.period.1, report.period.0))
            .or_default()
            .insert(report.campaign, report);
    }
    let mut business: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for &l in links {
        let id = l.campaign_id.as_str();
        campaigns.insert(id);
        by_period.entry((l.period_end, l.period_start)).or_default();
        business
            .entry((id, (l.period_start, l.period_end)))
            .or_default()
            .push(l);
    }
    by_period
        .into_iter()
        .rev()
        .map(|((end, start), reports)| {
            let campaign_rows: Vec<_> = campaigns
                .iter()
                .map(|&id| {
                    let f = reports
                        .get(id)
                        .map(|r| {
                            campaign_finance(
                                r,
                                business
                                    .get(&(id, (start, end)))
                                    .map(Vec::as_slice)
                                    .unwrap_or_default(),
                            )
                        })
                        .unwrap_or(FinanceResult {
                            gap: Some(Gap::MissingAdvertising),
                            ..Default::default()
                        });
                    (id, f)
                })
                .collect();
            let stamps: Vec<_> = reports.values().filter_map(|r| r.total.as_ref()).collect();
            let compatible_money = stamps
                .first()
                .is_none_or(|first| stamps.iter().all(|s| money_key(s) == money_key(first)));
            let comparable_leads = stamps
                .first()
                .is_some_and(|first| stamps.iter().all(|s| same_goal(s, first)));
            let mut total = FinanceResult::default();
            if compatible_money {
                total.spend = campaign_rows
                    .iter()
                    .filter_map(|(_, f)| f.spend)
                    .reduce(|a, b| a + b);
                if comparable_leads {
                    total.leads = known_sum(&campaign_rows, |(_, f)| f.leads);
                }
                total.gap = campaign_rows.iter().find_map(|(_, f)| f.gap);
                total.orders = known_sum(&campaign_rows, |(_, f)| f.orders);
                total.revenue = known_sum(&campaign_rows, |(_, f)| f.revenue);
                total.gross = known_sum(&campaign_rows, |(_, f)| f.gross);
            } else {
                total.gap = Some(Gap::IncompatibleMoney);
            }
            FinancePeriod {
                period: (start, end),
                total,
                campaigns: campaign_rows,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn ad(id: &str, campaign: &str, period: (u32, u32), tool: Tool, cost: i64) -> Snapshot {
        Snapshot {
            id: id.into(),
            campaign_id: campaign.into(),
            period_start: d(period.0),
            period_end: d(period.1),
            requested_period_end: None,
            report_type: ReportType::Perf,
            metrics: [
                (Metric::Spend, Decimal::from(cost)),
                (Metric::Conversions, Decimal::ONE),
            ]
            .into(),
            created_at: d(20).and_hms_opt(1, 0, 0).unwrap().and_utc(),
            tool,
            currency: "RUB".into(),
            time_zone: "Europe/Moscow".into(),
            conversion_definition: "Оплаченный заказ".into(),
            conversion_kind: None,
            vat: "без НДС".into(),
            coverage: match tool {
                Tool::YandexSearch => "Тип площадки = Поиск",
                Tool::YandexRsya => "Тип площадки = Сети",
                _ => "Без фильтров",
            }
            .into(),
            attribution: "last_click".into(),
            direct_summary: false,
            confirmed: true,
            company_analysis: false,
            source: "fixture".into(),
        }
    }

    fn sales(s: &Snapshot, orders: i64, revenue: i64) -> Link {
        Link {
            campaign_id: s.campaign_id.clone(),
            period_start: s.period_start,
            period_end: s.period_end,
            orders: Some(orders.into()),
            revenue: Some(revenue.into()),
            margin: Some(50.into()),
            leads: None,
            sales_definition: SalesDefinition::PaidSales,
            campaign_total: s.direct_summary,
            created_at: Utc::now(),
            tool: s.tool,
            currency: s.currency.clone(),
            time_zone: s.time_zone.clone(),
            source: s.id.clone(),
        }
    }

    #[test]
    fn direct_spend_reconciles_complete_placements_and_full_report_without_double_counting() {
        let search = ad("search", "A", (1, 7), Tool::YandexSearch, 700);
        let mut network = ad("network", "A", (1, 7), Tool::YandexRsya, 300);
        network.conversion_definition = "Заявка".into();
        let mut detail = search.clone();
        detail.report_type = ReportType::Query;
        let mut full = ad("full", "A", (1, 7), Tool::YandexRsya, 1100);
        full.coverage = "Без фильтров".into();
        full.direct_summary = true;
        for reports in [
            [&search, &network, &detail, &search],
            [&detail, &search, &network, &search],
        ] {
            let periods = campaign_periods(&reports);
            assert_eq!(periods.len(), 1);
            let p = &periods[0];
            assert_eq!(
                (p.search, p.network, p.spend),
                (Some(700.into()), Some(300.into()), Some(1000.into()))
            );
            assert_eq!(p.metric(Metric::Conversions), None);
        }
        let periods = campaign_periods(&[&detail, &full, &network, &search]);
        assert_eq!(periods[0].spend, Some(1100.into()));
        assert_eq!(periods[0].difference, Some(100.into()));
        let paid = sales(&full, 1, 5000);
        assert_eq!(
            campaign_finance(&periods[0], &[&paid]).cac(),
            Some(1100.into())
        );
        full.confirmed = false;
        let periods = campaign_periods(&[&search, &full, &network]);
        assert!(periods[0].total.is_none());
        assert_eq!(
            campaign_finance(&periods[0], &[&paid]).gap,
            Some(Gap::UnconfirmedSpend)
        );

        network.vat = "с НДС".into();
        let periods = campaign_periods(&[&search, &network]);
        assert!(periods[0].total.is_none());
    }

    #[test]
    fn finance_uses_latest_complete_scope_period_and_keeps_incomplete_period_visible() {
        let mut a1 = ad("a1", "A", (1, 7), Tool::YandexSearch, 1000);
        let mut a2 = ad("a2", "A", (8, 14), Tool::YandexSearch, 1000);
        let mut b1 = ad("b1", "B", (1, 7), Tool::YandexSearch, 2000);
        let mut b2 = ad("b2", "B", (8, 14), Tool::YandexSearch, 2000);
        for snapshot in [&mut a1, &mut a2, &mut b1, &mut b2] {
            snapshot.coverage = "Все размещения".into();
            snapshot.direct_summary = true;
        }
        let a1_paid = sales(&a1, 1, 5000);
        let a2_paid = sales(&a2, 1, 5000);
        let b1_paid = sales(&b1, 2, 5000);
        let b2_paid = sales(&b2, 2, 5000);
        let reports = campaign_periods(&[&a1, &a2, &b1]);
        let periods = finance_periods(&reports, &[&a1_paid, &a2_paid, &b1_paid]);
        assert_eq!(periods[0].period, (d(8), d(14)));
        assert_eq!(periods[0].total.spend, Some(1000.into()));
        assert_eq!(periods[0].campaigns[1].1.gap, Some(Gap::MissingAdvertising));
        assert_eq!(periods[0].campaigns[0].1.cac(), Some(1000.into()));
        assert_eq!(periods[0].total.cac(), None);
        let complete = periods.iter().find(|p| p.total.gap.is_none()).unwrap();
        assert_eq!(complete.period, (d(1), d(7)));
        assert_eq!(complete.total.cac(), Some(1000.into()));

        let reports = campaign_periods(&[&a1, &b1, &a2, &b2]);
        let periods = finance_periods(&reports, &[&a1_paid, &a2_paid, &b1_paid]);
        assert_eq!(periods[0].total.spend, Some(3000.into()));
        assert_eq!(periods[0].campaigns[1].1.gap, Some(Gap::MissingBusiness));
        assert_eq!(
            (
                periods[0].total.cac(),
                periods[0].total.roas(),
                periods[0].total.roi()
            ),
            (None, None, None)
        );
        let orders_only = Link {
            revenue: None,
            ..b2_paid.clone()
        };
        let periods = finance_periods(&reports, &[&a1_paid, &a2_paid, &b1_paid, &orders_only]);
        assert_eq!(periods[0].total.cac(), Some(1000.into()));
        assert_eq!(
            (periods[0].total.roas(), periods[0].total.roi()),
            (None, None)
        );
        let periods = finance_periods(&reports, &[&a1_paid, &a2_paid, &b1_paid, &b2_paid]);
        assert_eq!(
            periods
                .iter()
                .find(|p| p.total.gap.is_none())
                .unwrap()
                .period,
            (d(8), d(14))
        );
        assert_eq!(periods[0].total.cac(), Some(1000.into()));
    }
}
