//! Gate 3 «Платные инструменты продукта» → «VK Реклама»: the paid-social workspace (stage values, overrides, format
//! plans), its creative cards and the campaign card «Таргет · VK Реклама · Продукт/Услуга». Reads are scoped by
//! membership; writes run after the route checked the product.

use std::collections::BTreeMap;

use sqlx::types::Json;
use sqlx::{Executor, FromRow, PgConnection, PgPool, Postgres};
use uuid::Uuid;

use crate::project_access;

/// The workspace values; every map defaults to empty.
#[derive(Debug, Clone, Default, PartialEq, Eq, FromRow)]
pub struct VkWorkspaceRow {
    pub fields: Json<BTreeMap<String, String>>,
    pub stage_overrides: Json<BTreeMap<String, String>>,
    pub format_plans: Json<BTreeMap<String, u32>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, FromRow)]
pub struct VkCreativeRow {
    pub id: Uuid,
    pub format: String,
    pub campaign_goal: String,
    pub creative_angle: String,
    pub offer_ref: String,
    pub cta_ref: String,
    pub asset: String,
    pub text: String,
    pub headline: String,
    pub destination: String,
    pub budget: String,
    pub spend: String,
    pub result: String,
    pub status: String,
}

/// The «Таргет · VK Реклама» campaign card; every text column defaults to empty.
#[derive(Debug, Clone, Default, PartialEq, Eq, FromRow)]
pub struct VkTargetRow {
    pub decision: String,
    pub launch_status: String,
    pub campaign_name: String,
    pub objective: String,
    pub budget: String,
    pub utm: String,
    pub creative: String,
    pub notes: String,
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
}

/// Text columns [`save_target_text`] may write.
pub const TARGET_TEXT_COLUMNS: [&str; 18] = [
    "decision",
    "launch_status",
    "campaign_name",
    "objective",
    "budget",
    "utm",
    "creative",
    "notes",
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
];

/// Creative columns editable by the workspace.
pub const CREATIVE_COLUMNS: [&str; 13] = [
    "format",
    "campaign_goal",
    "creative_angle",
    "offer_ref",
    "cta_ref",
    "asset",
    "text",
    "headline",
    "destination",
    "budget",
    "spend",
    "result",
    "status",
];

pub async fn workspace<'e>(
    executor: impl Executor<'e, Database = Postgres>,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<VkWorkspaceRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select w.fields, w.stage_overrides, w.format_plans
           from product_vk_workspaces w
          where w.project_id = $1 and w.product_id = $2 and {}",
        project_access("w.project_id", "$3")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(user_id)
    .fetch_optional(executor)
    .await
}

/// Which map of the workspace a write changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceMap {
    Fields,
    StageOverrides,
    FormatPlans,
}

impl WorkspaceMap {
    fn column(self) -> &'static str {
        match self {
            WorkspaceMap::Fields => "fields",
            WorkspaceMap::StageOverrides => "stage_overrides",
            WorkspaceMap::FormatPlans => "format_plans",
        }
    }
}

async fn lock_product(
    conn: &mut PgConnection,
    project: Uuid,
    product: Uuid,
    user: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    Ok(sqlx::query_as::<_, (Uuid,)>(sqlx::AssertSqlSafe(format!(
        "select p.id from products p where p.id = $1 and p.project_id = $2
            and ($3::uuid is null or {}) for no key update",
        project_access("$2", "$3")
    )))
    .bind(product)
    .bind(project)
    .bind(user)
    .fetch_optional(conn)
    .await?
    .is_some())
}

#[derive(Default, PartialEq, Eq)]
pub struct Snapshot {
    pub workspace: VkWorkspaceRow,
    pub creatives: Vec<VkCreativeRow>,
    pub target: VkTargetRow,
}

pub enum CheckedEdit<'a> {
    Field(&'a str, Option<serde_json::Value>),
    Creative {
        id: Uuid,
        column: &'a str,
        value: &'a str,
    },
}

/// Writes only if the VK-owned inputs used to validate the edit still match.
pub async fn apply_checked(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    product: Uuid,
    expected: &Snapshot,
    edit: CheckedEdit<'_>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_product(&mut tx, project, product, Some(user)).await? {
        return Ok(false);
    }
    let current = Snapshot {
        workspace: workspace(&mut *tx, user, project, product)
            .await?
            .unwrap_or_default(),
        creatives: creatives(&mut *tx, user, project, product).await?,
        target: target(&mut *tx, user, project, product)
            .await?
            .unwrap_or_default(),
    };
    if &current != expected {
        return Ok(false);
    }
    match edit {
        CheckedEdit::Field(key, value) => {
            save_workspace_on(&mut tx, project, product, WorkspaceMap::Fields, key, value).await?;
        }
        CheckedEdit::Creative { id, column, value } => {
            if !save_creative_text(&mut tx, project, product, id, column, value).await? {
                return Ok(false);
            }
        }
    }
    tx.commit().await?;
    Ok(true)
}

/// Sets one key of a workspace map; `None` removes it.
pub async fn save_workspace_value(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    map: WorkspaceMap,
    key: &str,
    value: Option<serde_json::Value>,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    if lock_product(&mut tx, project_id, product_id, None).await? {
        save_workspace_on(&mut tx, project_id, product_id, map, key, value).await?;
    }
    tx.commit().await
}

