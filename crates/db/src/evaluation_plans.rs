//! Gate 4 «Оценка и оптимизация» · plans and the change journal (docs/domain/02-gates-3-5.md «Plan, fact and
//! deviation», «Change journal»): the Gate 3 campaign cards a tool can be planned by, the confirmed plan link of a
//! registry campaign, the recorded changes, and the rows of one import whatever its status (an older Search report
//! opened from «История загрузок»). Reads are scoped by membership; writes run after the route checked access and
//! name the project in every statement.

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::evaluation::RecordRow;
use crate::project_access;

/// A Gate 3 campaign card of a product: `card` = `master` («Мастер кампаний») or `vk_target` («Таргет · VK Реклама»).
#[derive(Debug, Clone, FromRow)]
pub struct PlanCardRow {
    pub card: String,
    pub product_id: Uuid,
    pub campaign_name: String,
    pub objective: String,
    pub launch_status: String,
    pub budget: String,
    pub notes: String,
}

/// The project's Gate 3 campaign cards, by product then card.
pub async fn plan_cards(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<PlanCardRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select card, product_id, campaign_name, objective, launch_status, budget, notes from (
            select 'master' as card, product_id, campaign_name, objective, launch_status, budget, notes
              from product_master_campaigns where project_id = $1
            union all
            select 'vk_target', product_id, campaign_name, objective, launch_status, budget, notes
              from product_vk_targets where project_id = $1
         ) c where {} order by product_id, card",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

#[derive(Debug, Clone, FromRow)]
pub struct PlanLinkRow {
    pub campaign_id: Uuid,
    pub tool: String,
    pub plan_key: String,
}

pub async fn plan_links(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<PlanLinkRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select campaign_id, tool, plan_key from evaluation_plan_links
          where project_id = $1 and period_slot = '' and {} order by campaign_id, tool",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Sets (`Some`) or removes (`None`) the plan of a campaign for a tool; `false` when the campaign is not in the
/// project.
pub async fn set_plan_link(
    pool: &PgPool,
    project_id: Uuid,
    campaign_id: Uuid,
    tool: &str,
    plan_key: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let exists: Option<(Uuid,)> =
        sqlx::query_as("select id from evaluation_campaigns where id = $1 and project_id = $2")
            .bind(campaign_id)
            .bind(project_id)
            .fetch_optional(pool)
            .await?;
    if exists.is_none() {
        return Ok(false);
    }
    match plan_key {
        Some(key) => {
            sqlx::query(
                "insert into evaluation_plan_links (campaign_id, project_id, tool, plan_key) values ($1, $2, $3, $4)
                 on conflict (campaign_id, tool, period_slot) do update set plan_key = excluded.plan_key, updated_at = now()",
            )
            .bind(campaign_id)
            .bind(project_id)
            .bind(tool)
            .bind(key)
            .execute(pool)
            .await?;
        }
        None => {
            sqlx::query(
                "delete from evaluation_plan_links where campaign_id = $1 and project_id = $2 and tool = $3 and period_slot = ''",
            )
            .bind(campaign_id)
            .bind(project_id)
            .bind(tool)
            .execute(pool)
            .await?;
        }
    }
    Ok(true)
}

#[derive(Debug, Clone, FromRow)]
pub struct ApprovedLink {
    pub campaign_id: Uuid,
    pub period_slot: String,
    pub approved_version_id: Uuid,
}

pub async fn approved_links(
    pool: &PgPool,
    project_id: Uuid,
    placement: &str,
) -> Result<Vec<ApprovedLink>, sqlx::Error> {
    sqlx::query_as(
        "select campaign_id, period_slot, approved_version_id from evaluation_plan_links
          where project_id = $1 and tool = $2 and approved_version_id is not null",
    )
    .bind(project_id)
    .bind(placement)
    .fetch_all(pool)
    .await
}

pub struct ApprovedLinkInput<'a> {
    pub project_id: Uuid,
    pub campaign_id: Uuid,
    pub placement: &'a str,
    pub period_slot: &'a str,
    pub version_id: Uuid,
    pub landing_id: Uuid,
}

pub async fn set_approved_link(
    pool: &PgPool,
    input: ApprovedLinkInput<'_>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "insert into evaluation_plan_links
          (campaign_id, project_id, tool, period_slot, plan_key, approved_version_id, landing_confirmation_id)
         select c.id, c.project_id, l.placement, $4, 'approved:' || p.id::text, p.id, l.id
           from evaluation_campaigns c
           join evaluation_campaign_landings l on l.campaign_id = c.id and l.placement = $3 and l.id = $6
           join product_paid_plan_versions p on p.project_id = c.project_id and p.id = $5
                and p.product_id is not distinct from l.product_id and p.placement = l.placement
                and (p.product_id is not null or p.snapshot -> 'page' ->> 'key' = l.page_key)
          where c.id = $2 and c.project_id = $1
         on conflict (campaign_id, tool, period_slot) do update set
           plan_key = excluded.plan_key, approved_version_id = excluded.approved_version_id,
           landing_confirmation_id = excluded.landing_confirmation_id, updated_at = now()",
    )
    .bind(input.project_id)
    .bind(input.campaign_id)
    .bind(input.placement)
    .bind(input.period_slot)
    .bind(input.version_id)
    .bind(input.landing_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn remove_approved_link(
    pool: &PgPool,
    project_id: Uuid,
    campaign_id: Uuid,
    placement: &str,
    version_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "delete from evaluation_plan_links
        where project_id = $1 and campaign_id = $2 and tool = $3 and approved_version_id = $4",
    )
    .bind(project_id)
    .bind(campaign_id)
    .bind(placement)
    .bind(version_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// A recorded change of «6. Журнал изменений».
#[derive(Debug, Clone, FromRow)]
pub struct IterationRow {
    pub id: Uuid,
    pub product_id: Option<Uuid>,
    pub campaign_id: Option<Uuid>,
    pub campaign_name: String,
    pub change_date: NaiveDate,
    pub level: String,
    pub before: String,
    pub after: String,
    pub reason: String,
    pub hypothesis: String,
    pub target_metric: Option<String>,
    pub check_date: Option<NaiveDate>,
    pub status: String,
    pub outcome: String,
    pub created_at: DateTime<Utc>,
}

const ITERATION_COLUMNS: &str =
    "id, product_id, campaign_id, campaign_name, change_date, level, before, after, reason,
    hypothesis, target_metric, check_date, status, outcome, created_at";

/// The project's changes, newest first.
pub async fn iterations(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<IterationRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {ITERATION_COLUMNS} from evaluation_iterations
          where project_id = $1 and {} order by created_at desc, id desc",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// A change as written.
#[derive(Debug, Clone)]
pub struct IterationInput {
    pub product_id: Option<Uuid>,
    pub campaign_id: Option<Uuid>,
    pub change_date: NaiveDate,
    pub level: String,
    pub before: String,
    pub after: String,
    pub reason: String,
    pub hypothesis: String,
    pub target_metric: Option<String>,
    pub check_date: Option<NaiveDate>,
    pub status: String,
    pub outcome: String,
}

/// The campaign's name when it is a registry campaign of the project (`Ok(None)`: no such campaign).
async fn campaign_name(
    pool: &PgPool,
    project_id: Uuid,
    campaign_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    let row: Option<(String, String)> = sqlx::query_as(
        "select name, external_id from evaluation_campaigns where id = $1 and project_id = $2",
    )
    .bind(campaign_id)
    .bind(project_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(name, external)| if name.is_empty() { external } else { name }))
}

/// Inserts a change; `None` when its campaign is not in the project.
pub async fn insert_iteration(
    pool: &PgPool,
    project_id: Uuid,
    user_id: Uuid,
    input: &IterationInput,
) -> Result<Option<IterationRow>, sqlx::Error> {
    let name = match input.campaign_id {
        Some(c) => match campaign_name(pool, project_id, c).await? {
            Some(n) => n,
            None => return Ok(None),
        },
        None => String::new(),
    };
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into evaluation_iterations (id, project_id, product_id, campaign_id, campaign_name, change_date, level,
                before, after, reason, hypothesis, target_metric, check_date, status, outcome, created_by)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
         returning {ITERATION_COLUMNS}"
    )))
    .bind(crate::new_id())
    .bind(project_id)
    .bind(input.product_id)
    .bind(input.campaign_id)
    .bind(name)
    .bind(input.change_date)
    .bind(&input.level)
    .bind(&input.before)
    .bind(&input.after)
    .bind(&input.reason)
    .bind(&input.hypothesis)
    .bind(&input.target_metric)
    .bind(input.check_date)
    .bind(&input.status)
    .bind(&input.outcome)
    .bind(user_id)
    .fetch_one(pool)
    .await
    .map(Some)
}

