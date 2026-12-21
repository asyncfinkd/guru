//! Gate 3 «Реализация» · «Визуализация идей контент-плана · Компания» (docs/domain/02-gates-3-5.md «Визуализация идей
//! контент-плана · Компания»): «Что нужно сделать» (coverage of the base volume, the format / activity summary, the
//! quarter goal, unused formats and topics) and «Недельный календарь идей» (the idea bank and the seven days of a
//! week). It reads the content plan: its period, priority, base composition, planned activities, and the company blog
//! articles.

use std::collections::BTreeSet;

use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;
use uuid::Uuid;

use crate::content_plan::{
    self as plan, ARTICLE_WEEKLY, Base, BaseAd, CHOICE_WEEKLY, FORMATS, Kind, Period, PlanScope,
    Platform, Priority, Row, Topic, VIDEO_WEEKLY, VolumeLine,
};

/// The order of «Формат / активность» rows (legacy `G4_COMPANY_PROMOTION_ORDER`).
pub const SUMMARY_ORDER: [Row; 13] = [
    Row::ShortVideo,
    Row::Pr,
    Row::PaidReach,
    Row::Carousel,
    Row::Case,
    Row::Article,
    Row::LongVideo,
    Row::PaidSearch,
    Row::Retarget,
    Row::Cart,
    Row::Stories,
    Row::Email,
    Row::Loyalty,
];

/// The strategy's default weekly volume of main publications (short videos 3 + carousels 1); the quarter goal is
/// derived from it.
pub const MAIN_WEEKLY: u32 = 4;

/// The general topics of the content strategy («Темы без использования»).
pub const STRATEGY_TOPICS: [Topic; 6] = [
    Topic::ProblemSolution,
    Topic::BeforeAfter,
    Topic::UsefulExplanation,
    Topic::Backstage,
    Topic::CaseResult,
    Topic::Trend,
];

/// The card select offers at most this many days besides the shown week (legacy stops adding at 36).
const MAX_DATE_OPTIONS: usize = 35;
/// Weeks the «Неделя» select lists; a longer period gets a date field instead.
const MAX_WEEK_OPTIONS: usize = 52;

/// Where a calendar item comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PlanCalendarSource)]
pub enum Source {
    /// A planned activity of «Контент-план · Компания».
    Activity,
    /// An article of «Блог · Компания».
    Article,
    /// A publication already scheduled in the shared marketing calendar.
    CalendarEvent,
}

/// An item of the calendar: a planned activity or a blog article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub source: Source,
    pub id: Uuid,
    pub row: Row,
    pub kind: Kind,
    /// The day it is placed on (activities: «Дата планирования»; articles: see [`article_date`]).
    pub date: Option<NaiveDate>,
}

/// The marketing calendar has a free-text format, optionally followed by platform names.
pub fn publication_row(format: &str) -> Option<Row> {
    let label = format
        .split('·')
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    Row::parse(&label)
        .filter(|row| row.is_format())
        .or(match label.as_str() {
            "короткое вертикальное видео" => Some(Row::ShortVideo),
            "фото / кейс" => Some(Row::Case),
            "карусель / подборка" => Some(Row::Carousel),
            "блог / seo-статья" | "экспертный текст / статья" => {
                Some(Row::Article)
            }
            "stories" => Some(Row::Stories),
            "длинное видео" => Some(Row::LongVideo),
            _ => None,
        })
}

/// The day a blog article is planned on: its own calendar day once one was chosen here (`Some(None)` = moved to the
/// bank), else its «Дата публикации» when that names a real day (legacy `promotionScheduledDate`, else the article
/// date).
pub fn article_date(own: Option<Option<NaiveDate>>, publication_date: &str) -> Option<NaiveDate> {
    own.unwrap_or_else(|| crate::implementation_blog::day(publication_date))
}

/// An article shows in the calendar once it has a title, a summary, a safe public URL or a planned day.
pub fn article_listed(title: &str, summary: &str, url: &str, date: Option<NaiveDate>) -> bool {
    !title.trim().is_empty()
        || !summary.trim().is_empty()
        || crate::implementation_blog::safe_link(url).is_some_and(|u| u.starts_with("http"))
        || date.is_some()
}

pub fn in_period(date: Option<NaiveDate>, period: &Period) -> bool {
    date.is_some_and(|d| d >= period.start && d <= period.end)
}

/// docs «Банк идей»: an item without a day, or with a day outside the planning period. Published materials are
/// never in the bank (publications are not ported, so nothing is published yet).
pub fn in_bank(item: &Item, period: &Period) -> bool {
    !in_period(item.date, period)
}