async fn save_workspace_on(
    conn: &mut PgConnection,
    project_id: Uuid,
    product_id: Uuid,
    map: WorkspaceMap,
    key: &str,
    value: Option<serde_json::Value>,
) -> Result<(), sqlx::Error> {
    let column = map.column();
    sqlx::query_as::<_, (Uuid,)>(sqlx::AssertSqlSafe(format!(
        "insert into product_vk_workspaces (product_id, project_id, {column})
         values ($1, $2, case when $4::jsonb is null then '{{}}'::jsonb else jsonb_build_object($3::text, $4::jsonb) end)
         on conflict (product_id) do update
            set {column} = case when $4::jsonb is null then product_vk_workspaces.{column} - $3::text
                                else product_vk_workspaces.{column} || jsonb_build_object($3::text, $4::jsonb) end,
                updated_at = now() returning product_id"
    )))
    .bind(product_id)
    .bind(project_id)
    .bind(key)
    .bind(value.map(Json))
    .fetch_one(conn)
    .await?;
    Ok(())
}

pub async fn creatives<'e>(
    executor: impl Executor<'e, Database = Postgres>,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<VkCreativeRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.id, c.format, c.campaign_goal, c.creative_angle, c.offer_ref, c.cta_ref, c.asset, c.text,
                c.headline, c.destination, c.budget, c.spend, c.result, c.status
           from product_vk_creatives c
          where c.project_id = $1 and c.product_id = $2 and {}
          order by c.created_at, c.id",
        project_access("c.project_id", "$3")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(user_id)
    .fetch_all(executor)
    .await
}

/// Serializes additions of cards for a product so parallel requests cannot exceed the limit.
pub async fn insert_creative(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    c: &VkCreativeRow,
    limit: i64,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_product(&mut tx, project_id, product_id, None).await? {
        return Ok(false);
    }
    let inserted = sqlx::query_as::<_, (Uuid,)>(

        "insert into product_vk_creatives (id, project_id, product_id, format, campaign_goal, creative_angle,
                offer_ref, cta_ref, asset, text, headline, destination, budget, spend, result, status)
         select $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16
          where (select count(*) from product_vk_creatives where project_id = $2 and product_id = $3) < $17
         returning id",
    )
    .bind(c.id)
    .bind(project_id)
    .bind(product_id)
    .bind(&c.format)
    .bind(&c.campaign_goal)
    .bind(&c.creative_angle)
    .bind(&c.offer_ref)
    .bind(&c.cta_ref)
    .bind(&c.asset)
    .bind(&c.text)
    .bind(&c.headline)
    .bind(&c.destination)
    .bind(&c.budget)
    .bind(&c.spend)
    .bind(&c.result)
    .bind(&c.status)
    .bind(limit)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(inserted.is_some())
}

/// Saves one column of a card; `column` must be one of [`CREATIVE_COLUMNS`]. True when the card exists.
async fn save_creative_text(
    conn: &mut PgConnection,
    project_id: Uuid,
    product_id: Uuid,
    id: Uuid,
    column: &str,
    value: &str,
) -> Result<bool, sqlx::Error> {
    assert!(
        CREATIVE_COLUMNS.contains(&column),
        "unknown column {column}"
    );
    let done = sqlx::query_as::<_, (Uuid,)>(sqlx::AssertSqlSafe(format!(
        "update product_vk_creatives set {column} = $4 where id = $1 and project_id = $2 and product_id = $3 returning id"
    )))
    .bind(id)
    .bind(project_id)
    .bind(product_id)
    .bind(value)
    .fetch_optional(conn)
    .await?;
    Ok(done.is_some())
}

/// Deletes a card and clears «Рекламная идея / креатив» when it pointed to it; true when the card existed.
pub async fn delete_creative(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_product(&mut tx, project_id, product_id, None).await? {
        return Ok(false);
    }
    let done = sqlx::query(
        "delete from product_vk_creatives where id = $1 and project_id = $2 and product_id = $3",
    )
    .bind(id)
    .bind(project_id)
    .bind(product_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "update product_vk_workspaces set fields = fields - 'creative_card_id', updated_at = now()
          where product_id = $1 and project_id = $2 and fields ->> 'creative_card_id' = $3",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(id.to_string())
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(done.rows_affected() > 0)
}

pub async fn target<'e>(
    executor: impl Executor<'e, Database = Postgres>,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Option<VkTargetRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select t.decision, t.launch_status, t.campaign_name, t.objective, t.budget, t.utm, t.creative, t.notes,
                t.segment_id, t.jtbd_key, t.geography, t.age, t.gender, t.search_queries, t.interests,
                t.communities, t.customer_bases, t.site_visitors, t.lookalikes
           from product_vk_targets t
          where t.project_id = $1 and t.product_id = $2 and {}",
        project_access("t.project_id", "$3")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(user_id)
    .fetch_optional(executor)
    .await
}

/// Saves one text column of the card; `column` must be one of [`TARGET_TEXT_COLUMNS`].
pub async fn save_target_text(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    column: &str,
    value: &str,
) -> Result<(), sqlx::Error> {
    assert!(
        TARGET_TEXT_COLUMNS.contains(&column),
        "unknown column {column}"
    );
    let mut tx = pool.begin().await?;
    if !lock_product(&mut tx, project_id, product_id, None).await? {
        return Ok(());
    }
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into product_vk_targets (product_id, project_id, {column}) values ($1, $2, $3)
         on conflict (product_id) do update set {column} = excluded.{column}, updated_at = now()"
    )))
    .bind(product_id)
    .bind(project_id)
    .bind(value)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

/// «Сегмент аудитории»: choosing one clears the JTBD.
pub async fn save_target_segment(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    segment_id: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_product(&mut tx, project_id, product_id, None).await? {
        return Ok(());
    }
    sqlx::query(
        "insert into product_vk_targets (product_id, project_id, segment_id) values ($1, $2, $3)
         on conflict (product_id) do update set segment_id = excluded.segment_id, jtbd_key = '', updated_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(segment_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}