/// Updates a change of the project; `None` when the change or its campaign is not in the project.
pub async fn update_iteration(
    pool: &PgPool,
    project_id: Uuid,
    id: Uuid,
    input: &IterationInput,
) -> Result<Option<IterationRow>, sqlx::Error> {
    let name = match input.campaign_id {
        Some(c) => match campaign_name(pool, project_id, c).await? {
            Some(n) => Some(n),
            None => return Ok(None),
        },
        None => None,
    };
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update evaluation_iterations set product_id = $3, campaign_id = $4,
                campaign_name = coalesce($5, case when $4::uuid is null then '' else campaign_name end),
                change_date = $6, level = $7, before = $8, after = $9, reason = $10, hypothesis = $11,
                target_metric = $12, check_date = $13, status = $14, outcome = $15, updated_at = now()
          where id = $1 and project_id = $2
         returning {ITERATION_COLUMNS}"
    )))
    .bind(id)
    .bind(project_id)
    .bind(input.product_id)
    .bind(input.campaign_id)
    .bind(name)
    .bind(input.change_date)
    .bind(&input.level)
    .bind(&input.before)
    .bind(&input.after)
    .bind(&input.reason)
    .bind(&input.hypothesis)
    .bind(&input.target_metric)
    .bind(input.check_date)
    .bind(&input.status)
    .bind(&input.outcome)
    .fetch_optional(pool)
    .await
}

/// Deletes a change of the project; `false` when there was none.
pub async fn delete_iteration(
    pool: &PgPool,
    project_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query("delete from evaluation_iterations where id = $1 and project_id = $2")
        .bind(id)
        .bind(project_id)
        .execute(pool)
        .await?;
    Ok(done.rows_affected() > 0)
}

/// The rows of one import of the project, superseded or not.
pub async fn import_records(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    import_ids: &[Uuid],
) -> Result<Vec<RecordRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select t.import_id, t.campaign_id, t.record from evaluation_rows t
          where t.project_id = $1 and t.import_id = any($3) and {} order by t.id",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(import_ids)
    .fetch_all(pool)
    .await
}
