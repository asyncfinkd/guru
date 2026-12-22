//! Reuse scoped Gate 4 evidence in Passport without treating company totals as product data.
use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{DateTime, NaiveDate, Utc};
use guru_db::evaluation::{EvaluationData, ImportRow};
use guru_db::evaluation_landings::Confirmation;
use guru_db::oauth_accounts::Account;
use guru_domain::evaluation_import::Metric as EvalMetric;
use guru_domain::metrika_landing::MetrikaLandingFact;
use guru_domain::passport_assessment::{self as assessment, Role, Slice, WebmasterDay};
use guru_domain::passport_metrics::{self as domain, Metric, Provider, Range, Timing};
use guru_domain::webmaster_landing::{DEVICE, LOCATION, REGION, WebmasterLandingImport};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use uuid::Uuid;

use super::evaluation_landings::{self, EvalLandingResult, Sources};

pub(super) struct Page<'a> {
    pub key: &'a str,
    pub url: &'a str,
    pub product: Option<Uuid>,
    pub goal: Option<&'a str>,
    pub timing: &'a Timing,
    pub today: NaiveDate,
}

pub(super) fn role(timing: &Timing, period: &Range, today: NaiveDate) -> Option<Role> {
    let within = |window: &Range| period.start >= window.start && period.end <= window.end;
    if let Some(before) = &timing.before
        && within(before)
    {
        return Some(if before == period {
            Role::Baseline
        } else {
            Role::Before
        });
    }
    if let Some(after) = &timing.after
        && within(after)
        && domain::date(&period.end).is_some_and(|end| end < today)
    {
        return Some(Role::After);
    }
    None
}

fn range(start: NaiveDate, end: NaiveDate) -> Range {
    Range {
        start: start.to_string(),
        end: end.to_string(),
    }
}

#[derive(Default)]
pub(super) struct Facts {
    pub slices: Vec<Slice>,
    pub last_success: HashMap<Provider, DateTime<Utc>>,
    pub direct_bound: bool,
}
impl Facts {
    pub fn success(&mut self, provider: Provider, at: DateTime<Utc>) {
        self.last_success
            .entry(provider)
            .and_modify(|previous| *previous = (*previous).max(at))
            .or_insert(at);
    }

    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        provider: Provider,
        role: Role,
        period: Range,
        complete: bool,
        currency: String,
        at: DateTime<Utc>,
        metrics: Vec<(Metric, f64)>,
    ) {
        self.success(provider, at);
        self.slices.push(Slice {
            provider,
            role,
            period,
            complete,
            currency,
            received_at: at.to_rfc3339(),
            metrics,
        });
    }
}

fn active(row: &ImportRow) -> bool {
    matches!(row.status.as_str(), "imported" | "updated")
}

pub(super) fn metrika(out: &mut Facts, page: &Page<'_>, imports: &[ImportRow], counter: &str) {
    for row in imports.iter().filter(|row| {
        row.source == "api"
            && row.tool.as_deref() == Some("yandex_metrika")
            && row.product_id == page.product
            && active(row)
    }) {
        let Some(fact) = row
            .meta
            .0
            .pointer("/evidence/metrika_landing")
            .cloned()
            .and_then(|v| serde_json::from_value::<MetrikaLandingFact>(v).ok())
        else {
            continue;
        };
        if fact.page_key != page.key
            || fact.url != page.url
            || fact.counter_id != counter
            || fact.end > fact.complete_through
        {
            continue;
        }
        out.success(Provider::Metrika, fact.checked_at);
        let period = range(fact.start, fact.end);
        let Some(role) = role(page.timing, &period, page.today) else {
            continue;
        };
        let mut metrics = vec![
            (Metric::Traffic, fact.visits as f64),
            (Metric::Visitors, fact.visitors as f64),
        ];
        if fact.goal_id.as_deref() == page.goal
            && page.goal.is_some()
            && let Some(target) = fact.target_visits
        {
            metrics.push((Metric::TargetVisits, target as f64));
            if fact.visits > 0 {
                metrics.push((
                    Metric::MetrikaConversion,
                    100.0 * target as f64 / fact.visits as f64,
                ))
            }
        }
        out.add(
            Provider::Metrika,
            role,
            period,
            true,
            String::new(),
            fact.checked_at,
            metrics,
        );
    }
}

