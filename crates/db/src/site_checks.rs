//! Gate 2 «Домен и HTTPS»: the stored checks of the passport website. Reads are scoped by membership;
//! writes run after the route checked access (`require_project`).

use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct SiteCheck {
    pub id: Uuid,
    pub target: String,
    pub result: String,
    pub checked_at: DateTime<Utc>,
    /// `guru_domain::site_check::Observation`.
    pub observation: Json<serde_json::Value>,
}

/// Every check of the project, newest first.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<SiteCheck>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.id, c.target, c.result, c.checked_at, c.observation from site_checks c
          where c.project_id = $1 and {} order by c.checked_at desc, c.id desc",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn insert(
    pool: &PgPool,
    project_id: Uuid,
    target: &str,
    result: &str,
    checked_at: DateTime<Utc>,
    observation: &serde_json::Value,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::now_v7();
    sqlx::query(
        "insert into site_checks (id, project_id, target, result, checked_at, observation)
         values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(project_id)
    .bind(target)
    .bind(result)
    .bind(checked_at)
    .bind(Json(observation))
    .execute(pool)
    .await?;
    Ok(id)
}
