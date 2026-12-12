use super::*;
use chrono::TimeZone;
use std::str::FromStr;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

fn d(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, day).unwrap()
}

fn at(minute: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, 10, minute, 0).unwrap()
}

fn snap(
    id: &str,
    start: u32,
    end: u32,
    rt: ReportType,
    spend: &str,
    conv: &str,
    minute: u32,
) -> Snapshot {
    let mut metrics = Metrics::new();
    metrics.insert(Metric::Spend, dec(spend));
    metrics.insert(Metric::Conversions, dec(conv));
    Snapshot {
        id: id.into(),
        campaign_id: "c1".into(),
        period_start: d(start),
        period_end: d(end),
        requested_period_end: None,
        report_type: rt,
        metrics,
        created_at: at(minute),
        tool: Tool::YandexRsya,
        currency: "RUB".into(),
        time_zone: "Europe/Moscow".into(),
        conversion_definition: "Заявка".into(),
        conversion_kind: None,
        vat: "без НДС".into(),
        coverage: "все кампании".into(),
        attribution: "last_click".into(),
        direct_summary: false,
        confirmed: true,
        company_analysis: false,
        source: "f.xlsx".into(),
    }
}

#[test]
fn direct_totals_and_final_comparisons_exclude_overlapping_or_partial_facts() {
    let month = snap("month", 1, 30, ReportType::Perf, "1000", "50", 1);
    let mut preliminary = snap("partial", 8, 12, ReportType::Perf, "220", "12", 2);
    preliminary.requested_period_end = Some(d(14));
    let earlier = snap("earlier", 1, 5, ReportType::Perf, "120", "10", 1);
    assert!(compare(&[&earlier, &preliminary]).is_none());
    let complete = snap("full", 8, 14, ReportType::Perf, "300", "20", 3);
    let totals = canonical_totals(&[&month, &preliminary, &complete]);
    assert_eq!(totals.len(), 1);
    assert_eq!(totals[0].metric(Metric::Spend), Some(dec("300")));
}

fn link(end: u32, orders: &str, revenue: &str, margin: Option<&str>) -> Link {
    Link {
        campaign_id: "c1".into(),
        period_start: d(1),
        period_end: d(end),
        orders: Some(dec(orders)),
        revenue: Some(dec(revenue)),
        margin: margin.map(dec),
        leads: None,
        sales_definition: SalesDefinition::PaidSales,
        campaign_total: false,
        created_at: at(0),
        tool: Tool::YandexRsya,
        currency: "RUB".into(),
        time_zone: "Europe/Moscow".into(),
        source: "crm.csv".into(),
    }
}

/// docs/domain/02-gates-3-5.md «Canonical snapshots»: one per (campaign, start, end); perf > search_placement >
/// placement > query; ties → newest; Search workspace analyses left out.
#[test]
fn canonical_snapshots_priority_then_newest() {
    let q = snap("q", 1, 7, ReportType::Query, "1", "1", 9);
    let p = snap("p", 1, 7, ReportType::Perf, "2", "1", 1);
    let p2 = snap("p2", 1, 7, ReportType::Perf, "3", "1", 2);
    let mut search = snap("s", 8, 14, ReportType::Perf, "3", "1", 3);
    search.company_analysis = true;
    let all = [&q, &p, &p2, &search];
    let c = canonical(&all);
    assert_eq!(c.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["p2"]);
}

