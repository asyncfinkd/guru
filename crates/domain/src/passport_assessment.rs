//! Project passport «Показатели проекта» with data (docs/domain/01-gates-0-2.md «Project passport · Показатели
//! проекта» → «Facts and dynamics»): which windows the passport fetch reads, which fetched slices may be compared,
//! the change of a pair, the coverage of a scope and its status (legacy `GuruPassportPeriods.windows/pair/within`,
//! `guruPassportV7Comparison`, `guruPassportMeasureDelta`, `guruPassportV7ScopeModel`, `directCampaignTotals`).

use std::collections::HashSet;

use chrono::{DateTime, Datelike, Duration as Days, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::passport_metrics::{Metric, Provider, Range, Row, SourceStates, Status, Timing, date};

/// How a metric is shown and which way is better (legacy `GURU_PASSPORT_V7_ROWS` kind).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportMetricKind)]
pub enum Kind {
    Count,
    /// `%`; a change is in «п. п.».
    Pct,
    /// In the fact's currency (`₽` for RUB).
    Money,
    /// «поз.».
    Position,
    /// Seconds.
    Duration,
}

pub fn kind(m: Metric) -> Kind {
    use Metric as M;
    match m {
        M::OrganicCtr
        | M::Ctr
        | M::Conversion
        | M::MetrikaConversion
        | M::Romi
        | M::Drr
        | M::BounceRate => Kind::Pct,
        M::Cost | M::Cpl | M::Cpa | M::Revenue | M::Profit | M::AverageCheck => Kind::Money,
        M::OrganicPosition => Kind::Position,
        M::VisitDuration => Kind::Duration,
        _ => Kind::Count,
    }
}

/// `Some(1)`: growth is better, `Some(-1)`: a fall is better, `Some(0)`: depends on the goal, `None`: a volume.
pub fn direction(m: Metric) -> Option<i8> {
    use Metric as M;
    match m {
        M::Traffic
        | M::Visitors
        | M::Pageviews
        | M::PageUsers
        | M::OrganicImpressions
        | M::OrganicClicks
        | M::Impressions
        | M::Clicks => None,
        M::OrganicPosition | M::Cpl | M::Cpa | M::Drr | M::BounceRate => Some(-1),
        M::Cost | M::AverageCheck | M::VisitDepth | M::VisitDuration => Some(0),
        _ => Some(1),
    }
}

/// The ratio metrics and their denominators (legacy `GURU_PASSPORT_ZERO_BASE`).
fn denominator(m: Metric) -> Option<Metric> {
    use Metric as M;
    Some(match m {
        M::Ctr => M::Impressions,
        M::OrganicCtr | M::OrganicPosition => M::OrganicImpressions,
        M::MetrikaConversion | M::BounceRate | M::VisitDepth | M::VisitDuration | M::Conversion => {
            M::Traffic
        }
        M::AverageCheck => M::Orders,
        M::Cpl => M::LeadsTotal,
        M::Cpa => M::Leads,
        M::Romi => M::Cost,
        M::Drr => M::Revenue,
        _ => return None,
    })
}

/// The role of a fetched slice: the whole baseline, the baseline days paired with the available evaluation days,
/// or those evaluation days.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportFactRole)]
pub enum Role {
    Baseline,
    Before,
    After,
}

impl Role {
    pub fn key(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Before => "before",
            Self::After => "after",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Baseline, Self::Before, Self::After]
            .into_iter()
            .find(|r| r.key() == value)
    }
}

/// One stored slice of a source: the totals of one period.
#[derive(Debug, Clone, PartialEq)]
pub struct Slice {
    pub provider: Provider,
    pub role: Role,
    pub period: Range,
    /// Not sampled, not partial.
    pub complete: bool,
    pub currency: String,
    /// RFC 3339.
    pub received_at: String,
    pub metrics: Vec<(Metric, f64)>,
}

/// One value shown in a cell.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[schema(as = PassportFact)]
pub struct Fact {
    pub value: f64,
    pub period: Range,
    pub provider: Provider,
    /// «Неполный срез».
    pub partial: bool,
    /// ISO code (`RUB`) for money; empty otherwise.
    pub currency: String,
    /// When the slice was received (RFC 3339).
    pub received_at: String,
}

/// The headline of «Динамика».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportChangeHeadline)]
pub enum Headline {
    /// «Без изменений» (zero base, no change).
    Unchanged,
    /// The relative change in %.
    Percent,
    /// «Не рассчитано» (non-positive base).
    NotCalculated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportTrend)]
pub enum Trend {
    /// «Рост».
    Rise,
    /// «Снижение».
    Fall,
    /// «Не изменился».
    Same,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportTone)]
pub enum Tone {
    Good,
    Bad,
    Neutral,
}

/// A compared pair.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[schema(as = PassportChange)]
pub struct Change {
    /// Days compared.
    pub n: i64,
    /// Current − baseline (percentage points for `%` rows).
    pub change: f64,
    /// Relative change in %, when the base is positive.
    pub relative: Option<f64>,
    pub headline: Headline,
    pub trend: Trend,
    pub tone: Tone,
}

/// Why a pair is not compared, or a note under a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportCompareWhy)]
pub enum CompareWhy {
    /// «Нет пары данных».
    NoPair,
    /// «Периоды не подтверждены».
    NotPlanned,
    /// «Неполный срез».
    Partial,
    /// «Фактические срезы за другие даты».
    OtherDates,
    /// «Различаются источники, охват или методика».
    Incomparable,
    /// «Полнота сопоставимых периодов не подтверждена источником».
    Unconfirmed,
    /// «Процент не определяется при неположительной базе».
    ZeroBase,
    /// «Изменение объёма».
    Volume,
    /// «Оценка зависит от цели».
    DependsOnGoal,
    /// «Знаменатель равен нулю».
    ZeroDenominator,
}

fn shift(d: NaiveDate, n: i64) -> NaiveDate {
    d.checked_add_signed(Days::days(n)).unwrap_or(d)
}

