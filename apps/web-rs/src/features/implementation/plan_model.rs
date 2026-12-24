//! Pure rules of the content plan (React `content-plan-query.ts` and
//! `content-plan-direction.tsx`).

use chrono::Datelike;
use guru_contracts::{
    ImplementationToolGroup, ImplementationToolStatus, NaiveDate, PlanRow, PlanRowView, PlanTopic,
    Uuid,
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
}
