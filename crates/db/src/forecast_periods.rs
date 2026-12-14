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
    pub plan_version_id: Option<Uuid>,
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    scope: &str,
) -> Result<Option<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select f.change, f.duration, f.custom, f.plan_version_id from forecast_periods f
          where f.project_id = $1 and f.scope = $3 and {}",
        project_access("f.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(scope)
    .fetch_optional(pool)
    .await
}
/// Writes the settings only when they are still `previous` (`None`: no row yet), the state the change was computed
/// from: `false` when another request changed them in the meantime; reload and apply the change again.
pub async fn save(
    pool: &PgPool,
    project_id: Uuid,
    scope: &str,
    previous: Option<&Row>,
    r: &Row,
) -> Result<bool, sqlx::Error> {
    let written = match previous {
        None => sqlx::query(
            "insert into forecast_periods (project_id, scope, change, duration, custom, plan_version_id) values ($1, $2, $3, $4, $5, $6)
             on conflict (project_id, scope) do nothing",
        )
        .bind(project_id)
        .bind(scope)
        .bind(&r.change)
        .bind(&r.duration)
        .bind(&r.custom)
        .bind(r.plan_version_id)
        .execute(pool)
        .await?,
        Some(p) => sqlx::query(
            "update forecast_periods set change = $3, duration = $4, custom = $5, plan_version_id = $6, updated_at = now()
              where project_id = $1 and scope = $2 and change = $7 and duration = $8 and custom = $9
                and plan_version_id is not distinct from $10",
        )
        .bind(project_id)
        .bind(scope)
        .bind(&r.change)
        .bind(&r.duration)
        .bind(&r.custom)
        .bind(r.plan_version_id)
        .bind(&p.change)
        .bind(&p.duration)
        .bind(&p.custom)
        .bind(p.plan_version_id)
        .execute(pool)
        .await?,
    };
    Ok(written.rows_affected() > 0)
}