/// Reports for distinct placements or filters must survive duplicate selection independently.
#[test]
fn canonical_snapshots_preserve_independent_placements() {
    let mut search = snap("search", 1, 7, ReportType::Perf, "700", "10", 2);
    search.tool = Tool::YandexSearch;
    let rsya = snap("rsya", 1, 7, ReportType::Perf, "300", "4", 2);
    let older_rsya = snap("older", 1, 7, ReportType::Perf, "250", "4", 1);
    let mut query = search.clone();
    query.id = "query".into();
    query.report_type = ReportType::Query;
    let mut filtered = search.clone();
    filtered.id = "filtered".into();
    filtered.coverage = "Только Москва".into();

    let mut total = rsya.clone();
    total.id = "campaign_total".into();
    total.direct_summary = true;
    total.metrics.insert(Metric::Spend, dec("1100"));

    for reports in [
        [&search, &rsya, &older_rsya, &query, &filtered, &total],
        [&total, &filtered, &query, &older_rsya, &rsya, &search],
    ] {
        let ids = canonical_by_placement(&reports)
            .into_iter()
            .map(|report| report.id.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            ids,
            ["campaign_total", "filtered", "rsya", "search"]
                .into_iter()
                .collect()
        );
    }
}

/// A matching end date does not establish that the business and ad reports are comparable.
#[test]
fn business_links_require_exact_snapshot_scope() {
    let record = link(7, "1", "5000", Some("34"));
    let report = snap("report", 1, 7, ReportType::Perf, "1000", "10", 2);
    assert!(record.matches_snapshot(&report));
    for different in [
        Snapshot {
            campaign_id: "c2".into(),
            ..report.clone()
        },
        Snapshot {
            period_start: d(2),
            ..report.clone()
        },
        Snapshot {
            period_end: d(8),
            ..report.clone()
        },
        Snapshot {
            tool: Tool::YandexSearch,
            ..report.clone()
        },
        Snapshot {
            currency: "USD".into(),
            ..report.clone()
        },
        Snapshot {
            time_zone: "UTC".into(),
            ..report.clone()
        },
    ] {
        assert!(!record.matches_snapshot(&different));
    }
}

/// «Granularity»: 1 day = day; ≤ 7 = week; ≤ 31 = month; else period.
#[test]
fn granularity_by_period_length() {
    assert_eq!(granularity(d(1), d(1)), Granularity::Day);
    assert_eq!(granularity(d(1), d(7)), Granularity::Week);
    assert_eq!(granularity(d(1), d(8)), Granularity::Month);
    assert_eq!(granularity(d(1), d(30)), Granularity::Month);
    assert_eq!(
        granularity(d(1), NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()),
        Granularity::Period
    );
}

/// «Before/after»: a greedy chain of non-overlapping snapshots in the finest bucket; the last two compared on CPA.
#[test]
fn before_after_compares_last_two_on_cpa() {
    let w1 = snap("w1", 1, 7, ReportType::Perf, "1000", "10", 1);
    let w2 = snap("w2", 8, 14, ReportType::Perf, "1000", "20", 2);
    let overlap = snap("o", 5, 11, ReportType::Perf, "1", "1", 3);
    let month = snap("m", 1, 30, ReportType::Perf, "5000", "10", 4);
    let all = [&w1, &w2, &overlap, &month];
    let c = compare(&all).unwrap();
    assert_eq!(c.chain.granularity, Granularity::Week);
    assert_eq!((c.before.id.as_str(), c.after.id.as_str()), ("w1", "w2"));
    assert_eq!(c.before_cpa, Some(dec("100")));
    assert_eq!(c.after_cpa, Some(dec("50")));
    assert_eq!(c.change, Some(dec("0.5")));
    assert_eq!(c.conclusion, Conclusion::Better);
    assert!(compare(&[&month]).is_none());
    let zero = snap("z", 15, 21, ReportType::Perf, "100", "0", 5);
    assert_eq!(
        compare(&[&w2, &zero]).unwrap().conclusion,
        Conclusion::NotEnough
    );
}

