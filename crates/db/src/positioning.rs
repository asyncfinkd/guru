//! Gate 0 «Позиционирование · Компания» (1:1 with projects). Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct PositioningRow {
    pub category: Option<String>,
    pub key_difference: Option<String>,
    pub basis: Option<String>,
    pub unified: Option<String>,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

const RETURNING: &str = "b.category, b.key_difference, b.basis, b.unified, b.version, b.updated_at";

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<PositioningRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {RETURNING} from project_positioning b where b.project_id = $1 and {}",
        project_access("b.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub struct PositioningValues<'a> {
    pub category: Option<&'a str>,
    pub key_difference: Option<&'a str>,
    pub basis: Option<&'a str>,
    pub unified: Option<&'a str>,
}

pub enum SaveOutcome {
    Saved(PositioningRow),
    /// Carries the current row (`None` when never saved).
    VersionMismatch(Option<PositioningRow>),
}

/// Compare-and-swap save; `expected_version` 0 inserts. The caller has checked access.
pub async fn save(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    expected_version: i64,
    v: PositioningValues<'_>,
) -> Result<SaveOutcome, sqlx::Error> {
    let sql = if expected_version == 0 {
        format!(
            "insert into project_positioning as b (project_id, category, key_difference, basis, unified)
             select $1, $3, $4, $5, $6 where {} on conflict (project_id) do nothing returning {RETURNING}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update project_positioning b set category = $3, key_difference = $4, basis = $5, unified = $6,
                 version = b.version + 1, updated_at = now()
              where b.project_id = $1 and b.version = $7 and {} returning {RETURNING}",
            project_access("b.project_id", "$2")
        )
    };
    let saved: Option<PositioningRow> = sqlx::query_as(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(v.category)
        .bind(v.key_difference)
        .bind(v.basis)
        .bind(v.unified)
        .bind(expected_version)
        .fetch_optional(pool)
        .await?;
    match saved {
        Some(row) => Ok(SaveOutcome::Saved(row)),
        None => Ok(SaveOutcome::VersionMismatch(
            get(pool, user_id, project_id).await?,
        )),
    }
}
