//! Gate 0 product block → «Оффер и CTA · Продукт/Услуга». Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{new_id, project_access};

#[derive(Debug, Clone, FromRow)]
pub struct ProductOfferRow {
    pub id: Uuid,
    pub product_id: Uuid,
    pub rational: Option<String>,
    pub irrational: Option<String>,
    pub social: Option<String>,
    pub unified: Option<String>,
    pub cta_primary: Option<String>,
    pub cta_secondary: Option<String>,
    pub cta_alternative: Option<String>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

const COLUMNS: &str = "o.id, o.product_id, o.rational, o.irrational, o.social, o.unified, \
     o.cta_primary, o.cta_secondary, o.cta_alternative, o.version, o.created_at, o.updated_at";

pub struct OfferValues<'a> {
    pub rational: Option<&'a str>,
    pub irrational: Option<&'a str>,
    pub social: Option<&'a str>,
    pub unified: Option<&'a str>,
    pub cta_primary: Option<&'a str>,
    pub cta_secondary: Option<&'a str>,
    pub cta_alternative: Option<&'a str>,
}

/// Every product offer of the project, in creation order.
pub async fn list_for_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<ProductOfferRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from product_offers o where o.project_id = $1 and {} order by o.created_at, o.id",
        project_access("o.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub enum CreateOutcome {
    Created(Box<ProductOfferRow>),
    LimitReached,
    NotFound,
}

/// «+ Добавить оффер»: an empty offer, if `can_add(current count)`. Locks the product row.
pub async fn create(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    can_add: fn(usize) -> bool,
) -> Result<CreateOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let found: Option<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select p.id from products p where p.id = $3 and p.project_id = $1 and {} for update",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(&mut *tx)
    .await?;
    if found.is_none() {
        return Ok(CreateOutcome::NotFound);
    }
    let n: i64 = sqlx::query_scalar("select count(*) from product_offers where product_id = $1")
        .bind(product_id)
        .fetch_one(&mut *tx)
        .await?;
    if !can_add(usize::try_from(n).unwrap_or(usize::MAX)) {
        return Ok(CreateOutcome::LimitReached);
    }
    let row: ProductOfferRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into product_offers as o (id, project_id, product_id) values ($1, $2, $3) returning {COLUMNS}"
    )))
    .bind(new_id())
    .bind(project_id)
    .bind(product_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(CreateOutcome::Created(Box::new(row)))
}

pub enum UpdateOutcome {
    Updated(Box<ProductOfferRow>),
    VersionMismatch(Box<ProductOfferRow>),
    NotFound,
}

async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<Option<ProductOfferRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from product_offers o where o.id = $3 and o.project_id = $1 and {}",
        project_access("o.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// Compare-and-swap update on `version`.
pub async fn update(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    expected_version: i64,
    v: OfferValues<'_>,
) -> Result<UpdateOutcome, sqlx::Error> {
    let saved: Option<ProductOfferRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update product_offers o set rational = $4, irrational = $5, social = $6, unified = $7,
             cta_primary = $8, cta_secondary = $9, cta_alternative = $10, version = o.version + 1, updated_at = now()
          where o.id = $3 and o.project_id = $1 and o.version = $11 and {} returning {COLUMNS}",
        project_access("o.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .bind(v.rational)
    .bind(v.irrational)
    .bind(v.social)
    .bind(v.unified)
    .bind(v.cta_primary)
    .bind(v.cta_secondary)
    .bind(v.cta_alternative)
    .bind(expected_version)
    .fetch_optional(pool)
    .await?;
    Ok(match saved {
        Some(row) => UpdateOutcome::Updated(Box::new(row)),
        None => match get(pool, user_id, project_id, id).await? {
            Some(current) => UpdateOutcome::VersionMismatch(Box::new(current)),
            None => UpdateOutcome::NotFound,
        },
    })
}

/// `false` when not found.
pub async fn delete(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(sqlx::AssertSqlSafe(format!(
        "delete from product_offers o where o.id = $3 and o.project_id = $1 and {}",
        project_access("o.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}
