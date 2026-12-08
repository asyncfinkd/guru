//! Project passport «Показатели проекта»: the evaluation period settings per scope. Reads are scoped by
//! membership; writes run after the route checked access (`require_project`).

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct Row {
    pub scope: String,
    pub change: String,
    pub duration: String,
    pub custom: String,
    pub from_date: String,
    pub after_date: String,
}

pub async fn list(pool: &PgPool, user_id: Uuid, project_id: Uuid) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.scope, p.change, p.duration, p.custom, p.from_date, p.after_date from passport_periods p
          where p.project_id = $1 and {} order by p.scope",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn save(pool: &PgPool, project_id: Uuid, r: &Row) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into passport_periods (project_id, scope, change, duration, custom, from_date, after_date)
         values ($1, $2, $3, $4, $5, $6, $7)
         on conflict (project_id, scope) do update set change = excluded.change, duration = excluded.duration,
           custom = excluded.custom, from_date = excluded.from_date, after_date = excluded.after_date,
           updated_at = now()",
    )
    .bind(project_id)
    .bind(&r.scope)
    .bind(&r.change)
    .bind(&r.duration)
    .bind(&r.custom)
    .bind(&r.from_date)
    .bind(&r.after_date)
    .execute(pool)
    .await?;
    Ok(())
}
