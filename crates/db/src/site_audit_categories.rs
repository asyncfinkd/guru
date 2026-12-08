//! «Структура сайта — аудит · Категории»: one page per registry category plus pages added by hand.
//! Scoped by membership: every write goes through `resolve`, which checks access.

use sqlx::types::JsonValue;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct CategoryPageRow {
    pub id: Uuid,
    /// The registry category; `None` for a page added by hand.
    pub category_id: Option<Uuid>,
    /// Name of a page added by hand (a category page takes the category's name).
    pub name: String,
    pub page_needed: String,
    pub fields: JsonValue,
    pub links: JsonValue,
    pub exclusions: JsonValue,
}

pub async fn pages(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<CategoryPageRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.id, p.category_id, p.name, p.page_needed, p.fields, p.links, p.exclusions
           from site_audit_category_pages p where p.project_id = $1 and {}
          order by p.created_at, p.id",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// The stored page of `key`: a category id (its page is created on the first edit) or the id of a page added
/// by hand. `None` when neither exists or the user has no access.
pub async fn resolve(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    key: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let row: Option<(Uuid,)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "with ins as (
           insert into site_audit_category_pages (id, project_id, category_id)
           select $4, c.project_id, c.id from categories c where c.id = $3 and c.project_id = $1 and {access_c}
           on conflict (project_id, category_id) do nothing
           returning id)
         select id from ins
         union all
         select p.id from site_audit_category_pages p
          where p.project_id = $1 and {access_p} and (p.category_id = $3 or (p.id = $3 and p.category_id is null))
         limit 1",
        access_c = project_access("c.project_id", "$2"),
        access_p = project_access("p.project_id", "$2"),
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(key)
    .bind(crate::new_id())
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(id,)| id))
}

/// Pages added by hand.
pub async fn count_added(pool: &PgPool, project_id: Uuid) -> Result<i64, sqlx::Error> {
    let (n,): (i64,) = sqlx::query_as(
        "select count(*) from site_audit_category_pages where project_id = $1 and category_id is null",
    )
    .bind(project_id)
    .fetch_one(pool)
    .await?;
    Ok(n)
}

/// «+ Добавить страницу». `None` without access.
pub async fn add(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let row: Option<(Uuid,)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into site_audit_category_pages (id, project_id) select $3, $1 where {} returning id",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(crate::new_id())
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(id,)| id))
}

/// Removes a page added by hand (a category page exists while its category does). False when not found.
pub async fn remove(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from site_audit_category_pages p where p.id = $3 and p.project_id = $1 and p.category_id is null and {}",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// Renames a page added by hand. False when not found or a category page.
pub async fn rename(
    pool: &PgPool,
    project_id: Uuid,
    id: Uuid,
    name: &str,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update site_audit_category_pages set name = $3, updated_at = now()
          where id = $2 and project_id = $1 and category_id is null",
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
        "update site_audit_category_pages set page_needed = $3, updated_at = now() where id = $2 and project_id = $1",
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
        "update site_audit_category_pages set fields = fields || jsonb_build_object($3::text, $4::text), updated_at = now()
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

pub async fn set_links(
    pool: &PgPool,
    project_id: Uuid,
    id: Uuid,
    links: JsonValue,
    exclusions: JsonValue,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update site_audit_category_pages set links = $3, exclusions = $4, updated_at = now()
          where id = $2 and project_id = $1",
    )
    .bind(project_id)
    .bind(id)
    .bind(links)
    .bind(exclusions)
    .execute(pool)
    .await?;
    Ok(())
}
