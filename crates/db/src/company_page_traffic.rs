//! Observations of a launch page, keyed by its Gate 0 company identity.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool, types::Json};
use uuid::Uuid;

#[derive(FromRow)]
pub struct Observation {
    pub page_key: String,
    pub kind: String,
    pub page_url: String,
    pub counter_id: Option<String>,
    pub goal_id: Option<String>,
    pub checked_at: DateTime<Utc>,
    pub url_result: Option<Json<serde_json::Value>>,
    pub confirmed: bool,
}

pub async fn list(pool: &PgPool, project: Uuid) -> Result<Vec<Observation>, sqlx::Error> {
    sqlx::query_as(
        "select page_key, kind, page_url, counter_id, goal_id, checked_at, url_result, confirmed
           from company_page_traffic_checks where project_id = $1 and jsonb_schema_version = 1",
    )
    .bind(project)
    .fetch_all(pool)
    .await
}

pub async fn save(pool: &PgPool, project: Uuid, row: &Observation) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into company_page_traffic_checks
            (project_id, page_key, kind, page_url, counter_id, goal_id, checked_at, url_result, confirmed)
         values ($1,$2,$3,$4,$5,$6,$7,$8,$9)
         on conflict (project_id, page_key, kind) do update
             set page_url = excluded.page_url, counter_id = excluded.counter_id,
                 goal_id = excluded.goal_id, checked_at = excluded.checked_at,
                 url_result = excluded.url_result, confirmed = excluded.confirmed,
                 jsonb_schema_version = excluded.jsonb_schema_version
         where company_page_traffic_checks.checked_at <= excluded.checked_at",
    )
    .bind(project)
    .bind(&row.page_key)
    .bind(&row.kind)
    .bind(&row.page_url)
    .bind(&row.counter_id)
    .bind(&row.goal_id)
    .bind(row.checked_at)
    .bind(&row.url_result)
    .bind(row.confirmed)
    .execute(pool)
    .await?;
    Ok(())
}
