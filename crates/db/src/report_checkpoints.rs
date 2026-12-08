//! Reports gate «Точка отсчёта»: the saved checkpoints of the company (`product` `None`) or of one product. Reads
//! are scoped by membership; a new checkpoint locks the project row and reads the scope's last one in the same
//! transaction, so two presses never save the same data twice.

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct Row {
    pub id: Uuid,
    pub taken_at: DateTime<Utc>,
    pub name: String,
    pub goal_id: Option<Uuid>,
    pub goal_description: Option<String>,
    /// A `guru_domain::goal::Metric` key.
    pub goal_metric: Option<String>,
    pub goal_target: Option<Decimal>,
    pub goal_deadline: Option<NaiveDate>,
    pub goal_budget: Option<Decimal>,
    pub goal_allowed_cost: Option<Decimal>,
    pub goal_updated_at: Option<DateTime<Utc>>,
    /// Sidebar unit keys of the Gate 2 company blocks, in order.
    pub readiness_keys: Vec<String>,
    /// Their statuses (`guru_domain::gate0::BlockStatus` keys), same order.
    pub readiness_statuses: Vec<String>,
}

const COLUMNS: &str = "c.id, c.taken_at, c.name, c.goal_id, c.goal_description, c.goal_metric, c.goal_target, \
     c.goal_deadline, c.goal_budget, c.goal_allowed_cost, c.goal_updated_at, c.readiness_keys, c.readiness_statuses";

/// Every checkpoint of one scope of a project the user is a member of, oldest first (the first is the baseline).
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product: Option<Uuid>,
) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from report_checkpoints c
          where c.project_id = $1 and c.product_id is not distinct from $3 and {}
          order by c.taken_at, c.id",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product)
    .fetch_all(pool)
    .await
}

/// Start a capture: lock the project and read the scope's latest checkpoint. `None`: no such project for this user.
pub async fn begin(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product: Option<Uuid>,
) -> Result<Option<(Transaction<'static, Postgres>, Option<Row>)>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let found: Option<(Uuid,)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.id from projects p where p.id = $1 and {} for update of p",
        project_access("p.id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;
    if found.is_none() {
        return Ok(None);
    }
    let last = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from report_checkpoints c where c.project_id = $1 \
         and c.product_id is not distinct from $2 order by c.taken_at desc, c.id desc limit 1"
    )))
    .bind(project_id)
    .bind(product)
    .fetch_optional(&mut *tx)
    .await?;
    Ok(Some((tx, last)))
}

/// Save a checkpoint of the scope (its `id` and `taken_at` as given) and commit.
pub async fn insert(
    mut tx: Transaction<'static, Postgres>,
    project_id: Uuid,
    product: Option<Uuid>,
    row: &Row,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into report_checkpoints (id, project_id, taken_at, name, goal_id, goal_description, goal_metric,
             goal_target, goal_deadline, goal_budget, goal_allowed_cost, goal_updated_at, readiness_keys,
             readiness_statuses, product_id)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)",
    )
    .bind(row.id)
    .bind(project_id)
    .bind(row.taken_at)
    .bind(&row.name)
    .bind(row.goal_id)
    .bind(&row.goal_description)
    .bind(&row.goal_metric)
    .bind(row.goal_target)
    .bind(row.goal_deadline)
    .bind(row.goal_budget)
    .bind(row.goal_allowed_cost)
    .bind(row.goal_updated_at)
    .bind(&row.readiness_keys)
    .bind(&row.readiness_statuses)
    .bind(product)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}
