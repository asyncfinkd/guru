//! Append-only landing confirmations on a Direct registry campaign.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct Confirmation {
    pub id: Uuid,
    pub entity_kind: String,
    pub entity_id: String,
    pub page_key: String,
    pub page_url: String,
    pub product_id: Option<Uuid>,
    pub confirmed_url: String,
    pub confirmed_at: DateTime<Utc>,
    pub effective_from: Option<NaiveDate>,
}

pub async fn history(
    pool: &PgPool,
    project: Uuid,
    campaign: Uuid,
    placement: &str,
) -> Result<Vec<Confirmation>, sqlx::Error> {
    sqlx::query_as(
        "select l.id, l.entity_kind, l.entity_id, l.page_key, l.page_url, l.product_id,
                l.confirmed_url, l.confirmed_at, l.effective_from
           from evaluation_campaign_landings l join evaluation_campaigns c on c.id = l.campaign_id
          where c.project_id = $1 and c.id = $2 and l.placement = $3
          order by l.confirmed_at desc, l.id desc",
    )
    .bind(project)
    .bind(campaign)
    .bind(placement)
    .fetch_all(pool)
    .await
}

#[derive(FromRow)]
struct CampaignConfirmation {
    campaign_id: Uuid,
    placement: String,
    #[sqlx(flatten)]
    confirmation: Confirmation,
}

pub async fn placement_history(
    pool: &PgPool,
    project: Uuid,
    placement: &str,
) -> Result<BTreeMap<Uuid, Vec<Confirmation>>, sqlx::Error> {
    let rows = sqlx::query_as::<_, CampaignConfirmation>(
        "select l.campaign_id, l.placement, l.id, l.entity_kind, l.entity_id,
                l.page_key, l.page_url, l.product_id, l.confirmed_url, l.confirmed_at, l.effective_from
           from evaluation_campaign_landings l join evaluation_campaigns c on c.id = l.campaign_id
          where c.project_id = $1 and c.family = 'yandex_direct' and l.placement = $2
          order by l.confirmed_at desc, l.id desc",
    )
    .bind(project)
    .bind(placement)
    .fetch_all(pool)
    .await?;
    let mut history: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for row in rows {
        history
            .entry(row.campaign_id)
            .or_default()
            .push(row.confirmation);
    }
    Ok(history)
}

/// Include other destinations for a candidate placement so a later reassignment
/// can end the selected product's historical link.
pub async fn product_history(
    pool: &PgPool,
    project: Uuid,
    product: Uuid,
) -> Result<BTreeMap<(Uuid, String), Vec<Confirmation>>, sqlx::Error> {
    let rows = sqlx::query_as::<_, CampaignConfirmation>(
        "select l.campaign_id, l.placement, l.id, l.entity_kind, l.entity_id,
                l.page_key, l.page_url, l.product_id, l.confirmed_url, l.confirmed_at, l.effective_from
           from evaluation_campaign_landings l join evaluation_campaigns c on c.id = l.campaign_id
          where c.project_id = $1 and c.family = 'yandex_direct'
            and exists (select from evaluation_campaign_landings p
                         where p.campaign_id = l.campaign_id and p.placement = l.placement
                           and p.product_id = $2)
          order by l.confirmed_at desc, l.id desc",
    )
    .bind(project)
    .bind(product)
    .fetch_all(pool)
    .await?;
    let mut history: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for row in rows {
        history
            .entry((row.campaign_id, row.placement))
            .or_default()
            .push(row.confirmation);
    }
    Ok(history)
}

/// Direct campaigns explicitly assigned to this product or confirmed for its current page.
pub async fn direct_for_product(
    pool: &PgPool,
    project: Uuid,
    product: Uuid,
    page: Option<&str>,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    sqlx::query_as(
        "select c.account_id, c.external_id
           from evaluation_campaigns c
          where c.project_id=$1 and c.family='yandex_direct'
            and (c.product_id=$2 or exists (
               select 1 from (
                 select distinct on (placement, entity_kind, entity_id) product_id, page_url
                   from evaluation_campaign_landings
                  where campaign_id=c.id
                  order by placement, entity_kind, entity_id, confirmed_at desc, id desc
               ) current_page where current_page.product_id=$2 and current_page.page_url=$3
            ))
          order by c.external_id, c.account_id",
    )
    .bind(project)
    .bind(product)
    .bind(page)
    .fetch_all(pool)
    .await
}

