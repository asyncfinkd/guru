//! Gate 0 «Цель проекта и ограничения» (docs/domain/01-gates-0-2.md).

use chrono::NaiveDate;
use rust_decimal::Decimal;
use thiserror::Error;

use crate::gate0::BlockStatus;
use crate::money;
use crate::text::{self, TextError};

pub const MAX_ACTIVE: usize = 3;
pub const DESCRIPTION_MAX_CHARS: usize = 2000;

/// «Основной показатель».
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    Leads,
    Sales,
    Revenue,
    Profit,
    Cpl,
    Cpa,
    Roi,
}

impl Metric {
    pub const ALL: [Metric; 7] = [
        Metric::Leads,
        Metric::Sales,
        Metric::Revenue,
        Metric::Profit,
        Metric::Cpl,
        Metric::Cpa,
        Metric::Roi,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Metric::Leads => "leads",
            Metric::Sales => "sales",
            Metric::Revenue => "revenue",
            Metric::Profit => "profit",
            Metric::Cpl => "cpl",
            Metric::Cpa => "cpa",
            Metric::Roi => "roi",
        }
    }

    pub fn from_key(key: &str) -> Option<Metric> {
        Metric::ALL.into_iter().find(|m| m.key() == key)
    }
}

/// The six goal fields, validated or not.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GoalFields {
    pub description: Option<String>,
    pub metric: Option<Metric>,
    pub target_value: Option<Decimal>,
    pub deadline: Option<NaiveDate>,
    pub budget: Option<Decimal>,
    pub allowed_cost: Option<Decimal>,
}

impl GoalFields {
    pub fn filled(&self) -> usize {
        [
            self.description.is_some(),
            self.metric.is_some(),
            self.target_value.is_some(),
            self.deadline.is_some(),
            self.budget.is_some(),
            self.allowed_cost.is_some(),
        ]
        .into_iter()
        .filter(|x| *x)
        .count()
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GoalError {
    #[error("description: {0}")]
    Description(TextError),
    #[error("{0}: must be ≥ 0 with at most 2 decimals")]
    Amount(&'static str),
}

impl GoalError {
    pub fn field(&self) -> &'static str {
        match self {
            GoalError::Description(_) => "description",
            GoalError::Amount(f) => f,
        }
    }
}

/// Trim the description; amounts ≥ 0 with ≤ 2 decimals (target value up to 14 integer digits, money 12).
pub fn validate(input: GoalFields) -> Result<GoalFields, GoalError> {
    let description = text::optional_text(input.description.as_deref(), DESCRIPTION_MAX_CHARS)
        .map_err(GoalError::Description)?;
    let check = |field: &'static str, v: Option<Decimal>, digits: u32| match v {
        Some(d) if !money::valid_amount(d, digits) => Err(GoalError::Amount(field)),
        other => Ok(other.map(|d| d.round_dp(2))),
    };
    Ok(GoalFields {
        description,
        metric: input.metric,
        target_value: check("target_value", input.target_value, 14)?,
        deadline: input.deadline,
        budget: check("budget", input.budget, 12)?,
        allowed_cost: check("allowed_cost", input.allowed_cost, 12)?,
    })
}

/// An active goal as the status rule sees it.
pub struct ActiveGoal<'a> {
    pub fields: &'a GoalFields,
    pub is_primary: bool,
}

/// Block status: nothing filled in any active goal → not started; primary fully filled → ready; else in progress.
pub fn status(active: &[ActiveGoal<'_>]) -> BlockStatus {
    if active.iter().all(|g| g.fields.filled() == 0) {
        return BlockStatus::NotStarted;
    }
    match active.iter().find(|g| g.is_primary) {
        Some(p) if p.fields.filled() == 6 => BlockStatus::Ready,
        _ => BlockStatus::InProgress,
    }
}

/// A goal can be added or restored only while fewer than 3 are active.
pub fn can_activate(active_count: usize) -> bool {
    active_count < MAX_ACTIVE
}

/// A newly added or restored goal becomes primary only when no goal is active.
pub fn becomes_primary(active_count: usize) -> bool {
    active_count == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn full() -> GoalFields {
        GoalFields {
            description: Some("155 заявок".into()),
            metric: Some(Metric::Leads),
            target_value: Some(Decimal::from(155)),
            deadline: NaiveDate::from_ymd_opt(2027, 3, 31),
            budget: Some(Decimal::from(300_000)),
            allowed_cost: Some(Decimal::from(2000)),
        }
    }

    /// «Цель проекта и ограничения»: status.
    #[test]
    fn project_goal_status() {
        let empty = GoalFields::default();
        let partial = GoalFields {
            metric: Some(Metric::Sales),
            ..Default::default()
        };
        let full = full();
        assert_eq!(status(&[]), BlockStatus::NotStarted);
        assert_eq!(
            status(&[ActiveGoal {
                fields: &empty,
                is_primary: true
            }]),
            BlockStatus::NotStarted
        );
        assert_eq!(
            status(&[ActiveGoal {
                fields: &partial,
                is_primary: true
            }]),
            BlockStatus::InProgress
        );
        assert_eq!(
            status(&[ActiveGoal {
                fields: &full,
                is_primary: true
            }]),
            BlockStatus::Ready
        );
        // A full additional goal does not make the block ready.
        assert_eq!(
            status(&[
                ActiveGoal {
                    fields: &partial,
                    is_primary: true
                },
                ActiveGoal {
                    fields: &full,
                    is_primary: false
                },
            ]),
            BlockStatus::InProgress
        );
    }

    /// «Цель проекта и ограничения»: at most 3 active goals; primary only when none is active.
    #[test]
    fn project_goal_limits() {
        assert!(can_activate(0) && can_activate(2));
        assert!(!can_activate(3));
        assert!(becomes_primary(0));
        assert!(!becomes_primary(1));
    }

    /// «Цель проекта и ограничения»: field rules.
    #[test]
    fn project_goal_validation() {
        let v = validate(GoalFields {
            description: Some("  ".into()),
            target_value: Some(Decimal::from_str("155.500").unwrap()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(v.description, None);
        assert_eq!(v.target_value.unwrap().to_string(), "155.50");
        let e = validate(GoalFields {
            budget: Some(Decimal::from(-1)),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.field(), "budget");
        let e = validate(GoalFields {
            allowed_cost: Some(Decimal::from_str("1.001").unwrap()),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.field(), "allowed_cost");
        for m in Metric::ALL {
            assert_eq!(Metric::from_key(m.key()), Some(m));
        }
    }
}
