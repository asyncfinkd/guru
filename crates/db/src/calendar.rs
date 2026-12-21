//! «Маркетинговый календарь событий»: events (with their products and yearly runs), plans for catalogue occasions and
//! the period note. Reads are scoped by membership; writes run after the route checked access (`require_project`).
//! An event change is a compare-and-swap on its `updated_at` (the revision the page read).

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct EventRow {
    pub id: Uuid,
    pub title: String,
    pub event_date: NaiveDate,
    pub preparation_date: Option<NaiveDate>,
    pub event_type: String,
    pub tool: String,
    pub format: String,
    pub details: String,
    pub yearly: bool,
    pub status: String,
    pub completed_at: Option<DateTime<Utc>>,
    pub task_id: Option<Uuid>,
    pub source_href: String,
    pub source_checked: Option<NaiveDate>,
    pub source_geography: String,
    pub product_ids: Vec<Uuid>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct RunRow {
    pub event_id: Uuid,
    pub run_date: NaiveDate,
    pub status: String,
    pub completed_at: Option<DateTime<Utc>>,
    pub task_id: Option<Uuid>,
}

#[derive(Debug, Clone, FromRow)]
pub struct PlanRow {
    pub product_id: Option<Uuid>,
    pub template_key: String,
    pub decision: String,
    pub campaign: String,
    pub preparation: String,
}

/// The editable fields of an event.
pub struct EventValues<'a> {
    pub title: &'a str,
    pub date: NaiveDate,
    pub preparation: Option<NaiveDate>,
    pub event_type: &'a str,
    pub tool: &'a str,
    pub format: &'a str,
    pub details: &'a str,
    pub yearly: bool,
    pub source_href: &'a str,
    pub source_checked: Option<NaiveDate>,
    pub source_geography: &'a str,
    pub product_ids: &'a [Uuid],
}

