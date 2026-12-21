//! What a project member may read of the background jobs (`jobs`, crate `guru-jobs`): the newest job of a kind
//! for the project, scoped by membership. Enqueuing, claiming and finishing jobs live in `guru-jobs`.

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct ProjectJob {
    pub id: Uuid,
    /// `queued`, `running`, `done` or `failed`.
    pub status: String,
    pub run_at: DateTime<Utc>,
    pub attempts: i32,
    pub max_attempts: i32,
    pub last_error: Option<String>,
    pub note: Option<String>,
    pub result: Option<Json<Value>>,
    pub payload: Json<Value>,
    pub created_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

/// The newest job of `kind` for the project.
pub async fn latest(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    kind: &str,
) -> Result<Option<ProjectJob>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select j.id, j.status, j.run_at, j.attempts, j.max_attempts, j.last_error, j.note, j.result, j.payload, j.created_at,
                j.finished_at
           from jobs j
          where j.project_id = $1 and j.kind = $2 and {}
          order by j.created_at desc, j.id desc limit 1",
        project_access("j.project_id", "$3")
    )))
    .bind(project_id)
    .bind(kind)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// The latest page-scoped requests, keyed by their exact stored scope.
pub async fn latest_scoped(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    kind: &str,
) -> Result<Vec<ProjectJob>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select distinct on (j.payload->>'scope') j.id,j.status,j.run_at,j.attempts,j.max_attempts,j.last_error,j.note,
                j.result,j.payload,j.created_at,j.finished_at from jobs j
          where j.project_id=$1 and j.kind=$2 and {} order by j.payload->>'scope', j.created_at desc,j.id desc",
        project_access("j.project_id", "$3")
    )))
    .bind(project_id).bind(kind).bind(user_id).fetch_all(pool).await
}
