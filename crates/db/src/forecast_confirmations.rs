//! Gate 5 «Рекомендации Aladdin»: confirmations per scope («Подтвердить», «Сброс подтверждений»). Reads are scoped
//! by membership; writes run after the route checked access (`require_project`).

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

/// An active (not withdrawn) confirmation.
#[derive(Debug, Clone, FromRow)]
pub struct Row {
    pub id: Uuid,
    pub signature: String,
    pub recommendation_id: String,
    pub confirmed_at: DateTime<Utc>,
    pub withdrawn_at: Option<DateTime<Utc>>,
    pub iteration_id: Option<Uuid>,
}

/// The active confirmations of a scope.
pub async fn active(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    scope: &str,
) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.id, c.signature, c.recommendation_id, c.confirmed_at, c.withdrawn_at, link.iteration_id
           from forecast_recommendation_confirmations c
           left join forecast_recommendation_changes link on link.project_id = c.project_id and link.confirmation_id = c.id
          where c.project_id = $1 and c.scope = $3 and c.withdrawn_at is null and {}
          order by c.confirmed_at, c.id",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(scope)
    .fetch_all(pool)
    .await
}

/// Keep accepted priority decisions visible as history, including withdrawn ones.
pub async fn priority_history(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    scope: &str,
) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.id, c.signature, c.recommendation_id, c.confirmed_at, c.withdrawn_at, link.iteration_id
           from forecast_recommendation_confirmations c
           left join forecast_recommendation_changes link on link.project_id = c.project_id and link.confirmation_id = c.id
          where c.project_id = $1 and c.scope = $3 and c.recommendation_id like 'priority-%' and {}
          order by c.confirmed_at desc, c.id desc",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id).bind(user_id).bind(scope).fetch_all(pool).await
}

/// What «Подтвердить» stores.
#[derive(Debug, Clone)]
pub struct Confirm<'a> {
    pub scope: &'a str,
    pub signature: &'a str,
    pub recommendation_id: &'a str,
    pub decision: &'a str,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
}

/// Records a confirmation; an active one with the same signature is kept (returns `false`).
pub async fn confirm(
    pool: &PgPool,
    project_id: Uuid,
    c: &Confirm<'_>,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "insert into forecast_recommendation_confirmations
           (id, project_id, scope, signature, recommendation_id, decision, period_start, period_end)
         values ($1, $2, $3, $4, $5, $6, $7, $8)
         on conflict (project_id, scope, md5(signature)) where withdrawn_at is null do nothing",
    )
    .bind(Uuid::now_v7())
    .bind(project_id)
    .bind(c.scope)
    .bind(c.signature)
    .bind(c.recommendation_id)
    .bind(c.decision)
    .bind(c.period_start)
    .bind(c.period_end)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// «Сброс подтверждений»: withdraws every active confirmation of the scope; returns how many.
pub async fn withdraw_all(
    pool: &PgPool,
    project_id: Uuid,
    scope: &str,
) -> Result<u64, sqlx::Error> {
    let done = sqlx::query(
        "update forecast_recommendation_confirmations set withdrawn_at = now()
          where project_id = $1 and scope = $2 and withdrawn_at is null",
    )
    .bind(project_id)
    .bind(scope)
    .execute(pool)
    .await?;
    Ok(done.rows_affected())
}

/// Connect an accepted recommendation to an existing change; a change is linked only once.
pub async fn link_iteration(
    pool: &PgPool,
    project_id: Uuid,
    confirmation_id: Uuid,
    iteration_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let linked: Option<Uuid> = sqlx::query_scalar(
        "insert into forecast_recommendation_changes (project_id, confirmation_id, iteration_id)
         select c.project_id, c.id, i.id from forecast_recommendation_confirmations c
         join evaluation_iterations i on i.project_id = c.project_id
         where c.project_id = $1 and c.id = $2 and i.id = $3 and c.withdrawn_at is null
         on conflict do nothing returning iteration_id",
    )
    .bind(project_id)
    .bind(confirmation_id)
    .bind(iteration_id)
    .fetch_optional(pool)
    .await?;
    if linked.is_some() {
        return Ok(true);
    }
    sqlx::query_scalar(
        "select exists(select 1 from forecast_recommendation_changes
          where project_id=$1 and confirmation_id=$2 and iteration_id=$3)",
    )
    .bind(project_id)
    .bind(confirmation_id)
    .bind(iteration_id)
    .fetch_one(pool)
    .await
}
