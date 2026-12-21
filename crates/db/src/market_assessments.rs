//! One market assessment per project/company or product, with explicit membership checks.
use serde_json::Value;
use sqlx::{PgPool, types::Json};
use uuid::Uuid;

use crate::project_access;

pub async fn get(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    product: Option<Uuid>,
) -> Result<Option<Value>, sqlx::Error> {
    Ok(sqlx::query_scalar::<_, Json<Value>>(sqlx::AssertSqlSafe(format!(
        "select assessment from market_assessments where project_id = $1 and product_id is not distinct from $3 and {}", project_access("$1", "$2")
    ))).bind(project).bind(user).bind(product).fetch_optional(pool).await?.map(|r| r.0))
}

pub async fn save(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
    product: Option<Uuid>,
    assessment: &Value,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into market_assessments(project_id, product_id, assessment) select $1, $3, $4 where {} and ($3::uuid is null or exists(select 1 from products where id=$3 and project_id=$1)) on conflict(project_id, product_id) do update set assessment=excluded.assessment, updated_at=now()", project_access("$1", "$2")
    ))).bind(project).bind(user).bind(product).bind(Json(assessment)).execute(pool).await?;
    Ok(result.rows_affected() == 1)
}