fn text(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

fn bounds(r: &Range) -> Option<(NaiveDate, NaiveDate)> {
    let (s, e) = (date(&r.start)?, date(&r.end)?);
    (s <= e).then_some((s, e))
}

/// Days in a range, 0 when invalid.
pub fn length(r: &Range) -> i64 {
    bounds(r).map_or(0, |(s, e)| (e - s).num_days() + 1)
}

fn range(s: NaiveDate, e: NaiveDate) -> Range {
    Range {
        start: text(s),
        end: text(e),
    }
}

/// The windows available on `today`: the whole baseline and the evaluation days up to yesterday; `None` before the
/// evaluation starts or without confirmed periods (legacy `GuruPassportPeriods.windows`).
pub fn windows(t: &Timing, today: NaiveDate) -> Option<(Range, Range)> {
    if !t.planned {
        return None;
    }
    let before = t.before.clone()?;
    let (start, end) = bounds(t.after.as_ref()?)?;
    if start >= today {
        return None;
    }
    let end = if end < today { end } else { shift(today, -1) };
    Some((before, range(start, end)))
}

/// The last `d` baseline days and the first `d` evaluation days through `through` (legacy
/// `GuruPassportPeriods.pair`).
pub fn pair(before: &Range, current: &Range, through: NaiveDate) -> Option<(Range, Range)> {
    let (_, before_end) = bounds(before)?;
    let (start, end) = bounds(current)?;
    if through > end || through < start {
        return None;
    }
    let days = (through - start).num_days() + 1;
    if days > length(before) {
        return None;
    }
    Some((
        range(shift(before_end, 1 - days), before_end),
        range(start, through),
    ))
}

/// A before-side slice ends with the baseline; an after-side one starts with the evaluation (legacy `within`).
fn within(t: &Timing, after: bool, period: &Range) -> bool {
    let (Some(b), Some(a)) = (t.before.as_ref(), t.after.as_ref()) else {
        return false;
    };
    if length(period) == 0 {
        return false;
    }
    if after {
        period.start == a.start && period.end <= a.end
    } else {
        period.start >= b.start && period.end == b.end
    }
}

/// The fetch plan of a source on `today`: the whole baseline, the available evaluation days, and — once the
/// source says how far its data is complete (`through`) — the comparable pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchPlan {
    pub baseline: Range,
    pub current: Range,
}

pub fn fetch_plan(t: &Timing, today: NaiveDate) -> Option<FetchPlan> {
    windows(t, today).map(|(baseline, current)| FetchPlan { baseline, current })
}

impl FetchPlan {
    /// The pair to store for a source complete through `through` (the end of the available days at most).
    pub fn pair(&self, through: NaiveDate) -> Option<(Range, Range)> {
        let (_, end) = bounds(&self.current)?;
        pair(&self.baseline, &self.current, through.min(end))
    }
}

/// The last complete day of a Metrika answer: its `data_lag` (seconds) back from now, in the counter's zone, minus
/// the partly processed day (legacy `metrikaThrough`).
pub fn metrika_through(
    lag_seconds: i64,
    now: DateTime<Utc>,
    zone: chrono_tz::Tz,
) -> Option<NaiveDate> {
    if !(0..=550 * 86_400).contains(&lag_seconds) {
        return None;
    }
    let at = now - Days::seconds(lag_seconds);
    Some(shift(at.with_timezone(&zone).date_naive(), -1))
}

/// Direct statistics older than three years (from the first of the month) are refused.
pub fn direct_oldest(today: NaiveDate) -> NaiveDate {
    NaiveDate::from_ymd_opt(today.year() - 3, today.month(), 1).unwrap_or(today)
}

/// Direct settles the three closed days before yesterday: a period ending on or before `today − 4` is mature.
pub fn direct_mature(period_end: NaiveDate, today: NaiveDate) -> bool {
    period_end <= shift(today, -4)
}

/// The totals of a `CAMPAIGN_PERFORMANCE_REPORT` TSV (no title, no summary) of the project campaigns: fields
/// `CampaignId, Impressions, Clicks, Cost` (+ `ClientLogin` for a managed advertiser). Cost is summed in kopecks.
/// While the period is not mature a missing campaign or an all-zero report is `direct_statistics_settling`.
pub fn direct_campaign_totals(
    tsv: &str,
    selected: &[String],
    client_login: Option<&str>,
    mature: bool,
) -> Result<Vec<(Metric, f64)>, &'static str> {
    let mut lines = tsv.trim_start_matches('\u{feff}').trim_end().lines();
    let mut fields = vec!["CampaignId", "Impressions", "Clicks", "Cost"];
    if client_login.is_some() {
        fields.push("ClientLogin");
    }
    if lines.next() != Some(fields.join("\t").as_str()) {
        return Err("api_schema");
    }
    let selected: HashSet<&str> = selected.iter().map(String::as_str).collect();
    let mut seen = HashSet::new();
    let (mut shows, mut clicks, mut cents) = (0u64, 0u64, 0u64);
    for line in lines {
        let row: Vec<&str> = line.split('\t').collect();
        if row.len() != fields.len() || !selected.contains(row[0]) || !seen.insert(row[0]) {
            return Err("api_schema");
        }
        if let Some(login) = client_login
            && !row[4].eq_ignore_ascii_case(login)
        {
            return Err("api_schema");
        }
        if row[1..4].contains(&"--") {
            return Err("partial_statistics");
        }
        let int = |s: &str| -> Result<u64, &'static str> {
            if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
                return Err("api_schema");
            }
            s.parse().map_err(|_| "api_schema")
        };
        let money = {
            let (whole, frac) = row[3].split_once('.').unwrap_or((row[3], ""));
            if frac.len() > 2 || !frac.bytes().all(|b| b.is_ascii_digit()) {
                return Err("api_schema");
            }
            int(whole)? * 100
                + format!("{frac:0<2}")
                    .parse::<u64>()
                    .map_err(|_| "api_schema")?
        };
        shows += int(row[1])?;
        clicks += int(row[2])?;
        cents += money;
    }
    if !mature && (seen.len() != selected.len() || shows + clicks + cents == 0) {
        return Err("direct_statistics_settling");
    }
    let mut out = vec![
        (Metric::Impressions, shows as f64),
        (Metric::Clicks, clicks as f64),
        (Metric::Cost, cents as f64 / 100.0),
    ];
    if shows > 0 {
        out.push((Metric::Ctr, 100.0 * clicks as f64 / shows as f64));
    }
    Ok(out)
}

