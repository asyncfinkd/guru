//! Associations between prepared Gate 3 ads and a confirmed Direct registry entry.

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
}

pub async fn list(pool: &PgPool, scope: Scope) -> Result<Vec<Link>, sqlx::Error> {
    sqlx::query_as(
        "select local_ad, page_key, page_url, account_id, campaign_id, external_group, external_ad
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
             external_ad = excluded.external_ad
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
