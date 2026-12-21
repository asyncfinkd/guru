//! Project passport «Показатели проекта»: the statistics the passport fetch received (`passport_metric_facts`). Reads
//! are scoped by membership; writes run in the fetch job after it checked access (`require_project`).

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct Row {
    pub scope: String,
    pub source: String,
    pub role: String,
    pub metric: String,
    pub resource_id: String,
    pub page_url: Option<String>,
    /// The Metrika goal the slice was read with (`""` = none).
    pub goal_id: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub value: f64,
    pub complete: bool,
    pub currency: String,
    pub received_at: DateTime<Utc>,
}

/// The facts of a scope (`company`, `category:<id>`, `product:<id>`).
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    scope: &str,
) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select f.scope, f.source, f.role, f.metric, f.resource_id, f.goal_id, f.page_url, f.period_start, f.period_end,
                f.value::float8 as value, f.complete, f.currency, f.received_at
           from passport_metric_facts f
          where f.project_id = $1 and f.scope = $2 and {}
          order by f.source, f.role, f.metric",
        project_access("f.project_id", "$3")
    )))
    .bind(project_id)
    .bind(scope)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Facts of every scope of the project, in one read.
pub async fn list_all(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select f.scope, f.source, f.role, f.metric, f.resource_id, f.goal_id, f.page_url, f.period_start, f.period_end,
                 f.value::float8 as value, f.complete, f.currency, f.received_at
           from passport_metric_facts f where f.project_id = $1 and {} order by f.scope, f.source, f.role, f.metric",
        project_access("f.project_id", "$2")
    )))
    .bind(project_id).bind(user_id).fetch_all(pool).await
}

/// One received slice: the totals of a period.
#[derive(Debug, Clone)]
pub struct NewSlice<'a> {
    pub scope: &'a str,
    pub source: &'a str,
    pub role: &'a str,
    pub resource_id: &'a str,
    pub page_url: Option<&'a str>,
    /// The Metrika goal read with the slice (`""` = none).
    pub goal_id: &'a str,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub complete: bool,
    pub currency: &'a str,
    pub metrics: &'a [(String, f64)],
}

/// Replaces the rows of the slice's scope, source and role in one transaction.
pub async fn save(pool: &PgPool, project_id: Uuid, s: &NewSlice<'_>) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    if let Some(url) = s.page_url {
        // Keep independently verified metrics for the same scope, URL and dates if one provider
        // response was incomplete. A changed URL/resource/period cannot reuse old facts.
        sqlx::query("delete from passport_metric_facts where project_id=$1 and scope=$2 and source=$3 and role=$4
            and (resource_id <> $5 or page_url is distinct from $6 or period_start <> $7 or period_end <> $8
                or (metric in ('target_visits','goal_reaches','metrika_conversion') and goal_id <> $9))")
            .bind(project_id).bind(s.scope).bind(s.source).bind(s.role).bind(s.resource_id).bind(url)
            .bind(s.period_start).bind(s.period_end).bind(s.goal_id).execute(&mut *tx).await?;
    } else {
        sqlx::query("delete from passport_metric_facts where project_id = $1 and scope = $2 and source = $3 and role = $4")
            .bind(project_id).bind(s.scope).bind(s.source).bind(s.role).execute(&mut *tx).await?;
    }
    for (metric, value) in s.metrics {
        sqlx::query(
            "insert into passport_metric_facts (project_id, scope, source, role, metric, resource_id, period_start,
                period_end, value, complete, currency, goal_id, page_url)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9::float8::numeric(20, 6), $10, $11, $12, $13)
             on conflict (project_id, scope, source, role, metric) do update set
                resource_id=excluded.resource_id, period_start=excluded.period_start, period_end=excluded.period_end,
                value=excluded.value, complete=excluded.complete, currency=excluded.currency, goal_id=excluded.goal_id,
                page_url=excluded.page_url, received_at=now()",
        )
        .bind(project_id).bind(s.scope).bind(s.source).bind(s.role).bind(metric).bind(s.resource_id)
        .bind(s.period_start).bind(s.period_end).bind(value).bind(s.complete).bind(s.currency).bind(s.goal_id).bind(s.page_url)
        .execute(&mut *tx).await?;
    }
    tx.commit().await
}
