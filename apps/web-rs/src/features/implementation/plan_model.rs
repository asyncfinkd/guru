//! Pure rules of the content plan (React `content-plan-query.ts` and
//! `content-plan-direction.tsx`).

use chrono::Datelike;
use guru_contracts::{
    CalendarEventStatus, ImplementationToolGroup, ImplementationToolStatus, NaiveDate,
    PlanActivityKind, PlanCalendarItem, PlanCalendarPublication, PlanPaidDates, PlanRow,
    PlanRowView, PlanTopic, PlanVisualization, Uuid,
};
use guru_ui::StatusKind;

/// `Intl` «month: long» alone: the nominative.
const MONTHS: [&str; 12] = [
    "январь",
    "февраль",
    "март",
    "апрель",
    "май",
    "июнь",
    "июль",
    "август",
    "сентябрь",
    "октябрь",
    "ноябрь",
    "декабрь",
];

pub fn month_name(date: NaiveDate) -> &'static str {
    MONTHS[date.month0() as usize]
}

/// `Intl` «day: numeric, month: long»: the genitive.
const OF_MONTHS: [&str; 12] = [
    "января",
    "февраля",
    "марта",
    "апреля",
    "мая",
    "июня",
    "июля",
    "августа",
    "сентября",
    "октября",
    "ноября",
    "декабря",
];

pub(super) fn of_month(date: NaiveDate) -> &'static str {
    OF_MONTHS[date.month0() as usize]
}

/// «30 ноября».
pub fn day_label(date: NaiveDate) -> String {
    format!("{} {}", date.day(), of_month(date))
}

/// The key of a week's label and its values: «1–7 декабря 2026», «30 ноября –
/// 6 декабря 2026» or «28 декабря 2026 – 3 января 2027».
pub fn week_parts(start: NaiveDate, end: NaiveDate) -> (&'static str, [(&'static str, String); 6]) {
    let key = if start.year() != end.year() {
        "weekYears"
    } else if start.month() == end.month() {
        "weekSame"
    } else {
        "weekLabel"
    };
    let parts = [
        ("from", start.day().to_string()),
        ("fromMonth", of_month(start).to_owned()),
        ("fromYear", start.year().to_string()),
        ("to", end.day().to_string()),
        ("month", of_month(end).to_owned()),
        ("year", end.year().to_string()),
    ];
    (key, parts)
}

/// «06.12.2026», or two of them for a longer period.
pub fn paid_dates(period: &PlanPaidDates) -> String {
    let day = |date: NaiveDate| date.format("%d.%m.%Y").to_string();
    if period.start == period.end {
        return day(period.start);
    }
    format!("{} – {}", day(period.start), day(period.end))
}

/// What a day of the calendar shows for a filter: all kinds, or one of them.
/// The publications are the project's own, the prepared ads are paid.
pub struct Shown {
    pub items: Vec<Uuid>,
    pub publications: Vec<Uuid>,
}

impl Shown {
    pub fn new(day: &Column, filter: Option<PlanActivityKind>) -> Self {
        let of = |kind| filter.is_none_or(|filter| filter == kind);
        let items = day.items.iter().filter(|item| of(item.kind));
        let own = day.publications.iter();
        let own = own.filter(|_| of(PlanActivityKind::Owned));
        let ads = day.prepared_ads.iter();
        let ads = ads.filter(|_| of(PlanActivityKind::Paid));
        Self {
            items: items.map(|item| item.id).collect(),
            publications: own.chain(ads).map(|item| item.id).collect(),
        }
    }

    pub fn total(&self) -> usize {
        self.items.len() + self.publications.len()
    }
}

/// «Банк идей» (no date) or a day of the week.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub date: Option<NaiveDate>,
    pub items: Vec<PlanCalendarItem>,
    pub publications: Vec<PlanCalendarPublication>,
    pub prepared_ads: Vec<PlanCalendarPublication>,
}

/// The column of `date`; `None` is the bank.
pub fn column(viz: &PlanVisualization, date: Option<NaiveDate>) -> Option<Column> {
    let Some(date) = date else {
        return Some(Column {
            date,
            items: viz.bank.clone(),
            publications: Vec::new(),
            prepared_ads: Vec::new(),
        });
    };
    let day = viz.days.iter().find(|day| day.date == date)?;
    Some(Column {
        date: Some(date),
        items: day.items.clone(),
        publications: day.publications.clone(),
        prepared_ads: day.prepared_ads.clone(),
    })
}

/// Whether an activity dropped on a column moves; one of its own stays.
pub fn moves_to(column: &Column, id: Uuid) -> bool {
    let own = column.items.iter().find(|item| item.id == id);
    own.is_none_or(|item| item.date != column.date)
}

/// «Запланированные публикации в общем календаре за неделю», without the
/// cancelled ones.
pub fn weekly_publications(viz: &PlanVisualization) -> usize {
    let days = viz.days.iter().flat_map(|day| &day.publications);
    days.filter(|publication| publication.status != CalendarEventStatus::Cancelled)
        .count()
}

/// The key of the period's label and its values: «1–30 ноябрь 2026» or
/// «30 ноябрь – 6 декабрь 2026».
pub fn period_parts(
    start: NaiveDate,
    end: NaiveDate,
) -> (&'static str, [(&'static str, String); 5]) {
    let same = (start.year(), start.month()) == (end.year(), end.month());
    let parts = [
        ("from", start.day().to_string()),
        ("fromMonth", month_name(start).to_owned()),
        ("to", end.day().to_string()),
        ("month", month_name(end).to_owned()),
        ("year", end.year().to_string()),
    ];
    (
        if same {
            "periodLabelSame"
        } else {
            "periodLabel"
        },
        parts,
    )
}

