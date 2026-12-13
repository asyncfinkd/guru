//! Gate 2 «Яндекс Метрика · Компания»: the values saved with the steps. Reads are scoped by membership; writes run
//! after the route checked access (`require_project`).

use chrono::{DateTime, NaiveDateTime, Utc};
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

pub async fn save(pool: &PgPool, project_id: Uuid, v: &Values) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into metrika_company (project_id, counter_id, automatic_goals, webvisor, filter_mode, counter_check,
                primary_goal_id, primary_goal_name, primary_goal_counter, primary_goal_state)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         on conflict (project_id) do update set counter_id = excluded.counter_id,
           automatic_goals = excluded.automatic_goals, webvisor = excluded.webvisor,
           filter_mode = excluded.filter_mode, counter_check = excluded.counter_check,
           primary_goal_id = excluded.primary_goal_id, primary_goal_name = excluded.primary_goal_name,
           primary_goal_counter = excluded.primary_goal_counter, primary_goal_state = excluded.primary_goal_state,
           updated_at = now()",
    )
    .bind(project_id)
    .bind(&v.counter_id)
    .bind(&v.automatic_goals)
    .bind(&v.webvisor)
    .bind(&v.filter_mode)
    .bind(&v.counter_check)
    .bind(&v.primary_goal_id)
    .bind(&v.primary_goal_name)
    .bind(&v.primary_goal_counter)
    .bind(&v.primary_goal_state)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Debug, FromRow)]
pub struct ControlView {
    pub test_id: Uuid,
    pub site: String,
    pub counter_id: String,
    pub started_at: DateTime<Utc>,
    pub checked_at: Option<DateTime<Utc>>,
    pub hit_at: Option<NaiveDateTime>,
    pub status: String,
}

pub async fn control_view(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
) -> Result<Option<ControlView>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select v.test_id, v.site, v.counter_id, v.started_at, v.checked_at, v.hit_at, v.status
         from company_metrika_control_views v where v.project_id = $1 and {}",
        project_access("v.project_id", "$2")
    )))
    .bind(project)
    .bind(user)
    .fetch_optional(pool)
    .await
}

pub async fn start_control_view(
    pool: &PgPool,
    project: Uuid,
    test: Uuid,
    site: &str,
    counter: &str,
) -> Result<ControlView, sqlx::Error> {
    sqlx::query_as(
        "insert into company_metrika_control_views (project_id, test_id, site, counter_id)
         values ($1, $2, $3, $4)
         on conflict (project_id) do update set test_id = excluded.test_id, site = excluded.site,
             counter_id = excluded.counter_id, started_at = excluded.started_at,
             checked_at = null, hit_at = null, status = 'waiting'
         returning test_id, site, counter_id, started_at, checked_at, hit_at, status",
    )
    .bind(project)
    .bind(test)
    .bind(site)
    .bind(counter)
    .fetch_one(pool)
    .await
}

pub async fn finish_control_view_check(
    pool: &PgPool,
    project: Uuid,
    test: Uuid,
    status: &str,
    hit_at: Option<NaiveDateTime>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update company_metrika_control_views set checked_at = now(), hit_at = $3, status = $4
         where project_id = $1 and test_id = $2 and status <> 'confirmed'",
    )
    .bind(project)
    .bind(test)
    .bind(hit_at)
    .bind(status)
    .execute(pool)
    .await?;
    Ok(())
}
