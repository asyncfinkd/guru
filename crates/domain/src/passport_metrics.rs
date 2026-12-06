//! Project passport «Показатели проекта» (docs/domain/01-gates-0-2.md «Project passport · Показатели проекта»,
//! 00 «Before / after periods»): the evaluation periods per scope (company, category page, product page) and the
//! metric rows with their expected sources. Dates are `YYYY-MM-DD` strings as entered; an invalid one is kept and
//! explained, never guessed.

use chrono::{Duration as Days, NaiveDate};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::passport_assessment::{Change, CompareWhy, Fact, Kind};

/// The longest custom period, in days.
pub const MAX_DAYS: i64 = 550;

/// «Продолжительность»: 7/14/28 days or «Своя».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = PassportPeriodLength)]
pub enum PeriodLength {
    #[serde(rename = "7")]
    D7,
    #[serde(rename = "14")]
    D14,
    #[serde(rename = "28")]
    D28,
    #[serde(rename = "custom")]
    Custom,
}

impl PeriodLength {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "7" => Some(Self::D7),
            "14" => Some(Self::D14),
            "28" => Some(Self::D28),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::D7 => "7",
            Self::D14 => "14",
            Self::D28 => "28",
            Self::Custom => "custom",
        }
    }
}

/// The stored settings of one scope; the defaults are legacy's (28 days, custom 42).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = PassportPeriodSettings)]
pub struct Settings {
    /// «Дата изменений».
    pub change: String,
    pub duration: PeriodLength,
    /// «Количество дней» of «Своя», as typed.
    pub custom: String,
    /// «Начало исходного периода».
    pub from: String,
    /// «Начало оценки».
    pub after: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            change: String::new(),
            duration: PeriodLength::D28,
            custom: "42".into(),
            from: String::new(),
            after: String::new(),
        }
    }
}

/// What a period control changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportPeriodKey)]
pub enum Key {
    Change,
    Duration,
    Custom,
    From,
    After,
    /// «Восстановить автоматические даты».
    Auto,
}

/// The control day of an instant: legacy reports by Moscow dates.
pub fn control_day(now: chrono::DateTime<chrono::Utc>) -> NaiveDate {
    now.with_timezone(&chrono_tz::Europe::Moscow).date_naive()
}

/// A strict calendar date: `YYYY-MM-DD` that names a real day.
pub fn date(value: &str) -> Option<NaiveDate> {
    if value.len() != 10 {
        return None;
    }
    let d = NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()?;
    (d.format("%Y-%m-%d").to_string() == value).then_some(d)
}

