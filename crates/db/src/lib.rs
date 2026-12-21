//! Database access. Every query scopes by organization membership where tenancy applies.

pub mod audience;
pub mod brand;
pub mod calendar;
pub mod catalog;
pub mod company_launch;
pub mod company_page_traffic;
pub mod company_rsya;
pub mod company_search;
pub mod comparison;
pub mod content_plan;
pub mod customer_lifecycle;
pub mod demand;
pub mod direct_ad_links;
pub mod evaluation;
pub mod evaluation_business;
pub mod evaluation_landings;
pub mod evaluation_plans;
pub mod export;
pub mod forecast_confirmations;
pub mod forecast_learning;
pub mod forecast_periods;
pub mod goals;
pub mod implementation_blog;
pub mod implementation_creative;
pub mod implementation_message;
pub mod implementation_tools;
pub mod jobs;
pub mod journal;
pub mod jtbd;
pub mod keywords;
pub mod legal_page_checks;
pub mod market_assessments;
pub mod marketing;
pub mod metrika_company;
pub mod oauth_accounts;
pub mod offers;
pub mod passport_facts;
pub mod passport_periods;
pub mod positioning;
pub mod product_comparison;
pub mod product_demand;
pub mod product_description;
pub mod product_goal;
pub mod product_offers;
pub mod product_paid_plan;
pub mod product_rsya;
pub mod product_search;
pub mod product_selection;
pub mod product_services;
pub mod product_strategy;
pub mod product_vk;
pub mod product_yandex;
pub mod profiles;
pub mod projects;
pub mod published_content;
pub mod report_checkpoints;
pub mod report_events;
pub mod segments;
pub mod sessions;
pub mod site_audit;
pub mod site_audit_categories;
pub mod site_audit_landing;
pub mod site_checks;
pub mod site_images;
pub mod site_product_pages;
pub mod site_semantics;
pub mod site_service_pages;
pub mod site_tilda;
pub mod traffic_layouts;
pub mod traffic_services;
pub mod unit_economics;
pub mod users;
pub mod usp;
pub mod vk_company;
pub mod webmaster_checks;
pub mod webmaster_recrawls;

use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::Duration;

pub use sqlx::PgPool as Pool;

/// Migrations embedded from `db/migrations` at compile time.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../db/migrations");

pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await
}

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    MIGRATOR.run(pool).await
}

/// True when the error is a unique-constraint violation on the given constraint/index.
pub fn is_unique_violation(err: &sqlx::Error, constraint: &str) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") && db.constraint() == Some(constraint))
}

/// SQL predicate: the user `$user` is an admin, or a member of the organization owning project `$project`.
pub(crate) fn project_access(project: &str, user: &str) -> String {
    format!(
        "({admin} or exists (select 1 from projects ap join memberships am on am.organization_id = ap.organization_id
                  where ap.id = {project} and am.user_id = {user}))",
        admin = is_admin(user)
    )
}

/// SQL predicate: the user `$user` has the `admin` role (sees every project).
pub(crate) fn is_admin(user: &str) -> String {
    format!("exists (select 1 from users au where au.id = {user} and au.role = 'admin')")
}

/// SQL predicate: project `p` is visible to `$user` (admin, or member of its organization).
pub(crate) fn project_visible(user: &str) -> String {
    format!(
        "({admin} or exists (select 1 from memberships vm where vm.organization_id = p.organization_id and vm.user_id = {user}))",
        admin = is_admin(user)
    )
}

pub fn new_id() -> uuid::Uuid {
    uuid::Uuid::now_v7()
}
