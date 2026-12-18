//! Uploaded images of «Структура сайта — аудит» (docs «Image upload»). Reads are scoped by membership; writes run
//! after the route checked access (`require_project`).

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct ImageRow {
    pub mime: String,
    pub bytes: Vec<u8>,
}

pub async fn add(
    pool: &PgPool,
    project_id: Uuid,
    name: &str,
    mime: &str,
    bytes: &[u8],
) -> Result<Uuid, sqlx::Error> {
    let id = crate::new_id();
    sqlx::query(
        "insert into site_images (id, project_id, name, mime, bytes) values ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(project_id)
    .bind(name)
    .bind(mime)
    .bind(bytes)
    .execute(pool)
    .await?;
    Ok(id)
}

/// Check attachment ownership without reading image bytes.
pub async fn contains_all(
    pool: &PgPool,
    project_id: Uuid,
    ids: &[Uuid],
) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        "select count(*) from site_images where project_id = $1 and id = any($2)",
    )
    .bind(project_id)
    .bind(ids)
    .fetch_one(pool)
    .await?;
    Ok(count == ids.len() as i64)
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<Option<ImageRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select i.mime, i.bytes from site_images i where i.id = $3 and i.project_id = $1 and {}",
        project_access("i.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}
