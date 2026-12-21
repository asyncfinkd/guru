//! Gate 3 company launch settings, scoped to one saved Search or РСЯ group.

use serde_json::Value;
use sqlx::{FromRow, PgPool, types::Json};
use uuid::Uuid;

use crate::project_access;

#[derive(Clone, Copy)]
pub enum GroupKey {
    Search(Uuid),
    Rsya(Uuid),
}

impl GroupKey {
    pub(crate) fn ids(self) -> (Option<Uuid>, Option<Uuid>) {
        match self {
            Self::Search(id) => (Some(id), None),
            Self::Rsya(id) => (None, Some(id)),
        }
    }
}

#[derive(FromRow)]
pub struct Group {
    pub segment_id: Option<Uuid>,
    pub page_key: Option<String>,
    pub audience: Option<Json<Value>>,
}

pub async fn group(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    key: GroupKey,
) -> Result<Option<Group>, sqlx::Error> {
    let (id, from, active) = match key {
        GroupKey::Search(id) => (
            id,
            "null::uuid as segment_id, null::text as page_key, null::jsonb as audience from company_search_groups g",
            "exists (select 1 from company_search_group_phrases p where p.project_id = g.project_id and p.group_id = g.id)",
        ),
        GroupKey::Rsya(id) => (
            id,
            "g.segment_id, g.page_key, g.audience from company_rsya_groups g",
            "true",
        ),
    };
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {from} where g.project_id = $1 and g.id = $3 and {active} and {}",
        project_access("g.project_id", "$2")
    )))
    .bind(project)
    .bind(user)
    .bind(id)
    .fetch_optional(pool)
    .await
}

#[derive(FromRow)]
pub struct Version {
    pub version: i64,
    pub settings: Json<Value>,
}

pub async fn version(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    key: GroupKey,
) -> Result<Option<Version>, sqlx::Error> {
    let (search, rsya) = key.ids();
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select l.version, l.settings from company_group_launch l
         where l.project_id = $1 and l.search_group_id is not distinct from $3 and l.rsya_group_id is not distinct from $4 and {}",
        project_access("l.project_id", "$2")
    )))
    .bind(project)
    .bind(user)
    .bind(search)
    .bind(rsya)
    .fetch_optional(pool)
    .await
}

pub async fn save(
    pool: &PgPool,
    project: Uuid,
    key: GroupKey,
    expected: i64,
    settings: &Value,
) -> Result<bool, sqlx::Error> {
    let (search, rsya) = key.ids();
    let changed = if expected == 0 {
        sqlx::query(
            "insert into company_group_launch (project_id, search_group_id, rsya_group_id, settings)
             values ($1, $2, $3, $4) on conflict (project_id, search_group_id, rsya_group_id) do nothing",
        )
        .bind(project).bind(search).bind(rsya).bind(Json(settings)).execute(pool).await?
    } else {
        sqlx::query(
            "update company_group_launch set settings = $4, version = version + 1
             where project_id = $1 and search_group_id is not distinct from $2 and rsya_group_id is not distinct from $3 and version = $5",
        )
        .bind(project).bind(search).bind(rsya).bind(Json(settings)).bind(expected).execute(pool).await?
    };
    Ok(changed.rows_affected() != 0)
}
