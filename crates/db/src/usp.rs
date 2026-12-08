//! Gate 0 «УТП · Компания»: one current row per project, archived rows are history.
//! Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct UspRow {
    pub client_gets: Option<String>,
    pub client_change: Option<String>,
    pub uniqueness: Option<String>,
    pub strength: Option<String>,
    pub unified: Option<String>,
    pub version: i64,
    pub archived_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

const RETURNING: &str = "u.client_gets, u.client_change, u.uniqueness, u.strength, u.unified, \
     u.version, u.archived_at, u.updated_at";

/// The current УТП, if any.
pub async fn current(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<UspRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {RETURNING} from company_usp u where u.project_id = $1 and u.archived_at is null and {}",
        project_access("u.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// «Сохранённые варианты УТП», newest first.
pub async fn history(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<UspRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {RETURNING} from company_usp u where u.project_id = $1 and u.archived_at is not null and {}
          order by u.archived_at desc",
        project_access("u.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub struct UspValues<'a> {
    pub client_gets: Option<&'a str>,
    pub client_change: Option<&'a str>,
    pub uniqueness: Option<&'a str>,
    pub strength: Option<&'a str>,
    pub unified: Option<&'a str>,
}

pub enum SaveOutcome {
    Saved(UspRow),
    /// Carries the current row (`None` when there is none).
    VersionMismatch(Option<UspRow>),
}

/// Compare-and-swap save of the current УТП; `expected_version` 0 creates it. The caller has checked access.
pub async fn save(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    expected_version: i64,
    v: UspValues<'_>,
) -> Result<SaveOutcome, sqlx::Error> {
    let sql = if expected_version == 0 {
        format!(
            "insert into company_usp as u (id, project_id, client_gets, client_change, uniqueness, strength, unified)
             select $8, $1, $3, $4, $5, $6, $7 where {}
             on conflict (project_id) where archived_at is null do nothing returning {RETURNING}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update company_usp u set client_gets = $3, client_change = $4, uniqueness = $5, strength = $6,
                 unified = $7, version = u.version + 1, updated_at = now()
              where u.project_id = $1 and u.archived_at is null and u.version = $9 and {} returning {RETURNING}",
            project_access("u.project_id", "$2")
        )
    };
    let saved: Option<UspRow> = sqlx::query_as(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(v.client_gets)
        .bind(v.client_change)
        .bind(v.uniqueness)
        .bind(v.strength)
        .bind(v.unified)
        .bind(Uuid::now_v7())
        .bind(expected_version)
        .fetch_optional(pool)
        .await?;
    match saved {
        Some(row) => Ok(SaveOutcome::Saved(row)),
        None => Ok(SaveOutcome::VersionMismatch(
            current(pool, user_id, project_id).await?,
        )),
    }
}

/// «Удалить УТП»: move the current row to history if it still has `expected_version`.
/// Returns false on a version mismatch or when there is no current УТП.
pub async fn archive(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    expected_version: i64,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "update company_usp u set archived_at = now(), updated_at = now()
          where u.project_id = $1 and u.archived_at is null and u.version = $3 and {}",
        project_access("u.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(expected_version)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}