fn text(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

/// A date `n` days away, inside the four-digit years a date field holds.
fn shift(d: NaiveDate, n: i64) -> Option<NaiveDate> {
    let next = d.checked_add_signed(Days::days(n))?;
    (1..=9999)
        .contains(&chrono::Datelike::year(&next))
        .then_some(next)
}

/// The number of days; `None` unless a whole number in 1–550.
pub fn days(s: &Settings) -> Option<i64> {
    let n = match s.duration {
        PeriodLength::D7 => 7,
        PeriodLength::D14 => 14,
        PeriodLength::D28 => 28,
        PeriodLength::Custom => {
            let v: f64 = s.custom.trim().parse().ok()?;
            if v.fract() != 0.0 || !v.is_finite() || v.abs() > 1e6 {
                return None;
            }
            v as i64
        }
    };
    (1..=MAX_DAYS).contains(&n).then_some(n)
}

/// Applies a change: a new change date or duration (or «Восстановить автоматические даты») puts the baseline
/// right before the change day and the evaluation right after it; a manual start keeps the others.
pub fn apply(settings: &Settings, key: Key, value: &str) -> Settings {
    let mut next = settings.clone();
    match key {
        Key::Change => next.change = value.to_owned(),
        Key::Duration => {
            if let Some(d) = PeriodLength::parse(value) {
                next.duration = d;
            }
        }
        Key::Custom => next.custom = value.to_owned(),
        Key::From => next.from = value.to_owned(),
        Key::After => next.after = value.to_owned(),
        Key::Auto => {}
    }
    if matches!(key, Key::Change | Key::Duration | Key::Custom | Key::Auto) {
        let auto = date(&next.change)
            .zip(days(&next))
            .and_then(|(c, n)| Some((shift(c, -n)?, shift(c, 1)?)));
        match auto {
            Some((from, after)) => {
                next.from = text(from);
                next.after = text(after);
            }
            None => {
                next.from.clear();
                next.after.clear();
            }
        }
    }
    next
}

/// Whether the starts were moved by hand (the methodology section then opens by itself).
pub fn shifted(s: &Settings) -> bool {
    match (date(&s.change), days(s)) {
        (Some(c), Some(n)) => {
            shift(c, -n).map(text).as_deref() != Some(s.from.as_str())
                || shift(c, 1).map(text).as_deref() != Some(s.after.as_str())
        }
        _ => false,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, ToSchema)]
#[schema(as = PassportRange)]
pub struct Range {
    pub start: String,
    pub end: String,
}

/// Why no period plan exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportPeriodWhy)]
pub enum Why {
    /// «Укажите целое число дней от 1 до 550.»
    Days,
    /// «Укажите фактическую дату внесения изменений.»
    Change,
    /// «Укажите начало исходного периода и периода оценки.»
    Starts,
    /// «Дата окончания выходит за допустимые границы.»
    Bounds,
    /// «Исходный период должен закончиться до даты изменения.»
    BeforeChange,
    /// «Период оценки начинается после дня изменения.»
    AfterChange,
}

/// The period status (the metric scope may replace it, see [`scope_status`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportPeriodStatus)]
pub enum Status {
    /// «Не настроено».
    NotConfigured,
    /// «Ожидается начало оценки».
    AwaitingStart,
    /// «Предварительные».
    Preliminary,
    /// «Ожидается статистика».
    AwaitingStatistics,
    /// «Нет подключённых источников».
    NoSources,
    /// «Итоговые»: every tracked metric is compared over the whole period.
    Final,
    /// «Получение данных»: a passport fetch is running.
    Fetching,
    /// «Часть показателей подтверждена»: the Direct rows are final, others are not.
    PartlyConfirmed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = PassportTiming)]
pub struct Timing {
    /// Days in each period (0 when the duration is invalid).
    pub n: i64,
    pub elapsed: i64,
    pub remaining: i64,
    pub before: Option<Range>,
    pub after: Option<Range>,
    /// Set when the periods are confirmed.
    pub planned: bool,
    pub status: Status,
    pub why: Option<Why>,
}

/// The baseline and evaluation windows of equal length around the change day, and how far the evaluation got
/// on `today`.
pub fn plan(s: &Settings, today: NaiveDate) -> Timing {
    let n = days(s);
    let mut t = Timing {
        n: n.unwrap_or(0),
        elapsed: 0,
        remaining: n.unwrap_or(0),
        before: None,
        after: None,
        planned: false,
        status: Status::NotConfigured,
        why: None,
    };
    let Some(n) = n else {
        t.why = Some(Why::Days);
        return t;
    };
    let Some(change) = date(&s.change) else {
        t.why = Some(Why::Change);
        return t;
    };
    let (Some(from), Some(after)) = (date(&s.from), date(&s.after)) else {
        t.why = Some(Why::Starts);
        return t;
    };
    let (before_end, after_end) = (shift(from, n - 1), shift(after, n - 1));
    let range = |start: NaiveDate, end: Option<NaiveDate>| Range {
        start: text(start),
        end: end.map(text).unwrap_or_default(),
    };
    t.before = Some(range(from, before_end));
    t.after = Some(range(after, after_end));
    let (Some(before_end), Some(_)) = (before_end, after_end) else {
        t.why = Some(Why::Bounds);
        return t;
    };
    if before_end >= change {
        t.why = Some(Why::BeforeChange);
        return t;
    }
    if after <= change {
        t.why = Some(Why::AfterChange);
        return t;
    }
    let elapsed = (today - after).num_days().clamp(0, n);
    t.elapsed = elapsed;
    t.remaining = n - elapsed;
    t.planned = true;
    t.status = if elapsed == 0 {
        Status::AwaitingStart
    } else if elapsed < n {
        Status::Preliminary
    } else {
        Status::AwaitingStatistics
    };
    t
}

/// With no data source connected nothing is tracked: once the evaluation runs the scope says so.
pub fn scope_status(t: &Timing, tracked: bool) -> Status {
    if t.planned && t.elapsed > 0 && !tracked {
        Status::NoSources
    } else {
        t.status
    }
}

