//! Rows of the gate header exports (docs/domain/03-calendar-reports-tools.md «Gate header exports»). The caller
//! names the tables (`guru_domain::export::TABLES`); every row is read as JSON, scoped by membership, inside one
//! read-only snapshot so a file never mixes two states of the project.

use serde_json::Value;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::project_access;

/// How a table reaches the exported project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link<'a> {
    /// The `projects` row (`id` = the project).
    ProjectRow,
    /// A `project_id` column.
    ProjectId,
    /// `column` references `parent.id`; `parent` has a `project_id`.
    Parent { column: &'a str, parent: &'a str },
}

#[derive(Debug, FromRow)]
struct JsonRow {
    row: Value,
}

/// A read-only, repeatable-read transaction: every read of one export sees the same state.
pub async fn snapshot(pool: &PgPool) -> Result<Transaction<'static, Postgres>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("set transaction isolation level repeatable read, read only")
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}

/// A plain SQL identifier (`[a-z0-9_]`), quoted; anything else is refused.
fn ident(name: &str) -> Result<String, sqlx::Error> {
    if !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        Ok(format!("\"{name}\""))
    } else {
        Err(sqlx::Error::Protocol(format!(
            "not an export identifier: {name}"
        )))
    }
}

/// Every row of `table` that belongs to `project_id` (the user must be a member), as JSON objects without the
/// `omit` columns, in a stable order (by their content). Empty when the user has no access.
pub async fn rows(
    tx: &mut Transaction<'static, Postgres>,
    user_id: Uuid,
    project_id: Uuid,
    table: &str,
    link: Link<'_>,
    omit: &[&str],
) -> Result<Vec<Value>, sqlx::Error> {
    let table = ident(table)?;
    for column in omit {
        ident(column)?;
    }
    let filter = match link {
        Link::ProjectRow => "t.id = $1".to_owned(),
        Link::ProjectId => "t.project_id = $1".to_owned(),
        Link::Parent { column, parent } => format!(
            "exists (select 1 from {} p where p.id = t.{} and p.project_id = $1)",
            ident(parent)?,
            ident(column)?
        ),
    };
    let omit: Vec<String> = omit.iter().map(|c| (*c).to_owned()).collect();
    let found: Vec<JsonRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select x.row from (select to_jsonb(t) - $3::text[] as row from {table} t where {filter} and {}) x \
         order by x.row",
        project_access("$1", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(&omit)
    .fetch_all(&mut **tx)
    .await?;
    Ok(found.into_iter().map(|r| r.row).collect())
}

/// The names of every table of the public schema and whether it has a `project_id` column (the check that every
/// table is either exported or deliberately left out).
pub async fn schema_tables(pool: &PgPool) -> Result<Vec<(String, bool)>, sqlx::Error> {
    sqlx::query_as(
        "select c.table_name::text, bool_or(c.column_name = 'project_id')
           from information_schema.columns c
           join information_schema.tables t using (table_schema, table_name)
          where c.table_schema = 'public' and t.table_type = 'BASE TABLE'
          group by c.table_name order by c.table_name",
    )
    .fetch_all(pool)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_are_plain() {
        assert_eq!(ident("journal_tasks").unwrap(), "\"journal_tasks\"");
        assert!(ident("x; drop table users").is_err());
        assert!(ident("").is_err());
        assert!(ident("Users").is_err());
    }
}
