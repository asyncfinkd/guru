//! Gate 3 «Контент-план · Компания» and «Контент-план · Продукт/Услуга»: the plan settings, the planned activities
//! and the docked tool groups. `product` = `None` is the company plan, `Some(id)` the plan of one catalog product
//! (the route checked the product is the project's). Reads are scoped by membership; writes run after the route
//! checked access (`require_project`).

use chrono::NaiveDate;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct Settings {
    pub period_count: i32,
    pub period_unit: String,
    pub base_format: Option<String>,
    pub base_ad: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct ActivityRow {
    pub id: Uuid,
    pub row_key: String,
    pub topic: String,
    pub message: String,
    pub scheduled_date: Option<NaiveDate>,
    pub creative_id: Option<Uuid>,
}

#[derive(Debug, Clone, FromRow)]
pub struct DockRow {
    pub tool_group: String,
    pub activity_id: Uuid,
}

pub async fn settings(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product: Option<Uuid>,
) -> Result<Option<Settings>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.period_count, c.period_unit, c.base_format, c.base_ad from content_plans c
          where c.project_id = $1 and c.product_id is not distinct from $3 and {}",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product)
    .fetch_optional(pool)
    .await
}

/// «Период планирования».
pub async fn set_period(
    pool: &PgPool,
    project_id: Uuid,
    product: Option<Uuid>,
    count: i32,
    unit: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into content_plans (project_id, product_id, period_count, period_unit) values ($1, $2, $3, $4)
         on conflict (project_id, product_id) do update set period_count = excluded.period_count,
           period_unit = excluded.period_unit, updated_at = now()",
    )
    .bind(project_id)
    .bind(product)
    .bind(count)
    .bind(unit)
    .execute(pool)
    .await?;
    Ok(())
}

/// «Состав базового плана»: only supplied values are updated.
pub async fn set_base(
    pool: &PgPool,
    project_id: Uuid,
    product: Option<Uuid>,
    format: Option<&str>,
    ad: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into content_plans (project_id, product_id, base_format, base_ad) values ($1, $2, $3, $4)
         on conflict (project_id, product_id) do update
           set base_format = coalesce(excluded.base_format, content_plans.base_format),
               base_ad = coalesce(excluded.base_ad, content_plans.base_ad),
               updated_at = now()",
    )
    .bind(project_id)
    .bind(product)
    .bind(format)
    .bind(ad)
    .execute(pool)
    .await?;
    Ok(())
}

/// The planned activities in planning order.
pub async fn activities(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product: Option<Uuid>,
) -> Result<Vec<ActivityRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select a.id, a.row_key, a.topic, a.message, a.scheduled_date, l.creative_id from content_plan_activities a
          left join content_plan_creative_links l on l.activity_id=a.id
          where a.project_id = $1 and a.product_id is not distinct from $3 and {} order by a.created_at, a.id",
        project_access("a.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(product)
    .fetch_all(pool)
    .await
}

pub struct NewActivity<'a> {
    pub project_id: Uuid,
    pub product: Option<Uuid>,
    pub id: Uuid,
    pub row: &'a str,
    pub topic: &'a str,
    pub message: &'a str,
    pub creative: Option<Uuid>,
}

