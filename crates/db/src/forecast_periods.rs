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
#[derive(Debug, Clone, FromRow)]
pub struct GoalBinding {
    pub plan_id: Uuid,
    pub campaign_id: Uuid,
    pub snapshot: serde_json::Value,
    pub selected_at: chrono::DateTime<chrono::Utc>,
}

pub struct GoalBindingInput {
    pub plan_id: Uuid,
    pub campaign_id: Uuid,
    pub snapshot: serde_json::Value,
    pub goal_id: Uuid,
    pub product_goal: bool,
    pub goal_version: i64,
}

pub async fn goal_bindings(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    scope: &str,
) -> Result<Vec<GoalBinding>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!("select plan_id,campaign_id,snapshot,selected_at from forecast_plan_goal_bindings where project_id=$1 and scope=$3 and {}", project_access("$1", "$2"))))
        .bind(project).bind(user).bind(scope).fetch_all(pool).await
}

/// Writes the settings only when they are still `previous` (`None`: no row yet), the state the change was computed
/// from: `false` when another request changed them in the meantime; reload and apply the change again.
pub async fn save(
    pool: &PgPool,
    project_id: Uuid,
    scope: &str,
    previous: Option<&Row>,
    r: &Row,
    binding: Option<&GoalBindingInput>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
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
        .execute(&mut *tx)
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
        .execute(&mut *tx)
        .await?,
    };
    if written.rows_affected() == 0 {
        return Ok(false);
    }
    if let Some(binding) = binding {
        let version: Option<i64> = if binding.product_goal {
            sqlx::query_scalar(
                "select version from product_goals where project_id=$1 and product_id=$2 for share",
            )
            .bind(project_id)
            .bind(binding.goal_id)
            .fetch_optional(&mut *tx)
            .await?
        } else {
            sqlx::query_scalar("select version from company_goals where project_id=$1 and id=$2 and is_primary and archived_at is null for share")
                .bind(project_id).bind(binding.goal_id).fetch_optional(&mut *tx).await?
        };
        if version != Some(binding.goal_version) {
            return Ok(false);
        }
        sqlx::query("insert into forecast_plan_goal_bindings(project_id,scope,plan_id,campaign_id,snapshot) values($1,$2,$3,$4,$5) on conflict do nothing")
            .bind(project_id).bind(scope).bind(binding.plan_id).bind(binding.campaign_id).bind(&binding.snapshot).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(true)
}

pub async fn report_changes(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
) -> Result<Vec<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select forecast_id,iteration_id from forecast_report_changes where project_id=$1 and {}",
        project_access("$1", "$2")
    )))
    .bind(project)
    .bind(user)
    .fetch_all(pool)
    .await
}

/// The same change can be linked to one immutable forecast. Repeating the same request is idempotent.
pub async fn link_report_change(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    forecast: Uuid,
    iteration: Uuid,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(sqlx::AssertSqlSafe(format!("insert into forecast_report_changes(project_id,forecast_id,iteration_id) select $1,$3,$4 where {} on conflict do nothing", project_access("$1", "$2"))))
        .bind(project).bind(user).bind(forecast).bind(iteration).execute(&mut *tx).await?;
    let linked: Option<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("select forecast_id from forecast_report_changes where project_id=$1 and iteration_id=$3 and {}", project_access("$1", "$2"))))
        .bind(project).bind(user).bind(iteration).fetch_optional(&mut *tx).await?;
    tx.commit().await?;
    Ok(linked == Some(forecast))
}
