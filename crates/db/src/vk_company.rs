//! Gate 2 «VK»: the values saved with the steps. Reads are scoped by membership; writes run after the route
//! checked access (`require_project`).

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, Default, FromRow)]
pub struct Values {
    pub vk_account: Option<String>,
    pub pixel_id: Option<String>,
    pub catalog_use: Option<String>,
    pub catalog_reason: Option<String>,
    pub catalog_evidence: Option<String>,
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<Values>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select v.vk_account, v.pixel_id, v.catalog_use, v.catalog_reason, v.catalog_evidence from vk_company v
          where v.project_id = $1 and {}",
        project_access("v.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn save(pool: &PgPool, project_id: Uuid, v: &Values) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into vk_company (project_id, vk_account, pixel_id, catalog_use, catalog_reason, catalog_evidence)
         values ($1, $2, $3, $4, $5, $6)
         on conflict (project_id) do update set vk_account = excluded.vk_account, pixel_id = excluded.pixel_id,
           catalog_use = excluded.catalog_use, catalog_reason = excluded.catalog_reason,
           catalog_evidence = excluded.catalog_evidence, updated_at = now()",
    )
    .bind(project_id)
    .bind(&v.vk_account)
    .bind(&v.pixel_id)
    .bind(&v.catalog_use)
    .bind(&v.catalog_reason)
    .bind(&v.catalog_evidence)
    .execute(pool)
    .await?;
    Ok(())
}
