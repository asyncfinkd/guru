//! Metrics of «Семантика страницы» queries and the queries picked from «Семантика и спрос» (docs «Семантика страницы»). Reads are scoped by membership; writes
//! run after the route checked access (`require_project`).

use sqlx::types::JsonValue;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct SemanticsRow {
    pub page: String,
    pub metrics: JsonValue,
    /// Queries picked from «Семантика и спрос» by normalised query (`page_semantic_link::LinksByKey`).
    pub links: JsonValue,
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<SemanticsRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select s.page, s.metrics, s.links from site_page_semantics s where s.project_id = $1 and {} order by s.page",
        project_access("s.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn save(
    pool: &PgPool,
    project_id: Uuid,
    page: &str,
    metrics: JsonValue,
    links: JsonValue,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into site_page_semantics (project_id, page, metrics, links) values ($1, $2, $3, $4)
         on conflict (project_id, page) do update set metrics = $3, links = $4, updated_at = now()",
    )
    .bind(project_id)
    .bind(page)
    .bind(metrics)
    .bind(links)
    .execute(pool)
    .await?;
    Ok(())
}
