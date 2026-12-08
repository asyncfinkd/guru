//! Tilda block codes of «Структура сайта — аудит» (docs «Tilda codes»). Reads are scoped by membership; writes
//! run after the route checked access (`require_project`).

use sqlx::types::JsonValue;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct TildaRow {
    pub block: String,
    pub codes: Option<JsonValue>,
    pub draft: Option<JsonValue>,
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<TildaRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select t.block, t.codes, t.draft from site_tilda_blocks t where t.project_id = $1 and {} order by t.block",
        project_access("t.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Saves valid codes and drops the draft.
pub async fn save_codes(
    pool: &PgPool,
    project_id: Uuid,
    block: &str,
    codes: JsonValue,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into site_tilda_blocks (project_id, block, codes) values ($1, $2, $3)
         on conflict (project_id, block) do update set codes = $3, draft = null, updated_at = now()",
    )
    .bind(project_id)
    .bind(block)
    .bind(codes)
    .execute(pool)
    .await?;
    Ok(())
}

/// Keeps what was typed while a code is invalid; the saved codes stay.
pub async fn save_draft(
    pool: &PgPool,
    project_id: Uuid,
    block: &str,
    draft: JsonValue,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into site_tilda_blocks (project_id, block, draft) values ($1, $2, $3)
         on conflict (project_id, block) do update set draft = $3, updated_at = now()",
    )
    .bind(project_id)
    .bind(block)
    .bind(draft)
    .execute(pool)
    .await?;
    Ok(())
}
