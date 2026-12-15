//! Gate 1 «Юнит-экономика · Продукт/Услуга»: the calculator record of each product. Reads are scoped by
//! membership; writes run after the route checked access (`require_product`).

use sqlx::types::JsonValue;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct UnitRow {
    pub product_id: Uuid,
    pub model: JsonValue,
}

#[derive(Debug, FromRow)]
pub struct SavedModel {
    pub model: JsonValue,
    pub version: i64,
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<SavedModel>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select model, version from product_unit_economics
         where project_id = $1 and product_id = $3 and {}",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await
}

/// The saved calculators of the project's products.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<UnitRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select u.product_id, u.model from product_unit_economics u where u.project_id = $1 and {}",
        project_access("u.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Saves the whole calculator of a product.
pub async fn save(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    model: &JsonValue,
    expected: i64,
) -> Result<Option<SavedModel>, sqlx::Error> {
    if expected == 0 {
        return sqlx::query_as(
            "insert into product_unit_economics (product_id, project_id, model) values ($1, $2, $3)
             on conflict (product_id) do nothing returning model, version",
        )
        .bind(product_id)
        .bind(project_id)
        .bind(model)
        .fetch_optional(pool)
        .await;
    }
    sqlx::query_as(
        "update product_unit_economics set model = $3, version = version + 1, updated_at = now()
         where product_id = $1 and project_id = $2 and version = $4
         returning model, version",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(model)
    .bind(expected)
    .fetch_optional(pool)
    .await
}
