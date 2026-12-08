//! Gate 2 · Продукт/Услуга: the marks, route and outcome of a product's services («Посадочная товара», «Сквозная
//! проверка заявки»). Reads are scoped by membership; writes run after the route checked the product
//! (`require_product`).

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct Mark {
    pub service_id: String,
    pub step_id: String,
    pub context: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct ServiceState {
    pub service_id: String,
    pub route: Option<String>,
    pub outcome: Option<String>,
    pub outcome_context: String,
    pub outcome_at: Option<DateTime<Utc>>,
    /// «Событие VK» of «События VK Рекламы».
    pub event: Option<String>,
}

/// Every mark of the product's services.
pub async fn marks(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<Mark>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select s.service_id, s.step_id, s.context from product_service_steps s
          where s.project_id = $1 and s.product_id = $2 and {} order by s.service_id, s.step_id",
        project_access("s.project_id", "$3")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// The route and outcome of each of the product's services that has one.
pub async fn states(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<ServiceState>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select s.service_id, s.route, s.outcome, s.outcome_context, s.outcome_at, s.event from product_services s
          where s.project_id = $1 and s.product_id = $2 and {} order by s.service_id",
        project_access("s.project_id", "$3")
    )))
    .bind(project_id)
    .bind(product_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Saves a mark with its context, or clears it (`None`).
pub async fn set_mark(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    service_id: &str,
    step_id: &str,
    context: Option<&str>,
) -> Result<(), sqlx::Error> {
    let query = match context {
        Some(c) => sqlx::query(
            "insert into product_service_steps (product_id, project_id, service_id, step_id, context)
             values ($1, $2, $3, $4, $5)
             on conflict (product_id, service_id, step_id) do update set context = excluded.context, marked_at = now()",
        )
        .bind(product_id)
        .bind(project_id)
        .bind(service_id)
        .bind(step_id)
        .bind(c),
        None => sqlx::query(
            "delete from product_service_steps where product_id = $1 and project_id = $2 and service_id = $3 and step_id = $4",
        )
        .bind(product_id)
        .bind(project_id)
        .bind(service_id)
        .bind(step_id),
    };
    query.execute(pool).await?;
    Ok(())
}

/// Saves the chosen route.
pub async fn set_route(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    service_id: &str,
    route: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_services (product_id, project_id, service_id, route) values ($1, $2, $3, $4)
         on conflict (product_id, service_id) do update set route = excluded.route",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(service_id)
    .bind(route)
    .execute(pool)
    .await?;
    Ok(())
}

/// Saves the «Событие VK» (`None` clears it).
pub async fn set_event(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    service_id: &str,
    event: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_services (product_id, project_id, service_id, event) values ($1, $2, $3, $4)
         on conflict (product_id, service_id) do update set event = excluded.event",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(service_id)
    .bind(event)
    .execute(pool)
    .await?;
    Ok(())
}

/// Saves «Работает» / «Не работает» with its context.
pub async fn set_outcome(
    pool: &PgPool,
    project_id: Uuid,
    product_id: Uuid,
    service_id: &str,
    outcome: &str,
    context: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into product_services (product_id, project_id, service_id, outcome, outcome_context, outcome_at)
         values ($1, $2, $3, $4, $5, now())
         on conflict (product_id, service_id) do update
           set outcome = excluded.outcome, outcome_context = excluded.outcome_context, outcome_at = now()",
    )
    .bind(product_id)
    .bind(project_id)
    .bind(service_id)
    .bind(outcome)
    .bind(context)
    .execute(pool)
    .await?;
    Ok(())
}

/// Every product of the project with its «Куда ведёт трафик» (empty = not chosen), in catalog order: the pixel of
/// the «VK» group is not needed when none leads to the site.
pub async fn routes(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select p.id, coalesce(s.route, '') from products p
           left join product_services s on s.product_id = p.id and s.service_id = 'product-landing'
          where p.project_id = $1 and {} order by p.created_at, p.id",
        project_access("p.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}
