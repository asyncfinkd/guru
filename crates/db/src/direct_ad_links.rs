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

pub async fn save(pool: &PgPool, scope: Scope, link: &Link) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if scope.placement == "yandex_rsya" {
        sqlx::query("select pg_advisory_xact_lock(hashtextextended('rsya-link:' || $1::uuid, 0))")
            .bind(scope.project)
            .execute(&mut *tx)
            .await?;
        let assigned: bool = sqlx::query_scalar(
            "select exists (
                select from direct_ad_links l
                where l.project_id = $1 and l.placement = $2 and l.group_id <> $3
                  and lower(l.account_id) = lower($4) and l.campaign_id = $5 and l.external_group = $6
                  and (exists (select from product_rsya_groups g
                               where g.project_id = l.project_id and g.product_id = l.product_id and g.id = l.group_id)
                    or exists (select from company_rsya_groups g
                               where l.product_id is null and g.project_id = l.project_id and g.id = l.group_id
                                 and g.page_key = l.page_key))
            )",
        )
        .bind(scope.project)
        .bind(scope.placement)
        .bind(scope.group)
        .bind(&link.account_id)
        .bind(link.campaign_id)
        .bind(&link.external_group)
        .fetch_one(&mut *tx)
        .await?;
        if assigned {
            return Ok(false);
        }
    }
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
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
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

#[derive(FromRow)]
pub struct SearchGroupObservation {
    pub account_id: String,
    pub campaign_id: Uuid,
    pub external_group: String,
    pub page_key: String,
    pub page_url: String,
    pub attempted_at: DateTime<Utc>,
    pub observed_at: Option<DateTime<Utc>>,
    pub snapshot: Option<sqlx::types::Json<serde_json::Value>>,
}

pub async fn search_groups(
    pool: &PgPool,
    scope: Scope,
) -> Result<Vec<SearchGroupObservation>, sqlx::Error> {
    sqlx::query_as(
        "select account_id, campaign_id, external_group, page_key, page_url,
                attempted_at, observed_at, snapshot
           from direct_search_group_observations where project_id = $1 and group_id = $2
            and product_id is not distinct from $3
          order by campaign_id, external_group",
    )
    .bind(scope.project)
    .bind(scope.group)
    .bind(scope.product)
    .fetch_all(pool)
    .await
}

/// Keep the last successful observation after an error for the same association.
pub async fn observe_search_group(
    pool: &PgPool,
    scope: Scope,
    link: &Link,
    attempt: DateTime<Utc>,
    snapshot: Option<&serde_json::Value>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into direct_search_group_observations as old
           (project_id, product_id, group_id, account_id, campaign_id, external_group,
            page_key, page_url, attempted_at, observed_at, snapshot)
         select $1, $2, $3, $4, $5, $6, $7, $8, $9, case when $10::jsonb is not null then $9 end, $10
          where exists (select from direct_ad_links l
                         where l.project_id = $1 and l.product_id is not distinct from $2
                           and l.group_id = $3 and l.account_id = $4 and l.campaign_id = $5
                           and l.external_group = $6 and l.page_key = $7 and l.page_url = $8
                           and l.placement = 'yandex_search')
         on conflict (project_id, group_id, account_id, campaign_id, external_group)
         do update set attempted_at = excluded.attempted_at, page_key = excluded.page_key,
            page_url = excluded.page_url,
            observed_at = case
                when excluded.observed_at is not null then excluded.observed_at
                when old.page_key = excluded.page_key and old.page_url = excluded.page_url
                then old.observed_at end,
            snapshot = case
                when excluded.snapshot is not null then excluded.snapshot
                when old.page_key = excluded.page_key and old.page_url = excluded.page_url
                then old.snapshot end
          where old.product_id is not distinct from excluded.product_id
            and old.attempted_at < excluded.attempted_at",
    )
    .bind(scope.project)
    .bind(scope.product)
    .bind(scope.group)
    .bind(&link.account_id)
    .bind(link.campaign_id)
    .bind(&link.external_group)
    .bind(&link.page_key)
    .bind(&link.page_url)
    .bind(attempt)
    .bind(snapshot.map(sqlx::types::Json))
    .execute(pool)
    .await?;
    Ok(())
}
