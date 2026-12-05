//! Project passport (1:1 with projects). Scoped by membership in every query.

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct ProfileRow {
    pub project_id: Uuid,
    pub description: Option<String>,
    pub niche: Option<String>,
    pub website: Option<String>,
    pub what_we_sell: Option<String>,
    pub geography: Option<String>,
    pub owner: Option<String>,
    pub average_check: Option<Decimal>,
    pub start_date: Option<NaiveDate>,
    pub timezone: String,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

const COLUMNS: &str = "pp.project_id, pp.description, pp.niche, pp.website, pp.what_we_sell, pp.geography, \
     pp.owner, pp.average_check, pp.start_date, pp.timezone, pp.version, pp.updated_at";

pub struct ProfileValues<'a> {
    pub description: Option<&'a str>,
    pub niche: Option<&'a str>,
    pub website: Option<&'a str>,
    pub what_we_sell: Option<&'a str>,
    pub geography: Option<&'a str>,
    pub owner: Option<&'a str>,
    pub average_check: Option<Decimal>,
    pub start_date: Option<NaiveDate>,
    pub timezone: &'a str,
}

/// The saved passport, or `None` when never saved (or no access).
pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<ProfileRow>, sqlx::Error> {
    sqlx::query_as(&format!(
        "select {COLUMNS} from project_profiles pp where pp.project_id = $1 and {}",
        project_access("pp.project_id", "$2")
    ))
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
            "insert into project_profiles as pp (project_id, description, niche, website, what_we_sell, geography, owner,
                 average_check, start_date, timezone)
             select $1, $3, $4, $5, $6, $7, $8, $9, $10, $11 where {}
             on conflict (project_id) do nothing
             returning {COLUMNS}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update project_profiles pp set description = $3, niche = $4, website = $5, what_we_sell = $6,
                 geography = $7, owner = $8, average_check = $9, start_date = $10, timezone = $11,
                 version = pp.version + 1, updated_at = now()
             where pp.project_id = $1 and pp.version = $12 and {}
             returning {COLUMNS}",
            project_access("pp.project_id", "$2")
        )
    };
    let saved: Option<ProfileRow> = sqlx::query_as(&sql)
        .bind(project_id)
        .bind(user_id)
        .bind(v.description)
        .bind(v.niche)
        .bind(v.website)
        .bind(v.what_we_sell)
        .bind(v.geography)
        .bind(v.owner)
        .bind(v.average_check)
        .bind(v.start_date)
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
