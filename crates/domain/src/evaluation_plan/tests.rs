use super::*;
use chrono::{TimeZone, Utc};
use std::str::FromStr;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

fn d(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, day).unwrap()
}

fn obs(
    campaign: &str,
    start: u32,
    end: u32,
    spend: Option<&str>,
    conv: Option<&str>,
) -> Observation {
    let mut metrics = Metrics::new();
    if let Some(s) = spend {
        metrics.insert(Metric::Spend, dec(s));
    }
    if let Some(c) = conv {
        metrics.insert(Metric::Conversions, dec(c));
    }
    Observation {
        campaign_id: campaign.into(),
        tool: Tool::YandexRsya,
        period_start: d(start),
        period_end: d(end),
        requested_period_end: None,
        currency: "RUB".into(),
        time_zone: "Europe/Moscow".into(),
        conversion_definition: "Заявка".into(),
        metrics,
        source: "f.xlsx".into(),
    }
}

fn approved(o: &Observation) -> ApprovedPlan {
    let mut metrics = Metrics::new();
    metrics.insert(Metric::Spend, dec("1000"));
    metrics.insert(Metric::Conversions, dec("10"));
    ApprovedPlan {
        tool: Some(o.tool),
        period_start: o.period_start,
        period_end: o.period_end,
        currency: o.currency.clone(),
        time_zone: o.time_zone.clone(),
        conversion_definition: o.conversion_definition.clone(),
        metrics,
    }
}

fn link(campaign: &str, start: u32, end: u32, minute: u32) -> Link {
    Link {
        campaign_id: campaign.into(),
        period_start: d(start),
        period_end: d(end),
        orders: Some(dec("4")),
        revenue: Some(dec("8000")),
        margin: Some(dec("50")),
        leads: Some(dec("10")),
        sales_definition: SalesDefinition::PaidSales,
        campaign_total: false,
        created_at: Utc.with_ymd_and_hms(2026, 12, 1, 10, minute, 0).unwrap(),
        tool: Tool::YandexRsya,
        currency: "RUB".into(),
        time_zone: "Europe/Moscow".into(),
        source: "crm.csv".into(),
    }
}

#[test]
fn plan_fact_deviation_plan_keys_round_trip() {
    let key = PlanCard::Master.key("p1");
    assert_eq!(key, "master:p1");
    assert_eq!(PlanCard::parse_key(&key), Some((PlanCard::Master, "p1")));
    assert_eq!(
        PlanCard::parse_key("vk_target:x"),
        Some((PlanCard::VkTarget, "x"))
    );
    assert_eq!(PlanCard::parse_key("other:x"), None);
    assert_eq!(PlanCard::parse_key("master:"), None);
    assert_eq!(PlanCard::Master.tool(), Tool::YandexRsya);
    assert_eq!(PlanCard::VkTarget.tool(), Tool::VkAds);
}

#[test]
fn plan_fact_deviation_plan_lines_need_a_filled_field() {
    assert!(!is_plan_line(&CardFields::default()));
    assert!(!is_plan_line(&CardFields {
        budget: "  ".into(),
        ..CardFields::default()
    }));
    assert!(is_plan_line(&CardFields {
        launch_status: "draft".into(),
        ..CardFields::default()
    }));
}

#[test]
fn plan_fact_deviation_plan_check() {
    let o = obs("c", 1, 7, Some("1200"), Some("8"));
    let none = plan_check(None, false, None, &o);
    assert_eq!(none.reason, Some(PlanReason::NoLink));
    // A link to a card that no longer exists counts as no link.
    let gone = plan_check(Some("master:p"), false, None, &o);
    assert_eq!(gone.reason, Some(PlanReason::NoLink));
    // A linked card without an approved plan for the period.
    let linked = plan_check(Some("master:p"), true, None, &o);
    assert_eq!(linked.key.as_deref(), Some("master:p"));
    assert!(!linked.comparable);
    assert_eq!(linked.reason, Some(PlanReason::Mismatch));
    let plan = approved(&o);
    let ok = plan_check(Some("master:p"), true, Some(&plan), &o);
    assert!(ok.comparable);
    assert_eq!(ok.reason, None);
    let other_period = ApprovedPlan {
        period_end: d(8),
        ..plan.clone()
    };
    assert_eq!(
        plan_check(Some("k"), true, Some(&other_period), &o).reason,
        Some(PlanReason::Mismatch)
    );
    let other_tool = ApprovedPlan {
        tool: Some(Tool::YandexSearch),
        ..plan
    };
    assert_eq!(
        plan_check(Some("k"), true, Some(&other_tool), &o).reason,
        Some(PlanReason::ScopeUnconfirmed)
    );
}

