//! Gate 2 «Яндекс Вебмастер · Компания»: the latest automatic read of each source (`api`, `pages`). Reads are
//! scoped by membership; writes run after the route checked access (`require_project`).

use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct WebmasterCheck {
    /// `api` or `pages`.
    pub kind: String,
    pub checked_at: DateTime<Utc>,
    /// `guru_domain::webmaster_audit::ApiAudit` or `PageObservation`.
    pub result: Json<serde_json::Value>,
}

/// Both stored reads of the project.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<WebmasterCheck>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.kind, c.checked_at, c.result from webmaster_checks c
          where c.project_id = $1 and {} order by c.kind",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn product_index(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<WebmasterCheck>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.kind, c.checked_at, c.result from webmaster_checks c
          where c.project_id = $1 and c.kind = 'product_index' and {}",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// Replaces the read of `kind`.
pub async fn upsert(
    pool: &PgPool,
    project_id: Uuid,
    kind: &str,
    checked_at: DateTime<Utc>,
    result: &serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into webmaster_checks (project_id, kind, checked_at, result) values ($1, $2, $3, $4)
         on conflict (project_id, kind) do update set checked_at = excluded.checked_at, result = excluded.result",
    )
    .bind(project_id)
    .bind(kind)
    .bind(checked_at)
    .bind(Json(result))
    .execute(pool)
    .await?;
    Ok(())
}
