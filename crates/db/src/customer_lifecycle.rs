//! Sourced customer research per existing project, segment and JTBD. Business facts remain in evaluation_business.
use serde_json::Value;
use sqlx::{FromRow, PgPool, types::Json};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, FromRow)]
pub struct ResearchRow {
    pub research: Json<Value>,
    pub version: i64,
}

pub async fn list(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    product: Option<Uuid>,
) -> Result<Vec<ResearchRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select research, version from customer_lifecycle_research where project_id=$1 and product_id is not distinct from $3 and {} order by segment_id, jtbd_id",
        project_access("$1", "$2")
    ))).bind(project).bind(user).bind(product).fetch_all(pool).await
}

pub struct ResearchWrite<'a> {
    pub project: Uuid,
    pub product: Option<Uuid>,
    pub segment: Uuid,
    pub jtbd: Option<Uuid>,
    pub research: &'a Value,
    pub expected: i64,
}

pub async fn save(
    pool: &PgPool,
    user: Uuid,
    input: ResearchWrite<'_>,
) -> Result<Option<ResearchRow>, sqlx::Error> {
    let query = if input.expected == 0 {
        "insert into customer_lifecycle_research(project_id,product_id,segment_id,jtbd_id,research) select $1,$3,$4,$5,$6 where {access} and $7=0 on conflict do nothing returning research,version"
    } else {
        "update customer_lifecycle_research set research=$6,version=version+1,updated_at=now() where project_id=$1 and product_id is not distinct from $3 and segment_id=$4 and jtbd_id is not distinct from $5 and version=$7 and {access} returning research,version"
    };
    sqlx::query_as(sqlx::AssertSqlSafe(
        query.replace("{access}", &project_access("$1", "$2")),
    ))
    .bind(input.project)
    .bind(user)
    .bind(input.product)
    .bind(input.segment)
    .bind(input.jtbd)
    .bind(Json(input.research))
    .bind(input.expected)
    .fetch_optional(pool)
    .await
}
