//! Gate 3 «Платные инструменты продукта» → «Яндекс Директ / РСЯ · Продукт/Услуга» (campaign values and ad groups)
//! and «Яндекс Директ / Мастер кампаний · Продукт/Услуга» (the campaign card). Reads are scoped by membership; writes
//! run after the route checked the product.

use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool, Postgres};
use uuid::Uuid;

use crate::project_access;

/// The РСЯ campaign values; every text column defaults to empty.
#[derive(Debug, Clone, Default, FromRow)]
pub struct RsyaBuildRow {
    pub campaign_name: String,
    pub geography: String,
    pub launch_date: String,
    pub utm_template: String,
    pub promotion_type: String,
    pub promotion_description: String,
    pub promotion_discount: String,
    pub promotion_code: String,
    pub promotion_from: String,
    pub promotion_to: String,
    pub promotion_url: String,
    pub expected_cpa: String,
    pub volume_from: String,
    pub volume_to: String,
    pub volume_count: String,
    pub volume_evidence: String,
    pub volume_checked_at: Option<DateTime<Utc>>,
    pub volume_goal_id: String,
    pub volume_counter_id: String,
    pub placements: Json<serde_json::Value>,
    pub prelaunch_checks: Vec<String>,
}

/// The text columns a field may write (the route maps its field enum onto one of these).
pub const RSYA_TEXT_COLUMNS: [&str; 16] = [
    "campaign_name",
    "geography",
    "launch_date",
    "utm_template",
    "promotion_type",
    "promotion_description",
    "promotion_discount",
    "promotion_code",
    "promotion_from",
    "promotion_to",
    "promotion_url",
    "expected_cpa",
    "volume_from",
    "volume_to",
    "volume_count",
    "volume_evidence",
];

pub async fn rsya_build(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<RsyaBuildRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select b.campaign_name, b.geography, b.launch_date, b.utm_template, b.promotion_type,
                b.promotion_description, b.promotion_discount, b.promotion_code, b.promotion_from, b.promotion_to,
                b.promotion_url, b.expected_cpa, b.volume_from, b.volume_to, b.volume_count, b.volume_evidence,
                b.volume_checked_at, b.volume_goal_id, b.volume_counter_id, b.placements, b.prelaunch_checks
           from product_rsya_builds b
          where b.project_id = $1 and b.product_id = $2 and {}",
        project_access("b.project_id", "$3")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// Saves one text column; `column` must be one of [`RSYA_TEXT_COLUMNS`].
pub async fn save_rsya_text<'e>(
    executor: impl sqlx::Executor<'e, Database = Postgres>,
    project_id: Uuid,
    product_id: Uuid,
    column: &str,
    value: &str,
) -> Result<(), sqlx::Error> {
    assert!(
        RSYA_TEXT_COLUMNS.contains(&column),
        "unknown column {column}"
    );
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into product_rsya_builds (product_id, project_id, {column}) values ($1, $2, $3)
         on conflict (product_id) do update set {column} = excluded.{column}, updated_at = now()"
    )))
    .bind(product_id)
    .bind(project_id)
    .bind(value)
    .execute(executor)
    .await?;
    Ok(())
}

/// The volume check's stamp: when it was entered and for which goal and counter.
pub async fn save_rsya_volume_stamp<'e>(
    executor: impl sqlx::Executor<'e, Database = Postgres>,
    project_id: Uuid,
    product_id: Uuid,
    checked_at: Option<DateTime<Utc>>,
    goal_id: &str,
    counter_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_rsya_builds (product_id, project_id, volume_checked_at, volume_goal_id, volume_counter_id)
         values ($1, $2, $3, $4, $5)
         on conflict (product_id) do update set volume_checked_at = excluded.volume_checked_at,
                volume_goal_id = excluded.volume_goal_id, volume_counter_id = excluded.volume_counter_id,
                updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(checked_at)
    .bind(goal_id)
    .bind(counter_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn save_rsya_placements(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    placements: &Json<serde_json::Value>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_rsya_builds (product_id, project_id, placements) values ($1, $2, $3)
         on conflict (product_id) do update set placements = excluded.placements, updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(placements)
    .execute(pool)
    .await?;
    Ok(())
}

/// Sets or clears one «Проверка перед запуском» item in a single statement, so parallel toggles of different items
/// do not overwrite each other.
pub async fn set_rsya_check(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    key: &str,
    checked: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_rsya_builds (product_id, project_id, prelaunch_checks)
         values ($1, $2, case when $4 then array[$3::text] else '{}'::text[] end)
         on conflict (product_id) do update set
             prelaunch_checks = (
                 select coalesce(array_agg(distinct k order by k), '{}')
                   from unnest(array_remove(product_rsya_builds.prelaunch_checks, $3)
                               || case when $4 then array[$3::text] else '{}'::text[] end) as k
             ),
             updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(key)
    .bind(checked)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, FromRow)]
