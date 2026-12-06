//! Reports gate · Компания: «Точка отсчёта» (docs/domain/03-calendar-reports-tools.md «Точка отсчёта (live
//! 2.3.526)»).
//!
//! A checkpoint is a frozen copy of what the report knows about the company at the moment «Зафиксировать точку
//! отсчёта» is pressed: the project name, the current goal and the Gate 2 company readiness. The first checkpoint is
//! the baseline; later ones are its versions. A new checkpoint is refused when it would hold the same data as the
//! last one. Facts, plans, forecasts, confirmed strategy decisions and unit economics are part of the legacy
//! snapshot too; their sources are not ported, so they are always empty here.

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::forecasting::metric_from_text;
use crate::gate0::BlockStatus;
use crate::goal::{GoalFields, Metric};
use crate::sidebar::{Owner, Unit};

/// «Цель» as a checkpoint stores it (legacy `g7ReportGoal` of the company: the primary active Gate 0 goal).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GoalSnapshot {
    /// The goal record the values came from; `None` without an active primary goal.
    pub id: Option<Uuid>,
    pub description: Option<String>,
    /// The goal's metric, or the one its description names.
    pub metric: Option<Metric>,
    pub target: Option<Decimal>,
    pub deadline: Option<NaiveDate>,
    pub budget: Option<Decimal>,
    pub allowed_cost: Option<Decimal>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// One Gate 2 company block and its status at the moment of the checkpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readiness {
    /// The sidebar unit key (`company-domain`, …).
    pub key: String,
    pub status: BlockStatus,
}

/// What a checkpoint holds besides its id and time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    /// The project name («Проект» when empty).
    pub name: String,
    pub goal: GoalSnapshot,
    pub readiness: Vec<Readiness>,
}

/// The primary active company goal.
pub struct PrimaryGoal<'a> {
    pub id: Uuid,
    pub fields: &'a GoalFields,
    pub updated_at: DateTime<Utc>,
}

/// «Текущая цель» and the goal of a new checkpoint.
pub fn goal(primary: Option<PrimaryGoal<'_>>) -> GoalSnapshot {
    let Some(p) = primary else {
        return GoalSnapshot::default();
    };
    let f = p.fields;
    GoalSnapshot {
        id: Some(p.id),
        description: f.description.clone(),
        metric: f
            .metric
            .or_else(|| f.description.as_deref().and_then(metric_from_text)),
        target: f.target_value,
        deadline: f.deadline,
        budget: f.budget,
        allowed_cost: f.allowed_cost,
        updated_at: Some(p.updated_at),
    }
}

/// The readiness part: the Gate 2 units of the scope (the company's, or the product's), in sidebar order.
pub fn readiness(units: &[Unit], owner: Owner) -> Vec<Readiness> {
    units
        .iter()
        .filter(|u| u.owner == owner)
        .map(|u| Readiness {
            key: u.key.clone(),
            status: u.status,
        })
        .collect()
}

/// What «Зафиксировать точку отсчёта» does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capture {
    /// Save a new checkpoint.
    Record,
    /// «Предыдущая версия содержит те же данные.»: nothing is saved.
    Unchanged,
}

/// A new checkpoint is saved unless the last one holds the same content.
pub fn capture(last: Option<&Content>, next: &Content) -> Capture {
    if last == Some(next) {
        Capture::Unchanged
    } else {
        Capture::Record
    }
}

/// Where a goal reference leads now (legacy `g7ReportSource` of a `goal` reference).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// «Gate 0 · Цель · <описание или id>» with «Открыть источник →».
    Goal { label: String },
    /// «Источник недоступен · <id>»: the goal was archived or deleted.
    Unavailable { id: Uuid },
    /// «Источник не установлен».
    Unset,
}