/// The company Metrika values of a slice (legacy `siteDataset`): visits and users; with a confirmed goal also its
/// target visits, reaches and the conversion = 100 · target visits / visits (visits > 0).
pub fn metrika_metrics(visits: f64, users: f64, goal: Option<(f64, f64)>) -> Vec<(Metric, f64)> {
    let mut out = vec![(Metric::Traffic, visits), (Metric::Visitors, users)];
    if let Some((target, reaches)) = goal {
        out.push((Metric::TargetVisits, target));
        out.push((Metric::GoalReaches, reaches));
        if visits > 0.0 {
            out.push((Metric::MetrikaConversion, 100.0 * target / visits));
        }
    }
    out
}

/// The metrics read with a Metrika goal: they count only for the goal they were read with.
pub fn goal_metric(m: Metric) -> bool {
    matches!(
        m,
        Metric::TargetVisits | Metric::GoalReaches | Metric::MetrikaConversion
    )
}

/// One day of the Webmaster search-query history: shows, clicks and the average show position.
#[derive(Debug, Clone, PartialEq)]
pub struct WebmasterDay {
    pub date: NaiveDate,
    pub shows: u64,
    pub clicks: u64,
    pub position: Option<f64>,
}

/// The days of a `search-queries/all/history` answer (`indicators.TOTAL_SHOWS / TOTAL_CLICKS / AVG_SHOW_POSITION`)
/// inside `period` that have both shows and clicks, sorted (legacy `webmasterHistory` collect). A repeated day, a
/// non-integer count, a negative position or more clicks than shows is `api_schema`.
pub fn webmaster_days(
    raw: &serde_json::Value,
    period: &Range,
) -> Result<Vec<WebmasterDay>, &'static str> {
    use std::collections::BTreeMap;
    let source = raw
        .get("indicators")
        .filter(|v| v.is_object())
        .ok_or("api_schema")?;
    let (start, end) = bounds(period).ok_or("invalid_period")?;
    let collect = |key: &str, count: bool| -> Result<BTreeMap<NaiveDate, f64>, &'static str> {
        let mut map = BTreeMap::new();
        let Some(rows) = source.get(key).and_then(|v| v.as_array()) else {
            return Ok(map);
        };
        for row in rows {
            let Some(dt) = row
                .get("date")
                .and_then(|d| d.as_str())
                .filter(|d| d.len() < 48)
                .and_then(|d| d.get(..10))
                .and_then(date)
            else {
                continue;
            };
            if dt < start || dt > end {
                continue;
            }
            let value = row.get("value").and_then(|v| v.as_f64());
            let valid = value.is_some_and(|v| {
                v.is_finite()
                    && v >= 0.0
                    && (!count || (v.fract() == 0.0 && v <= 9_007_199_254_740_991.0))
            });
            if !valid || map.contains_key(&dt) {
                return Err("api_schema");
            }
            map.insert(dt, value.unwrap_or_default());
        }
        Ok(map)
    };
    let shows = collect("TOTAL_SHOWS", true)?;
    let clicks = collect("TOTAL_CLICKS", true)?;
    let positions = collect("AVG_SHOW_POSITION", false)?;
    let mut days = Vec::new();
    for (dt, s) in &shows {
        let Some(c) = clicks.get(dt) else { continue };
        if c > s {
            return Err("api_schema");
        }
        days.push(WebmasterDay {
            date: *dt,
            shows: *s as u64,
            clicks: *c as u64,
            position: positions.get(dt).copied(),
        });
    }
    Ok(days)
}

/// The last day of the unbroken run of days from the period start (legacy `webmasterPrefix`): Webmaster lags a few
/// days, so the evaluation side is read only as far as its data goes.
pub fn webmaster_prefix(days: &[WebmasterDay], period: &Range) -> Option<NaiveDate> {
    let (mut at, end) = bounds(period)?;
    let mut last = None;
    for d in days {
        if at > end || d.date != at {
            break;
        }
        last = Some(at);
        at = shift(at, 1);
    }
    last
}

/// The organic totals of a Webmaster history slice.
#[derive(Debug, Clone, PartialEq)]
pub struct WebmasterTotals {
    /// The days the answer covers (may be shorter than asked).
    pub period: Range,
    /// The covered days are the asked period.
    pub complete: bool,
    pub metrics: Vec<(Metric, f64)>,
}

/// The totals over `period` (legacy `webmasterHistory`): shows and clicks summed; CTR = clicks / shows; the average
/// position weighted by shows, only when every day with shows has a position ≥ 1. No days, or a missing day inside
/// the covered run (never counted as zero), → `None`.
pub fn webmaster_totals(days: &[WebmasterDay], period: &Range) -> Option<WebmasterTotals> {
    let (start, end) = bounds(period)?;
    let days: Vec<&WebmasterDay> = days
        .iter()
        .filter(|d| d.date >= start && d.date <= end)
        .collect();
    let (first, last) = (days.first()?.date, days.last()?.date);
    if (last - first).num_days() + 1 != days.len() as i64 {
        return None;
    }
    let shows: u64 = days.iter().map(|d| d.shows).sum();
    let clicks: u64 = days.iter().map(|d| d.clicks).sum();
    let mut metrics = vec![
        (Metric::OrganicImpressions, shows as f64),
        (Metric::OrganicClicks, clicks as f64),
    ];
    if shows > 0 {
        metrics.push((Metric::OrganicCtr, 100.0 * clicks as f64 / shows as f64));
        if days
            .iter()
            .all(|d| d.shows == 0 || d.position.is_some_and(|p| p >= 1.0))
        {
            let weighted: f64 = days
                .iter()
                .map(|d| d.position.unwrap_or(0.0) * d.shows as f64)
                .sum();
            metrics.push((Metric::OrganicPosition, weighted / shows as f64));
        }
    }
    Some(WebmasterTotals {
        period: range(first, last),
        complete: first == start && last == end,
        metrics,
    })
}

