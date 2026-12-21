//! «Семантика и спрос · Продукт/Услуга»: phrases stored in a product's analysis and phrase relevance. Reads are
//! scoped by membership; writes run after the route checked access (`require_project`) and the product.

use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::demand::UnmatchedRow;
use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct DemandRow {
    pub product_id: Uuid,
    pub key: String,
    pub phrase: String,
    pub vol: String,
    pub query_count: String,
    pub wordstat: Option<Json<serde_json::Value>>,
    pub forecast_clicks: String,
    pub click_price: String,
    pub bid: String,
    pub forecast_budget: String,
    pub target: Option<String>,
    pub additional_jtbd_id: Option<Uuid>,
    /// «Новая из импорта»: stored by a metrics import while not in the list, its place not chosen yet.
    pub imported_new: bool,
    /// Moved to «Кандидаты из карточки» by «×»: kept with its data, listed only while a source has the phrase.
    pub parked: bool,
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
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select d.product_id, d.key, d.phrase, d.vol, d.query_count, d.wordstat, d.forecast_clicks, d.click_price, d.bid,
                d.forecast_budget, d.target, d.additional_jtbd_id, d.imported_new, d.parked
           from product_demand_rows d where d.project_id = $1 and d.product_id = $3 and {}
          order by d.position",
        project_access("d.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_all(pool)
    .await
}

/// Every product's stored phrases (the «Семантика страницы» of a product's page reads their metrics).
pub async fn list_all(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<DemandRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select d.product_id, d.key, d.phrase, d.vol, d.query_count, d.wordstat, d.forecast_clicks, d.click_price, d.bid,
                d.forecast_budget, d.target, d.additional_jtbd_id, d.imported_new, d.parked
           from product_demand_rows d where d.project_id = $1 and {}
          order by d.product_id, d.position",
        project_access("d.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Clears «Новая из импорта» once the phrase's place is chosen.
pub async fn clear_new(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update product_demand_rows set imported_new = false, updated_at = now()
          where project_id = $1 and product_id = $2 and key = $3 and imported_new",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(key)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, FromRow)]
pub struct NotRelevantRow {
    pub product_id: Uuid,
    pub key: String,
}

/// Phrases marked «Не релевантна», of every product of the project.
pub async fn not_relevant(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<NotRelevantRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select n.product_id, n.key from product_phrase_not_relevant n where n.project_id = $1 and {}",
        project_access("n.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Sets or clears «Не релевантна» of a product's phrase.
pub async fn set_not_relevant(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
    value: bool,
) -> Result<(), sqlx::Error> {
    let query = if value {
        "insert into product_phrase_not_relevant (product_id, project_id, key)
         select id, project_id, $3 from products where id = $2 and project_id = $1
         on conflict (product_id, key) do nothing"
    } else {
        "delete from product_phrase_not_relevant where project_id = $1 and product_id = $2 and key = $3"
    };
    sqlx::query(query)
        .bind(project_id)
        .bind(product_id)
        .bind(key)
        .execute(pool)
        .await?;
    Ok(())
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

/// Update only the confirmed frequency on an existing phrase row.
pub async fn set_wordstat(
    pool: &PgPool,
    project: Uuid,
    product: Uuid,
    key: &str,
    observation: Option<serde_json::Value>,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query("update product_demand_rows set wordstat = $4, updated_at = now() where project_id = $1 and product_id = $2 and key = $3")
        .bind(project).bind(product).bind(key).bind(observation.map(Json)).execute(pool).await?.rows_affected() == 1)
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
    Ok(sqlx::query(sqlx::AssertSqlSafe(format!(
        "update product_demand_rows set {column} = $4, updated_at = now()
          where project_id = $1 and product_id = $2 and key = $3"
    )))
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

/// «×»: the row moves to «Кандидаты из карточки» with its data (parked; «Новая из импорта» cleared).
pub async fn park(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update product_demand_rows set parked = true, imported_new = false, updated_at = now()
          where project_id = $1 and product_id = $2 and key = $3",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(key)
    .execute(pool)
    .await?;
    Ok(())
}

/// A phrase typed into the analysis again: its parked row is listed again.
pub async fn unpark(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update product_demand_rows set parked = false, updated_at = now()
          where project_id = $1 and product_id = $2 and key = $3 and parked",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(key)
    .execute(pool)
    .await?;
    Ok(())
}

/// Stores a «Кандидаты из карточки» phrase's data (a metric typed there) as a parked row; an existing row is kept.
pub async fn ensure_parked(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
    phrase: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_demand_rows (product_id, project_id, key, phrase, parked)
         select id, project_id, $3, $4, true from products where id = $2 and project_id = $1
         on conflict (product_id, key) do nothing",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(key)
    .bind(phrase)
    .execute(pool)
    .await?;
    Ok(())
}

/// A «Кандидаты из карточки» phrase deleted there: its parked data goes too.
pub async fn remove_parked(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "delete from product_demand_rows
          where project_id = $1 and product_id = $2 and key = $3 and parked",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(key)
    .execute(pool)
    .await?;
    Ok(())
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
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select r.key, r.rating from product_keyword_relevance r
          where r.project_id = $1 and r.product_id = $3 and {}",
        project_access("r.project_id", "$2")
    )))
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

/// One file phrase of «Импорт CSV/XLS/XLSX с метриками»: `None` keeps the stored value.
pub struct ImportedPhrase {
    pub key: String,
    pub phrase: String,
    pub values: [Option<String>; 6],
    /// Not in the list before: stored as «Новая из импорта» (a row already stored keeps its mark).
    pub new: bool,
}

/// What an import writes besides the metrics.
pub struct ImportWrite<'a> {
    pub file_name: &'a str,
    pub phrases: &'a [ImportedPhrase],
    /// Set on every phrase of the file (an import from an additional JTBD tab): `(target, additional_jtbd_id)`.
    pub assign: Option<(&'a str, Uuid)>,
    pub matched: i32,
    pub unmatched: &'a [UnmatchedRow],
}

/// Apply a metrics import in one transaction: each phrase stored in the analysis with the file's metrics (the
/// phrase text set to the list's), new ones as «Новая из импорта», and the import recorded as the last one. `false` when the
/// project or the product is not accessible.
pub async fn import(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    w: ImportWrite<'_>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let recorded = sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into product_demand_imports (product_id, project_id, file_name, matched, created, unmatched)
         select p.id, p.project_id, $4, $5, $6, $7 from products p where p.id = $3 and p.project_id = $1 and {}
         on conflict (product_id) do update set file_name = $4, matched = $5, created = $6, unmatched = $7,
             imported_at = now()",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .bind(w.file_name)
    .bind(w.matched)
    .bind(i32::try_from(w.phrases.iter().filter(|p| p.new).count()).unwrap_or(i32::MAX))
    .bind(Json(w.unmatched))
    .execute(&mut *tx)
    .await?;
    if recorded.rows_affected() != 1 {
        return Ok(false);
    }
    let (target, additional) = w.assign.map_or((None, None), |(t, id)| (Some(t), Some(id)));
    for r in w.phrases {
        let [
            vol,
            query_count,
            forecast_clicks,
            click_price,
            bid,
            forecast_budget,
        ] = &r.values;
        sqlx::query(
            "insert into product_demand_rows as d
                 (product_id, project_id, key, phrase, vol, query_count, forecast_clicks, click_price, bid,
                  forecast_budget, target, additional_jtbd_id, imported_new)
             values ($2, $1, $3, $4, coalesce($5, ''), coalesce($6, ''), coalesce($7, ''), coalesce($8, ''),
                     coalesce($9, ''), coalesce($10, ''), $11, $12, $13)
             on conflict (product_id, key) do update set phrase = $4,
                 vol = coalesce($5, d.vol), query_count = coalesce($6, d.query_count),
                 forecast_clicks = coalesce($7, d.forecast_clicks), click_price = coalesce($8, d.click_price),
                 bid = coalesce($9, d.bid), forecast_budget = coalesce($10, d.forecast_budget),
                 target = coalesce($11, d.target),
                 additional_jtbd_id = case when $11 is null then d.additional_jtbd_id else $12 end,
                 parked = false, updated_at = now()",
        )
        .bind(project_id)
        .bind(product_id)
        .bind(&r.key)
        .bind(&r.phrase)
        .bind(vol)
        .bind(query_count)
        .bind(forecast_clicks)
        .bind(click_price)
        .bind(bid)
        .bind(forecast_budget)
        .bind(target)
        .bind(additional)
        .bind(r.new)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(true)
}

#[derive(Debug, Clone, FromRow)]
pub struct ImportRow {
    pub file_name: String,
    pub matched: i32,
    pub created: i32,
    pub unmatched: Json<Vec<UnmatchedRow>>,
    pub imported_at: DateTime<Utc>,
}

/// The product's last metrics import.
pub async fn last_import(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<ImportRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select i.file_name, i.matched, i.created, i.unmatched, i.imported_at from product_demand_imports i
          where i.project_id = $1 and i.product_id = $3 and {}",
        project_access("i.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await
}
