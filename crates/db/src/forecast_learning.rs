//! Gate 5 «Цикл обучения» of a product: locks (never updated), the execution journal and the closed cycles. Reads
//! are scoped by membership; writes run after the route checked access (`require_product`). The JSON documents are
//! the domain's `forecasting_learning` types; the route reads and validates them.

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

/// A lock with its review when the cycle is closed.
#[derive(Debug, Clone, FromRow)]
pub struct LockRow {
    pub id: Uuid,
    pub product_id: Uuid,
    pub content_hash: String,
    pub lock: Json<serde_json::Value>,
    pub locked_at: DateTime<Utc>,
    pub changed: Option<String>,
    pub review: Option<Json<serde_json::Value>>,
    pub closed_at: Option<DateTime<Utc>>,
}

const LOCK_COLUMNS: &str =
    "l.id, l.product_id, l.content_hash, l.lock, l.locked_at, r.changed, r.review, r.closed_at
     from forecast_learning_locks l left join forecast_learning_reviews r on r.lock_id = l.id";

/// The locks of a product, newest first (legacy `gllLocks`).
pub async fn locks(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<LockRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {LOCK_COLUMNS}
          where l.project_id = $1 and l.product_id = $3 and {}
          order by l.locked_at desc, l.id desc",
        project_access("l.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_all(pool)
    .await
}

/// Every closed cycle of the project in closing order (the knowledge base reads them all).
pub async fn closed(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<LockRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {LOCK_COLUMNS}
          where l.project_id = $1 and r.lock_id is not null and {}
          order by r.closed_at, l.id",
        project_access("l.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// What «Зафиксировать прогноз до запуска» stores.
#[derive(Debug, Clone)]
pub struct NewLock<'a> {
    pub product_id: Uuid,
    pub content_hash: &'a str,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub lock: &'a serde_json::Value,
}

/// Stores a lock; the same promise for the product again is refused (`None`).
pub async fn insert_lock(
    pool: &PgPool,
    project_id: Uuid,
    l: &NewLock<'_>,
) -> Result<Option<Uuid>, sqlx::Error> {
    let id = Uuid::now_v7();
    let done = sqlx::query(
        "insert into forecast_learning_locks (id, project_id, product_id, content_hash, period_start, period_end, lock)
         values ($1, $2, $3, $4, $5, $6, $7)
         on conflict (product_id, content_hash) do nothing",
    )
    .bind(id)
    .bind(project_id)
    .bind(l.product_id)
    .bind(l.content_hash)
    .bind(l.period_start)
    .bind(l.period_end)
    .bind(Json(l.lock))
    .execute(pool)
    .await?;
    Ok((done.rows_affected() == 1).then_some(id))
}

/// A journal entry.
#[derive(Debug, Clone, FromRow)]
pub struct JournalRow {
    pub id: Uuid,
    pub lock_id: Uuid,
    pub entry: Json<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

/// The journal of a product's locks in writing order.
pub async fn journal(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<JournalRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select j.id, j.lock_id, j.entry, j.created_at
           from forecast_learning_journal j join forecast_learning_locks l on l.id = j.lock_id
          where l.project_id = $1 and l.product_id = $3 and {}
          order by j.created_at, j.id",
        project_access("l.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_all(pool)
    .await
}

/// Appends a journal entry to a lock.
pub async fn append(
    pool: &PgPool,
    lock_id: Uuid,
    entry: &serde_json::Value,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::now_v7();
    sqlx::query("insert into forecast_learning_journal (id, lock_id, entry) values ($1, $2, $3)")
        .bind(id)
        .bind(lock_id)
        .bind(Json(entry))
        .execute(pool)
        .await?;
    Ok(id)
}

/// «Закрыть цикл»: stores the review; a closed cycle stays closed (`false`).
pub async fn close(
    pool: &PgPool,
    lock_id: Uuid,
    changed: &str,
    review: &serde_json::Value,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "insert into forecast_learning_reviews (lock_id, changed, review) values ($1, $2, $3)
         on conflict (lock_id) do nothing",
    )
    .bind(lock_id)
    .bind(changed)
    .bind(Json(review))
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}