/// «Decision rule»: no spend / leads → Проверить; weak queries → Минусовать; ROI > 0 → Масштабировать; ROI < 0 →
/// Остановить; else Продолжить.
#[test]
fn decision_rule_per_campaign() {
    let s = snap("s", 1, 7, ReportType::Perf, "1000", "10", 1);
    let none = snap("n", 1, 7, ReportType::Perf, "0", "0", 1);
    assert_eq!(
        decide(&[&none], &[], &[]).unwrap().recommendation,
        Recommendation::Check
    );
    assert_eq!(
        decide(&[&s], &[], &[]).unwrap().recommendation,
        Recommendation::Continue
    );
    let good = link(7, "5", "10000", Some("50"));
    let bad = link(7, "1", "1000", Some("50"));
    assert_eq!(
        decide(&[&s], &[&good], &[]).unwrap().recommendation,
        Recommendation::Scale
    );
    assert_eq!(
        decide(&[&s], &[&bad], &[]).unwrap().recommendation,
        Recommendation::Stop
    );
    let other_period = link(30, "5", "10000", Some("50"));
    assert_eq!(
        decide(&[&s], &[&other_period], &[]).unwrap().recommendation,
        Recommendation::Continue
    );
    let mut weak = crate::evaluation_import::Record {
        source_row: 2,
        campaign_id: "1".into(),
        campaign_name: String::new(),
        group_id: String::new(),
        ad_id: String::new(),
        query: "кофе бесплатно".into(),
        condition_name: String::new(),
        date: None,
        product_id: String::new(),
        metrics: Metrics::new(),
        position: None,
        ctr: None,
        cells: Vec::new(),
        dimensions: BTreeMap::new(),
    };
    weak.metrics.insert(Metric::Spend, dec("50"));
    assert_eq!(verdict(&weak), Verdict::Check);
    assert_eq!(
        decide(&[&s], &[&good], &[&weak]).unwrap().recommendation,
        Recommendation::Scale
    );
    weak.metrics.insert(Metric::Conversions, Decimal::ONE);
    assert_eq!(verdict(&weak), Verdict::Keep);
    assert_eq!(
        decide(&[&s], &[&good], &[&weak]).unwrap().recommendation,
        Recommendation::Scale
    );
    weak.metrics.insert(Metric::Conversions, Decimal::ZERO);
    assert_eq!(
        decide(&[&s], &[&good], &[&weak]).unwrap().recommendation,
        Recommendation::NegativeWeakQueries
    );
    assert_eq!(verdict(&weak), Verdict::Negative);
    assert!(decide(&[], &[], &[]).is_none());
}

#[test]
fn decision_rule_uses_nine_blocks_margin() {
    let s = snap("s", 1, 7, ReportType::Perf, "1000", "10", 1);
    for (margin, roi, expected) in [
        (None, None, Recommendation::Check),
        (Some("0"), Some("-1"), Recommendation::Stop),
        (Some("34"), Some("-0.15"), Recommendation::Stop),
        (Some("60"), Some("0.5"), Recommendation::Scale),
    ] {
        let l = link(7, "1", "2500", margin);
        assert_eq!(finance(dec("1000"), dec("10"), Some(&l)).roi, roi.map(dec));
        assert_eq!(decide(&[&s], &[&l], &[]).unwrap().recommendation, expected);
    }
}

/// «Nine blocks» 5: CPA = spend / leads; CAC = spend / orders; ROAS = revenue / spend; ДРР = spend / revenue; ROI =
/// (revenue · margin − spend) / spend, `None` without a margin.
#[test]
fn nine_blocks_finance_ratios() {
    let none = finance(dec("1000"), dec("10"), None);
    assert!(!none.ready);
    assert_eq!(none.cpa, Some(dec("100")));
    assert_eq!(
        (none.cac, none.roas, none.drr, none.roi),
        (None, None, None, None)
    );
    let l = link(7, "4", "8000", Some("25"));
    let f = finance(dec("1000"), dec("10"), Some(&l));
    assert!(f.ready);
    assert_eq!(f.cac, Some(dec("250")));
    assert_eq!(f.roas, Some(dec("8")));
    assert_eq!(f.drr, Some(dec("0.125")));
    assert_eq!(f.roi, Some(dec("1")));
    let no_margin = link(7, "4", "8000", None);
    assert_eq!(finance(dec("1000"), dec("10"), Some(&no_margin)).roi, None);
    assert_eq!(ad_status(dec("10"), dec("0")), AdStatus::NeedsReview);
    assert_eq!(ad_status(dec("10"), dec("1")), AdStatus::Ready);
}

