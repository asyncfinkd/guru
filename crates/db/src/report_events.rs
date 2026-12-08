//! Reports gate «История развития»: the dated event log (goal edits, journal changes). Rows are only appended, in
//! the transaction of the change they record; reads are scoped by membership.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::{new_id, project_access};

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct Row {
    pub id: Uuid,
    pub at: DateTime<Utc>,
    /// A `guru_domain::report_history::EventKind` key.
    pub kind: String,
    pub subject: String,
    pub ref_id: Uuid,
    pub before_kind: Option<String>,
    pub before_text: Option<String>,
    pub after_kind: Option<String>,
    pub after_text: Option<String>,
}

/// An event to append (`(kind, text)` values as `guru_domain::report_history::Value::parts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRow {
    pub kind: &'static str,
    pub subject: String,
    pub ref_id: Uuid,
    pub before: Option<(&'static str, String)>,
    pub after: Option<(&'static str, String)>,
}

/// The events of one scope (`None` = the company), oldest first.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Option<Uuid>,
) -> Result<Vec<Row>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select e.id, e.at, e.kind, e.subject, e.ref_id, e.before_kind, e.before_text, e.after_kind, e.after_text
           from report_events e
          where e.project_id = $1 and e.product_id is not distinct from $3 and {}
          order by e.at, e.id",
        project_access("e.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product_id)
    .fetch_all(pool)
    .await
}

/// Append events inside the caller's transaction (its access check already ran).
pub async fn insert(
    conn: &mut PgConnection,
    project_id: Uuid,
    product_id: Option<Uuid>,
    rows: &[NewRow],
) -> Result<(), sqlx::Error> {
    for r in rows {
        sqlx::query(
            "insert into report_events (id, project_id, product_id, kind, subject, ref_id, before_kind, before_text,
                 after_kind, after_text)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(new_id())
        .bind(project_id)
        .bind(product_id)
        .bind(r.kind)
        .bind(&r.subject)
        .bind(r.ref_id)
        .bind(r.before.as_ref().map(|(k, _)| *k))
        .bind(r.before.as_ref().map(|(_, t)| t.as_str()))
        .bind(r.after.as_ref().map(|(k, _)| *k))
        .bind(r.after.as_ref().map(|(_, t)| t.as_str()))
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}