pub struct RsyaGroupRow {
    pub id: Uuid,
    pub jtbd_key: String,
    pub fixed: bool,
    pub fixed_at: Option<DateTime<Utc>>,
    pub name: String,
    pub keywords: String,
    pub interests: String,
    pub ads: Json<serde_json::Value>,
    pub audience: Option<Json<serde_json::Value>>,
}

/// The product's РСЯ groups in creation order.
pub async fn rsya_groups(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<RsyaGroupRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select g.id, g.jtbd_key, g.fixed, g.fixed_at, g.name, g.keywords, g.interests, g.ads, g.audience
           from product_rsya_groups g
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

/// Inserts a group; a group without a JTBD is allowed only as the first group.
pub async fn insert_rsya_group(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    g: &RsyaGroupRow,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("select pg_advisory_xact_lock(hashtextextended('rsya-product:' || $1::uuid, 0))")
        .bind(product_id)
        .execute(&mut *tx)
        .await?;
    let done = sqlx::query(
        "insert into product_rsya_groups (id, project_id, product_id, jtbd_key, fixed, fixed_at, name, keywords,
                interests, ads, audience)
         select $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11
         where $4 <> '' or not exists (select from product_rsya_groups where product_id = $3)",
    )
    .bind(g.id)
    .bind(project_id)
    .bind(product_id)
    .bind(&g.jtbd_key)
    .bind(g.fixed)
    .bind(g.fixed_at)
    .bind(&g.name)
    .bind(&g.keywords)
    .bind(&g.interests)
    .bind(&g.ads)
    .bind(&g.audience)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(done.rows_affected() > 0)
}

/// Saves everything a user edits on a group (its JTBD never changes).
pub async fn save_rsya_group(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    g: &RsyaGroupRow,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update product_rsya_groups set fixed = $4, fixed_at = $5, name = $6, keywords = $7, interests = $8, ads = $9, audience = $10
          where id = $1 and project_id = $2 and product_id = $3",
    )
    .bind(g.id)
    .bind(project_id)
    .bind(product_id)
    .bind(g.fixed)
    .bind(g.fixed_at)
    .bind(&g.name)
    .bind(&g.keywords)
    .bind(&g.interests)
    .bind(&g.ads)
    .bind(&g.audience)
    .execute(pool)
    .await?;
    Ok(())
}

/// Deletes a group; true when it existed.
pub async fn delete_rsya_group(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "delete from product_rsya_groups where id = $1 and project_id = $2 and product_id = $3",
    )
    .bind(id)
    .bind(project_id)
    .bind(product_id)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() > 0)
}

/// The Мастер кампаний card; every text column defaults to empty.
#[derive(Debug, Clone, Default, FromRow)]
pub struct MasterRow {
    pub decision: String,
    pub launch_status: String,
    pub campaign_name: String,
    pub objective: String,
    pub budget: String,
    pub utm: String,
    pub segment_id: Option<Uuid>,
    pub jtbd_key: String,
    pub geography: String,
    pub age: String,
    pub gender: String,
    pub search_queries: String,
    pub interests: String,
    pub communities: String,
    pub customer_bases: String,
    pub site_visitors: String,
    pub lookalikes: String,
    pub creative: String,
    pub notes: String,
}

/// The text columns a field may write.
pub const MASTER_TEXT_COLUMNS: [&str; 18] = [
    "decision",
    "launch_status",
    "campaign_name",
    "objective",
    "budget",
    "utm",
    "jtbd_key",
    "geography",
    "age",
    "gender",
    "search_queries",
    "interests",
    "communities",
    "customer_bases",
    "site_visitors",
    "lookalikes",
    "creative",
    "notes",
];

pub async fn master(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<MasterRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select m.decision, m.launch_status, m.campaign_name, m.objective, m.budget, m.utm, m.segment_id, m.jtbd_key,
                m.geography, m.age, m.gender, m.search_queries, m.interests, m.communities, m.customer_bases,
                m.site_visitors, m.lookalikes, m.creative, m.notes
           from product_master_campaigns m
          where m.project_id = $1 and m.product_id = $2 and {}",
        project_access("m.project_id", "$3")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// Saves one text column; `column` must be one of [`MASTER_TEXT_COLUMNS`].
pub async fn save_master_text(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    column: &str,
    value: &str,
) -> Result<(), sqlx::Error> {
    assert!(
        MASTER_TEXT_COLUMNS.contains(&column),
        "unknown column {column}"
    );
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into product_master_campaigns (product_id, project_id, {column}) values ($1, $2, $3)
         on conflict (product_id) do update set {column} = excluded.{column}, updated_at = now()"
    )))
    .bind(product_id)
    .bind(project_id)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

/// «Сегмент аудитории»: choosing one clears the JTBD.
pub async fn save_master_segment(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    segment_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_master_campaigns (product_id, project_id, segment_id) values ($1, $2, $3)
         on conflict (product_id) do update set segment_id = excluded.segment_id, jtbd_key = '', updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(segment_id)
    .execute(pool)
    .await?;
    Ok(())
}
