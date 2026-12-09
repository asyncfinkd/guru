//! Gate 2 «Готовность к трафику»: the saved results of the company service steps. Reads are scoped by
//! membership; writes run after the route checked access (`require_project`).

use sqlx::{Executor, FromRow, PgPool, Postgres};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct SavedStep {
    pub service_id: String,
    pub step_id: String,
    /// `done`, `failed`, `review` or `not_needed`.
    pub result: String,
    /// What the result was saved for (`guru_domain::legal_protection`); usually empty.
    pub value: String,
}

/// Every saved step of the project's company services.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<SavedStep>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select s.service_id, s.step_id, s.result, s.value from company_service_steps s where s.project_id = $1 and {}
          order by s.service_id, s.step_id",
        project_access("s.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Saves a step's result with what it applies to (`value`, usually empty), or clears it (`None`).
pub async fn set(
    pool: &PgPool,
    project_id: Uuid,
    service_id: &str,
    step_id: &str,
    result: Option<(&str, &str)>,
) -> Result<(), sqlx::Error> {
    set_on(pool, project_id, service_id, step_id, result).await
}

pub(crate) async fn set_on<'e>(
    executor: impl Executor<'e, Database = Postgres>,
    project_id: Uuid,
    service_id: &str,
    step_id: &str,
    result: Option<(&str, &str)>,
) -> Result<(), sqlx::Error> {
    let query = match result {
        Some((r, value)) => sqlx::query(
            "insert into company_service_steps (project_id, service_id, step_id, result, value)
             values ($1, $2, $3, $4, $5)
             on conflict (project_id, service_id, step_id) do update set result = excluded.result, value = excluded.value",
        )
        .bind(project_id)
        .bind(service_id)
        .bind(step_id)
        .bind(r)
        .bind(value),
        None => sqlx::query(
            "delete from company_service_steps where project_id = $1 and service_id = $2 and step_id = $3",
        )
        .bind(project_id)
        .bind(service_id)
        .bind(step_id),
    };
    query.execute(executor).await?;
    Ok(())
}

/// Clears the marks of a service's steps that are not in `keep` (steps deleted in «Изменить»).
pub(crate) async fn retain<'e>(
    executor: impl Executor<'e, Database = Postgres>,
    project_id: Uuid,
    service_id: &str,
    keep: &[String],
) -> Result<(), sqlx::Error> {
    sqlx::query_as::<_, (String,)>(
        "delete from company_service_steps where project_id = $1 and service_id = $2 and step_id <> all($3) returning step_id",
    )
    .bind(project_id)
    .bind(service_id)
    .bind(keep)
    .fetch_all(executor)
    .await?;
    Ok(())
}
