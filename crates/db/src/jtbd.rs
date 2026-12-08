//! Gate 0 product block → JTBD. Scoped by membership in every query.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{new_id, project_access};

#[derive(Debug, Clone, FromRow)]
pub struct JtbdRow {
    pub id: Uuid,
    pub product_id: Uuid,
    pub situation: Option<String>,
    pub desired_action: Option<String>,
    pub result: Option<String>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

const COLUMNS: &str = "j.id, j.product_id, j.situation, j.desired_action, j.result, j.version, j.created_at, j.updated_at";

/// Every JTBD of the project (all products), in creation order.
pub async fn list_for_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<JtbdRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from product_jtbd j where j.project_id = $1 and {} order by j.created_at, j.id",
        project_access("j.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// JTBD of one product, in creation order. `None` when the product is not in the project.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<Vec<JtbdRow>>, sqlx::Error> {
    let found: Option<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select p.id from products p where p.id = $3 and p.project_id = $1 and {}",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await?;
    if found.is_none() {
        return Ok(None);
    }
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from product_jtbd j where j.product_id = $1 order by j.created_at, j.id"
    )))
    .bind(product_id)
    .fetch_all(pool)
    .await?;
    Ok(Some(rows))
}

pub enum CreateOutcome {
    Created(Box<JtbdRow>),
    LimitReached,
    NotFound,
}

/// «+ Добавить JTBD»: an empty JTBD, if `can_add(current count)`. Locks the product row.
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
    let n: i64 = sqlx::query_scalar("select count(*) from product_jtbd where product_id = $1")
        .bind(product_id)
        .fetch_one(&mut *tx)
        .await?;
    if !can_add(usize::try_from(n).unwrap_or(usize::MAX)) {
        return Ok(CreateOutcome::LimitReached);
    }
    let row: JtbdRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into product_jtbd as j (id, project_id, product_id) values ($1, $2, $3) returning {COLUMNS}"
    )))
    .bind(new_id())
    .bind(project_id)
    .bind(product_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(CreateOutcome::Created(Box::new(row)))
}

pub struct JtbdValues<'a> {
    pub situation: Option<&'a str>,
    pub desired_action: Option<&'a str>,
    pub result: Option<&'a str>,
}

pub enum UpdateOutcome {
    Updated(Box<JtbdRow>),
    VersionMismatch(Box<JtbdRow>),
    NotFound,
}

async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<Option<JtbdRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from product_jtbd j where j.id = $3 and j.project_id = $1 and {}",
        project_access("j.project_id", "$2")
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
    v: JtbdValues<'_>,
) -> Result<UpdateOutcome, sqlx::Error> {
    let saved: Option<JtbdRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update product_jtbd j set situation = $4, desired_action = $5, result = $6,
             version = j.version + 1, updated_at = now()
          where j.id = $3 and j.project_id = $1 and j.version = $7 and {} returning {COLUMNS}",
        project_access("j.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .bind(v.situation)
    .bind(v.desired_action)
    .bind(v.result)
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
        "delete from product_jtbd j where j.id = $3 and j.project_id = $1 and {}",
        project_access("j.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}