/// The project's events, oldest first.
pub async fn events(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<EventRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select e.id, e.title, e.event_date, e.preparation_date, e.event_type, e.tool, e.format, e.details, e.yearly,
                e.status, e.completed_at, e.task_id, e.source_href, e.source_checked, e.source_geography,
                array(select p.product_id from calendar_event_products p where p.event_id = e.id
                      order by p.product_id) as product_ids,
                e.updated_at
           from calendar_events e
          where e.project_id = $1 and {}
          order by e.created_at, e.id",
        project_access("e.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// The stored days of the project's yearly events.
pub async fn runs(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<RunRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select r.event_id, r.run_date, r.status, r.completed_at, r.task_id
           from calendar_event_runs r join calendar_events e on e.id = r.event_id
          where e.project_id = $1 and {}
          order by r.event_id, r.run_date",
        project_access("e.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// The plans for catalogue occasions, in the order they were first saved.
pub async fn plans(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<PlanRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select t.product_id, t.template_key, t.decision, t.campaign, t.preparation
           from calendar_template_plans t
          where t.project_id = $1 and {}
          order by t.created_at, t.id",
        project_access("t.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// «Примечание о периоде» (empty when never saved).
pub async fn note(pool: &PgPool, user_id: Uuid, project_id: Uuid) -> Result<String, sqlx::Error> {
    let row: Option<(String,)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select s.period_note from calendar_settings s where s.project_id = $1 and {}",
        project_access("s.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(n,)| n).unwrap_or_default())
}

pub async fn save_note(pool: &PgPool, project_id: Uuid, note: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into calendar_settings (project_id, period_note) values ($1, $2)
         on conflict (project_id) do update set period_note = excluded.period_note, updated_at = now()",
    )
    .bind(project_id)
    .bind(note)
    .execute(pool)
    .await?;
    Ok(())
}

async fn set_products(
    conn: &mut PgConnection,
    event_id: Uuid,
    product_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query("delete from calendar_event_products where event_id = $1")
        .bind(event_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "insert into calendar_event_products (event_id, product_id)
         select $1, unnest($2::uuid[]) on conflict do nothing",
    )
    .bind(event_id)
    .bind(product_ids)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// A new event («Утвердить мероприятие»), planned.
pub async fn insert_event(
    pool: &PgPool,
    project_id: Uuid,
    id: Uuid,
    v: &EventValues<'_>,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    insert_event_in(&mut tx, project_id, id, v).await?;
    tx.commit().await
}

pub(crate) async fn insert_event_in(
    conn: &mut PgConnection,
    project_id: Uuid,
    id: Uuid,
    v: &EventValues<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into calendar_events (id, project_id, title, event_date, preparation_date, event_type, tool, format,
             details, yearly, source_href, source_checked, source_geography)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
    )
    .bind(id)
    .bind(project_id)
    .bind(v.title)
    .bind(v.date)
    .bind(v.preparation)
    .bind(v.event_type)
    .bind(v.tool)
    .bind(v.format)
    .bind(v.details)
    .bind(v.yearly)
    .bind(v.source_href)
    .bind(v.source_checked)
    .bind(v.source_geography)
    .execute(&mut *conn)
    .await?;
    set_products(conn, id, v.product_ids).await
}

/// Claim the event at the revision the page read and move its revision on. `false`: it changed meanwhile (or is
/// gone).
pub(crate) async fn claim(
    conn: &mut PgConnection,
    project_id: Uuid,
    id: Uuid,
    expected: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let row: Option<(Uuid,)> = sqlx::query_as(
        "update calendar_events set updated_at = greatest(clock_timestamp(), updated_at + interval '1 microsecond')
          where project_id = $1 and id = $2 and updated_at = $3 returning id",
    )
    .bind(project_id)
    .bind(id)
    .bind(expected)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.is_some())
}

/// «Сохранить изменения». `false`: the event changed since `expected`.
pub async fn update_event(
    pool: &PgPool,
    project_id: Uuid,
    id: Uuid,
    expected: DateTime<Utc>,
    v: &EventValues<'_>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !claim(&mut tx, project_id, id, expected).await? {
        return Ok(false);
    }
    sqlx::query(
        "update calendar_events set title = $3, event_date = $4, preparation_date = $5, event_type = $6, tool = $7,
             format = $8, details = $9, yearly = $10, source_href = $11, source_checked = $12, source_geography = $13
          where project_id = $1 and id = $2",
    )
    .bind(project_id)
    .bind(id)
    .bind(v.title)
    .bind(v.date)
    .bind(v.preparation)
    .bind(v.event_type)
    .bind(v.tool)
    .bind(v.format)
    .bind(v.details)
    .bind(v.yearly)
    .bind(v.source_href)
    .bind(v.source_checked)
    .bind(v.source_geography)
    .execute(&mut *tx)
    .await?;
    set_products(&mut tx, id, v.product_ids).await?;
    tx.commit().await?;
    Ok(true)
}

/// What an action writes.
pub enum Write {
    /// The status of a one-off event (`run` = `None`) or of one day of a yearly event.
    Status {
        run: Option<NaiveDate>,
        status: &'static str,
        completed_at: Option<DateTime<Utc>>,
    },
    /// «Отменить серию».
    Series,
    /// The journal task of a one-off event or of one day.
    Task {
        run: Option<NaiveDate>,
        task_id: Uuid,
    },
}

/// Apply an action on `conn` (a transaction the caller commits). `false`: the event changed since `expected`.
pub async fn apply(
    conn: &mut PgConnection,
    project_id: Uuid,
    id: Uuid,
    expected: DateTime<Utc>,
    write: &Write,
) -> Result<bool, sqlx::Error> {
    if !claim(conn, project_id, id, expected).await? {
        return Ok(false);
    }
    match write {
        Write::Status {
            run: None,
            status,
            completed_at,
        } => {
            sqlx::query(
                "update calendar_events set status = $3, completed_at = coalesce($4, completed_at)
                  where project_id = $1 and id = $2",
            )
            .bind(project_id)
            .bind(id)
            .bind(status)
            .bind(completed_at)
            .execute(&mut *conn)
            .await?;
        }
        Write::Status {
            run: Some(day),
            status,
            completed_at,
        } => {
            sqlx::query(
                "insert into calendar_event_runs (event_id, run_date, status, completed_at) values ($1, $2, $3, $4)
                 on conflict (event_id, run_date) do update set status = excluded.status,
                     completed_at = coalesce(excluded.completed_at, calendar_event_runs.completed_at)",
            )
            .bind(id)
            .bind(day)
            .bind(status)
            .bind(completed_at)
            .execute(&mut *conn)
            .await?;
        }
        Write::Series => {
            sqlx::query(
                "update calendar_events set status = 'cancelled' where project_id = $1 and id = $2",
            )
            .bind(project_id)
            .bind(id)
            .execute(&mut *conn)
            .await?;
        }
        Write::Task { run: None, task_id } => {
            sqlx::query(
                "update calendar_events set task_id = $3 where project_id = $1 and id = $2",
            )
            .bind(project_id)
            .bind(id)
            .bind(task_id)
            .execute(&mut *conn)
            .await?;
        }
        Write::Task {
            run: Some(day),
            task_id,
        } => {
            sqlx::query(
                "insert into calendar_event_runs (event_id, run_date, task_id) values ($1, $2, $3)
                 on conflict (event_id, run_date) do update set task_id = excluded.task_id",
            )
            .bind(id)
            .bind(day)
            .bind(task_id)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(true)
}

/// «Сохранить план» of an occasion for an owner (`None` = «Компания»); an empty plan is removed.
pub async fn save_plan(pool: &PgPool, project_id: Uuid, plan: &PlanRow) -> Result<(), sqlx::Error> {
    if plan.decision.is_empty()
        && plan.campaign.trim().is_empty()
        && plan.preparation.trim().is_empty()
    {
        sqlx::query(
            "delete from calendar_template_plans
              where project_id = $1 and product_id is not distinct from $2 and template_key = $3",
        )
        .bind(project_id)
        .bind(plan.product_id)
        .bind(&plan.template_key)
        .execute(pool)
        .await?;
        return Ok(());
    }
    sqlx::query(
        "insert into calendar_template_plans (id, project_id, product_id, template_key, decision, campaign,
             preparation)
         values ($1, $2, $3, $4, $5, $6, $7)
         on conflict (project_id, product_id, template_key) do update set decision = excluded.decision,
             campaign = excluded.campaign, preparation = excluded.preparation, updated_at = now()",
    )
    .bind(crate::new_id())
    .bind(project_id)
    .bind(plan.product_id)
    .bind(&plan.template_key)
    .bind(&plan.decision)
    .bind(&plan.campaign)
    .bind(&plan.preparation)
    .execute(pool)
    .await?;
    Ok(())
}
