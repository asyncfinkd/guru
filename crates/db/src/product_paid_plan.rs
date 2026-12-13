//! Immutable Gate 3 plan versions for product and company campaign scopes.

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Clone, Copy)]
pub enum Placement {
    Search,
    Rsya,
}

impl Placement {
    pub fn key(self) -> &'static str {
        match self {
            Self::Search => "yandex_search",
            Self::Rsya => "yandex_rsya",
        }
    }
}

#[derive(Debug, FromRow)]
pub struct PlanVersion {
    pub id: Uuid,
    pub approved_at: DateTime<Utc>,
    pub snapshot: Json<Value>,
}

/// Read a specific version by id, or the latest in this placement when no id is supplied.
pub async fn version(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    placement: Placement,
    version_id: Option<Uuid>,
) -> Result<Option<PlanVersion>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select v.id, v.approved_at, v.snapshot from product_paid_plan_versions v
          where v.project_id = $1 and v.product_id = $2 and v.placement = $3
            and ($4::uuid is null or v.id = $4) and {}
          order by v.approved_at desc, v.id desc limit 1",
        project_access("v.project_id", "$5")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(placement.key())
    .bind(version_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

#[derive(Debug, FromRow)]
pub struct ProductVersion {
    pub id: Uuid,
    pub product_id: Uuid,
    pub approved_at: DateTime<Utc>,
    pub snapshot: Json<Value>,
}

/// The approved versions of the placement in a project whose membership the route checked.
pub async fn comparison_versions(
    pool: &PgPool,
    project: Uuid,
    placement: Placement,
    product: Option<Uuid>,
) -> Result<Vec<ProductVersion>, sqlx::Error> {
    sqlx::query_as(
        "select id, product_id, approved_at, snapshot from product_paid_plan_versions
        where project_id = $1 and placement = $2 and product_id is not null
          and ($3::uuid is null or product_id = $3)
        order by approved_at desc, id desc",
    )
    .bind(project)
    .bind(placement.key())
    .bind(product)
    .fetch_all(pool)
    .await
}

/// Serialize approvals on the product row and append only when the latest version matches.
/// Reuse the latest version for an identical retry.
pub async fn approve(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    placement: Placement,
    expected_latest: Option<Uuid>,
    snapshot: &Value,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "select id from products where id = $1 and project_id = $2 for update",
    )
    .bind(product_id)
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await?;
    let latest: Option<(Uuid, bool)> = sqlx::query_as(
        "select id, snapshot = $4 from product_paid_plan_versions
         where project_id = $1 and product_id = $2 and placement = $3
         order by approved_at desc, id desc limit 1",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(placement.key())
    .bind(Json(snapshot))
    .fetch_optional(&mut *tx)
    .await?;
    if latest.is_some_and(|(_, same)| same) {
        return Ok(true);
    }
    if latest.map(|(id, _)| id) != expected_latest {
        return Ok(false);
    }
    sqlx::query(
        "insert into product_paid_plan_versions (id, project_id, product_id, placement, snapshot)
         values ($1, $2, $3, $4, $5)",
    )
    .bind(crate::new_id())
    .bind(project_id)
    .bind(product_id)
    .bind(placement.key())
    .bind(Json(snapshot))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

/// Company versions after checking project access. A missing key selects the
/// whole-campaign budgets for the project.
pub async fn company_versions(
    pool: &PgPool,
    project: Uuid,
    placement: &str,
    company_key: Option<&str>,
) -> Result<Vec<PlanVersion>, sqlx::Error> {
    sqlx::query_as(
        "select id, approved_at, snapshot from product_paid_plan_versions
         where project_id = $1 and product_id is null and placement = $2
           and ($3::text is null or company_key = $3)
         order by approved_at desc, id desc",
    )
    .bind(project)
    .bind(placement)
    .bind(company_key)
    .fetch_all(pool)
    .await
}

pub enum CompanySharedBudget<'a> {
    Existing(Uuid),
    Approve { key: &'a str, snapshot: &'a Value },
}

pub struct CompanyApproval<'a> {
    pub project: Uuid,
    pub group: Uuid,
    pub placement: Placement,
    pub launch_version: i64,
    pub expected_latest: Option<Uuid>,
    pub snapshot: Value,
    pub shared: Option<CompanySharedBudget<'a>>,
}

