//! «Карточка товара · Продукт/Услуга»: one page per product. Reads are scoped by membership; writes run after the
//! route checked access (`require_project`) and that the product belongs to the project.

use sqlx::types::JsonValue;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct ProductPageRow {
    pub product_id: Uuid,
    pub fields: JsonValue,
    pub decisions: JsonValue,
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<ProductPageRow>, sqlx::Error> {
    sqlx::query_as(&format!(
        "select p.product_id, p.fields, p.decisions from site_product_pages p
          where p.project_id = $1 and {} order by p.created_at, p.product_id",
        project_access("p.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// «+ Добавить содержимое»: the product's page with its starting texts; an existing page is kept.
pub async fn add(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    fields: JsonValue,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into site_product_pages (product_id, project_id, fields)
         select id, project_id, $3 from products where id = $2 and project_id = $1
         on conflict (product_id) do nothing",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(fields)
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
        "update site_product_pages set fields = fields || jsonb_build_object($3::text, $4::text), updated_at = now()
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

/// Sets or clears («Реализовано» and «Не учитывать» both off) a section's decision. False when there is no page.
pub async fn set_decision(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    section: &str,
    decision: Option<&str>,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update site_product_pages
            set decisions = case when $4::text is null then decisions - $3::text
                                 else decisions || jsonb_build_object($3::text, $4::text) end,
                updated_at = now()
          where product_id = $2 and project_id = $1",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(section)
    .bind(decision)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}