/// The Monday of the week of a day.
pub fn week_start(day: NaiveDate) -> NaiveDate {
    day - Duration::days(i64::from(day.weekday().num_days_from_monday()))
}

/// The seven days of the week starting on `start`.
pub fn week_days(start: NaiveDate) -> [NaiveDate; 7] {
    std::array::from_fn(|i| start + Duration::days(i as i64))
}

/// The week shown when none was chosen: the current one, or the period's first week when the current week lies
/// entirely outside the period (legacy `g4CompanyPromotionAlignWeek`).
pub fn default_week(today: NaiveDate, period: &Period) -> NaiveDate {
    let start = week_start(today);
    let end = start + Duration::days(6);
    if start > period.end || end < period.start {
        week_start(period.start)
    } else {
        start
    }
}

/// «Неделя»: the weeks of the period from the Monday of its first day (at most 52; a longer period gets a date field,
/// `None`), plus the shown week when it lies outside.
pub fn week_options(period: &Period, current: NaiveDate) -> Option<Vec<NaiveDate>> {
    let first = week_start(period.start);
    let mut options = Vec::new();
    for index in 0..=MAX_WEEK_OPTIONS {
        let value = first + Duration::weeks(index as i64);
        if value > period.end {
            break;
        }
        if index == MAX_WEEK_OPTIONS {
            return None;
        }
        options.push(value);
    }
    if !options.contains(&current) {
        options.push(current);
        options.sort();
    }
    Some(options)
}

/// A day the card select («День активности») offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = PlanCalendarDateOption)]
pub struct DateOption {
    pub date: NaiveDate,
    /// «· вне периода».
    pub outside: bool,
}

/// docs «День активности»: the days of the shown week and of the period (until 36 days are listed), plus the item's
/// own day when missing; sorted.
pub fn date_options(
    week: &[NaiveDate; 7],
    period: &Period,
    own: Option<NaiveDate>,
) -> Vec<DateOption> {
    let mut dates: BTreeSet<NaiveDate> = week.iter().copied().collect();
    let mut day = period.start;
    while day <= period.end && dates.len() <= MAX_DATE_OPTIONS {
        dates.insert(day);
        day += Duration::days(1);
    }
    dates.extend(own);
    dates
        .into_iter()
        .map(|date| DateOption {
            date,
            outside: !in_period(Some(date), period),
        })
        .collect()
}

/// A row of «Формат / активность».
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SummaryRow {
    pub row: Row,
    /// «Базовый план», else «Дополнительно».
    pub base: bool,
    /// «План»: the first line of the row's «Объём контента».
    pub plan: VolumeLine,
    /// «В банке».
    pub bank: u32,
    /// «Запланировано»: items on a day of the period («Stories»: distinct days).
    pub planned: u32,
    /// «Запланировано» counts days («N дн.»).
    pub days: bool,
}

/// docs «Формат / активность»: the rows shown for the priority, in [`SUMMARY_ORDER`] (none for «Масштабирование»).
/// «Факт» needs published materials and the marketing calendar, which are not ported («Нет данных»).
pub fn summary(
    items: &[Item],
    base: Base,
    priority: Priority,
    period: &Period,
    scope: PlanScope,
    disabled: &BTreeSet<String>,
) -> Vec<SummaryRow> {
    SUMMARY_ORDER
        .into_iter()
        .filter(|row| !plan::excluded(*row, scope, disabled) && plan::visible(*row, base, priority))
        .map(|row| {
            let records: Vec<&Item> = items.iter().filter(|i| i.row == row).collect();
            let scheduled: Vec<&Item> = records
                .iter()
                .copied()
                .filter(|i| in_period(i.date, period))
                .collect();
            let days = row == Row::Stories;
            let planned = if days {
                scheduled
                    .iter()
                    .filter_map(|i| i.date)
                    .collect::<BTreeSet<_>>()
                    .len()
            } else {
                scheduled.len()
            };
            SummaryRow {
                row,
                base: plan::is_base(row, base, priority),
                plan: plan::volume(row, base, priority, period.weeks).0,
                bank: records.iter().filter(|i| in_bank(i, period)).count() as u32,
                planned: planned as u32,
                days,
            }
        })
        .collect()
}

/// The paid campaign line under the coverage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = PlanCampaignCoverage)]
pub enum Campaign {
    /// «Без платного запуска».
    NoPaid,
    /// The company summary has no per-placement budget and readiness.
    NotConfirmed,
    /// The visualization has a separate status per product placement.
    ByPlacement,
}

/// «Запланировано в базовом объёме: N из M публикаций».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = PlanCoverage)]
pub struct Coverage {
    pub covered: u32,
    pub total: u32,
    pub campaign: Campaign,
}

