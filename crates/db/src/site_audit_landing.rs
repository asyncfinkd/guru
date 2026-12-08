//! «Структура сайта — аудит · Лендинг»: pages linked to «Платформа» landing pages plus pages added by hand.
//! Reads are scoped by membership; writes run after the route checked access (`require_project`).

use sqlx::types::JsonValue;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct LandingPageRow {
    pub id: Uuid,
    /// The «Платформа» page; `None` for a page added by hand.
    pub platform_page_id: Option<Uuid>,
    pub name: String,
    pub page_needed: String,
    pub fields: JsonValue,
}

pub async fn pages(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<LandingPageRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.id, p.platform_page_id, p.name, p.page_needed, p.fields
           from site_audit_landing_pages p where p.project_id = $1 and {}
          order by p.created_at, p.id",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// The stored page of a «Платформа» page, created on the first edit.
pub async fn linked(
    pool: &PgPool,
    project_id: Uuid,
    platform_page_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    let (id,): (Uuid,) = sqlx::query_as(
        "with ins as (
           insert into site_audit_landing_pages (id, project_id, platform_page_id) values ($3, $1, $2)
           on conflict (project_id, platform_page_id) do nothing
           returning id)
         select id from ins
         union all
         select id from site_audit_landing_pages where project_id = $1 and platform_page_id = $2
         limit 1",
    )
    .bind(project_id)
    .bind(platform_page_id)
    .bind(crate::new_id())
    .fetch_one(pool)
    .await?;
    Ok(id)
}

/// «+ Добавить страницу»: a page added by hand.
pub async fn add(pool: &PgPool, project_id: Uuid) -> Result<Uuid, sqlx::Error> {
    let (id,): (Uuid,) = sqlx::query_as(
        "insert into site_audit_landing_pages (id, project_id) values ($2, $1) returning id",
    )
    .bind(project_id)
    .bind(crate::new_id())
    .fetch_one(pool)
    .await?;
    Ok(id)
}

/// Removes a page added by hand. False when not found.
pub async fn remove(pool: &PgPool, project_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "delete from site_audit_landing_pages where id = $2 and project_id = $1 and platform_page_id is null",
    )
    .bind(project_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// Renames a page added by hand. False when not found or linked to «Платформа».
pub async fn rename(
    pool: &PgPool,
    project_id: Uuid,
    id: Uuid,
    name: &str,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update site_audit_landing_pages set name = $3, updated_at = now()
          where id = $2 and project_id = $1 and platform_page_id is null",
    )
    .bind(project_id)
    .bind(id)
    .bind(name)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

pub async fn set_needed(
    pool: &PgPool,
    project_id: Uuid,
    id: Uuid,
    needed: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update site_audit_landing_pages set page_needed = $3, updated_at = now() where id = $2 and project_id = $1",
    )
    .bind(project_id)
    .bind(id)
    .bind(needed)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn set_field(
    pool: &PgPool,
    project_id: Uuid,
    id: Uuid,
    key: &str,
    value: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update site_audit_landing_pages set fields = fields || jsonb_build_object($3::text, $4::text), updated_at = now()
          where id = $2 and project_id = $1",
    )
    .bind(project_id)
    .bind(id)
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}