/// The host of the project site (`https://shop.ru/` → `shop.ru`), for the Metrika `startURLDomain` filter.
pub fn site_host(target: &str) -> Option<String> {
    url::Url::parse(target)
        .ok()?
        .host_str()
        .map(str::to_ascii_lowercase)
}

/// A counter time zone (`Europe/Moscow`).
pub fn zone(name: &str) -> Option<chrono_tz::Tz> {
    name.parse().ok()
}

/// A stable Direct report name for one request (legacy `GURU_C_` + hash): Direct caches reports by name, so the
/// same parameters reuse the report being built and other parameters get another name. FNV-1a, 64 bits.
pub fn direct_report_name(parts: &[&str]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for b in part.bytes().chain([0x1f]) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    format!("GURU_C_{h:016x}")
}

/// The change of a pair that may be compared (legacy `guruPassportMeasureDelta`): equal lengths, the baseline
/// before the evaluation, one source and one currency.
fn delta(left: &Fact, right: &Fact) -> Option<f64> {
    let (Some((_, le)), Some((rs, _))) = (bounds(&left.period), bounds(&right.period)) else {
        return None;
    };
    let n = length(&left.period);
    (n > 0
        && n == length(&right.period)
        && le < rs
        && left.provider == right.provider
        && left.currency == right.currency
        && left.value.is_finite()
        && right.value.is_finite())
    .then_some(right.value - left.value)
}

/// «Динамика» of a pair (legacy `guruPassportV7Comparison`).
pub fn compare(
    metric: Metric,
    left: Option<&Fact>,
    right: Option<&Fact>,
    t: &Timing,
    today: NaiveDate,
) -> (Option<Change>, Option<CompareWhy>) {
    let (Some(left), Some(right)) = (left, right) else {
        return (None, Some(CompareWhy::NoPair));
    };
    if !t.planned {
        return (None, Some(CompareWhy::NotPlanned));
    }
    if left.partial || right.partial {
        return (None, Some(CompareWhy::Partial));
    }
    let expected = windows(t, today).and_then(|(b, c)| {
        let (_, through) = bounds(&right.period)?;
        pair(&b, &c, through)
    });
    let n = length(&right.period);
    match expected {
        Some((b, c)) if n > 0 && c == right.period && b == left.period => {}
        _ => return (None, Some(CompareWhy::OtherDates)),
    }
    let Some(raw) = delta(left, right) else {
        return (None, Some(CompareWhy::Incomparable));
    };
    let d = (raw * 1e8).round() / 1e8;
    let dir = direction(metric);
    let headline = if d == 0.0 && left.value == 0.0 {
        Headline::Unchanged
    } else if left.value > 0.0 {
        Headline::Percent
    } else {
        Headline::NotCalculated
    };
    let tone = match dir {
        Some(dir) if dir != 0 && d != 0.0 => {
            if d * f64::from(dir) > 0.0 {
                Tone::Good
            } else {
                Tone::Bad
            }
        }
        _ => Tone::Neutral,
    };
    let why = if left.value <= 0.0 && d != 0.0 {
        Some(CompareWhy::ZeroBase)
    } else if dir.is_none() {
        Some(CompareWhy::Volume)
    } else if dir == Some(0) && d != 0.0 {
        Some(CompareWhy::DependsOnGoal)
    } else {
        None
    };
    let change = Change {
        n,
        change: d,
        relative: (left.value > 0.0).then_some(d / left.value * 100.0),
        headline,
        trend: if d > 0.0 {
            Trend::Rise
        } else if d < 0.0 {
            Trend::Fall
        } else {
            Trend::Same
        },
        tone,
    };
    (Some(change), why)
}

/// What a scope shows above its rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assessed {
    /// «Данные получены за N из E прошедших дней»: the longest compared run of a tracked metric.
    pub covered: i64,
    pub status: Status,
    /// The column periods of the compared run (`None` → the planned periods).
    pub display_before: Option<Range>,
    pub display_after: Option<Range>,
}

fn fact(slice: &Slice, value: f64) -> Fact {
    Fact {
        value,
        period: slice.period.clone(),
        provider: slice.provider,
        partial: !slice.complete,
        currency: slice.currency.clone(),
        received_at: slice.received_at.clone(),
    }
}

