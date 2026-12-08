use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::new_id;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum LifecycleStatus {
    Active,
    Archived,
}

#[derive(Debug, Clone, FromRow)]
pub struct ProjectRow {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub name: String,
    pub lifecycle_status: LifecycleStatus,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

const COLUMNS: &str =
    "p.id, p.organization_id, p.name, p.lifecycle_status, p.version, p.created_at, p.updated_at";

/// Projects visible to the user: an admin sees all, a user those of their organizations.
pub async fn list_for_user(
    pool: &PgPool,
    user_id: Uuid,
    include_archived: bool,
) -> Result<Vec<ProjectRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from projects p
         where {visible} and ($2 or p.lifecycle_status = 'active')
         order by p.updated_at desc, p.id",
        visible = crate::project_visible("$1")
    )))
    .bind(user_id)
    .bind(include_archived)
    .fetch_all(pool)
    .await
}

pub async fn get_for_user(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<ProjectRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from projects p
         where p.id = $2 and {visible}",
        visible = crate::project_visible("$1")
    )))
    .bind(user_id)
    .bind(project_id)
    .fetch_optional(pool)
    .await
}

pub async fn create(
    pool: &PgPool,
    organization_id: Uuid,
    created_by: Uuid,
    name: &str,
) -> Result<ProjectRow, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into projects as p (id, organization_id, name, created_by) values ($1, $2, $3, $4)
         returning {COLUMNS}"
    )))
    .bind(new_id())
    .bind(organization_id)
    .bind(name)
    .bind(created_by)
    .fetch_one(pool)
    .await
}

pub struct ProjectPatch<'a> {
    pub name: Option<&'a str>,
    pub lifecycle_status: Option<LifecycleStatus>,
}

pub enum UpdateOutcome {
    Updated(ProjectRow),
    /// The stored version differs from the expected one; carries the current row.
    VersionMismatch(ProjectRow),
    NotFound,
}

/// Compare-and-swap update scoped to the projects the user may see.
pub async fn update_for_user(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    expected_version: i64,
    patch: ProjectPatch<'_>,
) -> Result<UpdateOutcome, sqlx::Error> {
    let updated: Option<ProjectRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update projects p set
            name = coalesce($4, p.name),
            lifecycle_status = coalesce($5, p.lifecycle_status),
            version = p.version + 1,
            updated_at = now()
         where p.id = $2 and p.version = $3 and {visible}
         returning {COLUMNS}",
        visible = crate::project_visible("$1")
    )))
    .bind(user_id)
    .bind(project_id)
    .bind(expected_version)
    .bind(patch.name)
    .bind(patch.lifecycle_status)
    .fetch_optional(pool)
    .await?;

    if let Some(row) = updated {
        return Ok(UpdateOutcome::Updated(row));
    }
    Ok(match get_for_user(pool, user_id, project_id).await? {
        Some(current) => UpdateOutcome::VersionMismatch(current),
        None => UpdateOutcome::NotFound,
    })
}