pub(super) fn webmaster(
    out: &mut Facts,
    page: &Page<'_>,
    imports: &[ImportRow],
    account: &Account,
) {
    let mut daily: BTreeMap<NaiveDate, (DateTime<Utc>, WebmasterDay)> = BTreeMap::new();
    for row in imports.iter().filter(|row| {
        row.source == "api"
            && row.tool.as_deref() == Some("yandex_organic")
            && row.product_id == page.product
            && active(row)
    }) {
        let Some(fact) = row
            .meta
            .0
            .pointer("/evidence/webmaster_landing")
            .cloned()
            .and_then(|v| serde_json::from_value::<WebmasterLandingImport>(v).ok())
        else {
            continue;
        };
        if fact.page_key != page.key
            || guru_domain::metrika_landing::page_identity(&fact.url).as_deref() != Some(page.url)
            || fact.owner != account.account_id
            || Some(fact.host_id.as_str()) != account.resource_id.as_deref()
            || fact.device != DEVICE
            || fact.region != REGION
            || fact.location != LOCATION
        {
            continue;
        }
        if !fact.days.is_empty() {
            out.success(Provider::Webmaster, fact.checked_at)
        }
        for (date, day) in fact.days {
            if daily.get(&date).is_none_or(|(at, _)| *at < fact.checked_at) {
                daily.insert(
                    date,
                    (
                        fact.checked_at,
                        WebmasterDay {
                            date,
                            shows: day.impressions,
                            clicks: day.clicks,
                            position: day.position.and_then(|v| v.to_f64()),
                        },
                    ),
                );
            }
        }
    }
    for window in [page.timing.before.as_ref(), page.timing.after.as_ref()]
        .into_iter()
        .flatten()
    {
        let (Some(start), Some(end)) = (domain::date(&window.start), domain::date(&window.end))
        else {
            continue;
        };
        if start > end.min(page.today.pred_opt().unwrap_or(page.today)) {
            continue;
        }
        let days: Vec<_> = daily
            .range(start..=end.min(page.today.pred_opt().unwrap_or(page.today)))
            .map(|(_, value)| value)
            .collect();
        let mut runs = Vec::<Vec<&(DateTime<Utc>, WebmasterDay)>>::new();
        for day in days {
            if let Some(run) = runs.last_mut()
                && run
                    .last()
                    .is_some_and(|prev| prev.1.date.succ_opt() == Some(day.1.date))
            {
                run.push(day)
            } else {
                runs.push(vec![day])
            }
        }
        let Some(run) = runs
            .into_iter()
            .max_by_key(|run| (run.len(), run.first().map(|day| day.1.date)))
        else {
            continue;
        };
        let at = run.iter().map(|(at, _)| *at).max().unwrap();
        let days = run
            .into_iter()
            .map(|(_, day)| day.clone())
            .collect::<Vec<_>>();
        let Some(totals) = assessment::webmaster_totals(&days, window) else {
            continue;
        };
        let Some(role) = role(page.timing, &totals.period, page.today) else {
            continue;
        };
        out.add(
            Provider::Webmaster,
            role,
            totals.period,
            true,
            String::new(),
            at,
            totals.metrics,
        );
    }
}

pub(super) type PlacementHistory = BTreeMap<Uuid, Vec<Confirmation>>;
type DirectPeriod = (NaiveDate, NaiveDate, String);
type DirectAxis = (Uuid, String);
type DirectPeriodRows = BTreeMap<DirectAxis, (DateTime<Utc>, EvalLandingResult)>;

