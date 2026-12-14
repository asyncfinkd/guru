//! Gate 3 company РСЯ drafts. Selections point to company sources by ID or platform page key.

use serde_json::Value;
use sqlx::{FromRow, PgPool, types::Json};
use uuid::Uuid;

use crate::{new_id, project_access};

#[derive(Debug, FromRow)]
pub struct Group {
    pub id: Uuid,
    pub version: i64,
    pub name: String,
    pub segment_id: Option<Uuid>,
    pub page_key: Option<String>,
    pub interests: String,
    pub audience: Option<Json<Value>>,
}

pub struct Draft<'a> {
    pub name: &'a str,
    pub segment_id: Option<Uuid>,
    pub page_key: Option<&'a str>,
    pub interests: &'a str,
    pub audience: Option<Json<Value>>,
}

pub async fn list(pool: &PgPool, user: Uuid, project: Uuid) -> Result<Vec<Group>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select g.id, g.version, g.name, g.segment_id, g.page_key, g.interests, g.audience
         from company_rsya_groups g where g.project_id = $1 and {} order by g.id",
        project_access("g.project_id", "$2")
    )))
    .bind(project)
    .bind(user)
    .fetch_all(pool)
    .await
}

pub async fn create(pool: &PgPool, project: Uuid, draft: Draft<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into company_rsya_groups (project_id, id, name, segment_id, page_key, interests, audience)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(project)
    .bind(new_id())
    .bind(draft.name)
    .bind(draft.segment_id)
    .bind(draft.page_key)
    .bind(draft.interests)
    .bind(draft.audience)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn update(
    pool: &PgPool,
    project: Uuid,
    group: Uuid,
    version: i64,
    draft: Draft<'_>,
) -> Result<bool, sqlx::Error> {
    let updated = sqlx::query(
        "update company_rsya_groups
         set name = $4, segment_id = $5, page_key = $6, interests = $7,
             audience = coalesce($8, audience), version = version + 1
         where project_id = $1 and id = $2 and version = $3",
    )
    .bind(project)
    .bind(group)
    .bind(version)
    .bind(draft.name)
    .bind(draft.segment_id)
    .bind(draft.page_key)
    .bind(draft.interests)
    .bind(draft.audience)
    .execute(pool)
    .await?;
    Ok(updated.rows_affected() != 0)
}