pub async fn add_activity(pool: &PgPool, input: NewActivity<'_>) -> Result<(), sqlx::Error> {
    let NewActivity {
        project_id,
        product,
        id,
        row,
        topic,
        message,
        creative,
    } = input;
    let mut tx = pool.begin().await?;
    sqlx::query(
        "insert into content_plan_activities (id, project_id, product_id, row_key, topic, message)
         values ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(project_id)
    .bind(product)
    .bind(row)
    .bind(topic)
    .bind(message)
    .execute(&mut *tx)
    .await?;
    if let Some(creative) = creative {
        sqlx::query(
            "insert into content_plan_creative_links(activity_id,creative_id) values ($1,$2)",
        )
        .bind(id)
        .bind(creative)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await
}

/// «Дата планирования»; false when the activity is not in this plan.
pub async fn set_activity_date(
    pool: &PgPool,
    project_id: Uuid,
    product: Option<Uuid>,
    id: Uuid,
    date: Option<NaiveDate>,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "update content_plan_activities set scheduled_date = $3
          where project_id = $1 and id = $2 and product_id is not distinct from $4",
    )
    .bind(project_id)
    .bind(id)
    .bind(date)
    .bind(product)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// «Удалить активность» (its docked tool is parked by the cascade); false when it is not in this plan.
pub async fn delete_activity(
    pool: &PgPool,
    project_id: Uuid,
    product: Option<Uuid>,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "delete from content_plan_activities
          where project_id = $1 and id = $2 and product_id is not distinct from $3",
    )
    .bind(project_id)
    .bind(id)
    .bind(product)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

pub async fn docks(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<DockRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select d.tool_group, d.activity_id from content_plan_tool_docks d
          where d.project_id = $1 and {} order by d.tool_group",
        project_access("d.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Docks a tool group under an activity; `None` parks it.
pub async fn set_dock(
    pool: &PgPool,
    project_id: Uuid,
    group: &str,
    activity: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    match activity {
        Some(activity) => {
            sqlx::query(
                "insert into content_plan_tool_docks (project_id, tool_group, activity_id) values ($1, $2, $3)
                 on conflict (project_id, tool_group) do update set activity_id = excluded.activity_id",
            )
            .bind(project_id)
            .bind(group)
            .bind(activity)
            .execute(pool)
            .await?;
        }
        None => {
            sqlx::query(
                "delete from content_plan_tool_docks where project_id = $1 and tool_group = $2",
            )
            .bind(project_id)
            .bind(group)
            .execute(pool)
            .await?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone, FromRow)]
pub struct ArticleDateRow {
    pub article_id: Uuid,
    pub scheduled_date: Option<NaiveDate>,
}

/// «Недельный календарь идей»: the days chosen for blog articles (`None` = moved to the bank).
pub async fn article_dates(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<ArticleDateRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select d.article_id, d.scheduled_date from content_plan_article_dates d
          where d.project_id = $1 and {} order by d.article_id",
        project_access("d.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Places a blog article of the project on a day (`None` = the bank); false when the article is not the project's.
pub async fn set_article_date(
    pool: &PgPool,
    project_id: Uuid,
    article: Uuid,
    date: Option<NaiveDate>,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "insert into content_plan_article_dates (article_id, project_id, scheduled_date)
         select a.id, a.project_id, $3 from blog_articles a where a.id = $2 and a.project_id = $1
         on conflict (article_id) do update set scheduled_date = excluded.scheduled_date",
    )
    .bind(project_id)
    .bind(article)
    .bind(date)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Explicitly bind a historical activity without touching its content, date or tool.
pub async fn bind_creative(
    pool: &PgPool,
    project: Uuid,
    product: Option<Uuid>,
    activity: Uuid,
    creative: Uuid,
) -> Result<bool, sqlx::Error> {
    let changed = sqlx::query("insert into content_plan_creative_links(activity_id,creative_id)
        select a.id,$4 from content_plan_activities a where a.project_id=$1 and a.product_id is not distinct from $2 and a.id=$3
        on conflict (activity_id) do update set creative_id=excluded.creative_id")
        .bind(project).bind(product).bind(activity).bind(creative).execute(pool).await?;
    Ok(changed.rows_affected() == 1)
}

#[derive(Debug, FromRow)]
pub struct ScheduledActivity {
    pub id: Uuid,
    pub product_id: Option<Uuid>,
    pub row_key: String,
    pub topic: String,
    pub message: String,
    pub scheduled_date: NaiveDate,
}

/// The shared calendar reads the original scheduled activities across all owners.
pub async fn scheduled_activities(
    pool: &PgPool,
    user: Uuid,
    project: Uuid,
) -> Result<Vec<ScheduledActivity>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!("select a.id,a.product_id,a.row_key,a.topic,a.message,a.scheduled_date from content_plan_activities a
        where a.project_id=$1 and a.scheduled_date is not null and {} order by a.scheduled_date,a.id",project_access("a.project_id","$2"))))
        .bind(project).bind(user).fetch_all(pool).await
}
