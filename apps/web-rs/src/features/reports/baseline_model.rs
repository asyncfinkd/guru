//! What «Точка отсчёта» writes besides the server's texts.

#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use chrono::{DateTime, NaiveDate, Utc};
use guru_contracts::{ReportGoal, ReportSourceState};

/// The DOM id of the section: history events of a checkpoint open it.
pub const fn anchor(product: bool) -> &'static str {
    if product {
        "report-baseline-product"
    } else {
        "report-baseline"
    }
}

/// A calendar date in the report's local date order.
pub fn day(date: NaiveDate) -> String {
    date.format("%d.%m.%Y").to_string()
}

/// `2026-12-06T10:00:00.123Z` → `2026-12-06 10:00:00 UTC`.
pub fn stamp(at: DateTime<Utc>) -> String {
    at.format("%Y-%m-%d %H:%M:%S UTC").to_string()
}

/// The button names a repeated attempt until a snapshot was saved.
pub const fn capture_label(failed: bool, recorded: bool) -> &'static str {
    match (failed, recorded) {
        (true, _) => "retry",
        (false, true) => "version",
        (false, false) => "first",
    }
}

pub fn hides_goal_source_label(goal: &ReportGoal, current_product: bool) -> bool {
    current_product
        && goal.source.state == ReportSourceState::Goal
        && goal.description.as_deref().is_some_and(|description| {
            let description = description.trim();
            !description.is_empty() && description == goal.source.label.trim()
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_contracts::ReportSource;

    #[test]
    fn dates_and_the_button_match_react() {
        assert_eq!(day("2027-03-01".parse().unwrap()), "01.03.2027");
        let at = "2026-12-06T10:00:09.923Z".parse().unwrap();
        assert_eq!(stamp(at), "2026-12-06 10:00:09 UTC");
        assert_eq!(capture_label(false, false), "first");
        assert_eq!(capture_label(false, true), "version");
        assert_eq!(capture_label(true, true), "retry");
    }

    #[test]
    fn only_a_repeated_current_product_goal_hides_its_source_label() {
        let mut goal = ReportGoal {
            budget: None,
            deadline: None,
            description: Some("20 заявок".into()),
            metric: None,
            source: ReportSource {
                label: " 20 заявок ".into(),
                state: ReportSourceState::Goal,
            },
            target: None,
        };
        assert!(hides_goal_source_label(&goal, true));
        assert!(!hides_goal_source_label(&goal, false));

        goal.source.state = ReportSourceState::Unavailable;
        assert!(!hides_goal_source_label(&goal, true));
        goal.source.state = ReportSourceState::Unset;
        assert!(!hides_goal_source_label(&goal, true));

        goal.source.state = ReportSourceState::Goal;
        goal.source.label = "30 заявок".into();
        assert!(!hides_goal_source_label(&goal, true));

        goal.description = Some(" ".into());
        goal.source.label.clear();
        assert!(!hides_goal_source_label(&goal, true));
        goal.description = None;
        assert!(!hides_goal_source_label(&goal, true));
    }
}
