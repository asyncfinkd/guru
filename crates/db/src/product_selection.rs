//! Gate 0 «Продукт/Услуга» selector: the user's last chosen category and product. Scoped by membership.

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, Default, PartialEq, Eq, FromRow)]
pub struct SelectionRow {
    pub category_id: Option<Uuid>,
    pub uncategorized: bool,
    pub product_id: Option<Uuid>,
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<SelectionRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select s.category_id, s.uncategorized, s.product_id from product_selection s
          where s.project_id = $1 and s.user_id = $2 and {}",
        project_access("s.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// Upsert. `None` when the project is not accessible.
pub async fn save(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    v: &SelectionRow,
) -> Result<Option<SelectionRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into product_selection as s (user_id, project_id, category_id, uncategorized, product_id)
         select $2, $1, $3, $4, $5 where {}
         on conflict (user_id, project_id) do update
            set category_id = excluded.category_id, uncategorized = excluded.uncategorized,
                product_id = excluded.product_id, updated_at = now()
         returning s.category_id, s.uncategorized, s.product_id",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(v.category_id)
    .bind(v.uncategorized)
    .bind(v.product_id)
    .fetch_optional(pool)
    .await
}
