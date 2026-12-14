use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgExecutor, PgPool, Postgres, Transaction, types::Json};
use uuid::Uuid;

#[derive(Debug, FromRow)]
pub struct Revision {
    pub version: i64,
    pub context: Json<Value>,
    pub lead: Json<Value>,
    pub confirmed_at: DateTime<Utc>,
}

pub async fn latest(
    executor: impl PgExecutor<'_>,
    user: Uuid,
    project: Uuid,
) -> Result<Vec<Revision>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select distinct on (b.source, b.lead_id) b.version, b.context, b.lead, b.confirmed_at
           from evaluation_business_leads b join projects p on p.id = b.project_id
          where p.id = $2 and {visible}
          order by b.source, b.lead_id, b.version desc",
        visible = crate::project_visible("$1")
    )))
    .bind(user)
    .bind(project)
    .fetch_all(executor)
    .await
}

/// Serialize checks for an external ID across all campaigns and placements in a project.
pub async fn lock(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
) -> Result<Option<Transaction<'_, Postgres>>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let found: Option<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select p.id from projects p where p.id = $2 and {visible} for no key update",
        visible = crate::project_visible("$1")
    )))
    .bind(user)
    .bind(project)
    .fetch_optional(&mut *tx)
    .await?;
    Ok(found.map(|_| tx))
}

pub struct Write<'a> {
    pub source: &'a str,
    pub lead_id: &'a str,
    pub version: i64,
    pub context: Value,
    pub lead: Value,
}

pub async fn append(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    project: Uuid,
    write: Write<'_>,
) -> Result<Revision, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into evaluation_business_leads
            (project_id, source, lead_id, version, context, lead, confirmed_by)
         select p.id, $3, $4, $5, $6, $7, $1 from projects p
          where p.id = $2 and {visible}
         returning version, context, lead, confirmed_at",
        visible = crate::project_visible("$1")
    )))
    .bind(user)
    .bind(project)
    .bind(write.source)
    .bind(write.lead_id)
    .bind(write.version)
    .bind(Json(write.context))
    .bind(Json(write.lead))
    .fetch_one(&mut **tx)
    .await
}

#[derive(Debug, FromRow)]
pub struct Closure {
    pub target: Json<Value>,
    pub basis: Json<Value>,
    pub period_costs: rust_decimal::Decimal,
}

pub async fn closures(
    executor: impl PgExecutor<'_>,
    user: Uuid,
    project: Uuid,
) -> Result<Vec<Closure>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select distinct on (b.target) b.target, b.basis, b.period_costs
           from evaluation_business_closures b join projects p on p.id = b.project_id
          where p.id = $2 and {visible} order by b.target, b.version desc",
        visible = crate::project_visible("$1")
    )))
    .bind(user)
    .bind(project)
    .fetch_all(executor)
    .await
}

pub async fn close(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    project: Uuid,
    closure: Closure,
) -> Result<(), sqlx::Error> {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "insert into evaluation_business_closures (project_id, target, basis, period_costs, confirmed_by)
         select p.id, $3, $4, $5, $1 from projects p where p.id = $2 and {visible}",
        visible = crate::project_visible("$1")
    )))
    .bind(user)
    .bind(project)
    .bind(closure.target)
    .bind(closure.basis)
    .bind(closure.period_costs)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
