//! Gate 1 «Спрос · Компания»: metrics per normalized company phrase and the last import. Scoped by membership in
//! every query.

use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct MetricsRow {
    pub key: String,
    pub vol: String,
    pub query_count: String,
    pub wordstat: Option<Json<serde_json::Value>>,
    pub forecast_clicks: String,
    pub click_price: String,
    pub bid: String,
    pub forecast_budget: String,
}

impl MetricsRow {
    /// Values in [`COLUMNS`] order (the domain's metric order).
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

/// Metric columns in table order.
const COLUMNS: [&str; 6] = [
    "vol",
    "query_count",
    "forecast_clicks",
    "click_price",
    "bid",
    "forecast_budget",
];

/// Every stored row of the project (current and archived words).
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<MetricsRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select m.key, m.vol, m.query_count, m.wordstat, m.forecast_clicks, m.click_price, m.bid, m.forecast_budget
           from company_demand_metrics m where m.project_id = $1 and {}",
        project_access("m.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Save the observation independently of the legacy forecast query-count cell.
pub async fn set_wordstat(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    key: &str,
    observation: Option<serde_json::Value>,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into company_demand_metrics(project_id, key, wordstat) select $1, $3, $4 where {}
         on conflict (project_id, key) do update set wordstat = excluded.wordstat, updated_at = now()",
        project_access("$1", "$2")
    )))
    .bind(project).bind(user).bind(key).bind(observation.map(Json)).execute(pool).await?.rows_affected() == 1)
}

/// Set one metric (`index` into the table order, < 6) of a phrase. `false` when the project is not accessible.
pub async fn set(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    key: &str,
    index: usize,
    value: &str,
) -> Result<bool, sqlx::Error> {
    let col = COLUMNS[index];
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into company_demand_metrics (project_id, key, {col}) select $1, $3, $4 where {}
         on conflict (project_id, key) do update set {col} = excluded.{col}, updated_at = now()",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// One imported word: `None` keeps the stored value.
pub struct ImportedRow {
    pub key: String,
    pub values: [Option<String>; 6],
}

/// A file row that did not update a word.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UnmatchedRow {
    pub phrase: String,
    pub row: i32,
    pub reason: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct ImportRow {
    pub file_name: String,
    pub applied: i32,
    pub unmatched: Json<Vec<UnmatchedRow>>,
    pub imported_at: DateTime<Utc>,
}

/// Apply an import in one transaction and record it as the last one. `false` when the project is not accessible.
pub async fn import(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    file_name: &str,
    rows: &[ImportedRow],
    unmatched: &[UnmatchedRow],
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let recorded = sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into company_demand_imports as i (project_id, file_name, applied, unmatched)
         select $1, $3, $4, $5 where {}
         on conflict (project_id) do update set file_name = $3, applied = $4, unmatched = $5, imported_at = now()",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(file_name)
    .bind(i32::try_from(rows.len()).unwrap_or(i32::MAX))
    .bind(Json(unmatched))
    .execute(&mut *tx)
    .await?;
    if recorded.rows_affected() != 1 {
        return Ok(false);
    }
    for r in rows {
        let [
            vol,
            query_count,
            forecast_clicks,
            click_price,
            bid,
            forecast_budget,
        ] = &r.values;
        sqlx::query(
            "insert into company_demand_metrics as m
                 (project_id, key, vol, query_count, forecast_clicks, click_price, bid, forecast_budget)
             values ($1, $2, coalesce($3, ''), coalesce($4, ''), coalesce($5, ''), coalesce($6, ''), coalesce($7, ''),
                     coalesce($8, ''))
             on conflict (project_id, key) do update set
                 vol = coalesce($3, m.vol), query_count = coalesce($4, m.query_count),
                 forecast_clicks = coalesce($5, m.forecast_clicks), click_price = coalesce($6, m.click_price),
                 bid = coalesce($7, m.bid), forecast_budget = coalesce($8, m.forecast_budget), updated_at = now()",
        )
        .bind(project_id)
        .bind(&r.key)
        .bind(vol)
        .bind(query_count)
        .bind(forecast_clicks)
        .bind(click_price)
        .bind(bid)
        .bind(forecast_budget)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(true)
}

pub async fn last_import(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<ImportRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select i.file_name, i.applied, i.unmatched, i.imported_at from company_demand_imports i
          where i.project_id = $1 and {}",
        project_access("i.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}
