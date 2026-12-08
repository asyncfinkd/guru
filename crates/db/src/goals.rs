//! Gate 0 «Цель проекта и ограничения»: company goals and economics. Scoped by membership in every query.

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::catalog::UpdateOutcome;
use crate::{new_id, project_access};

#[derive(Debug, Clone, FromRow)]
pub struct GoalRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub description: Option<String>,
    /// A `guru_domain::goal::Metric` key.
    pub metric: Option<String>,
    pub target_value: Option<Decimal>,
    pub deadline: Option<NaiveDate>,
    pub budget: Option<Decimal>,
    pub allowed_cost: Option<Decimal>,
    pub is_primary: bool,
    pub archived_at: Option<DateTime<Utc>>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

const COLUMNS: &str = "g.id, g.project_id, g.description, g.metric, g.target_value, g.deadline, g.budget, \
     g.allowed_cost, g.is_primary, g.archived_at, g.version, g.created_at, g.updated_at";

/// Validated goal fields.
pub struct GoalValues<'a> {
    pub description: Option<&'a str>,
    pub metric: Option<&'a str>,
    pub target_value: Option<Decimal>,
    pub deadline: Option<NaiveDate>,
    pub budget: Option<Decimal>,
    pub allowed_cost: Option<Decimal>,
}

/// Domain rules for activating a goal (add / restore), given the number of active goals.
pub struct ActivationRules {
    pub can_activate: fn(usize) -> bool,
    pub becomes_primary: fn(usize) -> bool,
}

pub enum ActivateOutcome {
    Done(GoalRow),
    LimitReached,
    NotFound,
}

/// All goals of the project (active and archived), in creation order.
pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<GoalRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from company_goals g where g.project_id = $1 and {} order by g.created_at, g.id",
        project_access("g.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

async fn get(
    conn: &mut PgConnection,
    project_id: Uuid,
    id: Uuid,
) -> Result<Option<GoalRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from company_goals g where g.id = $2 and g.project_id = $1"
    )))
    .bind(project_id)
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Lock the project for goal changes; `false` when the user has no access.
async fn lock_project(
    conn: &mut PgConnection,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let found: Option<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "select p.id from projects p where p.id = $1 and {} for update",
        project_access("p.id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(conn)
    .await?;
    Ok(found.is_some())
}

async fn active_count(conn: &mut PgConnection, project_id: Uuid) -> Result<usize, sqlx::Error> {
    let n: i64 = sqlx::query_scalar(
        "select count(*) from company_goals where project_id = $1 and archived_at is null",
    )
    .bind(project_id)
    .fetch_one(conn)
    .await?;
    Ok(usize::try_from(n).unwrap_or(usize::MAX))
}

/// Make the oldest active goal primary when no active goal is.
async fn ensure_primary(conn: &mut PgConnection, project_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update company_goals set is_primary = true, version = version + 1, updated_at = now()
          where id = (select id from company_goals where project_id = $1 and archived_at is null
                       order by created_at, id limit 1)
            and not exists (select 1 from company_goals where project_id = $1 and is_primary)",
    )
    .bind(project_id)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn create(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    rules: &ActivationRules,
    v: GoalValues<'_>,
) -> Result<ActivateOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(ActivateOutcome::NotFound);
    }
    let active = active_count(&mut tx, project_id).await?;
    if !(rules.can_activate)(active) {
        return Ok(ActivateOutcome::LimitReached);
    }
    let row: GoalRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "insert into company_goals as g (id, project_id, description, metric, target_value, deadline, budget,
             allowed_cost, is_primary)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9) returning {COLUMNS}"
    )))
    .bind(new_id())
    .bind(project_id)
    .bind(v.description)
    .bind(v.metric)
    .bind(v.target_value)
    .bind(v.deadline)
    .bind(v.budget)
    .bind(v.allowed_cost)
    .bind((rules.becomes_primary)(active))
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ActivateOutcome::Done(row))
}

/// Replace the fields of an active goal (compare-and-swap on `version`); `log` turns the old and the new row into
/// the «История развития» events saved in the same transaction.
pub async fn update(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    expected_version: i64,
    v: GoalValues<'_>,
    log: impl FnOnce(&GoalRow, &GoalRow) -> Vec<crate::report_events::NewRow>,
) -> Result<UpdateOutcome<GoalRow>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(UpdateOutcome::NotFound);
    }
    let old = match get(&mut tx, project_id, id).await? {
        Some(row) if row.archived_at.is_none() => row,
        _ => return Ok(UpdateOutcome::NotFound),
    };
    if old.version != expected_version {
        return Ok(UpdateOutcome::VersionMismatch(old));
    }
    let row: GoalRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update company_goals g set description = $3, metric = $4, target_value = $5, deadline = $6, budget = $7,
             allowed_cost = $8, version = g.version + 1, updated_at = now()
          where g.id = $2 and g.project_id = $1
          returning {COLUMNS}"
    )))
    .bind(project_id)
    .bind(id)
    .bind(v.description)
    .bind(v.metric)
    .bind(v.target_value)
    .bind(v.deadline)
    .bind(v.budget)
    .bind(v.allowed_cost)
    .fetch_one(&mut *tx)
    .await?;
    crate::report_events::insert(&mut tx, project_id, None, &log(&old, &row)).await?;
    tx.commit().await?;
    Ok(UpdateOutcome::Updated(row))
}