pub(super) fn direct(
    out: &mut Facts,
    page: &Page<'_>,
    data: &EvaluationData,
    account: &Account,
    history: &[(&str, PlacementHistory)],
) {
    // One result per campaign/placement/period. Overlapping aggregates are never added together.
    let mut expected = BTreeSet::new();
    let mut periods: BTreeMap<DirectPeriod, DirectPeriodRows> = BTreeMap::new();
    for (placement, links) in history {
        for campaign in data.campaigns.iter().filter(|campaign| {
            campaign.family == "yandex_direct"
                && account.resource_campaigns.contains(&campaign.external_id)
                && (account.resource_id.as_deref() == Some(&campaign.account_id)
                    || account
                        .resource_owner
                        .as_ref()
                        .is_some_and(|owner| owner.eq_ignore_ascii_case(&campaign.account_id)))
        }) {
            let Some(links) = links.get(&campaign.id) else {
                continue;
            };
            if !links.iter().any(|link| {
                link.page_key == page.key
                    && link.page_url == page.url
                    && link.product_id == page.product
            }) {
                continue;
            }
            let axis = (campaign.id, (*placement).to_owned());
            expected.insert(axis.clone());
            let Ok(sources) = Sources::for_report(data, campaign.id, placement, None) else {
                continue;
            };
            let imported = sources
                .reports
                .iter()
                .map(|report| (report.import.id, report.import.created_at))
                .collect::<BTreeMap<_, _>>();
            for result in evaluation_landings::results_by_report(&sources.reports, links) {
                if result.page_url != page.url
                    || result.product_id != page.product
                    || page.product.is_none() && result.page_key.as_deref() != Some(page.key)
                {
                    continue;
                }
                let Some(&at) = imported.get(&result.report_id) else {
                    continue;
                };
                out.success(Provider::Direct, at);
                let period = range(result.period_start, result.period_end);
                if role(page.timing, &period, page.today).is_none() {
                    continue;
                }
                if result.currency.is_empty() {
                    continue;
                }
                let rows = periods
                    .entry((
                        result.period_start,
                        result.period_end,
                        result.currency.clone(),
                    ))
                    .or_default();
                if rows.get(&axis).is_none_or(|(old, _)| *old < at) {
                    rows.insert(axis.clone(), (at, result));
                }
            }
        }
    }
    out.direct_bound = !expected.is_empty();
    for ((start, end, currency), rows) in periods {
        let period = range(start, end);
        let Some(role) = role(page.timing, &period, page.today) else {
            continue;
        };
        let at = rows.values().map(|(at, _)| *at).max().unwrap();
        let mut complete = expected.iter().all(|axis| rows.contains_key(axis))
            && rows.values().all(|(_, result)| result.complete_scope)
            && assessment::direct_mature(end, page.today);
        let mut total = |metric, read: fn(&EvalLandingResult) -> Option<Decimal>| {
            let known = rows
                .values()
                .filter_map(|(_, result)| {
                    read(result)
                        .filter(|v| *v >= Decimal::ZERO && !result.incomplete.contains(&metric))
                })
                .collect::<Vec<_>>();
            if known.len() != rows.len() {
                complete = false;
            }
            if known.is_empty() {
                return None;
            }
            known
                .into_iter()
                .try_fold(Decimal::ZERO, |sum, value| sum.checked_add(value))
                .and_then(|value| value.to_f64())
        };
        let impressions = total(EvalMetric::Impressions, |r| r.impressions);
        let clicks = total(EvalMetric::Clicks, |r| r.clicks);
        let spend = total(EvalMetric::Spend, |r| r.spend);
        let mut metrics = [
            (Metric::Impressions, impressions),
            (Metric::Clicks, clicks),
            (Metric::Cost, spend),
        ]
        .into_iter()
        .filter_map(|(metric, value)| Some((metric, value?)))
        .collect::<Vec<_>>();
        if rows.values().all(|(_, result)| {
            result.impressions.is_some()
                && result.clicks.is_some()
                && !result.incomplete.contains(&EvalMetric::Impressions)
                && !result.incomplete.contains(&EvalMetric::Clicks)
        }) && let (Some(i), Some(c)) = (impressions, clicks)
            && i > 0.0
        {
            metrics.push((Metric::Ctr, 100.0 * c / i));
        }
        if !metrics.is_empty() {
            out.add(
                Provider::Direct,
                role,
                period,
                complete,
                currency,
                at,
                metrics,
            );
        }
    }
    // A total can be assembled from complete, disjoint daily observations, never a clipped
    // multi-day total. Keep the original report observations and dates intact.
    if let Some(plan) = assessment::fetch_plan(page.timing, page.today) {
        let mut wanted = vec![plan.baseline.clone(), plan.current.clone()];
        if let Some(through) = domain::date(&plan.current.end)
            && let Some((before, _)) = plan.pair(through)
            && before != plan.baseline
        {
            wanted.push(before);
        }
        for period in wanted {
            if let Some(slice) = direct_daily_slice(&out.slices, &period, page) {
                out.slices.push(slice);
            }
        }
    }
}

