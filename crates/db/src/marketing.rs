//! Gate 0 «Текущее состояние маркетинговой системы · Компания» (1:1 with projects). Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::types::JsonValue;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct MarketingRow {
    /// Domain-validated `InfraEntry` list.
    pub infra: JsonValue,
    /// Domain-validated `ChannelEntry` list.
    pub channels: JsonValue,
    /// Domain-validated `Platform`.
    pub platform: JsonValue,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

const RETURNING: &str = "m.infra, m.channels, m.platform, m.version, m.updated_at";

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<MarketingRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {RETURNING} from company_marketing_system m where m.project_id = $1 and {}",
        project_access("m.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub enum SaveOutcome {
    Saved(MarketingRow),
    /// Carries the current row (`None` when never saved).
    VersionMismatch(Option<MarketingRow>),
}

/// Compare-and-swap save; `expected_version` 0 inserts. The caller has checked access.
pub async fn save(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    expected_version: i64,
    infra: JsonValue,
    channels: JsonValue,
    platform: JsonValue,
) -> Result<SaveOutcome, sqlx::Error> {
    let sql = if expected_version == 0 {
        format!(
            "insert into company_marketing_system as m (project_id, infra, channels, platform)
             select $1, $3, $4, $6 where {} on conflict (project_id) do nothing returning {RETURNING}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update company_marketing_system m set infra = $3, channels = $4, platform = $6, version = m.version + 1, updated_at = now()
              where m.project_id = $1 and m.version = $5 and {} returning {RETURNING}",
            project_access("m.project_id", "$2")
        )
    };
    let saved: Option<MarketingRow> = sqlx::query_as(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(infra)
        .bind(channels)
        .bind(expected_version)
        .bind(platform)
        .fetch_optional(pool)
        .await?;
    match saved {
        Some(row) => Ok(SaveOutcome::Saved(row)),
        None => Ok(SaveOutcome::VersionMismatch(
            get(pool, user_id, project_id).await?,
        )),
    }
}
