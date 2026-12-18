//! «Страница услуги · Продукт/Услуга»: one page per service. Reads are scoped by membership; writes run after the
//! route checked access (`require_project`) and that the product belongs to the project.

use sqlx::types::JsonValue;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct ServicePageRow {
    pub product_id: Uuid,
    pub page_needed: String,
    pub fields: JsonValue,
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<ServicePageRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.product_id, p.page_needed, p.fields from site_service_pages p
          where p.project_id = $1 and {} order by p.created_at, p.product_id",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// «+ Добавить содержимое»: the product's page; an existing page is kept.
pub async fn add(pool: &PgPool, project_id: Uuid, product_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into site_service_pages (product_id, project_id)
         select id, project_id from products where id = $2 and project_id = $1
         on conflict (product_id) do nothing",
    )
    .bind(project_id)
    .bind(product_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Sets one text. False when the product has no page.
pub async fn set_field(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
    value: &str,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update site_service_pages set fields = fields || jsonb_build_object($3::text, $4::text), updated_at = now()
          where product_id = $2 and project_id = $1",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// Updates related fields in a single row write.
pub async fn set_fields(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    fields: &std::collections::BTreeMap<String, String>,
    expected: &std::collections::BTreeMap<String, String>,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update site_service_pages set fields = fields || $3::jsonb, updated_at = now()
          where product_id = $2 and project_id = $1
            and not exists (select 1 from jsonb_each_text($4::jsonb) as e(key, value)
                            where coalesce(site_service_pages.fields ->> e.key, '') <> e.value)",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(sqlx::types::Json(fields))
    .bind(sqlx::types::Json(expected))
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// «Использование страницы». False when the product has no page.
pub async fn set_needed(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    needed: &str,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update site_service_pages set page_needed = $3, updated_at = now() where product_id = $2 and project_id = $1",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(needed)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}