/// «Active tool» · Фактические результаты: per stream the canonical snapshot by priority without overlaps, then
/// business links of periods without a snapshot.
#[test]
fn active_tool_observations() {
    let a = snap("a", 1, 7, ReportType::Query, "1", "1", 1);
    let b = snap("b", 1, 7, ReportType::Perf, "2", "1", 2);
    let c = snap("c", 8, 14, ReportType::Perf, "3", "1", 3);
    let l = link(30, "2", "5000", None);
    let obs = observations("c1", &[&a, &b, &c], &[&l], Tool::YandexRsya);
    assert_eq!(obs.len(), 3);
    assert_eq!(obs[0].metrics.get(&Metric::Spend), Some(&dec("2")));
    assert_eq!(
        obs[1].metrics.get(&Metric::ActualRevenue),
        Some(&dec("5000"))
    );
    assert!(observations("c1", &[&a], &[], Tool::YandexSearch).is_empty());
}

/// «Yandex Direct «Search» workspace»: the official «Итого» wins for additive metrics; ratios follow; deltas show
/// the row sum against the total.
#[test]
fn search_workspace_facts_and_trend() {
    let sheets = crate::evaluation_import::tests::direct_search();
    let r = crate::evaluation_import::parse("s.xlsx", &sheets).unwrap();
    let rows: Vec<&Record> = r.records.iter().collect();
    let total = r.direct.as_ref().unwrap().totals.first();
    let f = search_facts(&rows, total);
    assert!(f.total_used);
    assert_eq!(f.metrics.get(&SearchMetric::Spend), Some(&dec("4500.5")));
    assert_eq!(f.metrics.get(&SearchMetric::Ctr), Some(&dec("4")));
    assert_eq!(
        f.metrics.get(&SearchMetric::Cpa),
        Some(&dec("1500.1666666666666666666666667"))
    );
    assert_eq!(f.delta.get(&Metric::Spend), Some(&dec("0")));
    let group: Vec<&Record> = rows
        .iter()
        .copied()
        .filter(|r| r.group_id == "552")
        .collect();
    let g = search_facts(&group, None);
    assert_eq!(g.metrics.get(&SearchMetric::Cpa), None);
    assert_eq!(g.metrics.get(&SearchMetric::Cpc), Some(&dec("75")));

    let doc = |id: &str, start: u32, end: u32| SearchDoc {
        id: id.into(),
        campaign_id: "c1".into(),
        period_start: d(start),
        period_end: d(end),
        comparison_key: "k".into(),
        comparable: true,
        dimensions: vec!["Тип площадки".into()],
        groups: vec!["551".into()],
        superseded: false,
    };
    let docs = vec![doc("a", 1, 7), doc("b", 8, 14), doc("c", 3, 9)];
    assert_eq!(previous(&docs[1], &docs, None).unwrap().id, "a");
    assert_eq!(
        previous(&docs[0], &docs, None),
        Err(TrendReason::NoPrevious)
    );
    let mut loose = doc("x", 8, 14);
    loose.comparable = false;
    assert_eq!(
        previous(&loose, &docs, None),
        Err(TrendReason::NotConfirmed)
    );
    assert_eq!(
        previous(&doc("next", 15, 21), &[loose], None),
        Err(TrendReason::NoPrevious)
    );
    let rate = delta(SearchMetric::Ctr, Some(dec("2")), Some(dec("3")));
    assert_eq!((rate.absolute, rate.relative), (Some(dec("1")), None));
    let spend = delta(SearchMetric::Spend, Some(dec("100")), Some(dec("150")));
    assert_eq!(spend.relative, Some(dec("0.5")));
}
