//! Gate 2 «Яндекс Метрика · Компания»: the values saved with the steps. Reads are scoped by membership; writes run
//! after the route checked access (`require_project`).

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, Default, FromRow)]
pub struct Values {
    pub counter_id: Option<String>,
    pub automatic_goals: Option<String>,
    pub webvisor: Option<String>,
    pub filter_mode: Option<String>,
    pub counter_check: Option<String>,
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<Values>, sqlx::Error> {
    sqlx::query_as(&format!(
        "select m.counter_id, m.automatic_goals, m.webvisor, m.filter_mode, m.counter_check from metrika_company m
          where m.project_id = $1 and {}",
        project_access("m.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn save(pool: &PgPool, project_id: Uuid, v: &Values) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into metrika_company (project_id, counter_id, automatic_goals, webvisor, filter_mode, counter_check)
         values ($1, $2, $3, $4, $5, $6)
         on conflict (project_id) do update set counter_id = excluded.counter_id,
           automatic_goals = excluded.automatic_goals, webvisor = excluded.webvisor,
           filter_mode = excluded.filter_mode, counter_check = excluded.counter_check, updated_at = now()",
    )
    .bind(project_id)
    .bind(&v.counter_id)
    .bind(&v.automatic_goals)
    .bind(&v.webvisor)
    .bind(&v.filter_mode)
    .bind(&v.counter_check)
    .execute(pool)
    .await?;
    Ok(())
}
