//! Gate 2 «Юридическая защита · Компания»: the latest page check of each document address. Reads are scoped by
//! membership; writes run after the route checked access (`require_project`).

use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct LegalPageCheck {
    pub url_key: String,
    pub checked_at: DateTime<Utc>,
    /// `guru_domain::legal_check::PageCheck`.
    pub result: Json<serde_json::Value>,
}

/// Every stored page check of the project.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<LegalPageCheck>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.url_key, c.checked_at, c.result from legal_page_checks c
          where c.project_id = $1 and {} order by c.url_key",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Replaces the answer for `url_key`.
pub async fn upsert(
    pool: &PgPool,
    project_id: Uuid,
    url_key: &str,
    checked_at: DateTime<Utc>,
    result: &serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into legal_page_checks (project_id, url_key, checked_at, result) values ($1, $2, $3, $4)
         on conflict (project_id, url_key) do update set checked_at = excluded.checked_at, result = excluded.result",
    )
    .bind(project_id)
    .bind(url_key)
    .bind(checked_at)
    .bind(Json(result))
    .execute(pool)
    .await?;
    Ok(())
}
