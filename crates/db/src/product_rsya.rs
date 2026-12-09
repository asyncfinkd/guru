//! Gate 3 «Платные инструменты продукта» → «Яндекс Директ / РСЯ · Продукт/Услуга» (campaign values and ad groups)
//! and «Яндекс Директ / Мастер кампаний · Продукт/Услуга» (the campaign card). Reads are scoped by membership; writes
//! run after the route checked the product.

use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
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

/// Saves a text field and its volume stamp together. Evidence changes the timestamp without
/// replacing the goal/counter recorded by the most recent count edit.
pub async fn save_rsya_field(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    column: &str,
    value: &str,
    counter: &str,
) -> Result<(), sqlx::Error> {
    assert!(
        RSYA_TEXT_COLUMNS.contains(&column),
        "unknown column {column}"
    );
    let text = sqlx::query_as::<_, (Uuid,)>(sqlx::AssertSqlSafe(format!(
        "insert into product_rsya_builds (product_id, project_id, {column}) values ($1, $2, $3)
         on conflict (product_id) do update set {column} = excluded.{column}, updated_at = now()
         returning product_id"
    )))
    .bind(product_id)
    .bind(project_id)
    .bind(value);
    if !matches!(
        column,
        "volume_from" | "volume_to" | "volume_count" | "volume_evidence"
    ) {
        text.fetch_one(pool).await?;
        return Ok(());
    }

    let mut tx = pool.begin().await?;
    text.fetch_one(&mut *tx).await?;
    sqlx::query_as::<_, (Uuid,)>(
        "update product_rsya_builds set volume_checked_at = clock_timestamp(),
                volume_goal_id = case when $3 then volume_goal_id else '' end,
                volume_counter_id = case when $3 then volume_counter_id else $4 end
          where product_id = $1 and project_id = $2 returning product_id",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(column == "volume_evidence")
    .bind(if column == "volume_count" {
        counter
    } else {
        ""
    })
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await
}

/// Saves a placement edit only if the stored array still matches the input snapshot.
pub async fn save_rsya_placements(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    previous: &Json<serde_json::Value>,
    placements: &Json<serde_json::Value>,
) -> Result<bool, sqlx::Error> {
    let saved = sqlx::query_as::<_, (Uuid,)>(
        "insert into product_rsya_builds (product_id, project_id, placements)
         select $1, $2, $3
          where $4 = '[]'::jsonb or exists (
              select 1 from product_rsya_builds where product_id = $1 and project_id = $2
          )
         on conflict (product_id) do update set placements = excluded.placements, updated_at = now()
          where product_rsya_builds.project_id = $2 and product_rsya_builds.placements = $4
         returning product_id",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(placements)
    .bind(previous)
    .fetch_optional(pool)
    .await?;
    Ok(saved.is_some())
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
}

/// The product's РСЯ groups in creation order.
pub async fn rsya_groups(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<RsyaGroupRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select g.id, g.jtbd_key, g.fixed, g.fixed_at, g.name, g.keywords, g.interests, g.ads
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

/// Inserts a group; false when the JTBD already has one.
pub async fn insert_rsya_group(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    g: &RsyaGroupRow,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "insert into product_rsya_groups (id, project_id, product_id, jtbd_key, fixed, fixed_at, name, keywords,
                interests, ads)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         on conflict (product_id, jtbd_key) do nothing",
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
    .execute(pool)
    .await?;
    Ok(done.rows_affected() > 0)
}

/// Saves an edit only while the group still matches the snapshot used to compute it.
pub async fn save_rsya_group(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    previous: &RsyaGroupRow,
    g: &RsyaGroupRow,
) -> Result<bool, sqlx::Error> {
    let updated = sqlx::query_as::<_, (Uuid,)>(
        "update product_rsya_groups set fixed = $4, fixed_at = $5, name = $6, keywords = $7, interests = $8, ads = $9
          where id = $1 and project_id = $2 and product_id = $3
            and fixed = $10 and fixed_at is not distinct from $11 and name = $12
            and keywords = $13 and interests = $14 and ads = $15
          returning id",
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
    .bind(previous.fixed)
    .bind(previous.fixed_at)
    .bind(&previous.name)
    .bind(&previous.keywords)
    .bind(&previous.interests)
    .bind(&previous.ads)
    .fetch_optional(pool)
    .await?;
    Ok(updated.is_some())
}

/// Serializes deletes for the product so two requests cannot each remove the other's fallback group.
pub async fn delete_rsya_group(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let product = sqlx::query_as::<_, (Uuid,)>(
        "select id from products where id = $1 and project_id = $2 for update",
    )
    .bind(product_id)
    .bind(project_id)
    .fetch_optional(&mut *tx)
    .await?;
    if product.is_none() {
        return Ok(false);
    }
    let removed = sqlx::query_as::<_, (Uuid,)>(
        "delete from product_rsya_groups g
          where g.id = $1 and g.project_id = $2 and g.product_id = $3 and not g.fixed
            and exists (select 1 from product_rsya_groups other
                         where other.project_id = $2 and other.product_id = $3 and other.id <> $1)
         returning g.id",
    )
    .bind(id)
    .bind(project_id)
    .bind(product_id)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(removed.is_some())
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