pub enum CompanyApprovalResult {
    Saved,
    Conflict,
    SharedBudgetUnavailable,
}

/// Serialize company approvals and save the campaign budget and its reference
/// in the same transaction. Each placement row stores only the reference.
pub async fn approve_company(
    pool: &PgPool,
    mut input: CompanyApproval<'_>,
) -> Result<CompanyApprovalResult, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query_scalar::<_, Uuid>("select id from projects where id = $1 for update")
        .bind(input.project)
        .fetch_one(&mut *tx)
        .await?;
    use crate::company_launch::GroupKey;
    let group = match input.placement {
        Placement::Search => GroupKey::Search(input.group),
        Placement::Rsya => GroupKey::Rsya(input.group),
    };
    let (search, rsya) = group.ids();
    let launch: Option<i64> = sqlx::query_scalar(
        "select version from company_group_launch
         where project_id = $1 and search_group_id is not distinct from $2
           and rsya_group_id is not distinct from $3 for share",
    )
    .bind(input.project)
    .bind(search)
    .bind(rsya)
    .fetch_optional(&mut *tx)
    .await?;
    if launch != Some(input.launch_version) {
        return Ok(CompanyApprovalResult::Conflict);
    }

    let key = input.group.to_string();
    let placement = input.placement.key();
    let latest: Option<(Uuid, Json<Value>)> = sqlx::query_as(
        "select id, snapshot from product_paid_plan_versions
         where project_id = $1 and placement = $2 and company_key = $3
         order by approved_at desc, id desc limit 1",
    )
    .bind(input.project)
    .bind(placement)
    .bind(&key)
    .fetch_optional(&mut *tx)
    .await?;
    let period = &input.snapshot["period"];
    let shared_id = match input.shared {
        None => None,
        Some(CompanySharedBudget::Existing(id)) => {
            let found: Option<Uuid> = sqlx::query_scalar(
                "select id from product_paid_plan_versions
                 where id = $1 and project_id = $2 and placement = 'campaign'
                   and snapshot -> 'period' = $3",
            )
            .bind(id)
            .bind(input.project)
            .bind(Json(period))
            .fetch_optional(&mut *tx)
            .await?;
            if found.is_none() {
                return Ok(CompanyApprovalResult::SharedBudgetUnavailable);
            }
            found
        }
        Some(CompanySharedBudget::Approve { key, snapshot }) => {
            let current: Option<(Uuid, bool)> = sqlx::query_as(
                "select id, snapshot = $4 from product_paid_plan_versions
                 where project_id = $1 and placement = 'campaign' and company_key = $2
                   and snapshot -> 'period' = $3
                 order by approved_at desc, id desc limit 1",
            )
            .bind(input.project)
            .bind(key)
            .bind(Json(period))
            .bind(Json(snapshot))
            .fetch_optional(&mut *tx)
            .await?;
            Some(match current {
                Some((id, true)) => id,
                _ => insert_company(&mut tx, input.project, "campaign", key, snapshot).await?,
            })
        }
    };
    input.snapshot["shared_budget_id"] = serde_json::json!(shared_id);
    if latest
        .as_ref()
        .is_some_and(|(_, stored)| stored.0 == input.snapshot)
    {
        return Ok(CompanyApprovalResult::Saved);
    }
    if latest.map(|(id, _)| id) != input.expected_latest {
        return Ok(CompanyApprovalResult::Conflict);
    }
    insert_company(&mut tx, input.project, placement, &key, &input.snapshot).await?;
    tx.commit().await?;
    Ok(CompanyApprovalResult::Saved)
}

async fn insert_company(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    project: Uuid,
    placement: &str,
    key: &str,
    snapshot: &Value,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "insert into product_paid_plan_versions (id, project_id, placement, company_key, snapshot)
         values ($1, $2, $3, $4, $5) returning id",
    )
    .bind(crate::new_id())
    .bind(project)
    .bind(placement)
    .bind(key)
    .bind(Json(snapshot))
    .fetch_one(&mut **tx)
    .await
}
