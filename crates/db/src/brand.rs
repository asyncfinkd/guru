//! Gate 0 «Цель бренда» (1:1 with projects). Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct BrandPurposeRow {
    pub functional: Option<String>,
    pub higher: Option<String>,
    pub unified: Option<String>,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

const RETURNING: &str = "b.functional, b.higher, b.unified, b.version, b.updated_at";

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<BrandPurposeRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {RETURNING} from project_brand_purpose b where b.project_id = $1 and {}",
        project_access("b.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub struct BrandPurposeValues<'a> {
    pub functional: Option<&'a str>,
    pub higher: Option<&'a str>,
    pub unified: Option<&'a str>,
}

pub enum SaveOutcome {
    Saved(BrandPurposeRow),
    /// Carries the current row (`None` when never saved).
    VersionMismatch(Option<BrandPurposeRow>),
}

/// Compare-and-swap save; `expected_version` 0 inserts. The caller has checked access.
pub async fn save(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    expected_version: i64,
    v: BrandPurposeValues<'_>,
) -> Result<SaveOutcome, sqlx::Error> {
    let sql = if expected_version == 0 {
        format!(
            "insert into project_brand_purpose as b (project_id, functional, higher, unified)
             select $1, $3, $4, $5 where {} on conflict (project_id) do nothing returning {RETURNING}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update project_brand_purpose b set functional = $3, higher = $4, unified = $5,
                 version = b.version + 1, updated_at = now()
              where b.project_id = $1 and b.version = $6 and {} returning {RETURNING}",
            project_access("b.project_id", "$2")
        )
    };
    let saved: Option<BrandPurposeRow> = sqlx::query_as(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(v.functional)
        .bind(v.higher)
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
