//! Gate 3 «Что мы доносим до клиента»: the variants and the chosen one per scope and stage. Reads are scoped by
//! membership; writes run after the route checked access (`require_project`).

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct Row {
    pub stage: String,
    pub variants: Vec<String>,
    pub selected: Option<i16>,
    pub reviewed_price: Option<String>,
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    scope: &str,
) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select m.stage, m.variants, m.selected, m.reviewed_price from implementation_messages m
          where m.project_id = $1 and m.scope = $3 and {} order by m.stage",
        project_access("m.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(scope)
    .fetch_all(pool)
    .await
}

pub async fn save(
    pool: &PgPool,
    project_id: Uuid,
    scope: &str,
    row: &Row,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into implementation_messages (project_id, scope, stage, variants, selected, reviewed_price)
         values ($1, $2, $3, $4, $5, $6)
         on conflict (project_id, scope, stage) do update set variants = excluded.variants,
           selected = excluded.selected, updated_at = now(),
           reviewed_price = coalesce(excluded.reviewed_price, implementation_messages.reviewed_price)",
    )
    .bind(project_id)
    .bind(scope)
    .bind(&row.stage)
    .bind(&row.variants)
    .bind(row.selected)
    .bind(&row.reviewed_price)
    .execute(pool)
    .await?;
    Ok(())
}