fn direct_daily_slice(slices: &[Slice], period: &Range, page: &Page<'_>) -> Option<Slice> {
    let (start, end) = (domain::date(&period.start)?, domain::date(&period.end)?);
    if slices.iter().any(|slice| {
        slice.provider == Provider::Direct && slice.complete && &slice.period == period
    }) {
        return None;
    }
    let mut currency = None;
    let mut received_at = String::new();
    let mut totals = [Decimal::ZERO; 3];
    let mut day = start;
    while day <= end {
        let day_text = day.to_string();
        let mut candidates = slices.iter().filter(|s| {
            s.provider == Provider::Direct
                && s.complete
                && s.period.start == day_text
                && s.period.end == day_text
        });
        let first = candidates.next()?;
        if candidates.any(|s| s.currency != first.currency || s.metrics != first.metrics)
            || currency.is_some_and(|c| c != first.currency)
        {
            return None;
        }
        currency = Some(first.currency.as_str());
        received_at = received_at.max(first.received_at.clone());
        for (total, metric) in
            totals
                .iter_mut()
                .zip([Metric::Impressions, Metric::Clicks, Metric::Cost])
        {
            let value = first.metrics.iter().find(|(m, _)| *m == metric)?.1;
            *total = total.checked_add(Decimal::try_from(value).ok()?)?;
        }
        day = day.succ_opt()?;
    }
    let [impressions, clicks, cost] = [
        totals[0].to_f64()?,
        totals[1].to_f64()?,
        totals[2].to_f64()?,
    ];
    let mut metrics = vec![
        (Metric::Impressions, impressions),
        (Metric::Clicks, clicks),
        (Metric::Cost, cost),
    ];
    if impressions > 0.0 {
        metrics.push((Metric::Ctr, 100.0 * clicks / impressions));
    }
    Some(Slice {
        provider: Provider::Direct,
        role: role(page.timing, period, page.today)?,
        period: period.clone(),
        complete: true,
        currency: currency?.to_owned(),
        received_at,
        metrics,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_direct_facts_are_reused_without_clipping_or_double_counting() {
        let today = domain::date("2026-12-22").unwrap();
        let timing = domain::plan(
            &domain::Settings {
                change: "2026-12-06".into(),
                from: "2026-11-13".into(),
                after: "2026-12-07".into(),
                duration: domain::PeriodLength::Custom,
                custom: "23".into(),
                ..Default::default()
            },
            today,
        );
        let page = Page {
            key: "product:test",
            url: "https://example.com/product",
            product: None,
            goal: None,
            timing: &timing,
            today,
        };
        let make = |start: &str, end: &str, complete| Slice {
            provider: Provider::Direct,
            role: Role::After,
            period: Range {
                start: start.into(),
                end: end.into(),
            },
            complete,
            currency: "RUB".into(),
            received_at: "2026-12-22T00:00:00Z".into(),
            metrics: vec![
                (Metric::Impressions, 100.0),
                (Metric::Clicks, 10.0),
                (Metric::Cost, 12.5),
            ],
        };
        let wanted = Range {
            start: "2026-12-07".into(),
            end: "2026-12-08".into(),
        };
        let mut slices = vec![
            make("2026-12-05", "2026-12-08", true),
            make("2026-12-07", "2026-12-07", true),
        ];
        assert!(direct_daily_slice(&slices, &wanted, &page).is_none());
        slices.push(make("2026-12-08", "2026-12-08", false));
        assert!(direct_daily_slice(&slices, &wanted, &page).is_none());
        slices.push(make("2026-12-08", "2026-12-08", true));
        let sum = direct_daily_slice(&slices, &wanted, &page).unwrap();
        assert_eq!(
            sum.metrics,
            vec![
                (Metric::Impressions, 200.0),
                (Metric::Clicks, 20.0),
                (Metric::Cost, 25.0),
                (Metric::Ctr, 10.0)
            ]
        );
        slices.push(sum);
        assert!(direct_daily_slice(&slices, &wanted, &page).is_none());
    }
}