/// Campaign context explicitly confirmed for the current company page.
pub async fn direct_for_company_page(
    pool: &PgPool,
    project: Uuid,
    page_key: &str,
    page_url: &str,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    sqlx::query_as(
        "select c.account_id, c.external_id
           from evaluation_campaigns c
          where c.project_id = $1 and c.family = 'yandex_direct'
            and exists (
                select 1 from (
                    select distinct on (placement, entity_kind, entity_id) product_id, page_key, page_url
                      from evaluation_campaign_landings
                     where campaign_id = c.id
                       and (effective_from is null or effective_from <= (now() at time zone 'Europe/Moscow')::date)
                     order by placement, entity_kind, entity_id, confirmed_at desc, id desc
                ) current_page
                where current_page.product_id is null and current_page.page_key = $2
                  and current_page.page_url = $3
            )
          order by c.external_id, c.account_id",
    )
    .bind(project)
    .bind(page_key)
    .bind(page_url)
    .fetch_all(pool)
    .await
}

pub struct Confirm<'a> {
    pub placement: &'a str,
    pub entity_kind: &'a str,
    pub entity_id: &'a str,
    pub page_key: &'a str,
    pub page_url: &'a str,
    pub product_id: Option<Uuid>,
    pub confirmed_url: &'a str,
    /// Lower-priority group (for an ad) or ads (for a group) whose historical attribution could overlap.
    pub parent_group: &'a str,
    pub child_ads: &'a [String],
}

pub async fn confirm(
    pool: &PgPool,
    project: Uuid,
    campaign: Uuid,
    input: Confirm<'_>,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let row = sqlx::query_scalar::<_, Uuid>(
        "select id from evaluation_campaigns where project_id = $1 and id = $2
            and family = 'yandex_direct' for update",
    )
    .bind(project)
    .bind(campaign)
    .fetch_optional(&mut *tx)
    .await?;
    if row.is_none() {
        return Ok(false);
    }
    let previous: Option<(String, String, String)> = sqlx::query_as(
        "select page_key, page_url, confirmed_url from evaluation_campaign_landings
          where campaign_id = $1 and placement = $2 and entity_kind = $3 and entity_id = $4
          order by confirmed_at desc, id desc limit 1",
    )
    .bind(campaign)
    .bind(input.placement)
    .bind(input.entity_kind)
    .bind(input.entity_id)
    .fetch_optional(&mut *tx)
    .await?;
    if previous.as_ref().is_some_and(|(key, page, url)| {
        key == input.page_key && page == input.page_url && url == input.confirmed_url
    }) {
        return Ok(true);
    }
    // First independent confirmation can apply to imported detail. A reassignment only applies
    // to the next full Moscow reporting day, even when an older report is uploaded again.
    sqlx::query(
        "insert into evaluation_campaign_landings
             (id, campaign_id, placement, entity_kind, entity_id, page_key, page_url, product_id, confirmed_url, effective_from)
         values ($1,$2,$3,$4,$5,$6,$7,$8,$9,
            case when $10 or exists (
                select from evaluation_campaign_landings
                 where campaign_id = $2 and placement = $3 and
                    (($11 <> '' and entity_kind = 'group' and entity_id = $11) or
                     (entity_kind = 'ad' and entity_id = any($12)))
            ) then (clock_timestamp() at time zone 'Europe/Moscow')::date + 1 end)",
    )
    .bind(crate::new_id())
    .bind(campaign)
    .bind(input.placement)
    .bind(input.entity_kind)
    .bind(input.entity_id)
    .bind(input.page_key)
    .bind(input.page_url)
    .bind(input.product_id)
    .bind(input.confirmed_url)
    .bind(previous.is_some())
    .bind(input.parent_group)
    .bind(input.child_ads)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}
