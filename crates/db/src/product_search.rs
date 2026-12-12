//! Gate 3 «Платные инструменты продукта» → «Яндекс Директ / Поиск · Продукт/Услуга»: the product's campaign
//! settings and its ad groups. Reads are scoped by membership; writes run after the route checked the product.

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

/// The campaign-level settings; every text column defaults to empty.
#[derive(Debug, Clone, Default, FromRow)]
pub struct BuildRow {
    pub segment_id: Option<Uuid>,
    pub geography: String,
    pub age: String,
    pub gender: String,
    pub search_queries: String,
    pub interests: String,
    pub communities: String,
    pub customer_bases: String,
    pub site_visitors: String,
    pub lookalikes: String,
    pub utm_template: String,
    pub currency: String,
    pub time_zone: String,
    pub conversion_definition: String,
    pub attribution_model: String,
    pub vat_mode: String,
    pub coverage: String,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    pub launch_checks: Vec<String>,
    pub excluded_phrases: Vec<String>,
}

/// The text columns a field may write (the route maps its field enum onto one of these).
pub const TEXT_COLUMNS: [&str; 16] = [
    "geography",
    "age",
    "gender",
    "search_queries",
    "interests",
    "communities",
    "customer_bases",
    "site_visitors",
    "lookalikes",
    "utm_template",
    "currency",
    "time_zone",
    "conversion_definition",
    "attribution_model",
    "vat_mode",
    "coverage",
];

#[derive(Debug, Clone, FromRow)]
pub struct GroupRow {
    pub id: Uuid,
    pub jtbd_key: String,
    pub fixed: bool,
    pub fixed_at: Option<DateTime<Utc>>,
    pub phrases: Vec<String>,
    pub minus: String,
    pub desired_leads: String,
    pub desired_scenario: String,
    pub ads: Json<serde_json::Value>,
    pub callouts: Json<serde_json::Value>,
    pub sitelinks: Json<serde_json::Value>,
}

pub async fn build(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<BuildRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select b.segment_id, b.geography, b.age, b.gender, b.search_queries, b.interests, b.communities,
                b.customer_bases, b.site_visitors, b.lookalikes, b.utm_template, b.currency, b.time_zone,
                b.conversion_definition, b.attribution_model, b.vat_mode, b.coverage, b.launch_checks,
                b.excluded_phrases, b.period_start, b.period_end
           from product_search_builds b
          where b.project_id = $1 and b.product_id = $2 and {}",
        project_access("b.project_id", "$3")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn save_plan_period(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    start: Option<NaiveDate>,
    end: Option<NaiveDate>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_search_builds (product_id, project_id, period_start, period_end)
         values ($1, $2, $3, $4)
         on conflict (product_id) do update set period_start = excluded.period_start,
             period_end = excluded.period_end, updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(start)
    .bind(end)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Debug, FromRow)]
pub struct PlanVersion {
    pub id: Uuid,
    pub approved_at: DateTime<Utc>,
    pub snapshot: Json<serde_json::Value>,
}