fn per_period(weeks: f64, weekly: u32) -> u32 {
    (weeks * f64::from(weekly)).round() as u32
}

/// docs «Покрытие»: per base row (short video, the «Выбор» format, the blog) the items on a day of the period, capped
/// at the row's target for the period; the total is the base norm.
pub fn coverage(items: &[Item], base: Base, period: &Period) -> Coverage {
    let targets = [
        (Row::ShortVideo, per_period(period.weeks, VIDEO_WEEKLY)),
        (base.format.row(), per_period(period.weeks, CHOICE_WEEKLY)),
        (Row::Article, per_period(period.weeks, ARTICLE_WEEKLY)),
    ];
    let covered = targets
        .iter()
        .map(|(row, target)| {
            let count = items
                .iter()
                .filter(|i| i.row == *row && in_period(i.date, period))
                .count() as u32;
            count.min(*target)
        })
        .sum();
    Coverage {
        covered,
        total: targets.iter().map(|(_, t)| t).sum(),
        campaign: if base.ad == BaseAd::None {
            Campaign::NoPaid
        } else {
            Campaign::NotConfirmed
        },
    }
}

/// «Q4 2026 · Основные публикации»: the quarter of the shown week's Monday.
pub fn quarter(week: NaiveDate) -> (u32, i32) {
    (week.month0() / 3 + 1, week.year())
}

/// The quarter goal of main publications: weekly volume × 12, rounded to tens.
pub fn quarter_target(weekly: u32) -> u32 {
    ((f64::from(weekly) * 12.0 / 10.0).round() as u32) * 10
}

