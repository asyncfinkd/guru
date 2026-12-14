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
          where l.project_id = $1 and l.product_id = $3
            and l.approved_plan_version_id is null and {}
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
          where l.project_id = $1 and l.approved_plan_version_id is null
            and r.lock_id is not null and {}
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
          where l.project_id = $1 and l.product_id = $3
            and l.approved_plan_version_id is null and {}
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

#[derive(Debug, FromRow)]
pub struct CampaignLockRow {
    pub id: Uuid,
    pub approved_plan_version_id: Uuid,
    pub campaign_id: Uuid,
    pub lock: Json<serde_json::Value>,
    pub locked_at: DateTime<Utc>,
}

pub async fn campaign_locks(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    product: Option<Uuid>,
) -> Result<Vec<CampaignLockRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, approved_plan_version_id, campaign_id, lock, locked_at
           from forecast_learning_locks
          where project_id = $1 and product_id is not distinct from $3
            and approved_plan_version_id is not null and {}
          order by locked_at desc, id desc",
        project_access("forecast_learning_locks.project_id", "$2")
    )))
    .bind(project)
    .bind(user)
    .bind(product)
    .fetch_all(pool)
    .await
}

pub struct NewCampaignLock<'a> {
    pub product: Option<Uuid>,
    pub plan: Uuid,
    pub campaign: Uuid,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub snapshot: &'a serde_json::Value,
}

/// Stores the first forecast for a plan and campaign, including concurrent retries.
pub async fn insert_campaign_lock(
    pool: &PgPool,
    project: Uuid,
    lock: NewCampaignLock<'_>,
) -> Result<Option<CampaignLockRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("select pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!(
            "campaign-forecast:{project}:{}:{}",
            lock.plan, lock.campaign
        ))
        .execute(&mut *tx)
        .await?;

    let existing = sqlx::query_as(
        "select id, approved_plan_version_id, campaign_id, lock, locked_at
           from forecast_learning_locks
          where project_id = $1 and product_id is not distinct from $2
            and approved_plan_version_id = $3 and campaign_id = $4",
    )
    .bind(project)
    .bind(lock.product)
    .bind(lock.plan)
    .bind(lock.campaign)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(row) = existing {
        tx.commit().await?;
        return Ok(Some(row));
    }

    // Only the old eight-digit content hash can collide here. The scope lock
    // above provides idempotency independently of that legacy constraint.
    for _ in 0..4 {
        let id = Uuid::now_v7();
        let row = sqlx::query_as(
            "insert into forecast_learning_locks
               (id, project_id, product_id, content_hash, period_start, period_end,
                lock, approved_plan_version_id, campaign_id, locked_at)
             select $1::uuid, $2, $3, right(replace($1::uuid::text, '-', ''), 8), $4, $5, $6, $7, $8, captured.at
             from (select clock_timestamp() as at) captured
             where (captured.at at time zone 'Europe/Moscow')::date < $4
             on conflict (product_id, content_hash) do nothing
             returning id, approved_plan_version_id, campaign_id, lock, locked_at",
        )
        .bind(id)
        .bind(project)
        .bind(lock.product)
        .bind(lock.start)
        .bind(lock.end)
        .bind(Json(lock.snapshot))
        .bind(lock.plan)
        .bind(lock.campaign)
        .fetch_optional(&mut *tx)
        .await?;
        if row.is_some() {
            tx.commit().await?;
            return Ok(row);
        }
    }
    tx.commit().await?;
    Ok(None)
}
