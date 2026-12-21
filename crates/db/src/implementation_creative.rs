//! Explicitly approved creative versions. Material links never rewrite their owners' dates or status.
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool, types::Json};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct Version {
    pub id: Uuid,
    pub content: Json<Value>,
    pub source_revision: String,
    pub approved_at: DateTime<Utc>,
}

pub async fn latest(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    scope: &str,
) -> Result<Option<Version>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.id, c.content, c.source_revision, c.approved_at from implementation_creative_versions c
         where c.project_id = $1 and c.scope = $3 and {} order by c.approved_at desc, c.id desc limit 1",
        project_access("c.project_id", "$2")
    )))
    .bind(project)
    .bind(user)
    .bind(scope)
    .fetch_optional(pool)
    .await
}

/// Compare against the version being reviewed. Concurrent approvals cannot silently replace one another.
pub async fn approve(
    pool: &PgPool,
    project: Uuid,
    scope: &str,
    expected: Option<Uuid>,
    content: &Value,
    source_revision: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("select id from projects where id = $1 for no key update")
        .bind(project)
        .execute(&mut *tx)
        .await?;
    let previous: Option<Version> = sqlx::query_as(
        "select id,content,source_revision,approved_at from implementation_creative_versions where project_id = $1 and scope = $2
         order by approved_at desc, id desc limit 1",
    )
    .bind(project)
    .bind(scope)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(previous) = &previous
        && previous.content.0 == *content
        && previous.source_revision == source_revision
    {
        return Ok(Some(previous.id));
    }
    if previous.as_ref().map(|version| version.id) != expected {
        return Ok(None);
    }
    let id = Uuid::now_v7();
    sqlx::query("insert into implementation_creative_versions (id, project_id, scope, content, source_revision, approved_at)
                values ($1, $2, $3, $4, $5, clock_timestamp())")
        .bind(id).bind(project).bind(scope).bind(Json(content)).bind(source_revision).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Some(id))
}

#[derive(Debug, Clone, FromRow)]
pub struct MaterialRow {
    pub id: Uuid,
    pub creative_id: Uuid,
    pub material: Json<Value>,
    pub source_revision: String,
    pub date: chrono::NaiveDate,
    pub status: String,
    pub revision: DateTime<Utc>,
}

pub async fn materials(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    scope: &str,
) -> Result<Vec<MaterialRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select e.id, m.creative_id, m.material, c.source_revision, e.event_date as date, e.status, e.updated_at as revision
         from calendar_creative_materials m join implementation_creative_versions c on c.id = m.creative_id
         join calendar_events e on e.id = m.event_id and c.project_id = e.project_id
         where c.project_id = $1 and c.scope = $3 and {} order by e.event_date, e.id",
         project_access("c.project_id", "$2")
    )))
    .bind(project).bind(user).bind(scope).fetch_all(pool).await
}

/// Save the material and its existing calendar event in one transaction.
pub async fn add_material(
    pool: &PgPool,
    project: Uuid,
    event: Uuid,
    creative: Uuid,
    data: &Value,
    event_values: &crate::calendar::EventValues<'_>,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    crate::calendar::insert_event_in(&mut tx, project, event, event_values).await?;
    sqlx::query("insert into calendar_creative_materials (event_id, creative_id, material) values ($1,$2,$3)")
        .bind(event).bind(creative).bind(Json(data)).execute(&mut *tx).await?;
    tx.commit().await
}

pub struct MaterialEdit<'a> {
    pub project: Uuid,
    pub event: Uuid,
    pub scope: &'a str,
    pub expected: DateTime<Utc>,
    pub creative: Uuid,
    pub data: &'a Value,
    pub values: &'a crate::calendar::EventValues<'a>,
}

pub async fn edit_material(pool: &PgPool, edit: MaterialEdit<'_>) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !crate::calendar::claim(&mut tx, edit.project, edit.event, edit.expected).await? {
        return Ok(false);
    }
    let changed = sqlx::query("update calendar_creative_materials m set creative_id = $2, material = $3
        from implementation_creative_versions c where m.event_id = $1 and m.creative_id = c.id and c.project_id = $4 and c.scope = $5")
        .bind(edit.event).bind(edit.creative).bind(Json(edit.data)).bind(edit.project).bind(edit.scope).execute(&mut *tx).await?;
    if changed.rows_affected() != 1 {
        return Ok(false);
    }
    let values = edit.values;
    sqlx::query("update calendar_events set title=$2, event_date=$3, tool=$4, format=$5, details=$6, event_type=$7 where id=$1 and project_id=$8")
        .bind(edit.event).bind(values.title).bind(values.date).bind(values.tool).bind(values.format).bind(values.details).bind(values.event_type).bind(edit.project).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(true)
}

pub async fn calendar_material_ids(pool: &PgPool, project: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar("select m.event_id from calendar_creative_materials m join calendar_events e on e.id=m.event_id where e.project_id=$1")
        .bind(project).fetch_all(pool).await
}

pub async fn link_historical_event(
    pool: &PgPool,
    edit: MaterialEdit<'_>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !crate::calendar::claim(&mut tx, edit.project, edit.event, edit.expected).await? {
        return Ok(false);
    }
    let changed = sqlx::query("insert into calendar_creative_materials(event_id, creative_id, material) values ($1,$2,$3) on conflict do nothing")
        .bind(edit.event).bind(edit.creative).bind(Json(edit.data)).execute(&mut *tx).await?;
    if changed.rows_affected() != 1 {
        return Ok(false);
    }
    tx.commit().await?;
    Ok(true)
}
