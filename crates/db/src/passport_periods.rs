//! Project passport «Показатели проекта»: the evaluation period settings per scope. Reads are scoped by
//! membership; writes run after the route checked access (`require_project`).

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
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

/// Applies a change to the latest settings under a lock for this project and scope.
pub async fn patch(
    pool: &PgPool,
    project_id: Uuid,
    scope: &str,
    apply: impl FnOnce(&mut Row),
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "insert into passport_periods (project_id, scope) values ($1, $2)
         on conflict (project_id, scope) do nothing",
    )
    .bind(project_id)
    .bind(scope)
    .execute(&mut *tx)
    .await?;
    let before: Row = sqlx::query_as(
        "select scope, change, duration, custom, from_date, after_date from passport_periods
         where project_id = $1 and scope = $2 for update",
    )
    .bind(project_id)
    .bind(scope)
    .fetch_one(&mut *tx)
    .await?;
    let mut next = before.clone();
    apply(&mut next);
    if next == before {
        // A no-op on a missing scope should not create a settings row.
        tx.rollback().await?;
        return Ok(false);
    }
    sqlx::query(
        "update passport_periods set change = $3, duration = $4, custom = $5,
           from_date = $6, after_date = $7, updated_at = now()
         where project_id = $1 and scope = $2",
    )
    .bind(project_id)
    .bind(scope)
    .bind(next.change)
    .bind(next.duration)
    .bind(next.custom)
    .bind(next.from_date)
    .bind(next.after_date)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}
