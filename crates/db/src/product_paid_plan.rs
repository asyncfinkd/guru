//! Immutable Gate 3 plan versions scoped by product and placement.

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
    fn key(self) -> &'static str {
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
        where project_id = $1 and placement = $2 and ($3::uuid is null or product_id = $3)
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
