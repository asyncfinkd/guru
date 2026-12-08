//! Gate 5 «Цель и период»: the forecast period settings per scope. Reads are scoped by membership; writes run
//! after the route checked access (`require_project`).

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct Row {
    pub change: String,
    /// `""` until a duration is chosen.
    pub duration: String,
    pub custom: String,
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    scope: &str,
) -> Result<Option<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select f.change, f.duration, f.custom from forecast_periods f
          where f.project_id = $1 and f.scope = $3 and {}",
        project_access("f.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(scope)
    .fetch_optional(pool)
    .await
}

pub async fn save(
    pool: &PgPool,
    project_id: Uuid,
    scope: &str,
    r: &Row,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into forecast_periods (project_id, scope, change, duration, custom) values ($1, $2, $3, $4, $5)
         on conflict (project_id, scope) do update set change = excluded.change, duration = excluded.duration,
           custom = excluded.custom, updated_at = now()",
    )
    .bind(project_id)
    .bind(scope)
    .bind(&r.change)
    .bind(&r.duration)
    .bind(&r.custom)
    .execute(pool)
    .await?;
    Ok(())
}
