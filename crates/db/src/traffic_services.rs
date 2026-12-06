//! Gate 2 «Готовность к трафику»: the «Готово» marks of the company service steps. Reads are scoped by
//! membership; writes run after the route checked access (`require_project`).

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct DoneStep {
    pub service_id: String,
    pub step_id: String,
}

/// Every done step of the project's company services.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<DoneStep>, sqlx::Error> {
    sqlx::query_as(&format!(
        "select s.service_id, s.step_id from company_service_steps s where s.project_id = $1 and {}
          order by s.service_id, s.step_id",
        project_access("s.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Marks a step done or clears the mark.
pub async fn set(
    pool: &PgPool,
    project_id: Uuid,
    service_id: &str,
    step_id: &str,
    done: bool,
) -> Result<(), sqlx::Error> {
    let sql = if done {
        "insert into company_service_steps (project_id, service_id, step_id) values ($1, $2, $3)
         on conflict do nothing"
    } else {
        "delete from company_service_steps where project_id = $1 and service_id = $2 and step_id = $3"
    };
    sqlx::query(sql)
        .bind(project_id)
        .bind(service_id)
        .bind(step_id)
        .execute(pool)
        .await?;
    Ok(())
}
