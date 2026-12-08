//! Gate 0 product block → «Описание продукта/услуги». Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::product_strategy::SaveOutcome;
use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct DescriptionRow {
    pub product_id: Uuid,
    pub draft: Option<String>,
    pub approved: Option<String>,
    pub approved_signature: Option<String>,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

const COLUMNS: &str =
    "d.product_id, d.draft, d.approved, d.approved_signature, d.version, d.updated_at";

pub struct DescriptionValues<'a> {
    pub draft: Option<&'a str>,
    pub approved: Option<&'a str>,
    pub approved_signature: Option<&'a str>,
}

pub async fn list_for_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<DescriptionRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from product_description d where d.project_id = $1 and {}",
        project_access("d.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<DescriptionRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from product_description d where d.product_id = $3 and d.project_id = $1 and {}",
        project_access("d.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await
}

/// Compare-and-swap save of the whole record; `expected_version` 0 inserts.
pub async fn save(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    expected_version: i64,
    v: DescriptionValues<'_>,
) -> Result<SaveOutcome<DescriptionRow>, sqlx::Error> {
    let sql = if expected_version == 0 {
        format!(
            "insert into product_description as d (product_id, project_id, draft, approved, approved_signature)
             select $3, $1, $4, $5, $6 where {} on conflict (product_id) do nothing returning {COLUMNS}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update product_description d set draft = $4, approved = $5, approved_signature = $6,
                 version = d.version + 1, updated_at = now()
              where d.product_id = $3 and d.project_id = $1 and d.version = $7 and {} returning {COLUMNS}",
            project_access("d.project_id", "$2")
        )
    };
    let saved: Option<DescriptionRow> = sqlx::query_as(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(product_id)
        .bind(v.draft)
        .bind(v.approved)
        .bind(v.approved_signature)
        .bind(expected_version)
        .fetch_optional(pool)
        .await?;
    Ok(match saved {
        Some(row) => SaveOutcome::Saved(row),
        None => SaveOutcome::VersionMismatch(get(pool, user_id, project_id, product_id).await?),
    })
}
