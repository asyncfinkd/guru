//! The project task journal (Reports gate). Reads are scoped by membership; a change locks the project row, reads
//! the tasks, and writes back only the rows that differ, all in one transaction.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct Row {
    pub id: Uuid,
    pub section: String,
    pub status: String,
    pub task: String,
    pub due_date: String,
    pub result: String,
    pub sort_order: i32,
    pub recurring: bool,
    pub template_id: Option<Uuid>,
    pub recurring_date: String,
    pub last_completed: String,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

const COLUMNS: &str = "t.id, t.section, t.status, t.task, t.due_date, t.result, t.sort_order, t.recurring, \
     t.template_id, t.recurring_date, t.last_completed, t.completed_at, t.created_at";

/// Every task of a project the user is a member of.
pub async fn list(pool: &PgPool, user_id: Uuid, project_id: Uuid) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from journal_tasks t where t.project_id = $1 and {} order by t.created_at, t.id",
        project_access("t.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Start a change: lock the project (changes of one journal run one after another) and read its tasks. `None`:
/// no such project for this user.
pub async fn begin(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<(Transaction<'static, Postgres>, Vec<Row>)>, sqlx::Error> {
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
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from journal_tasks t where t.project_id = $1 order by t.created_at, t.id"
    )))
    .bind(project_id)
    .fetch_all(&mut *tx)
    .await?;
    Ok(Some((tx, rows)))
}

/// Write the difference between `before` and `after`, append the change's «История развития» events and commit:
/// removed rows are deleted, new or changed rows are upserted.
pub async fn commit(
    mut tx: Transaction<'static, Postgres>,
    project_id: Uuid,
    before: &[Row],
    after: &[Row],
    events: &[crate::report_events::NewRow],
) -> Result<(), sqlx::Error> {
    for gone in before
        .iter()
        .filter(|b| !after.iter().any(|a| a.id == b.id))
    {
        sqlx::query("delete from journal_tasks where project_id = $1 and id = $2")
            .bind(project_id)
            .bind(gone.id)
            .execute(&mut *tx)
            .await?;
    }
    for r in after.iter().filter(|a| !before.contains(a)) {
        sqlx::query(
            "insert into journal_tasks (id, project_id, section, status, task, due_date, result, sort_order,
                 recurring, template_id, recurring_date, last_completed, completed_at, created_at)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
             on conflict (id) do update set section = excluded.section, status = excluded.status,
                 task = excluded.task, due_date = excluded.due_date, result = excluded.result,
                 sort_order = excluded.sort_order, recurring = excluded.recurring,
                 template_id = excluded.template_id, recurring_date = excluded.recurring_date,
                 last_completed = excluded.last_completed, completed_at = excluded.completed_at,
                 updated_at = now()
             where journal_tasks.project_id = excluded.project_id",
        )
        .bind(r.id)
        .bind(project_id)
        .bind(&r.section)
        .bind(&r.status)
        .bind(&r.task)
        .bind(&r.due_date)
        .bind(&r.result)
        .bind(r.sort_order)
        .bind(r.recurring)
        .bind(r.template_id)
        .bind(&r.recurring_date)
        .bind(&r.last_completed)
        .bind(r.completed_at)
        .bind(r.created_at)
        .execute(&mut *tx)
        .await?;
    }
    crate::report_events::insert(&mut tx, project_id, None, events).await?;
    tx.commit().await
}
