//! Gate 0 «Бизнес-цель · Продукт/Услуга». Scoped by membership in every query.

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::product_strategy::SaveOutcome;
use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct GoalRow {
    pub product_id: Uuid,
    pub metric: Option<String>,
    pub mode: String,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub weeks: Option<Decimal>,
    pub budget: Option<Decimal>,
    pub planned_sales: Option<Decimal>,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

/// Per-metric values; `metric` '' = typed before any metric was chosen.
#[derive(Debug, Clone, FromRow)]
pub struct DetailRow {
    pub metric: String,
    pub range_target: Option<Decimal>,
    pub weekly_target: Option<Decimal>,
    pub description: Option<String>,
    pub allowed_cost: Option<Decimal>,
}

#[derive(Debug, Clone)]
pub struct Goal {
    pub row: GoalRow,
    /// In metric order of creation is not kept: sorted by metric key.
    pub details: Vec<DetailRow>,
}

const COLUMNS: &str = "g.product_id, g.metric, g.mode, g.start_date, g.end_date, g.weeks, g.budget, \
     g.planned_sales, g.version, g.updated_at";

pub struct GoalValues<'a> {
    pub metric: Option<&'a str>,
    pub mode: &'a str,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub weeks: Option<Decimal>,
    pub budget: Option<Decimal>,
    pub planned_sales: Option<Decimal>,
    /// The current metric's values; the target goes to the weekly or the period slot.
    pub weekly_slot: bool,
    pub target: Option<Decimal>,
    pub description: Option<&'a str>,
    pub allowed_cost: Option<Decimal>,
}

async fn details<'e>(
    exec: impl sqlx::PgExecutor<'e>,
    product_id: Uuid,
) -> Result<Vec<DetailRow>, sqlx::Error> {
    sqlx::query_as(
        "select metric, range_target, weekly_target, description, allowed_cost
           from product_goal_details where product_id = $1 order by metric",
    )
    .bind(product_id)
    .fetch_all(exec)
    .await
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<Goal>, sqlx::Error> {
    let row: Option<GoalRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from product_goals g where g.product_id = $3 and g.project_id = $1 and {}",
        project_access("g.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await?;
    match row {
        Some(row) => Ok(Some(Goal {
            details: details(pool, product_id).await?,
            row,
        })),
        None => Ok(None),
    }
}

/// Compare-and-swap save; `expected_version` 0 inserts. Values typed before a metric was chosen move to the
/// first metric chosen when that metric has none of its own.
pub async fn save(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    expected_version: i64,
    v: GoalValues<'_>,
) -> Result<SaveOutcome<Goal>, sqlx::Error> {
    let sql = if expected_version == 0 {
        format!(
            "insert into product_goals as g (product_id, project_id, metric, mode, start_date, end_date, weeks,
                 budget, planned_sales)
             select $3, $1, $4, $5, $6, $7, $8, $9, $10 where {} on conflict (product_id) do nothing
             returning {COLUMNS}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update product_goals g set metric = $4, mode = $5, start_date = $6, end_date = $7, weeks = $8,
                 budget = $9, planned_sales = $10, version = g.version + 1, updated_at = now()
              where g.product_id = $3 and g.project_id = $1 and g.version = $11 and {} returning {COLUMNS}",
            project_access("g.project_id", "$2")
        )
    };
    let mut tx = pool.begin().await?;
    let saved: Option<GoalRow> = sqlx::query_as(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(product_id)
        .bind(v.metric)
        .bind(v.mode)
        .bind(v.start_date)
        .bind(v.end_date)
        .bind(v.weeks)
        .bind(v.budget)
        .bind(v.planned_sales)
        .bind(expected_version)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(row) = saved else {
        tx.rollback().await?;
        return Ok(SaveOutcome::VersionMismatch(
            get(pool, user_id, project_id, product_id).await?,
        ));
    };
    let key = v.metric.unwrap_or("");
    if !key.is_empty() {
        sqlx::query(
            "update product_goal_details set metric = $2 where product_id = $1 and metric = ''
               and not exists (select 1 from product_goal_details where product_id = $1 and metric = $2)",
        )
        .bind(product_id)
        .bind(key)
        .execute(&mut *tx)
        .await?;
    }
    let slot = if v.weekly_slot {
        "weekly_target"
    } else {
        "range_target"
    };
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into product_goal_details (product_id, metric, {slot}, description, allowed_cost)
         values ($1, $2, $3, $4, $5)
         on conflict (product_id, metric) do update
            set {slot} = excluded.{slot}, description = excluded.description, allowed_cost = excluded.allowed_cost"
    )))
    .bind(product_id)
    .bind(key)
    .bind(v.target)
    .bind(v.description)
    .bind(v.allowed_cost)
    .execute(&mut *tx)
    .await?;
    let details = details(&mut *tx, product_id).await?;
    tx.commit().await?;
    Ok(SaveOutcome::Saved(Goal { row, details }))
}