/// Where a metric's figures come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportProvider)]
pub enum Provider {
    Metrika,
    Webmaster,
    Direct,
    /// «Учёт продаж / CRM».
    Business,
    /// «Расчёт GURU».
    Calculated,
}

impl Provider {
    pub fn key(self) -> &'static str {
        match self {
            Self::Metrika => "metrika",
            Self::Webmaster => "webmaster",
            Self::Direct => "direct",
            Self::Business => "business",
            Self::Calculated => "calculated",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [
            Self::Metrika,
            Self::Webmaster,
            Self::Direct,
            Self::Business,
            Self::Calculated,
        ]
        .into_iter()
        .find(|p| p.key() == value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportMetric)]
pub enum Metric {
    Traffic,
    Visitors,
    Pageviews,
    PageUsers,
    BounceRate,
    VisitDepth,
    VisitDuration,
    OrganicImpressions,
    OrganicClicks,
    OrganicCtr,
    OrganicPosition,
    Impressions,
    Clicks,
    Ctr,
    Leads,
    Calls,
    LeadsTotal,
    Conversion,
    Cost,
    Cpl,
    Cpa,
    TargetVisits,
    GoalReaches,
    MetrikaConversion,
    Orders,
    Revenue,
    Profit,
    AverageCheck,
    Romi,
    Drr,
}

use Metric as M;
use Provider as P;

/// The company rows, in legacy order.
const COMPANY: [(Metric, Provider); 25] = [
    (M::Traffic, P::Metrika),
    (M::Visitors, P::Metrika),
    (M::OrganicImpressions, P::Webmaster),
    (M::OrganicClicks, P::Webmaster),
    (M::OrganicCtr, P::Webmaster),
    (M::OrganicPosition, P::Webmaster),
    (M::Impressions, P::Direct),
    (M::Clicks, P::Direct),
    (M::Ctr, P::Direct),
    (M::Leads, P::Metrika),
    (M::Calls, P::Metrika),
    (M::LeadsTotal, P::Calculated),
    (M::Conversion, P::Calculated),
    (M::Cost, P::Direct),
    (M::Cpl, P::Calculated),
    (M::Cpa, P::Calculated),
    (M::TargetVisits, P::Metrika),
    (M::GoalReaches, P::Metrika),
    (M::MetrikaConversion, P::Metrika),
    (M::Orders, P::Business),
    (M::Revenue, P::Business),
    (M::Profit, P::Business),
    (M::AverageCheck, P::Business),
    (M::Romi, P::Calculated),
    (M::Drr, P::Calculated),
];

/// A page (category or product) has the entry-page rows in place of «Трафик · визиты» and «Посетители».
const PAGE: [(Metric, Provider); 7] = [
    (M::Traffic, P::Metrika),
    (M::Visitors, P::Metrika),
    (M::Pageviews, P::Metrika),
    (M::PageUsers, P::Metrika),
    (M::BounceRate, P::Metrika),
    (M::VisitDepth, P::Metrika),
    (M::VisitDuration, P::Metrika),
];

/// Why a value is missing (shown in the value cells) or why the change is not evaluated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportMetricReason)]
pub enum Reason {
    /// «Источник не подключён».
    NotConnected,
    /// «Нет подтверждённого URL в Gate 0».
    NoUrl,
    /// «Общий URL нескольких позиций · данные не распределяются».
    SharedUrl,
    /// «Не настроена подтверждённая цель в Gate 2».
    NoGoal,
    /// «Нет подтверждённого источника заявок продукта. …».
    ProductLeads,
    /// «Нет подтверждённого источника фактических звонков продукта. …».
    ProductCalls,
    /// «Нет подтверждённых рекламных данных».
    NoAdsData,
    /// «Нет подтверждённого учёта продаж».
    NoSales,
    /// «Цель или соответствие не подтверждены».
    GoalNotConfirmed,
    /// «Не хватает исходных величин».
    MissingInputs,
    /// «Ожидается статистика»: the source is connected, no comparable slice yet.
    AwaitingStatistics,
    /// «Получение данных».
    Fetching,
    /// «Ошибка получения: <code text>» (the cell says «Ошибка получения»); the code is [`Row::code`].
    FetchFailed,
    /// A provider notice by code (`passportSources.actions.<code>`, e.g. «direct_statistics_settling»).
    Notice,
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[schema(as = PassportMetricRow)]
pub struct Row {
    pub metric: Metric,
    pub provider: Provider,
    /// How the value is shown and judged.
    pub kind: Kind,
    /// The value cells' text when a side has no fact; `None` → «Нет данных».
    pub phase: Option<Reason>,
    /// The failure or notice code of [`Reason::FetchFailed`] / [`Reason::Notice`].
    pub code: Option<String>,
    /// The «Динамика» explanation when a side is missing (under «Не оценено»).
    pub why: Option<Reason>,
    /// «Исходные показатели»: the baseline slice.
    pub left: Option<Fact>,
    /// «Текущие показатели»: the evaluation slice.
    pub right: Option<Fact>,
    /// The side is «Не рассчитано» (its denominator is zero).
    pub left_missing: bool,
    pub right_missing: bool,
    /// «Динамика» of a compared pair; `None` → «Не оценено».
    pub change: Option<Change>,
    /// Why a present pair is not compared, or a note on the change.
    pub compare_why: Option<CompareWhy>,
}

/// A page's landing: its URL from «Платформа» (Gate 0) on the site, unique among the catalog pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Landing {
    pub confirmed: bool,
    pub shared: bool,
}

/// What a scope knows of one data source (passport «Подключение источников данных» and the passport fetch).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceState {
    /// Bound to the project site with access confirmed.
    pub connected: bool,
    /// A passport fetch of the source is queued or running.
    pub fetching: bool,
    /// The failure code of the last fetch.
    pub error: Option<String>,
    /// A provider notice of the last fetch (Direct settling, no statistics …).
    pub notice: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceStates {
    pub metrika: SourceState,
    pub webmaster: SourceState,
    pub direct: SourceState,
}

impl SourceStates {
    pub fn of(&self, p: Provider) -> Option<&SourceState> {
        match p {
            P::Metrika => Some(&self.metrika),
            P::Webmaster => Some(&self.webmaster),
            P::Direct => Some(&self.direct),
            _ => None,
        }
    }
}

/// The rows of a scope before any fact is placed (legacy `guruPassportV7ScopeModel` phase): `landing` is `None` for
/// the company; `goal` says a confirmed Metrika goal exists for the scope; `planned` that the periods are confirmed.
pub fn rows(
    landing: Option<Landing>,
    goal: bool,
    planned: bool,
    sources: &SourceStates,
) -> Vec<Row> {
    let list: Vec<(Metric, Provider)> = match landing {
        None => COMPANY.to_vec(),
        Some(_) => PAGE.iter().chain(&COMPANY[2..]).copied().collect(),
    };
    let phase = |p: Provider| -> (Option<Reason>, Option<String>) {
        let Some(state) = sources.of(p) else {
            return (None, None);
        };
        if let Some(l) = landing
            && p != Provider::Direct
            && !l.confirmed
        {
            return (
                Some(if l.shared {
                    Reason::SharedUrl
                } else {
                    Reason::NoUrl
                }),
                None,
            );
        }
        if !state.connected {
            return (Some(Reason::NotConnected), None);
        }
        if !planned {
            return (None, None);
        }
        if state.fetching {
            (Some(Reason::Fetching), None)
        } else if let Some(e) = &state.error {
            (Some(Reason::FetchFailed), Some(e.clone()))
        } else if let Some(n) = &state.notice {
            (Some(Reason::Notice), Some(n.clone()))
        } else {
            (Some(Reason::AwaitingStatistics), None)
        }
    };
    list.into_iter()
        .map(|(metric, provider)| {
            let goal_metric = matches!(
                metric,
                M::TargetVisits | M::GoalReaches | M::MetrikaConversion
            );
            let (phase, code) = match metric {
                M::Leads if landing.is_some() => (Some(Reason::ProductLeads), None),
                M::Calls if landing.is_some() => (Some(Reason::ProductCalls), None),
                _ if goal_metric && !goal => (Some(Reason::NoGoal), None),
                _ => phase(provider),
            };
            let why = phase.unwrap_or(match provider {
                P::Direct => Reason::NoAdsData,
                P::Business => Reason::NoSales,
                _ if goal_metric
                    || matches!(metric, M::Calls | M::Conversion | M::Leads | M::LeadsTotal) =>
                {
                    Reason::GoalNotConfirmed
                }
                _ => Reason::MissingInputs,
            });
            Row {
                metric,
                provider,
                kind: crate::passport_assessment::kind(metric),
                phase,
                code,
                why: Some(why),
                left: None,
                right: None,
                left_missing: false,
                right_missing: false,
                change: None,
                compare_why: None,
            }
        })
        .collect()
}

/// The canonical landing URL: on the site's origin, without credentials or fragment, UTM tags dropped, not the
/// home page; `None` otherwise.
pub fn landing_url(raw: &str, site: &str) -> Option<String> {
    const UTM: [&str; 6] = [
        "utm_source",
        "utm_medium",
        "utm_campaign",
        "utm_term",
        "utm_content",
        "utm_id",
    ];
    let url = url::Url::parse(raw.trim()).ok()?;
    let target = url::Url::parse(site.trim()).ok()?;
    if url.origin() != target.origin()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || raw.trim().len() > 1024
    {
        return None;
    }
    let query: Vec<&str> = url
        .query()
        .unwrap_or("")
        .split('&')
        .filter(|pair| {
            let name = pair.split('=').next().unwrap_or("").to_ascii_lowercase();
            !pair.is_empty() && !(pair.contains('=') && UTM.contains(&name.as_str()))
        })
        .collect();
    if url.path() == "/" && query.is_empty() {
        return None;
    }
    let origin = url.origin().ascii_serialization();
    Some(if query.is_empty() {
        format!("{origin}{}", url.path())
    } else {
        format!("{origin}{}?{}", url.path(), query.join("&"))
    })
}

/// The status line of «Как предоставить доступ» while no Yandex account is connected (legacy
/// `guruPassportDelegationStatusHtml`; the OAuth connection is not ported, so a check never runs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PassportSourceNote)]
pub enum SourceNote {
    /// «Укажите адрес сайта проекта.»
    NoSite,
    /// «Для проверки нужен авторизованный аккаунт в «Подключении источников данных».»
    NeedsAccount,
}

pub fn source_note(site: &str) -> SourceNote {
    if site.trim().is_empty() {
        SourceNote::NoSite
    } else {
        SourceNote::NeedsAccount
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        date(s).unwrap()
    }

    #[test]
    fn before_after_periods_auto_dates() {
        let s = apply(&Settings::default(), Key::Change, "2026-03-10");
        assert_eq!(
            (s.from.as_str(), s.after.as_str()),
            ("2026-02-10", "2026-03-11")
        );
        let t = plan(&s, d("2026-03-20"));
        assert_eq!(
            t.before,
            Some(Range {
                start: "2026-02-10".into(),
                end: "2026-03-09".into()
            })
        );
        assert_eq!(
            t.after,
            Some(Range {
                start: "2026-03-11".into(),
                end: "2026-04-07".into()
            })
        );
        assert_eq!(
            (t.elapsed, t.remaining, t.status),
            (9, 19, Status::Preliminary)
        );
        assert_eq!(plan(&s, d("2026-03-11")).status, Status::AwaitingStart);
        assert_eq!(plan(&s, d("2026-05-01")).status, Status::AwaitingStatistics);
        assert_eq!(scope_status(&t, false), Status::NoSources);
        assert!(!shifted(&s));
        let moved = apply(&s, Key::After, "2026-03-15");
        assert!(shifted(&moved));
        assert_eq!(apply(&moved, Key::Auto, ""), s);
        let week = apply(&s, Key::Duration, "7");
        assert_eq!(
            (week.from.as_str(), week.after.as_str()),
            ("2026-03-03", "2026-03-11")
        );
    }

    #[test]
    fn before_after_periods_reasons() {
        let today = d("2026-03-20");
        assert_eq!(plan(&Settings::default(), today).why, Some(Why::Change));
        let custom = apply(&Settings::default(), Key::Duration, "custom");
        for bad in ["0", "551", "4.5", "", "x"] {
            let s = apply(&custom, Key::Custom, bad);
            assert_eq!(plan(&s, today).why, Some(Why::Days), "{bad}");
            let dated = apply(&apply(&custom, Key::Change, "2026-03-10"), Key::Custom, bad);
            assert_eq!(dated.from, "");
        }
        let s = apply(&Settings::default(), Key::Change, "2026-03-10");
        let why = |k: Key, v: &str| plan(&apply(&s, k, v), today).why;
        assert_eq!(why(Key::From, "2026-02-20"), Some(Why::BeforeChange));
        assert_eq!(why(Key::After, "2026-03-10"), Some(Why::AfterChange));
        assert_eq!(why(Key::After, ""), Some(Why::Starts));
        let late = apply(
            &apply(&Settings::default(), Key::Change, "9999-12-01"),
            Key::After,
            "9999-12-20",
        );
        assert_eq!(plan(&late, today).why, Some(Why::Bounds));
        assert!(date("2026-02-30").is_none());
    }

    #[test]
    fn project_metrics_rows() {
        let pick = |rs: &[Row], m: Metric| rs.iter().find(|r| r.metric == m).cloned().unwrap();
        let none = SourceStates::default();
        let company = rows(None, false, false, &none);
        assert_eq!(company.len(), 25);
        assert_eq!(company[0].phase, Some(Reason::NotConnected));
        assert_eq!(pick(&company, M::TargetVisits).phase, Some(Reason::NoGoal));
        assert_eq!(
            pick(&rows(None, true, false, &none), M::TargetVisits).phase,
            Some(Reason::NotConnected)
        );
        assert_eq!(
            pick(&company, M::LeadsTotal).why,
            Some(Reason::GoalNotConfirmed)
        );
        assert_eq!(pick(&company, M::Cpl).why, Some(Reason::MissingInputs));
        assert_eq!(pick(&company, M::Orders).phase, None);
        assert_eq!(pick(&company, M::Orders).why, Some(Reason::NoSales));
        let unconfirmed = Landing {
            confirmed: false,
            shared: false,
        };
        let page = rows(Some(unconfirmed), false, false, &none);
        assert_eq!(page.len(), 30);
        assert_eq!(page[2].metric, M::Pageviews);
        assert_eq!(pick(&page, M::Traffic).phase, Some(Reason::NoUrl));
        assert_eq!(
            pick(&page, M::Impressions).phase,
            Some(Reason::NotConnected)
        );
        assert_eq!(pick(&page, M::Leads).phase, Some(Reason::ProductLeads));
        assert_eq!(pick(&page, M::Calls).why, Some(Reason::ProductCalls));
        let shared = rows(
            Some(Landing {
                confirmed: false,
                shared: true,
            }),
            false,
            false,
            &none,
        );
        assert_eq!(pick(&shared, M::OrganicCtr).phase, Some(Reason::SharedUrl));
        let connected = SourceStates {
            metrika: SourceState {
                connected: true,
                ..SourceState::default()
            },
            direct: SourceState {
                connected: true,
                error: Some("rate_limit".into()),
                ..SourceState::default()
            },
            ..SourceStates::default()
        };
        let live = rows(None, false, true, &connected);
        assert_eq!(
            pick(&live, M::Traffic).phase,
            Some(Reason::AwaitingStatistics)
        );
        assert_eq!(pick(&live, M::Clicks).phase, Some(Reason::FetchFailed));
        assert_eq!(pick(&live, M::Clicks).code.as_deref(), Some("rate_limit"));
        assert_eq!(
            pick(&live, M::OrganicClicks).phase,
            Some(Reason::NotConnected)
        );
        assert_eq!(
            pick(&rows(None, false, false, &connected), M::Traffic).phase,
            None
        );
    }

    #[test]
    fn data_sources_note() {
        assert_eq!(source_note(" "), SourceNote::NoSite);
        assert_eq!(source_note("https://shop.ru"), SourceNote::NeedsAccount);
    }

    #[test]
    fn project_metrics_landing_url() {
        let site = "https://shop.ru";
        assert_eq!(
            landing_url("https://shop.ru/pizza?utm_source=x&id=2", site).as_deref(),
            Some("https://shop.ru/pizza?id=2")
        );
        assert_eq!(landing_url("https://shop.ru/", site), None);
        assert_eq!(landing_url("https://shop.ru/?utm_id=1", site), None);
        assert_eq!(landing_url("https://other.ru/pizza", site), None);
        assert_eq!(landing_url("https://shop.ru/pizza#a", site), None);
        assert_eq!(landing_url("pizza", site), None);
    }
}
