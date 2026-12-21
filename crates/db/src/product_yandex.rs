//! Gate 2 · «Яндекс · Продукт/Услуга»: the product's values and reviews. Reads are scoped by membership; writes
//! run after the route checked the product (`require_product`).

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, Default, FromRow)]
pub struct Values {
    pub main_action: Option<String>,
    pub indexed: Option<String>,
    pub manual_index_url: Option<String>,
    pub manual_index_checked_at: Option<DateTime<Utc>>,
    pub checked_note: Option<String>,
    pub webmaster_check: Option<sqlx::types::Json<serde_json::Value>>,
    pub webmaster_recrawl: Option<sqlx::types::Json<serde_json::Value>>,
    pub direct_utm_check: Option<sqlx::types::Json<serde_json::Value>>,
    /// The product goal of step 2 (all three set or none).
    pub goal_id: Option<String>,
    pub goal_name: Option<String>,
    pub goal_counter: Option<String>,
}

/// A picked product goal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goal {
    pub id: String,
    pub name: String,
    pub counter: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct EcommerceItem {
    pub counter_id: String,
    pub item_id: String,
    pub confirmed_at: DateTime<Utc>,
}

pub async fn ecommerce_item(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    product: Uuid,
) -> Result<Option<EcommerceItem>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select e.counter_id, e.item_id, e.confirmed_at from product_ecommerce_items e
          where e.project_id = $1 and e.product_id = $2 and {}",
        project_access("e.project_id", "$3")
    )))
    .bind(project)
    .bind(product)
    .bind(user)
    .fetch_optional(pool)
    .await
}

pub async fn save_ecommerce_item(
    pool: &PgPool,
    project: Uuid,
    product: Uuid,
    counter: &str,
    item: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_ecommerce_items (project_id, product_id, counter_id, item_id)
         select project_id, id, $3, $4 from products where project_id = $1 and id = $2
         on conflict (product_id) do update set counter_id = excluded.counter_id,
           item_id = excluded.item_id, confirmed_at = excluded.confirmed_at",
    )
    .bind(project)
    .bind(product)
    .bind(counter)
    .bind(item)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn clear_ecommerce_item(
    pool: &PgPool,
    project: Uuid,
    product: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from product_ecommerce_items where project_id = $1 and product_id = $2")
        .bind(project)
        .bind(product)
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(Debug, Clone, FromRow)]
pub struct Review {
    pub service_id: String,
    pub step_id: String,
    pub result: String,
    pub fingerprint: String,
    pub checked_at: DateTime<Utc>,
}

/// Products with a saved Metrika goal on the current counter. Gate 2 still verifies its evidence.
pub async fn goal_products(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    counter: &str,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select v.product_id from product_yandex v where v.project_id=$1 and v.goal_counter=$2 and v.goal_id is not null and {}",
        project_access("v.project_id", "$3")
    ))).bind(project).bind(counter).bind(user).fetch_all(pool).await
}

pub async fn values(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<Values>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select y.main_action, y.indexed, y.checked_note, y.manual_index_url, y.manual_index_checked_at, y.goal_id, y.goal_name, y.goal_counter,
                y.webmaster_check, y.webmaster_recrawl, y.direct_utm_check from product_yandex y
          where y.project_id = $1 and y.product_id = $2 and {}",
        project_access("y.project_id", "$3")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn save_values(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    v: &Values,
    update_indexed: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_yandex (product_id, project_id, main_action, indexed, checked_note, manual_index_url, manual_index_checked_at)
         values ($1, $2, $3, $4, $5, $6, case when $6::text is not null then now() end)
         on conflict (product_id) do update set main_action = excluded.main_action,
           checked_note = excluded.checked_note,
           indexed = case when $7 then excluded.indexed else product_yandex.indexed end,
           manual_index_url = case when $7 then excluded.manual_index_url else product_yandex.manual_index_url end,
           manual_index_checked_at = case when $7 and
               (excluded.indexed, excluded.manual_index_url) is distinct from
               (product_yandex.indexed, product_yandex.manual_index_url)
               then excluded.manual_index_checked_at else product_yandex.manual_index_checked_at end",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(&v.main_action)
    .bind(&v.indexed)
    .bind(&v.checked_note)
    .bind(&v.manual_index_url)
    .bind(update_indexed)
    .execute(pool)
    .await?;
    Ok(())
}

/// Picks (or, with `None`, clears) the product goal; the other values stay.
pub async fn save_goal(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    goal: Option<&Goal>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_yandex (product_id, project_id, goal_id, goal_name, goal_counter)
         values ($1, $2, $3, $4, $5)
         on conflict (product_id) do update set goal_id = excluded.goal_id, goal_name = excluded.goal_name,
           goal_counter = excluded.goal_counter",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(goal.map(|g| g.id.as_str()))
    .bind(goal.map(|g| g.name.as_str()))
    .bind(goal.map(|g| g.counter.as_str()))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn reviews(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<Review>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select r.service_id, r.step_id, r.result, r.fingerprint, r.checked_at from product_yandex_reviews r
          where r.project_id = $1 and r.product_id = $2 and {} order by r.service_id, r.step_id",
        project_access("r.project_id", "$3")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Saves a review with its fingerprint.
pub async fn save_review(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    service_id: &str,
    step_id: &str,
    result: &str,
    fingerprint: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_yandex_reviews (product_id, project_id, service_id, step_id, result, fingerprint)
         values ($1, $2, $3, $4, $5, $6)
         on conflict (product_id, service_id, step_id) do update
           set result = excluded.result, fingerprint = excluded.fingerprint, checked_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(service_id)
    .bind(step_id)
    .bind(result)
    .bind(fingerprint)
    .execute(pool)
    .await?;
    Ok(())
}

/// Replaces only the product's technical readiness evidence.
pub async fn save_webmaster_check(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    check: &serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_yandex (product_id, project_id, webmaster_check) values ($1, $2, $3)
         on conflict (product_id) do update set webmaster_check = excluded.webmaster_check",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(sqlx::types::Json(check))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn save_direct_utm_check(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    check: &serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_yandex (product_id, project_id, direct_utm_check) values ($1, $2, $3)
         on conflict (product_id) do update set direct_utm_check = excluded.direct_utm_check",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(sqlx::types::Json(check))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn save_webmaster_recrawl(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    task: &serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_yandex (product_id, project_id, webmaster_recrawl) values ($1, $2, $3)
         on conflict (product_id) do update set webmaster_recrawl = excluded.webmaster_recrawl",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(sqlx::types::Json(task))
    .execute(pool)
    .await?;
    Ok(())
}