#[test]
fn plan_fact_deviation_rows_and_deviation() {
    assert_eq!(
        deviation(Some(dec("1000")), Some(dec("1200"))),
        Deviation {
            absolute: Some(dec("200")),
            relative: Some(dec("0.2"))
        }
    );
    assert_eq!(
        deviation(Some(dec("-10")), Some(dec("-5"))).relative,
        Some(dec("0.5"))
    );
    assert_eq!(
        deviation(Some(Decimal::ZERO), Some(dec("3"))).relative,
        None
    );
    assert_eq!(deviation(None, Some(dec("3"))), Deviation::default());

    let o = obs("c", 1, 7, Some("1200"), Some("8"));
    let plan = approved(&o);
    let check = plan_check(Some("k"), true, Some(&plan), &o);
    let rows = plan_fact_rows(&o, Some(&plan), &check);
    // A paid tool lists the six traffic metrics.
    let listed: Vec<Metric> = rows.iter().map(|r| r.metric).collect();
    assert_eq!(
        listed,
        vec![
            Metric::Impressions,
            Metric::Reach,
            Metric::Clicks,
            Metric::Visits,
            Metric::Conversions,
            Metric::Spend
        ]
    );
    let spend = rows.iter().find(|r| r.metric == Metric::Spend).unwrap();
    assert_eq!(spend.plan, Some(dec("1000")));
    assert_eq!(spend.deviation.absolute, Some(dec("200")));
    let reach = rows.iter().find(|r| r.metric == Metric::Reach).unwrap();
    assert_eq!((reach.plan, reach.fact), (None, None));
    // Not comparable: no plan column.
    let linked = plan_check(Some("k"), true, None, &o);
    assert!(
        plan_fact_rows(&o, Some(&plan), &linked)
            .iter()
            .all(|r| r.plan.is_none())
    );
}

#[test]
fn plan_fact_deviation_card_metrics_by_kind() {
    let mut m = Metrics::new();
    m.insert(Metric::Opens, dec("5"));
    m.insert(Metric::Margin, dec("40"));
    assert_eq!(card_metrics(Tool::Email, &m), vec![Metric::Opens]);
    assert_eq!(
        card_metrics(Tool::VkContent, &m),
        vec![Metric::Impressions, Metric::Clicks, Metric::Opens]
    );
}

#[test]
fn plan_fact_deviation_observation_finance() {
    let o = obs("c", 1, 7, Some("1000"), Some("10"));
    let l1 = link("c", 1, 7, 1);
    let l2 = Link {
        revenue: Some(dec("10000")),
        ..link("c", 1, 7, 2)
    };
    let other = link("c", 8, 14, 3);
    let links = [&l1, &l2, &other];
    let chosen = observation_link(&o, &links).unwrap();
    assert_eq!(chosen.revenue, Some(dec("10000")));
    let f = observation_finance(&o, Some(chosen));
    assert_eq!(f.gross, Some(dec("5000")));
    assert_eq!(f.profit, Some(dec("4000")));
    assert_eq!(f.cpa, Some(dec("100")));
    assert_eq!(f.cac, Some(dec("250")));
    assert_eq!(f.roas, Some(dec("10")));
    assert_eq!(f.drr, Some(dec("0.1")));
    assert_eq!(f.romi, Some(dec("4")));
    // Orders that are not paid sales are not a CAC base; no margin → no profit or ROMI.
    let unpaid = Link {
        sales_definition: SalesDefinition::Orders,
        margin: None,
        ..link("c", 1, 7, 1)
    };
    let f = observation_finance(&o, Some(&unpaid));
    assert_eq!(
        (f.orders, f.cac, f.gross, f.profit, f.romi),
        (None, None, None, None, None)
    );
    assert_eq!(observation_finance(&o, None).cpa, Some(dec("100")));
}

#[test]
fn plan_fact_deviation_dynamics() {
    let now = obs("c", 15, 21, Some("1200"), Some("6"));
    let week1 = obs("c", 1, 7, Some("900"), Some("3"));
    let week2 = obs("c", 8, 14, Some("1000"), Some("4"));
    let longer = obs("c", 1, 14, Some("1"), Some("1"));
    let other = obs("x", 8, 14, Some("1"), Some("1"));
    let all = [&now, &week1, &week2, &longer, &other];
    let dy = dynamics(&now, &all).unwrap();
    assert_eq!((dy.period_start, dy.period_end), (d(8), d(14)));
    let spend = dy
        .metrics
        .iter()
        .find(|(m, _)| *m == Metric::Spend)
        .unwrap()
        .1;
    assert_eq!(spend.absolute, Some(dec("200")));
    assert_eq!(spend.relative, Some(dec("0.2")));
    assert!(dynamics(&week1, &all).is_none());
}

#[test]
fn plan_fact_deviation_totals() {
    let a = obs("a", 1, 7, Some("1000"), Some("10"));
    let b = obs("b", 1, 7, Some("500"), None);
    let c = obs("c", 8, 14, Some("300"), Some("3"));
    let la = link("a", 1, 7, 1);
    let lb = link("b", 1, 7, 1);
    let fa = observation_finance(&a, Some(&la));
    let fb = observation_finance(&b, Some(&lb));
    let fc = observation_finance(&c, None);
    let t = totals(&[(&a, fa), (&b, fb), (&c, fc)]);
    assert_eq!(t.len(), 2);
    let first = &t[0];
    let get = |m: Metric| first.metrics.iter().find(|(x, _)| *x == m).unwrap().1;
    assert_eq!(get(Metric::Spend), Some(dec("1500")));
    // One unknown part makes the sum unknown.
    assert_eq!(get(Metric::Conversions), None);
    assert_eq!(first.revenue, Some(dec("16000")));
    // Profits 3000 + 3500 over spend 1500.
    assert_eq!(first.profit, Some(dec("6500")));
    assert_eq!(first.romi, Some(dec("6500") / dec("1500")));
    assert_eq!(t[1].profit, None);
    assert_eq!(t[1].romi, None);
}
