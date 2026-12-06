//! Gate 4 «Оценка и оптимизация» · «6. Журнал изменений»: a recorded change (iteration) — было → стало → гипотеза →
//! метрика → дата проверки → статус → итог (docs/domain/02-gates-3-5.md «Nine blocks» 6, «Change journal»). Legacy
//! `G5_CHANGE_LEVELS`, `G5_CHANGE_STATUSES`, `G5_TARGET_METRICS` and the iteration record of `state.gate5.iterations`.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// «Уровень» of a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalIterationLevel)]
pub enum Level {
    Campaign,
    Group,
    Ad,
    Keyword,
    Placement,
    Bid,
    Budget,
    Strategy,
    Landing,
    Offer,
}

impl Level {
    pub const ALL: [Level; 10] = [
        Level::Campaign,
        Level::Group,
        Level::Ad,
        Level::Keyword,
        Level::Placement,
        Level::Bid,
        Level::Budget,
        Level::Strategy,
        Level::Landing,
        Level::Offer,
    ];
}

/// «Статус» of a change, in its working order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalIterationStatus)]
pub enum Status {
    /// «Запланировано».
    Planned,
    /// «Внесено».
    Applied,
    /// «Проверяется».
    Checking,
    /// «Сработало».
    Worked,
    /// «Не сработало».
    NotWorked,
    /// «Откатить».
    Rollback,
    /// «Зафиксировано».
    Fixed,
}

impl Status {
    pub const ALL: [Status; 7] = [
        Status::Planned,
        Status::Applied,
        Status::Checking,
        Status::Worked,
        Status::NotWorked,
        Status::Rollback,
        Status::Fixed,
    ];
}

/// «Метрика» the change is meant to move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalIterationMetric)]
pub enum TargetMetric {
    Cpa,
    Cpl,
    Ctr,
    Cr,
    Leads,
    Spend,
    Roas,
}

impl TargetMetric {
    pub const ALL: [TargetMetric; 7] = [
        TargetMetric::Cpa,
        TargetMetric::Cpl,
        TargetMetric::Ctr,
        TargetMetric::Cr,
        TargetMetric::Leads,
        TargetMetric::Spend,
        TargetMetric::Roas,
    ];
}

/// A change as entered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Iteration {
    pub change_date: NaiveDate,
    pub level: Level,
    pub before: String,
    pub after: String,
    pub reason: String,
    pub hypothesis: String,
    pub target_metric: Option<TargetMetric>,
    pub check_date: Option<NaiveDate>,
    pub status: Status,
    pub outcome: String,
}

pub const MAX_TEXT: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum IterationError {
    /// «Стало» is what was changed: without it there is nothing to check.
    #[error("the change («Стало») is empty")]
    EmptyChange,
    #[error("a text is longer than {MAX_TEXT} characters")]
    TooLong,
    /// The check cannot come before the change.
    #[error("the check date is before the change date")]
    CheckBeforeChange,
}

/// Checks an entered change (02 «Change journal»).
pub fn validate(i: &Iteration) -> Result<(), IterationError> {
    if i.after.trim().is_empty() {
        return Err(IterationError::EmptyChange);
    }
    if [&i.before, &i.after, &i.reason, &i.hypothesis, &i.outcome]
        .iter()
        .any(|t| t.chars().count() > MAX_TEXT)
    {
        return Err(IterationError::TooLong);
    }
    if i.check_date.is_some_and(|c| c < i.change_date) {
        return Err(IterationError::CheckBeforeChange);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Iteration {
        Iteration {
            change_date: NaiveDate::from_ymd_opt(2026, 11, 10).unwrap(),
            level: Level::Keyword,
            before: "ставка 20 ₽".into(),
            after: "ставка 15 ₽".into(),
            reason: "CPA выше цели".into(),
            hypothesis: "CPA снизится".into(),
            target_metric: Some(TargetMetric::Cpa),
            check_date: NaiveDate::from_ymd_opt(2026, 11, 24),
            status: Status::Planned,
            outcome: String::new(),
        }
    }

    #[test]
    fn nine_blocks_change_journal_validation() {
        assert_eq!(validate(&base()), Ok(()));
        let empty = Iteration {
            after: "  ".into(),
            ..base()
        };
        assert_eq!(validate(&empty), Err(IterationError::EmptyChange));
        let early = Iteration {
            check_date: NaiveDate::from_ymd_opt(2026, 11, 9),
            ..base()
        };
        assert_eq!(validate(&early), Err(IterationError::CheckBeforeChange));
        let same_day = Iteration {
            check_date: NaiveDate::from_ymd_opt(2026, 11, 10),
            ..base()
        };
        assert_eq!(validate(&same_day), Ok(()));
        let long = Iteration {
            outcome: "x".repeat(MAX_TEXT + 1),
            ..base()
        };
        assert_eq!(validate(&long), Err(IterationError::TooLong));
    }

    #[test]
    fn nine_blocks_change_journal_lists() {
        assert_eq!(Level::ALL.len(), 10);
        assert_eq!(Status::ALL.len(), 7);
        assert_eq!(TargetMetric::ALL.len(), 7);
        assert_eq!(
            serde_json::to_string(&Status::NotWorked).unwrap(),
            "\"not_worked\""
        );
    }
}