/// Resolves a goal id against the active goals `(id, current description)`.
pub fn goal_source(id: Option<Uuid>, active: &[(Uuid, Option<&str>)]) -> Source {
    let Some(id) = id else {
        return Source::Unset;
    };
    match active.iter().find(|(g, _)| *g == id) {
        Some((_, description)) => Source::Goal {
            label: description
                .filter(|d| !d.is_empty())
                .map_or_else(|| id.to_string(), str::to_owned),
        },
        None => Source::Unavailable { id },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn at() -> DateTime<Utc> {
        DateTime::from_str("2026-12-06T10:00:00Z").unwrap()
    }

    #[test]
    fn tochka_otscheta_goal_is_the_primary_goal() {
        assert_eq!(goal(None), GoalSnapshot::default());
        let fields = GoalFields {
            description: Some("155 заявок за квартал".into()),
            target_value: Some(Decimal::from(155)),
            budget: Some(Decimal::from(90000)),
            ..GoalFields::default()
        };
        let g = goal(Some(PrimaryGoal {
            id: id(1),
            fields: &fields,
            updated_at: at(),
        }));
        assert_eq!(g.id, Some(id(1)));
        // No metric chosen: the one the description names.
        assert_eq!(g.metric, Some(Metric::Leads));
        assert_eq!(g.target, Some(Decimal::from(155)));
        assert_eq!(g.budget, Some(Decimal::from(90000)));
        assert_eq!(g.updated_at, Some(at()));
        let chosen = GoalFields {
            metric: Some(Metric::Revenue),
            ..fields
        };
        let g = goal(Some(PrimaryGoal {
            id: id(1),
            fields: &chosen,
            updated_at: at(),
        }));
        assert_eq!(g.metric, Some(Metric::Revenue));
    }

    #[test]
    fn tochka_otscheta_readiness_is_the_company_units() {
        let units = vec![
            Unit::new("company-domain", Owner::Company, BlockStatus::Ready),
            Unit::new("product-x", Owner::Product, BlockStatus::NotStarted),
            Unit::new("company-leads", Owner::Company, BlockStatus::InProgress),
        ];
        assert_eq!(
            readiness(&units, Owner::Product),
            vec![Readiness {
                key: "product-x".into(),
                status: BlockStatus::NotStarted
            }]
        );
        assert_eq!(
            readiness(&units, Owner::Company),
            vec![
                Readiness {
                    key: "company-domain".into(),
                    status: BlockStatus::Ready
                },
                Readiness {
                    key: "company-leads".into(),
                    status: BlockStatus::InProgress
                },
            ]
        );
    }

    #[test]
    fn tochka_otscheta_same_data_is_not_saved_again() {
        let content = Content {
            name: "Проект".into(),
            goal: GoalSnapshot::default(),
            readiness: vec![],
        };
        assert_eq!(capture(None, &content), Capture::Record);
        assert_eq!(capture(Some(&content), &content), Capture::Unchanged);
        let renamed = Content {
            name: "Пиццерия".into(),
            ..content.clone()
        };
        assert_eq!(capture(Some(&content), &renamed), Capture::Record);
        let edited = Content {
            goal: GoalSnapshot {
                updated_at: Some(at()),
                ..GoalSnapshot::default()
            },
            ..content.clone()
        };
        assert_eq!(capture(Some(&content), &edited), Capture::Record);
    }

    #[test]
    fn tochka_otscheta_goal_source() {
        assert_eq!(goal_source(None, &[]), Source::Unset);
        assert_eq!(
            goal_source(Some(id(1)), &[(id(1), Some("Рост заявок"))]),
            Source::Goal {
                label: "Рост заявок".into()
            }
        );
        // An empty description shows the id, as live.
        assert_eq!(
            goal_source(Some(id(1)), &[(id(1), None)]),
            Source::Goal {
                label: id(1).to_string()
            }
        );
        assert_eq!(
            goal_source(Some(id(2)), &[(id(1), None)]),
            Source::Unavailable { id: id(2) }
        );
    }
}