/// Places the fetched slices into the rows and derives coverage and status (legacy `guruPassportV7ScopeModel`).
/// `page` scopes track the entry-page metrics; Direct is tracked only on the company scope.
pub fn assess(
    rows: &mut [Row],
    t: &Timing,
    today: NaiveDate,
    slices: &[Slice],
    goal: bool,
    sources: &SourceStates,
    page: bool,
) -> Assessed {
    for row in rows.iter_mut() {
        let goal_metric = matches!(
            row.metric,
            Metric::TargetVisits | Metric::GoalReaches | Metric::MetrikaConversion
        );
        if goal_metric && !goal {
            continue;
        }
        let mut candidates: Vec<(&Slice, f64)> = slices
            .iter()
            .filter(|s| match (row.provider, s.provider) {
                (Provider::Business, Provider::Business) => true,
                (Provider::Calculated, Provider::Business) => {
                    matches!(row.metric, Metric::Romi | Metric::Drr)
                }
                (Provider::Business, _) => false,
                (_, provider) => sources.of(provider).is_some_and(|st| st.connected),
            })
            .filter_map(|s| {
                s.metrics
                    .iter()
                    .find(|(m, v)| *m == row.metric && v.is_finite())
                    .map(|(_, v)| (s, *v))
            })
            .collect();
        candidates.sort_by(|(a, _), (b, _)| {
            b.period
                .end
                .cmp(&a.period.end)
                .then(b.complete.cmp(&a.complete))
                .then_with(|| {
                    if page {
                        a.period.start.cmp(&b.period.start)
                    } else {
                        std::cmp::Ordering::Equal
                    }
                })
                .then(b.received_at.cmp(&a.received_at))
        });
        let after: Vec<Fact> = candidates
            .iter()
            .filter(|(s, _)| s.role == Role::After)
            .map(|(s, v)| fact(s, *v))
            .collect();
        let before: Vec<Fact> = candidates
            .iter()
            .filter(|(s, _)| s.role != Role::After)
            .map(|(s, v)| fact(s, *v))
            .collect();
        let paired = after.iter().find_map(|r| {
            before
                .iter()
                .find(|l| compare(row.metric, Some(l), Some(r), t, today).0.is_some())
                .map(|l| (l.clone(), r.clone()))
        });
        let left = paired.as_ref().map(|p| p.0.clone()).or_else(|| {
            before
                .iter()
                .find(|f| Some(&f.period) == t.before.as_ref())
                .or(before.first())
                .cloned()
        });
        let right = paired
            .as_ref()
            .map(|p| p.1.clone())
            .or_else(|| after.first().cloned());
        let (change, why) = match (&left, &right) {
            (Some(l), Some(r)) if paired.is_none() && t.planned => (
                None,
                Some(if l.partial || r.partial {
                    CompareWhy::Partial
                } else {
                    CompareWhy::Unconfirmed
                }),
            ),
            _ => compare(row.metric, left.as_ref(), right.as_ref(), t, today),
        };
        if left.is_some() || right.is_some() {
            row.left = left;
            row.right = right;
            row.change = change;
            row.compare_why = why;
        }
    }
    // A ratio over a zero denominator is «Не рассчитано» (legacy `GURU_PASSPORT_ZERO_BASE`).
    let snapshot: Vec<(Metric, Option<Fact>, Option<Fact>)> = rows
        .iter()
        .map(|r| (r.metric, r.left.clone(), r.right.clone()))
        .collect();
    for row in rows.iter_mut() {
        let goal_metric = matches!(
            row.metric,
            Metric::TargetVisits | Metric::GoalReaches | Metric::MetrikaConversion
        );
        let Some(den) = denominator(row.metric) else {
            continue;
        };
        let Some((_, dl, dr)) = snapshot.iter().find(|(m, _, _)| *m == den) else {
            continue;
        };
        if goal_metric && !goal {
            continue;
        }
        for (after, base) in [(false, dl), (true, dr)] {
            let Some(base) = base else { continue };
            let ratio = if after { &row.right } else { &row.left };
            if base.value == 0.0
                && !base.partial
                && ratio.as_ref().is_none_or(|r| r.period == base.period)
                && (!t.planned || within(t, after, &base.period))
            {
                if after {
                    row.right = None;
                    row.right_missing = true;
                } else {
                    row.left = None;
                    row.left_missing = true;
                }
                row.change = None;
                row.compare_why = Some(CompareWhy::ZeroDenominator);
            }
        }
    }
    for row in rows.iter_mut() {
        if row.left.is_some() && row.right.is_some() || row.left_missing || row.right_missing {
            row.why = None;
        } else if row.left.is_some() || row.right.is_some() {
            // A lone side explains itself like an empty row (legacy: the phase wins over «Нет пары данных»).
            row.compare_why = None;
        }
    }
    let mut tracked: Vec<Metric> = if page {
        vec![
            Metric::Traffic,
            Metric::Visitors,
            Metric::Pageviews,
            Metric::PageUsers,
            Metric::OrganicImpressions,
            Metric::OrganicClicks,
        ]
    } else {
        vec![
            Metric::Traffic,
            Metric::Visitors,
            Metric::OrganicImpressions,
            Metric::OrganicClicks,
        ]
    };
    let provider = |m: Metric| rows.iter().find(|r| r.metric == m).map(|r| r.provider);
    tracked.retain(|m| {
        provider(*m)
            .and_then(|p| sources.of(p))
            .is_some_and(|s| s.connected)
    });
    let direct = sources.direct.connected;
    if direct {
        tracked.extend([Metric::Impressions, Metric::Clicks]);
    }
    let n_of = |m: Metric| {
        rows.iter()
            .find(|r| r.metric == m)
            .and_then(|r| r.change.as_ref())
            .map_or(0, |c| c.n)
    };
    let lengths: Vec<i64> = tracked.iter().map(|m| n_of(*m)).collect();
    let compared = lengths.iter().copied().max().unwrap_or(0);
    // Page reports can arrive for only one side. Show the actually available days without
    // inventing a comparison or assigning a company-level total to the page.
    let covered = if page {
        rows.iter()
            .filter(|row| tracked.contains(&row.metric))
            .filter_map(|row| row.right.as_ref())
            .filter(|fact| {
                bounds(&fact.period)
                    .zip(t.after.as_ref().and_then(bounds))
                    .is_some_and(|((start, end), (from, to))| {
                        start >= from && end <= to && end < today
                    })
            })
            .map(|fact| length(&fact.period))
            .max()
            .unwrap_or(0)
            .max(compared)
    } else {
        compared
    };
    let fetching = [&sources.metrika, &sources.webmaster, &sources.direct]
        .iter()
        .any(|s| s.connected && s.fetching);
    let status = if t.planned
        && t.elapsed == t.n
        && !lengths.is_empty()
        && lengths.iter().all(|n| *n == t.n)
    {
        Status::Final
    } else if t.planned && fetching {
        Status::Fetching
    } else if t.planned && t.elapsed > 0 && tracked.is_empty() {
        Status::NoSources
    } else if t.planned
        && t.elapsed == t.n
        && (page && covered > 0
            || direct && n_of(Metric::Impressions) == t.n && n_of(Metric::Clicks) == t.n)
    {
        Status::PartlyConfirmed
    } else {
        t.status
    };
    let display_after = (covered > 0)
        .then(|| {
            rows.iter()
                .find(|r| r.change.as_ref().is_some_and(|c| c.n == covered))
                .and_then(|r| r.right.as_ref().map(|f| f.period.clone()))
        })
        .flatten()
        .or_else(|| {
            if page && covered > 0 {
                rows.iter()
                    .filter(|row| tracked.contains(&row.metric))
                    .filter_map(|row| row.right.as_ref())
                    .find(|fact| length(&fact.period) == covered)
                    .map(|fact| fact.period.clone())
            } else {
                None
            }
        });
    let display_before = (compared == covered)
        .then_some(display_after.as_ref())
        .flatten()
        .and_then(|_| {
            let (_, end) = bounds(t.before.as_ref()?)?;
            Some(range(shift(end, 1 - covered), end))
        });
    Assessed {
        covered,
        status,
        display_before,
        display_after,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::passport_metrics::{Key, Settings, SourceState, apply, plan, rows};

    fn d(s: &str) -> NaiveDate {
        date(s).unwrap()
    }

    fn r(a: &str, b: &str) -> Range {
        Range {
            start: a.into(),
            end: b.into(),
        }
    }

    /// Change 2026-03-10, 28 days: baseline 02-10…03-09, evaluation 03-11…04-07; today 03-20.
    fn timing(today: &str) -> Timing {
        plan(
            &apply(&Settings::default(), Key::Change, "2026-03-10"),
            d(today),
        )
    }

    #[test]
    fn facts_and_dynamics_windows_and_pair() {
        let t = timing("2026-03-20");
        let (b, c) = windows(&t, d("2026-03-20")).unwrap();
        assert_eq!(b, r("2026-02-10", "2026-03-09"));
        assert_eq!(c, r("2026-03-11", "2026-03-19"));
        assert_eq!(
            pair(&b, &c, d("2026-03-15")),
            Some((r("2026-03-05", "2026-03-09"), r("2026-03-11", "2026-03-15")))
        );
        assert_eq!(pair(&b, &c, d("2026-03-10")), None);
        assert!(windows(&timing("2026-03-11"), d("2026-03-11")).is_none());
        let late = timing("2026-05-01");
        assert_eq!(
            windows(&late, d("2026-05-01")).unwrap().1,
            r("2026-03-11", "2026-04-07")
        );
        let plan = fetch_plan(&t, d("2026-03-20")).unwrap();
        assert_eq!(
            plan.pair(d("2026-03-25")).unwrap().1,
            r("2026-03-11", "2026-03-19")
        );
    }

    #[test]
    fn facts_and_dynamics_metrika_through() {
        let now = DateTime::parse_from_rfc3339("2026-03-20T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let msk = chrono_tz::Europe::Moscow;
        assert_eq!(metrika_through(0, now, msk), Some(d("2026-03-19")));
        assert_eq!(metrika_through(86_400, now, msk), Some(d("2026-03-18")));
        assert_eq!(metrika_through(-1, now, msk), None);
    }

    fn slice(p: Provider, role: Role, period: Range, metrics: Vec<(Metric, f64)>) -> Slice {
        Slice {
            provider: p,
            role,
            period,
            complete: true,
            currency: if p == Provider::Direct {
                "RUB".into()
            } else {
                String::new()
            },
            received_at: "2026-03-20T07:00:00Z".into(),
            metrics,
        }
    }

    fn connected() -> SourceStates {
        let on = SourceState {
            connected: true,
            ..SourceState::default()
        };
        SourceStates {
            metrika: on.clone(),
            webmaster: SourceState::default(),
            direct: on,
        }
    }

    #[test]
    fn facts_and_dynamics_company_assessment() {
        let today = d("2026-03-20");
        let t = timing("2026-03-20");
        let sources = connected();
        let mut list = rows(None, false, true, &sources);
        let slices = vec![
            slice(
                Provider::Metrika,
                Role::Baseline,
                r("2026-02-10", "2026-03-09"),
                vec![(Metric::Traffic, 2800.0), (Metric::Visitors, 2000.0)],
            ),
            slice(
                Provider::Metrika,
                Role::Before,
                r("2026-03-01", "2026-03-09"),
                vec![(Metric::Traffic, 900.0), (Metric::Visitors, 700.0)],
            ),
            slice(
                Provider::Metrika,
                Role::After,
                r("2026-03-11", "2026-03-19"),
                vec![(Metric::Traffic, 990.0), (Metric::Visitors, 700.0)],
            ),
            slice(
                Provider::Direct,
                Role::Before,
                r("2026-03-01", "2026-03-09"),
                vec![
                    (Metric::Impressions, 0.0),
                    (Metric::Clicks, 0.0),
                    (Metric::Cost, 0.0),
                ],
            ),
            slice(
                Provider::Direct,
                Role::After,
                r("2026-03-11", "2026-03-19"),
                vec![
                    (Metric::Impressions, 1000.0),
                    (Metric::Clicks, 50.0),
                    (Metric::Cost, 1234.5),
                    (Metric::Ctr, 5.0),
                ],
            ),
        ];
        let a = assess(&mut list, &t, today, &slices, false, &sources, false);
        let pick = |m: Metric| list.iter().find(|r| r.metric == m).unwrap();
        let traffic = pick(Metric::Traffic);
        assert_eq!(traffic.left.as_ref().unwrap().value, 900.0);
        let c = traffic.change.as_ref().unwrap();
        assert_eq!((c.n, c.change, c.relative), (9, 90.0, Some(10.0)));
        assert_eq!((c.trend, c.tone), (Trend::Rise, Tone::Neutral));
        assert_eq!(traffic.compare_why, Some(CompareWhy::Volume));
        assert_eq!(traffic.why, None);
        let visitors = pick(Metric::Visitors).change.clone().unwrap();
        assert_eq!((visitors.trend, visitors.change), (Trend::Same, 0.0));
        let clicks = pick(Metric::Clicks);
        assert_eq!(
            clicks.change.as_ref().unwrap().headline,
            Headline::NotCalculated
        );
        assert_eq!(clicks.compare_why, Some(CompareWhy::ZeroBase));
        let ctr = pick(Metric::Ctr);
        assert!(ctr.left_missing && ctr.left.is_none());
        assert_eq!(ctr.compare_why, Some(CompareWhy::ZeroDenominator));
        let cost = pick(Metric::Cost).change.clone().unwrap();
        assert_eq!(cost.tone, Tone::Neutral);
        assert_eq!(a.covered, 9);
        assert_eq!(a.status, Status::Preliminary);
        assert_eq!(a.display_after, Some(r("2026-03-11", "2026-03-19")));
        assert_eq!(a.display_before, Some(r("2026-03-01", "2026-03-09")));
        // Goal rows wait for a confirmed goal; organic rows for Webmaster.
        assert_eq!(pick(Metric::TargetVisits).left, None);
        assert_eq!(pick(Metric::OrganicClicks).left, None);
    }

    #[test]
    fn facts_and_dynamics_status() {
        let sources = connected();
        let t = timing("2026-03-20");
        let mut list = rows(None, false, true, &sources);
        let only_after = vec![slice(
            Provider::Metrika,
            Role::After,
            r("2026-03-11", "2026-03-19"),
            vec![(Metric::Traffic, 5.0)],
        )];
        let a = assess(
            &mut list,
            &t,
            d("2026-03-20"),
            &only_after,
            false,
            &sources,
            false,
        );
        assert_eq!(a.covered, 0);
        let traffic = list.iter().find(|r| r.metric == Metric::Traffic).unwrap();
        assert!(traffic.right.is_some() && traffic.why.is_some());
        let none = SourceStates::default();
        let mut empty = rows(None, false, true, &none);
        let a = assess(&mut empty, &t, d("2026-03-20"), &[], false, &none, false);
        assert_eq!(a.status, Status::NoSources);
        let fetching = SourceStates {
            metrika: SourceState {
                connected: true,
                fetching: true,
                ..SourceState::default()
            },
            ..SourceStates::default()
        };
        let mut f = rows(None, false, true, &fetching);
        let a = assess(&mut f, &t, d("2026-03-20"), &[], false, &fetching, false);
        assert_eq!(a.status, Status::Fetching);
        // The whole period compared for every tracked metric → «Итоговые».
        let done = timing("2026-04-10");
        let full = |p, role, period: Range| {
            slice(
                p,
                role,
                period,
                vec![
                    (Metric::Traffic, 10.0),
                    (Metric::Visitors, 8.0),
                    (Metric::Impressions, 100.0),
                    (Metric::Clicks, 3.0),
                ],
            )
        };
        let slices = vec![
            full(
                Provider::Metrika,
                Role::Baseline,
                r("2026-02-10", "2026-03-09"),
            ),
            full(
                Provider::Metrika,
                Role::After,
                r("2026-03-11", "2026-04-07"),
            ),
            full(
                Provider::Direct,
                Role::Baseline,
                r("2026-02-10", "2026-03-09"),
            ),
            full(Provider::Direct, Role::After, r("2026-03-11", "2026-04-07")),
        ];
        let mut list = rows(None, false, true, &sources);
        let a = assess(
            &mut list,
            &done,
            d("2026-04-10"),
            &slices,
            false,
            &sources,
            false,
        );
        assert_eq!((a.covered, a.status), (28, Status::Final));
    }

    #[test]
    fn facts_and_dynamics_other_dates_and_partial() {
        let t = timing("2026-03-20");
        let today = d("2026-03-20");
        let f = |period: Range, partial| Fact {
            value: 10.0,
            period,
            provider: Provider::Metrika,
            partial,
            currency: String::new(),
            received_at: String::new(),
        };
        let left = f(r("2026-03-01", "2026-03-09"), false);
        let right = f(r("2026-03-11", "2026-03-18"), false);
        assert_eq!(
            compare(Metric::Traffic, Some(&left), Some(&right), &t, today).1,
            Some(CompareWhy::OtherDates)
        );
        let right = f(r("2026-03-11", "2026-03-19"), true);
        assert_eq!(
            compare(Metric::Traffic, Some(&left), Some(&right), &t, today).1,
            Some(CompareWhy::Partial)
        );
        assert_eq!(
            compare(Metric::Traffic, None, Some(&right), &t, today).1,
            Some(CompareWhy::NoPair)
        );
    }

    #[test]
    fn facts_and_dynamics_direct_campaign_totals() {
        let ids = vec!["11".to_string(), "12".to_string()];
        let tsv =
            "CampaignId\tImpressions\tClicks\tCost\n11\t1000\t40\t1500.5\n12\t200\t10\t99.99\n";
        let totals = direct_campaign_totals(tsv, &ids, None, false).unwrap();
        assert_eq!(
            totals,
            vec![
                (Metric::Impressions, 1200.0),
                (Metric::Clicks, 50.0),
                (Metric::Cost, 1600.49),
                (Metric::Ctr, 100.0 * 50.0 / 1200.0),
            ]
        );
        let one = "CampaignId\tImpressions\tClicks\tCost\n11\t10\t1\t5\n";
        assert_eq!(
            direct_campaign_totals(one, &ids, None, false),
            Err("direct_statistics_settling")
        );
        assert!(direct_campaign_totals(one, &ids, None, true).is_ok());
        let managed = "CampaignId\tImpressions\tClicks\tCost\tClientLogin\n11\t10\t1\t5\tShop\n";
        assert!(direct_campaign_totals(managed, &ids, Some("shop"), true).is_ok());
        assert_eq!(
            direct_campaign_totals(managed, &ids, Some("other"), true),
            Err("api_schema")
        );
        let foreign = "CampaignId\tImpressions\tClicks\tCost\n99\t10\t1\t5\n";
        assert_eq!(
            direct_campaign_totals(foreign, &ids, None, true),
            Err("api_schema")
        );
        let dashes = "CampaignId\tImpressions\tClicks\tCost\n11\t--\t1\t5\n";
        assert_eq!(
            direct_campaign_totals(dashes, &ids, None, true),
            Err("partial_statistics")
        );
        assert!(direct_mature(d("2026-03-16"), d("2026-03-20")));
        assert!(!direct_mature(d("2026-03-17"), d("2026-03-20")));
        assert_eq!(direct_oldest(d("2026-03-20")), d("2023-03-01"));
        let name = direct_report_name(&["1", "2026-03-11", "2026-03-19"]);
        assert_eq!(name, direct_report_name(&["1", "2026-03-11", "2026-03-19"]));
        assert_ne!(name, direct_report_name(&["1", "2026-03-11", "2026-03-18"]));
        assert_eq!(site_host("https://Shop.ru/").as_deref(), Some("shop.ru"));
        assert!(zone("Europe/Moscow").is_some() && zone("Nowhere").is_none());
    }

    /// docs/domain/01-gates-0-2.md «Facts and dynamics» / integrations/yandex.md «Passport fetch» → Webmaster.
    #[test]
    fn facts_and_dynamics_webmaster_history() {
        let raw = serde_json::json!({"indicators": {
            "TOTAL_SHOWS": [
                {"date": "2026-11-01T00:00:00.000+03:00", "value": 100},
                {"date": "2026-11-02T00:00:00.000+03:00", "value": 300},
                {"date": "2026-11-03T00:00:00.000+03:00", "value": 0},
                {"date": "2026-10-31T00:00:00.000+03:00", "value": 9}
            ],
            "TOTAL_CLICKS": [
                {"date": "2026-11-01T00:00:00.000+03:00", "value": 10},
                {"date": "2026-11-02T00:00:00.000+03:00", "value": 20},
                {"date": "2026-11-03T00:00:00.000+03:00", "value": 0}
            ],
            "AVG_SHOW_POSITION": [
                {"date": "2026-11-01T00:00:00.000+03:00", "value": 2.0},
                {"date": "2026-11-02T00:00:00.000+03:00", "value": 6.0}
            ]
        }});
        let asked = r("2026-11-01", "2026-11-05");
        let days = webmaster_days(&raw, &asked).unwrap();
        assert_eq!(days.len(), 3, "out-of-period days are skipped");
        // Data through the 3rd: the evaluation side is read up to there.
        assert_eq!(webmaster_prefix(&days, &asked), Some(d("2026-11-03")));
        assert_eq!(
            webmaster_prefix(&days, &r("2026-10-30", "2026-11-05")),
            None
        );
        let t = webmaster_totals(&days, &r("2026-11-01", "2026-11-03")).unwrap();
        assert!(t.complete);
        assert_eq!(
            t.metrics,
            vec![
                (Metric::OrganicImpressions, 400.0),
                (Metric::OrganicClicks, 30.0),
                (Metric::OrganicCtr, 7.5),
                // (2·100 + 6·300) / 400; the day without shows needs no position.
                (Metric::OrganicPosition, 5.0),
            ]
        );
        // Asked for more than the answer covers: the covered days, not complete.
        let t = webmaster_totals(&days, &asked).unwrap();
        assert_eq!(t.period, r("2026-11-01", "2026-11-03"));
        assert!(!t.complete);
        // A gap inside the covered days is never read as zero.
        let gap: Vec<_> = days
            .iter()
            .filter(|x| x.date != d("2026-11-02"))
            .cloned()
            .collect();
        assert_eq!(webmaster_totals(&gap, &asked), None);
        assert_eq!(webmaster_totals(&[], &asked), None);
        // A day with shows and no position: no average position.
        let mut no_pos = days.clone();
        no_pos[1].position = None;
        let t = webmaster_totals(&no_pos, &asked).unwrap();
        assert!(t.metrics.iter().all(|(m, _)| *m != Metric::OrganicPosition));
        // Zero shows: no CTR, no position.
        let zero = vec![days[2].clone()];
        assert_eq!(webmaster_totals(&zero, &asked).unwrap().metrics.len(), 2);
        // Schema errors.
        let bad = |v: serde_json::Value| webmaster_days(&v, &asked);
        assert_eq!(bad(serde_json::json!({})), Err("api_schema"));
        assert_eq!(
            bad(serde_json::json!({"indicators": {"TOTAL_SHOWS": [
                {"date": "2026-11-01", "value": 1}, {"date": "2026-11-01", "value": 2}]}})),
            Err("api_schema")
        );
        assert_eq!(
            bad(
                serde_json::json!({"indicators": {"TOTAL_SHOWS": [{"date": "2026-11-01", "value": 1.5}]}})
            ),
            Err("api_schema")
        );
        assert_eq!(
            bad(serde_json::json!({"indicators": {
                "TOTAL_SHOWS": [{"date": "2026-11-01", "value": 1}],
                "TOTAL_CLICKS": [{"date": "2026-11-01", "value": 2}]}})),
            Err("api_schema")
        );
        assert_eq!(bad(serde_json::json!({"indicators": {}})), Ok(vec![]));
    }

    /// docs/domain/01-gates-0-2.md «Facts and dynamics» → the Metrika goal values.
    #[test]
    fn facts_and_dynamics_metrika_goal_values() {
        assert_eq!(
            metrika_metrics(200.0, 150.0, None),
            vec![(Metric::Traffic, 200.0), (Metric::Visitors, 150.0)]
        );
        assert_eq!(
            metrika_metrics(200.0, 150.0, Some((10.0, 12.0))),
            vec![
                (Metric::Traffic, 200.0),
                (Metric::Visitors, 150.0),
                (Metric::TargetVisits, 10.0),
                (Metric::GoalReaches, 12.0),
                (Metric::MetrikaConversion, 5.0),
            ]
        );
        assert_eq!(
            metrika_metrics(0.0, 0.0, Some((0.0, 0.0))).len(),
            4,
            "no conversion over zero visits"
        );
        assert!(goal_metric(Metric::GoalReaches) && !goal_metric(Metric::Traffic));
    }
}
