//! Project passport (1:1 with projects). Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct ProfileRow {
    pub project_id: Uuid,
    pub niche: Option<String>,
    pub website: Option<String>,
    pub geography: Option<String>,
    pub description: Option<String>,
    pub timezone: String,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

const COLUMNS: &str = "pp.project_id, pp.niche, pp.website, pp.geography, pp.description, pp.timezone, \
     pp.version, pp.updated_at";

pub struct ProfileValues<'a> {
    pub niche: Option<&'a str>,
    pub website: Option<&'a str>,
    pub geography: Option<&'a str>,
    pub description: Option<&'a str>,
    pub timezone: &'a str,
}

/// The saved passport, or `None` when never saved (or no access).
pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<ProfileRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from project_profiles pp where pp.project_id = $1 and {}",
        project_access("pp.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub enum SaveOutcome {
    Saved(ProfileRow),
    /// Version mismatch; carries the current row (`None` when it was never saved).
    VersionMismatch(Option<ProfileRow>),
}

/// Compare-and-swap save. `expected_version` 0 means «never saved»: insert.
/// The caller has already checked access to the project.
pub async fn save(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    expected_version: i64,
    v: ProfileValues<'_>,
) -> Result<SaveOutcome, sqlx::Error> {
    let sql = if expected_version == 0 {
        format!(
            "insert into project_profiles as pp (project_id, niche, website, geography, description, timezone)
             select $1, $3, $4, $5, $6, $7 where {}
             on conflict (project_id) do nothing
             returning {COLUMNS}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update project_profiles pp set niche = $3, website = $4, geography = $5, description = $6, timezone = $7,
                 version = pp.version + 1, updated_at = now()
             where pp.project_id = $1 and pp.version = $8 and {}
             returning {COLUMNS}",
            project_access("pp.project_id", "$2")
        )
    };
    let saved: Option<ProfileRow> = sqlx::query_as(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(v.niche)
        .bind(v.website)
        .bind(v.geography)
        .bind(v.description)
        .bind(v.timezone)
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
