//! Associations between prepared Gate 3 ads and a confirmed Direct registry entry.

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Clone, Copy)]
pub struct Scope {
    pub project: Uuid,
    pub product: Option<Uuid>,
    pub placement: &'static str,
    pub group: Uuid,
}

#[derive(FromRow)]
pub struct Link {
    pub local_ad: String,
    pub page_key: String,
    pub page_url: String,
    pub account_id: String,
    pub campaign_id: Uuid,
    pub external_group: String,
    pub external_ad: String,
    #[sqlx(flatten)]
    pub observation: Observation,
}

#[derive(Default, FromRow)]
pub struct Observation {
    pub observed_at: Option<DateTime<Utc>>,
    pub observed_issue: Option<String>,
    pub observed_title: Option<String>,
    pub observed_text: Option<String>,
    pub observed_href: Option<String>,
}

pub async fn list(pool: &PgPool, scope: Scope) -> Result<Vec<Link>, sqlx::Error> {
    sqlx::query_as(
        "select local_ad, page_key, page_url, account_id, campaign_id, external_group, external_ad,
                observed_at, observed_issue, observed_title, observed_text, observed_href
           from direct_ad_links where project_id = $1 and placement = $2 and group_id = $3
            and product_id is not distinct from $4",
    )
    .bind(scope.project)
    .bind(scope.placement)
    .bind(scope.group)
    .bind(scope.product)
    .fetch_all(pool)
    .await
}

pub async fn save(pool: &PgPool, scope: Scope, link: &Link) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into direct_ad_links
           (project_id, product_id, placement, group_id, local_ad, page_key, page_url,
            account_id, campaign_id, external_group, external_ad)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         on conflict (project_id, placement, group_id, local_ad) do update
         set page_key = excluded.page_key, page_url = excluded.page_url, account_id = excluded.account_id,
             campaign_id = excluded.campaign_id, external_group = excluded.external_group,
             external_ad = excluded.external_ad,
             observed_at = case
                 when (direct_ad_links.page_key, direct_ad_links.page_url, direct_ad_links.account_id,
                       direct_ad_links.campaign_id, direct_ad_links.external_group, direct_ad_links.external_ad)
                    = (excluded.page_key, excluded.page_url, excluded.account_id,
                       excluded.campaign_id, excluded.external_group, excluded.external_ad)
                 then direct_ad_links.observed_at
             end
         where direct_ad_links.product_id is not distinct from excluded.product_id",
    )
    .bind(scope.project)
    .bind(scope.product)
    .bind(scope.placement)
    .bind(scope.group)
    .bind(&link.local_ad)
    .bind(&link.page_key)
    .bind(&link.page_url)
    .bind(&link.account_id)
    .bind(link.campaign_id)
    .bind(&link.external_group)
    .bind(&link.external_ad)
    .execute(pool)
    .await?;
    Ok(())
}

/// Apply a refresh only to the same association and keep the latest attempt.
pub async fn observe(pool: &PgPool, scope: Scope, link: &Link) -> Result<(), sqlx::Error> {
    let source = &link.observation;
    sqlx::query(
        "update direct_ad_links
            set observed_at = $12, observed_issue = $13, observed_title = $14,
                observed_text = $15, observed_href = $16
          where project_id = $1 and placement = $2 and group_id = $3
            and product_id is not distinct from $4 and local_ad = $5
            and page_key = $6 and page_url = $7 and account_id = $8
            and campaign_id = $9 and external_group = $10 and external_ad = $11
            and (observed_at is null or observed_at < $12)",
    )
    .bind(scope.project)
    .bind(scope.placement)
    .bind(scope.group)
    .bind(scope.product)
    .bind(&link.local_ad)
    .bind(&link.page_key)
    .bind(&link.page_url)
    .bind(&link.account_id)
    .bind(link.campaign_id)
    .bind(&link.external_group)
    .bind(&link.external_ad)
    .bind(source.observed_at)
    .bind(&source.observed_issue)
    .bind(&source.observed_title)
    .bind(&source.observed_text)
    .bind(&source.observed_href)
    .execute(pool)
    .await?;
    Ok(())
}