/// «Форматы без использования»: every format × platform pair of the strategy (publications of the last 90 days would
/// remove pairs; they are not ported).
pub fn format_pairs() -> Vec<(Row, Platform)> {
    let none = BTreeSet::new();
    FORMATS
        .into_iter()
        .flat_map(|row| {
            plan::platforms(row, &none)
                .into_iter()
                .filter(|p| *p != Platform::TildaBlog)
                .map(move |p| (row, p))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content_plan::{BaseFormat, PeriodUnit, VolumeText, period};

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    const DEFAULT: Base = Base {
        format: BaseFormat::Case,
        ad: BaseAd::PaidSearch,
    };

    fn item(row: Row, date: Option<&str>) -> Item {
        Item {
            source: Source::Activity,
            id: Uuid::nil(),
            row,
            kind: row.kind().unwrap_or(Kind::Owned),
            date: date.map(day),
        }
    }

    #[test]
    fn visualization_idea_bank_and_week() {
        // Sunday 6 December 2026: the plan week is 30 November – 6 December.
        let p = period(1, PeriodUnit::Week, day("2026-12-06"));
        assert!(in_bank(&item(Row::Pr, None), &p));
        assert!(in_bank(&item(Row::Pr, Some("2026-12-07")), &p));
        assert!(!in_bank(&item(Row::Pr, Some("2026-11-30")), &p));
        assert_eq!(week_start(day("2026-12-06")), day("2026-11-30"));
        assert_eq!(week_days(day("2026-11-30"))[6], day("2026-12-06"));
        assert_eq!(default_week(day("2026-12-06"), &p), day("2026-11-30"));
        // A current week outside the period goes to the period's first week.
        assert_eq!(default_week(day("2027-01-20"), &p), day("2026-11-30"));
    }

    #[test]
    fn visualization_week_select() {
        let p = period(1, PeriodUnit::Week, day("2026-12-06"));
        assert_eq!(
            week_options(&p, day("2026-11-30")),
            Some(vec![day("2026-11-30")])
        );
        // A week outside the period is added in order.
        assert_eq!(
            week_options(&p, day("2026-11-23")),
            Some(vec![day("2026-11-23"), day("2026-11-30")])
        );
        // One quarter (Oct–Dec 2026): from Monday 28 September, 14 weeks.
        let q = period(1, PeriodUnit::Quarter, day("2026-12-06"));
        let weeks = week_options(&q, day("2026-11-30")).unwrap();
        assert_eq!(weeks.first(), Some(&day("2026-09-28")));
        assert_eq!(weeks.len(), 14);
        // Two years → more than 52 weeks: a date field.
        let y = period(2, PeriodUnit::Year, day("2026-12-06"));
        assert_eq!(week_options(&y, day("2026-11-30")), None);
    }

    #[test]
    fn visualization_day_of_activity_options() {
        let p = period(1, PeriodUnit::Week, day("2026-12-06"));
        let week = week_days(day("2026-12-07"));
        let options = date_options(&week, &p, Some(day("2027-02-01")));
        assert_eq!(options.len(), 15);
        assert_eq!(
            options[0],
            DateOption {
                date: day("2026-11-30"),
                outside: false
            }
        );
        assert!(options[7].outside);
        assert_eq!(options[14].date, day("2027-02-01"));
        // A long period stops at 36 days.
        let y = period(1, PeriodUnit::Year, day("2026-12-06"));
        assert_eq!(
            date_options(&week_days(day("2026-11-30")), &y, None).len(),
            36
        );
    }

    #[test]
    fn visualization_summary_rows() {
        let p = period(1, PeriodUnit::Week, day("2026-12-06"));
        let items = [
            item(Row::PaidSearch, Some("2026-12-01")),
            item(Row::PaidSearch, None),
            item(Row::Article, Some("2026-12-02")),
            item(Row::Stories, Some("2026-12-02")),
            item(Row::Stories, Some("2026-12-02")),
        ];
        let rows = summary(
            &items,
            DEFAULT,
            Priority::Base,
            &p,
            PlanScope::Company,
            &BTreeSet::new(),
        );
        // Live «Обязательный минимум»: video, «Охватная реклама», case, blog, «Перфоманс-реклама».
        assert_eq!(
            rows.iter().map(|r| r.row).collect::<Vec<_>>(),
            [
                Row::ShortVideo,
                Row::PaidReach,
                Row::Case,
                Row::Article,
                Row::PaidSearch
            ]
        );
        assert_eq!(
            (rows[0].plan.text, rows[0].plan.n, rows[0].base),
            (VolumeText::PerPeriod, 2, true)
        );
        assert_eq!(rows[3].plan.text, VolumeText::ArticlesPerWeek);
        assert_eq!((rows[3].bank, rows[3].planned), (0, 1));
        assert_eq!((rows[4].bank, rows[4].planned), (1, 1));
        assert!(
            summary(
                &items,
                DEFAULT,
                Priority::Scale,
                &p,
                PlanScope::Company,
                &BTreeSet::new()
            )
            .is_empty()
        );
        let all = summary(
            &items,
            DEFAULT,
            Priority::All,
            &p,
            PlanScope::Company,
            &BTreeSet::new(),
        );
        assert_eq!(all.len(), 13);
        let stories = all.iter().find(|r| r.row == Row::Stories).unwrap();
        assert_eq!((stories.planned, stories.days), (1, true));
        assert_eq!(all[1].row, Row::Pr);
    }

    #[test]
    fn visualization_coverage() {
        let p = period(1, PeriodUnit::Week, day("2026-12-06"));
        let c = coverage(&[], DEFAULT, &p);
        assert_eq!(
            c,
            Coverage {
                covered: 0,
                total: 6,
                campaign: Campaign::NotConfirmed
            }
        );
        // Four articles in the period count up to the target of 3; one outside does not count.
        let mut items: Vec<Item> = (1..=4)
            .map(|d| item(Row::Article, Some(&format!("2026-12-0{d}"))))
            .collect();
        items.push(item(Row::ShortVideo, Some("2026-12-20")));
        let none = Base {
            format: BaseFormat::Case,
            ad: BaseAd::None,
        };
        let c = coverage(&items, none, &p);
        assert_eq!((c.covered, c.campaign), (3, Campaign::NoPaid));
    }

    #[test]
    fn visualization_quarter_goal() {
        assert_eq!(quarter(day("2026-11-30")), (4, 2026));
        assert_eq!(quarter(day("2027-01-04")), (1, 2027));
        // Default strategy: 3 short videos + 1 carousel a week → ≈50 a quarter (live «0/50»).
        assert_eq!(quarter_target(MAIN_WEEKLY), 50);
        assert_eq!(quarter_target(0), 0);
    }

    #[test]
    fn visualization_unused_formats_and_article_day() {
        // Live: «Форматы без использования 21».
        let pairs = format_pairs();
        assert_eq!(pairs.len(), 21);
        assert_eq!(pairs[0], (Row::ShortVideo, Platform::VkClips));
        assert_eq!(pairs[20], (Row::LongVideo, Platform::Youtube));
        assert_eq!(STRATEGY_TOPICS.len(), 6);
        assert_eq!(article_date(None, "2026-12-03"), Some(day("2026-12-03")));
        assert_eq!(article_date(Some(None), "2026-12-03"), None);
        assert_eq!(
            article_date(Some(Some(day("2026-12-05"))), ""),
            Some(day("2026-12-05"))
        );
        assert!(!article_listed(" ", "", "javascript:x", None));
        assert!(!article_listed("", "", "#top", None));
        assert!(article_listed("", "", "https://example.com/a", None));
        assert!(article_listed("Статья", "", "", None));
    }
}