/// «Сделать основной». `false` when the goal is not an active goal of the project. `log` gets the previous primary
/// goal and the new one and returns the «История развития» event saved in the same transaction.
pub async fn make_primary(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    log: impl FnOnce(Option<&GoalRow>, &GoalRow) -> Option<crate::report_events::NewRow>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(false);
    }
    match get(&mut tx, project_id, id).await? {
        Some(g) if g.archived_at.is_none() => {
            if !g.is_primary {
                let previous: Option<GoalRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
                    "select {COLUMNS} from company_goals g
                      where g.project_id = $1 and g.is_primary and g.archived_at is null"
                )))
                .bind(project_id)
                .fetch_optional(&mut *tx)
                .await?;
                if let Some(event) = log(previous.as_ref(), &g) {
                    crate::report_events::insert(&mut tx, project_id, None, &[event]).await?;
                }
                sqlx::query(
                    "update company_goals set is_primary = false, version = version + 1, updated_at = now()
                      where project_id = $1 and is_primary",
                )
                .bind(project_id)
                .execute(&mut *tx)
                .await?;
                sqlx::query(
                    "update company_goals set is_primary = true, version = version + 1, updated_at = now() where id = $1",
                )
                .bind(id)
                .execute(&mut *tx)
                .await?;
            }
            tx.commit().await?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// «Архивировать»; the oldest remaining active goal becomes primary if needed.
pub async fn archive(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(false);
    }
    let done = sqlx::query(
        "update company_goals set archived_at = now(), is_primary = false, version = version + 1, updated_at = now()
          where id = $2 and project_id = $1 and archived_at is null",
    )
    .bind(project_id)
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        == 1;
    if done {
        ensure_primary(&mut tx, project_id).await?;
        tx.commit().await?;
    }
    Ok(done)
}

/// «Восстановить» an archived goal.
pub async fn restore(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    id: Uuid,
    rules: &ActivationRules,
) -> Result<ActivateOutcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !lock_project(&mut tx, user_id, project_id).await? {
        return Ok(ActivateOutcome::NotFound);
    }
    match get(&mut tx, project_id, id).await? {
        Some(g) if g.archived_at.is_some() => {}
        _ => return Ok(ActivateOutcome::NotFound),
    }
    let active = active_count(&mut tx, project_id).await?;
    if !(rules.can_activate)(active) {
        return Ok(ActivateOutcome::LimitReached);
    }
    let row: GoalRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "update company_goals g set archived_at = null, is_primary = $3, version = g.version + 1, updated_at = now()
          where g.id = $2 and g.project_id = $1 returning {COLUMNS}"
    )))
    .bind(project_id)
    .bind(id)
    .bind((rules.becomes_primary)(active))
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ActivateOutcome::Done(row))
}

// ---------- economics ----------

#[derive(Debug, Clone, FromRow)]
pub struct EconomicsRow {
    pub average_check: Option<Decimal>,
    pub target_cpa: Option<Decimal>,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}

pub async fn get_economics(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<EconomicsRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select e.average_check, e.target_cpa, e.version, e.updated_at from project_economics e
          where e.project_id = $1 and {}",
        project_access("e.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub enum EconomicsOutcome {
    Saved(EconomicsRow),
    /// Carries the current row (`None` when never saved).
    VersionMismatch(Option<EconomicsRow>),
}

/// Compare-and-swap save; `expected_version` 0 inserts. The caller has checked access.
pub async fn save_economics(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    expected_version: i64,
    average_check: Option<Decimal>,
    target_cpa: Option<Decimal>,
) -> Result<EconomicsOutcome, sqlx::Error> {
    let returning = "e.average_check, e.target_cpa, e.version, e.updated_at";
    let sql = if expected_version == 0 {
        format!(
            "insert into project_economics as e (project_id, average_check, target_cpa)
             select $1, $3, $4 where {} on conflict (project_id) do nothing returning {returning}",
            project_access("$1", "$2")
        )
    } else {
        format!(
            "update project_economics e set average_check = $3, target_cpa = $4, version = e.version + 1,
                 updated_at = now()
              where e.project_id = $1 and e.version = $5 and {} returning {returning}",
            project_access("e.project_id", "$2")
        )
    };
    let saved: Option<EconomicsRow> = sqlx::query_as(sqlx::AssertSqlSafe(&*sql))
        .bind(project_id)
        .bind(user_id)
        .bind(average_check)
        .bind(target_cpa)
        .bind(expected_version)
        .fetch_optional(pool)
        .await?;
    match saved {
        Some(row) => Ok(EconomicsOutcome::Saved(row)),
        None => Ok(EconomicsOutcome::VersionMismatch(
            get_economics(pool, user_id, project_id).await?,
        )),
    }
}
