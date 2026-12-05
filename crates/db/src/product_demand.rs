//! «Семантика и спрос · Продукт/Услуга»: phrases stored in a product's analysis and phrase relevance. Reads are
//! scoped by membership; writes run after the route checked access (`require_project`) and the product.

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct DemandRow {
    pub product_id: Uuid,
    pub key: String,
    pub phrase: String,
    pub vol: String,
    pub query_count: String,
    pub forecast_clicks: String,
    pub click_price: String,
    pub bid: String,
    pub forecast_budget: String,
    pub target: Option<String>,
    pub additional_jtbd_id: Option<Uuid>,
}

impl DemandRow {
    pub fn values(&self) -> [String; 6] {
        [
            self.vol.clone(),
            self.query_count.clone(),
            self.forecast_clicks.clone(),
            self.click_price.clone(),
            self.bid.clone(),
            self.forecast_budget.clone(),
        ]
    }
}

/// Metric columns in table order (`guru_domain::demand::Metric::ALL`).
pub const METRIC_COLUMNS: [&str; 6] = [
    "vol",
    "query_count",
    "forecast_clicks",
    "click_price",
    "bid",
    "forecast_budget",
];

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<DemandRow>, sqlx::Error> {
    sqlx::query_as(&format!(
        "select d.product_id, d.key, d.phrase, d.vol, d.query_count, d.forecast_clicks, d.click_price, d.bid,
                d.forecast_budget, d.target, d.additional_jtbd_id
           from product_demand_rows d where d.project_id = $1 and d.product_id = $3 and {}
          order by d.position",
        project_access("d.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_all(pool)
    .await
}

/// Stores a phrase in the analysis with its starting metrics; an existing row is kept. True when created.
pub async fn ensure(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
    phrase: &str,
    values: &[String; 6],
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "insert into product_demand_rows
           (product_id, project_id, key, phrase, vol, query_count, forecast_clicks, click_price, bid, forecast_budget)
         select id, project_id, $3, $4, $5, $6, $7, $8, $9, $10 from products where id = $2 and project_id = $1
         on conflict (product_id, key) do nothing",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(key)
    .bind(phrase)
    .bind(&values[0])
    .bind(&values[1])
    .bind(&values[2])
    .bind(&values[3])
    .bind(&values[4])
    .bind(&values[5])
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// One metric (`column` from `METRIC_COLUMNS`).
pub async fn set_metric(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
    column: &str,
    value: &str,
) -> Result<bool, sqlx::Error> {
    if !METRIC_COLUMNS.contains(&column) {
        return Ok(false);
    }
    Ok(sqlx::query(&format!(
        "update product_demand_rows set {column} = $4, updated_at = now()
          where project_id = $1 and product_id = $2 and key = $3"
    ))
    .bind(project_id)
    .bind(product_id)
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// The «JTBD» choice; `None` restores the automatic one.
pub async fn set_target(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
    target: Option<&str>,
    additional: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update product_demand_rows set target = $4, additional_jtbd_id = $5, updated_at = now()
          where project_id = $1 and product_id = $2 and key = $3",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(key)
    .bind(target)
    .bind(additional)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// Retypes a stored phrase. False when not found or the new key is already stored.
pub async fn rename(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
    new_key: &str,
    phrase: &str,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "update product_demand_rows set key = $4, phrase = $5, updated_at = now()
          where project_id = $1 and product_id = $2 and key = $3
            and ($3 = $4 or not exists (select 1 from product_demand_rows where product_id = $2 and key = $4))",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(key)
    .bind(new_key)
    .bind(phrase)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

/// «Удалить из анализа».
pub async fn remove(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(
        "delete from product_demand_rows where project_id = $1 and product_id = $2 and key = $3",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(key)
    .execute(pool)
    .await?
    .rows_affected()
        == 1)
}

#[derive(Debug, Clone, FromRow)]
pub struct RelevanceRow {
    pub key: String,
    pub rating: String,
}

pub async fn relevance(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<RelevanceRow>, sqlx::Error> {
    sqlx::query_as(&format!(
        "select r.key, r.rating from product_keyword_relevance r
          where r.project_id = $1 and r.product_id = $3 and {}",
        project_access("r.project_id", "$2")
    ))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_all(pool)
    .await
}

/// Sets or (with `None`, «Не оценено») clears a phrase's relevance.
pub async fn set_relevance(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
    rating: Option<&str>,
) -> Result<(), sqlx::Error> {
    match rating {
        Some(rating) => {
            sqlx::query(
                "insert into product_keyword_relevance (product_id, project_id, key, rating)
                 select id, project_id, $3, $4 from products where id = $2 and project_id = $1
                 on conflict (product_id, key) do update set rating = $4, updated_at = now()",
            )
            .bind(project_id)
            .bind(product_id)
            .bind(key)
            .bind(rating)
            .execute(pool)
            .await?;
        }
        None => {
            sqlx::query(
                "delete from product_keyword_relevance where project_id = $1 and product_id = $2 and key = $3",
            )
            .bind(project_id)
            .bind(product_id)
            .bind(key)
            .execute(pool)
            .await?;
        }
    }
    Ok(())
}