/// Read the latest version when no id is supplied, otherwise the specified version of this product.
pub async fn plan_version(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    version_id: Option<Uuid>,
) -> Result<Option<PlanVersion>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select v.id, v.approved_at, v.snapshot from product_search_plan_versions v
          where v.project_id = $1 and v.product_id = $2 and ($3::uuid is null or v.id = $3) and {}
          order by v.approved_at desc, v.id desc limit 1",
        project_access("v.project_id", "$4")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(version_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// Append an immutable version. The product row serializes approvals even for a product with no versions yet.
/// An identical retry is a success. A changed latest version requires the caller to reload before approving.
pub async fn approve_plan(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    expected_latest: Option<Uuid>,
    snapshot: &serde_json::Value,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "select id from products where id = $1 and project_id = $2 for update",
    )
    .bind(product_id)
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await?;
    let latest: Option<PlanVersion> = sqlx::query_as(
        "select id, approved_at, snapshot from product_search_plan_versions
         where project_id = $1 and product_id = $2 order by approved_at desc, id desc limit 1",
    )
    .bind(project_id)
    .bind(product_id)
    .fetch_optional(&mut *tx)
    .await?;
    if latest.as_ref().is_some_and(|p| p.snapshot.0 == *snapshot) {
        return Ok(true);
    }
    if latest.as_ref().map(|p| p.id) != expected_latest {
        return Ok(false);
    }
    sqlx::query(
        "insert into product_search_plan_versions (id, project_id, product_id, snapshot)
         values ($1, $2, $3, $4)",
    )
    .bind(crate::new_id())
    .bind(project_id)
    .bind(product_id)
    .bind(Json(snapshot))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

/// Saves one text column; `column` must be one of [`TEXT_COLUMNS`].
pub async fn save_text(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    column: &str,
    value: &str,
) -> Result<(), sqlx::Error> {
    assert!(TEXT_COLUMNS.contains(&column), "unknown column {column}");
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into product_search_builds (product_id, project_id, {column}) values ($1, $2, $3)
         on conflict (product_id) do update set {column} = excluded.{column}, updated_at = now()"
    )))
    .bind(product_id)
    .bind(project_id)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn save_segment(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    segment_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_search_builds (product_id, project_id, segment_id) values ($1, $2, $3)
         on conflict (product_id) do update set segment_id = excluded.segment_id, updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(segment_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn save_checks(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    checks: &[String],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_search_builds (product_id, project_id, launch_checks) values ($1, $2, $3)
         on conflict (product_id) do update set launch_checks = excluded.launch_checks, updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(checks)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn save_excluded(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    excluded: &[String],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_search_builds (product_id, project_id, excluded_phrases) values ($1, $2, $3)
         on conflict (product_id) do update set excluded_phrases = excluded.excluded_phrases, updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(excluded)
    .execute(pool)
    .await?;
    Ok(())
}

/// The product's groups in creation order.
pub async fn groups(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<GroupRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select g.id, g.jtbd_key, g.fixed, g.fixed_at, g.phrases, g.minus, g.desired_leads, g.desired_scenario,
                g.ads, g.callouts, g.sitelinks
           from product_search_groups g
          where g.project_id = $1 and g.product_id = $2 and {}
          order by g.created_at, g.id",
        project_access("g.project_id", "$3")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Inserts a group (a new one or a copy).
pub async fn insert_group(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    g: &GroupRow,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_search_groups (id, project_id, product_id, jtbd_key, fixed, fixed_at, phrases, minus,
                desired_leads, desired_scenario, ads, callouts, sitelinks)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
    )
    .bind(g.id)
    .bind(project_id)
    .bind(product_id)
    .bind(&g.jtbd_key)
    .bind(g.fixed)
    .bind(g.fixed_at)
    .bind(&g.phrases)
    .bind(&g.minus)
    .bind(&g.desired_leads)
    .bind(&g.desired_scenario)
    .bind(&g.ads)
    .bind(&g.callouts)
    .bind(&g.sitelinks)
    .execute(pool)
    .await?;
    Ok(())
}

/// Writes a group only when it is still as `previous` (the state the edit was computed from): `false` when another
/// request changed it in the meantime; reload and apply the edit again.
pub async fn save_group(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    previous: &GroupRow,
    g: &GroupRow,
) -> Result<bool, sqlx::Error> {
    let updated = sqlx::query(
        "update product_search_groups set fixed = $4, fixed_at = $5, phrases = $6, minus = $7, desired_leads = $8,
                desired_scenario = $9, ads = $10, callouts = $11, sitelinks = $12
          where id = $1 and project_id = $2 and product_id = $3
            and fixed = $13 and fixed_at is not distinct from $14 and phrases = $15 and minus = $16
            and desired_leads = $17 and desired_scenario = $18 and ads = $19 and callouts = $20
            and sitelinks = $21",
    )
    .bind(g.id)
    .bind(project_id)
    .bind(product_id)
    .bind(g.fixed)
    .bind(g.fixed_at)
    .bind(&g.phrases)
    .bind(&g.minus)
    .bind(&g.desired_leads)
    .bind(&g.desired_scenario)
    .bind(&g.ads)
    .bind(&g.callouts)
    .bind(&g.sitelinks)
    .bind(previous.fixed)
    .bind(previous.fixed_at)
    .bind(&previous.phrases)
    .bind(&previous.minus)
    .bind(&previous.desired_leads)
    .bind(&previous.desired_scenario)
    .bind(&previous.ads)
    .bind(&previous.callouts)
    .bind(&previous.sitelinks)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(updated > 0)
}

/// Deletes a group; true when it existed.
pub async fn delete_group(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "delete from product_search_groups where id = $1 and project_id = $2 and product_id = $3",
    )
    .bind(id)
    .bind(project_id)
    .bind(product_id)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() > 0)
}
