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
    pub primary_goal_id: Option<String>,
    pub primary_goal_name: Option<String>,
    pub primary_goal_counter: Option<String>,
    pub primary_goal_state: Option<String>,
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<Values>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select m.counter_id, m.automatic_goals, m.webvisor, m.filter_mode, m.counter_check, m.primary_goal_id,
                m.primary_goal_name, m.primary_goal_counter, m.primary_goal_state
           from metrika_company m
          where m.project_id = $1 and {}",
        project_access("m.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// Updates only the settings form. A changed counter invalidates the stored check.
pub async fn save_settings(pool: &PgPool, project_id: Uuid, v: &Values) -> Result<(), sqlx::Error> {
    sqlx::query_as::<_, (Uuid,)>(
        "insert into metrika_company as m (project_id, counter_id, automatic_goals, webvisor, filter_mode)
         values ($1, $2, $3, $4, $5)
         on conflict (project_id) do update set counter_id = excluded.counter_id,
           automatic_goals = excluded.automatic_goals, webvisor = excluded.webvisor,
           filter_mode = excluded.filter_mode,
           counter_check = case when m.counter_id is not distinct from excluded.counter_id then m.counter_check end,
           updated_at = now()
         returning project_id",
    )
    .bind(project_id)
    .bind(&v.counter_id)
    .bind(&v.automatic_goals)
    .bind(&v.webvisor)
    .bind(&v.filter_mode)
    .fetch_one(pool)
    .await?;
    Ok(())
}

/// Records a check only against the counter value used to make it.
pub async fn save_counter_check(
    pool: &PgPool,
    project_id: Uuid,
    counter: Option<&str>,
    check: &str,
) -> Result<bool, sqlx::Error> {
    let saved = sqlx::query_as::<_, (Uuid,)>(
        "insert into metrika_company as m (project_id, counter_check)
         select $1, $3 where $2::text is null or exists (
             select 1 from metrika_company where project_id = $1
         )
         on conflict (project_id) do update set counter_check = excluded.counter_check, updated_at = now()
          where m.counter_id is not distinct from $2
         returning project_id",
    )
    .bind(project_id)
    .bind(counter)
    .bind(check)
    .fetch_optional(pool)
    .await?;
    Ok(saved.is_some())
}

/// Updates only the main goal. The passport binding is independent of the settings form.
pub async fn save_primary_goal(
    pool: &PgPool,
    project_id: Uuid,
    v: &Values,
) -> Result<(), sqlx::Error> {
    sqlx::query_as::<_, (Uuid,)>(
        "insert into metrika_company (project_id, primary_goal_id, primary_goal_name, primary_goal_counter, primary_goal_state)
         values ($1, $2, $3, $4, $5)
         on conflict (project_id) do update set primary_goal_id = excluded.primary_goal_id,
           primary_goal_name = excluded.primary_goal_name, primary_goal_counter = excluded.primary_goal_counter,
           primary_goal_state = excluded.primary_goal_state, updated_at = now()
         returning project_id",
    )
    .bind(project_id)
    .bind(&v.primary_goal_id)
    .bind(&v.primary_goal_name)
    .bind(&v.primary_goal_counter)
    .bind(&v.primary_goal_state)
    .fetch_one(pool)
    .await?;
    Ok(())
}