/// `Number(text)` of a number input when it is an integer; blank text is not saved.
pub fn whole_number(text: &str) -> Option<i64> {
    let number: f64 = text.trim().parse().ok()?;
    (number.fract() == 0.0 && number.abs() < 9_007_199_254_740_992.0).then_some(number as i64)
}

/// The planned activity of a row's topic.
pub fn planned(row: &PlanRowView, topic: Option<PlanTopic>) -> Option<Uuid> {
    let topic = topic?;
    row.topics.iter().find(|item| item.topic == topic)?.activity
}

/// Rows whose platforms are listed; the others name them in the texts.
pub fn lists_platforms(row: &PlanRowView) -> bool {
    row.kind.is_none() || row.row == PlanRow::PaidReach
}

/// The groups that live in the content plan: the blog under it, the others at
/// an activity.
pub fn in_plan(group: ImplementationToolGroup) -> bool {
    use ImplementationToolGroup::*;
    matches!(group, Pr | Article | Cart | Email | Loyalty)
}

pub const fn tool_tone(status: ImplementationToolStatus) -> StatusKind {
    match status {
        ImplementationToolStatus::NoImplementation | ImplementationToolStatus::NotStarted => {
            StatusKind::NotStarted
        }
        ImplementationToolStatus::Ready => StatusKind::Ready,
        ImplementationToolStatus::NotNeeded => StatusKind::NotRequired,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(start: &str, end: &str) -> String {
        let (key, parts) = period_parts(start.parse().unwrap(), end.parse().unwrap());
        let parts = parts.map(|(_, value)| value).join(" ");
        format!("{key}: {parts}")
    }

    #[test]
    fn a_period_names_its_months_once_when_they_are_the_same() {
        assert_eq!(
            label("2026-11-01", "2026-11-30"),
            "periodLabelSame: 1 ноябрь 30 ноябрь 2026"
        );
        assert_eq!(
            label("2026-12-28", "2027-01-03"),
            "periodLabel: 28 декабрь 3 январь 2027"
        );
        // The same month of another year.
        assert!(label("2026-05-01", "2027-05-01").starts_with("periodLabel:"));
    }

    #[test]
    fn only_whole_counts_are_saved() {
        assert_eq!(whole_number("12"), Some(12));
        assert_eq!(whole_number("1e2"), Some(100));
        assert_eq!(whole_number("-3"), Some(-3));
        assert_eq!(whole_number("1.5"), None);
        assert_eq!(whole_number(""), None);
    }

    #[test]
    fn a_week_names_only_what_differs() {
        let label = |start: &str, end: &str| {
            let (key, parts) = week_parts(start.parse().unwrap(), end.parse().unwrap());
            format!("{key}: {}", parts.map(|(_, value)| value).join(" "))
        };
        assert_eq!(
            label("2026-12-07", "2026-12-13"),
            "weekSame: 7 декабря 2026 13 декабря 2026"
        );
        assert!(label("2026-11-30", "2026-12-06").starts_with("weekLabel: 30 ноября"));
        assert!(
            label("2026-12-28", "2027-01-03").starts_with("weekYears: 28 декабря 2026 3 января")
        );
        assert_eq!(day_label("2026-05-09".parse().unwrap()), "9 мая");
    }

    #[test]
    fn a_paid_period_of_one_day_is_one_date() {
        let dates = |start: &str, end: &str| {
            paid_dates(&PlanPaidDates {
                start: start.parse().unwrap(),
                end: end.parse().unwrap(),
            })
        };
        assert_eq!(dates("2026-12-06", "2026-12-06"), "06.12.2026");
        assert_eq!(dates("2026-12-06", "2027-01-04"), "06.12.2026 – 04.01.2027");
    }

    #[test]
    fn a_day_filters_its_cards_and_takes_only_other_ones() {
        let date: NaiveDate = "2026-12-30".parse().unwrap();
        let item = |n, kind, date| PlanCalendarItem {
            date,
            id: Uuid::from_u128(n),
            kind,
            number: Some(1),
            options: Vec::new(),
            row: PlanRow::Pr,
            source: guru_contracts::PlanCalendarSource::Activity,
            title: String::new(),
        };
        let publication = |n| PlanCalendarPublication {
            creative_material: false,
            date,
            format: String::new(),
            id: Uuid::from_u128(n),
            row: None,
            status: CalendarEventStatus::Planned,
            title: String::new(),
        };
        let day = Column {
            date: Some(date),
            items: vec![
                item(1, PlanActivityKind::External, Some(date)),
                item(2, PlanActivityKind::Paid, Some(date)),
            ],
            publications: vec![publication(3)],
            prepared_ads: vec![publication(4), publication(5)],
        };
        let total = |filter| Shown::new(&day, filter).total();
        assert_eq!(total(None), 5);
        assert_eq!(total(Some(PlanActivityKind::Owned)), 1);
        assert_eq!(total(Some(PlanActivityKind::Paid)), 3);
        assert_eq!(total(Some(PlanActivityKind::External)), 1);
        assert!(!moves_to(&day, Uuid::from_u128(1)));
        assert!(moves_to(&day, Uuid::from_u128(9)));
        // A bank lists dated activities of other weeks too: they lose the date.
        let bank = Column {
            date: None,
            items: vec![
                item(1, PlanActivityKind::Paid, Some(date)),
                item(2, PlanActivityKind::Paid, None),
            ],
            publications: Vec::new(),
            prepared_ads: Vec::new(),
        };
        assert!(moves_to(&bank, Uuid::from_u128(1)));
        assert!(!moves_to(&bank, Uuid::from_u128(2)));
    }
}
