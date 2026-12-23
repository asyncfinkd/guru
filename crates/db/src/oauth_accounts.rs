//! Yandex OAuth grants of a project and the started authorizations (docs/integrations/yandex.md). Token columns
//! hold sealed bytes only; sealing and opening happen in the HTTP layer with the server key. Reads are scoped by
//! membership; writes run after the route checked access (`require_project`) or on a row it already read.

use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

#[derive(Debug, Clone, FromRow)]
pub struct Account {
    pub id: Uuid,
    pub project_id: Uuid,
    pub source: String,
    pub connected_by: Option<Uuid>,
    pub client_id: String,
    pub account_id: String,
    pub login: String,
    pub role: String,
    pub representative: String,
    pub scopes: String,
    pub access_token: Vec<u8>,
    pub refresh_token: Vec<u8>,
    pub expires_at: DateTime<Utc>,
    pub status: String,
    pub resource_id: Option<String>,
    pub resource_name: Option<String>,
    pub resource_owner: Option<String>,
    pub resource_target: Option<String>,
    pub access: Option<String>,
    pub checked_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub updated_at: DateTime<Utc>,
    /// Direct: the advertiser login the user named (empty = the token's own account or the campaign registry).
    pub direct_advertiser: String,
    /// Direct: the `Client-Login` of the bound advertiser (none = the token's own account).
    pub resource_client_login: Option<String>,
    /// Direct: the project campaigns proven by their ad URLs.
    pub resource_campaigns: Vec<String>,
    /// Direct: result of the last successful campaign read for the current binding.
    pub direct_campaign_status: Option<Json<serde_json::Value>>,
}

const COLUMNS: &str = "a.id, a.project_id, a.source, a.connected_by, a.client_id, a.account_id, a.login, a.role, a.representative,
    a.scopes, a.access_token, a.refresh_token, a.expires_at, a.status, a.resource_id, a.resource_name,
    a.resource_owner, a.resource_target, a.access, a.checked_at, a.last_error, a.updated_at, a.direct_advertiser,
    a.resource_client_login, a.resource_campaigns, a.direct_campaign_status";

/// A new grant to store (sealed tokens prepared for `id`).
#[derive(Debug, Clone)]
pub struct NewGrant<'a> {
    pub id: Uuid,
    pub project_id: Uuid,
    pub source: &'a str,
    pub connected_by: Uuid,
    pub client_id: &'a str,
    pub account_id: &'a str,
    pub login: &'a str,
    pub role: &'a str,
    pub representative: &'a str,
    pub scopes: &'a str,
    pub access_token: &'a [u8],
    pub refresh_token: &'a [u8],
    pub expires_at: DateTime<Utc>,
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<Account>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from oauth_accounts a where a.project_id = $1 and {} order by a.source",
        project_access("a.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn get(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    source: &str,
) -> Result<Option<Account>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {COLUMNS} from oauth_accounts a where a.project_id = $1 and a.source = $2 and {}",
        project_access("a.project_id", "$3")
    )))
    .bind(project_id)
    .bind(source)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// Replaces the project's grant for the source: a new authorization starts unbound; the named Direct advertiser
/// is kept.
pub async fn replace(pool: &PgPool, g: &NewGrant<'_>) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    let advertiser: Option<String> = sqlx::query_scalar(
        "delete from oauth_accounts where project_id = $1 and source = $2 returning direct_advertiser",
    )
    .bind(g.project_id)
    .bind(g.source)
    .fetch_optional(&mut *tx)
    .await?;
    sqlx::query(
        "insert into oauth_accounts (id, project_id, source, connected_by, client_id, account_id, login, role,
            representative, scopes, access_token, refresh_token, expires_at, direct_advertiser)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
    )
    .bind(g.id)
    .bind(g.project_id)
    .bind(g.source)
    .bind(g.connected_by)
    .bind(g.client_id)
    .bind(g.account_id)
    .bind(g.login)
    .bind(g.role)
    .bind(g.representative)
    .bind(g.scopes)
    .bind(g.access_token)
    .bind(g.refresh_token)
    .bind(g.expires_at)
    .bind(advertiser.unwrap_or_default())
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

/// Stores refreshed tokens of a grant.
pub async fn update_tokens(
    pool: &PgPool,
    id: Uuid,
    access_token: &[u8],
    refresh_token: &[u8],
    expires_at: DateTime<Utc>,
    scopes: &str,
    expected_binding: Option<(&str, &str)>,
) -> Result<bool, sqlx::Error> {
    let (resource, target) = expected_binding.map_or((None, None), |(resource, target)| {
        (Some(resource), Some(target))
    });
    let result = sqlx::query(
        "update oauth_accounts set access_token = $2, refresh_token = $3, expires_at = $4, scopes = $5,
            status = 'authorized', updated_at = now() where id = $1
            and ($6::text is null or (resource_id = $6 and resource_target = $7))",
    )
    .bind(id)
    .bind(access_token)
    .bind(refresh_token)
    .bind(expires_at)
    .bind(scopes)
    .bind(resource)
    .bind(target)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Yandex refused the grant: «Авторизовать заново».
pub async fn mark_reauthorize(pool: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update oauth_accounts set status = 'reauthorize', last_error = 'authorization_revoked', updated_at = now()
         where id = $1",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

/// A campaign and its actual destinations and placements read during Direct discovery.
#[derive(Debug, Clone)]
pub struct DirectRegistryCandidate {
    pub external_id: String,
    pub name: String,
    pub kind: String,
    pub placements: Vec<String>,
    pub urls: Vec<String>,
    pub groups: u64,
    pub ads: u64,
}

/// A confirmed project resource to bind.
#[derive(Debug, Clone, Default)]
pub struct Binding<'a> {
    pub resource_id: &'a str,
    pub name: &'a str,
    pub owner: &'a str,
    pub target: &'a str,
    /// Direct: the `Client-Login` to send (none = own account).
    pub client_login: Option<&'a str>,
    /// Direct: the proven project campaigns.
    pub campaigns: &'a [String],
    pub direct_campaign_status: Option<&'a serde_json::Value>,
    pub direct_registry: &'a [DirectRegistryCandidate],
}

/// Binds the confirmed project resource; access is confirmed now.
pub async fn bind_resource(pool: &PgPool, id: Uuid, b: &Binding<'_>) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    let bound: Option<(Uuid, String)> = sqlx::query_as(
        "update oauth_accounts set resource_id = $2, resource_name = $3, resource_owner = $4, resource_target = $5,
            resource_client_login = $6, resource_campaigns = $7, direct_campaign_status = $8,
            access = 'available', checked_at = now(),
            last_error = null, updated_at = now() where id = $1 returning project_id, source",
    )
    .bind(id)
    .bind(b.resource_id)
    .bind(b.name)
    .bind(b.owner)
    .bind(b.target)
    .bind(b.client_login)
    .bind(b.campaigns)
    .bind(b.direct_campaign_status.map(Json))
    .fetch_optional(&mut *tx)
    .await?;
    if let Some((project, source)) = bound
        && source == "direct"
    {
        sqlx::query("update evaluation_campaigns set direct_inventory = null where project_id = $1 and direct_inventory is not null")
            .bind(project).execute(&mut *tx).await?;
        for candidate in b.direct_registry {
            let Some(tool) = candidate.placements.first() else {
                continue;
            };
            let inventory = crate::evaluation::DirectInventory {
                grant_id: id,
                resource_id: b.resource_id.to_owned(),
                site: b.target.to_owned(),
                checked_at: Utc::now(),
                placements: candidate.placements.clone(),
                urls: candidate.urls.clone(),
                groups: candidate.groups,
                ads: candidate.ads,
            };
            // Prefer a previous import that names this exact advertiser. Preserve its ID, attribution and reports.
            let existing: Option<Uuid> = sqlx::query_scalar(
                "select id from evaluation_campaigns where project_id = $1 and family = 'yandex_direct'
                    and external_id = $2 and (lower(account_id) = lower($3) or account_id = $4)
                    order by (account_id = $3) desc, inventory_only, created_at limit 1",
            ).bind(project).bind(&candidate.external_id).bind(b.owner).bind(b.resource_id)
                .fetch_optional(&mut *tx).await?;
            if let Some(existing) = existing {
                sqlx::query("update evaluation_campaigns set direct_inventory = $2 where id = $1")
                    .bind(existing)
                    .bind(Json(&inventory))
                    .execute(&mut *tx)
                    .await?;
            } else {
                sqlx::query(
                    "insert into evaluation_campaigns (id, project_id, tool, family, account_id, external_id, name,
                         campaign_type, inventory_only, direct_inventory)
                     values ($1,$2,$3,'yandex_direct',$4,$5,$6,$7,true,$8)
                     on conflict (project_id, family, account_id, external_id) do update
                     set direct_inventory = excluded.direct_inventory",
                ).bind(crate::new_id()).bind(project).bind(tool).bind(b.owner).bind(&candidate.external_id)
                    .bind(&candidate.name).bind(&candidate.kind).bind(Json(&inventory)).execute(&mut *tx).await?;
            }
        }
    }
    tx.commit().await
}

/// Direct: stores the advertiser login the user named (empty clears it) and drops the binding, which the next
/// discovery finds again for that advertiser.
pub async fn set_direct_advertiser(
    pool: &PgPool,
    id: Uuid,
    advertiser: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update oauth_accounts set direct_advertiser = $2, resource_id = null, resource_name = null,
            resource_owner = null, resource_target = null, resource_client_login = null, resource_campaigns = '{}',
            direct_campaign_status = null,
            access = null, updated_at = now() where id = $1 and direct_advertiser is distinct from $2",
    )
    .bind(id)
    .bind(advertiser)
    .execute(pool)
    .await?;
    Ok(())
}

/// Direct campaigns of the Gate 4 campaign registry (legacy `guruPassportDirectInputs`): (account, campaign id)
/// of the `yandex_direct` family with a numeric id.
pub async fn direct_registry(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select lower(c.account_id), c.external_id from evaluation_campaigns c
         where c.project_id = $1 and c.family = 'yandex_direct' and not c.inventory_only and c.external_id ~ '^[1-9][0-9]{{0,19}}$'
           and c.account_id <> '' and {}
         order by 1, 2",
        project_access("c.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Records the result of a check: `access` changes only when the check decided it; `error` replaces the last one.
pub async fn note_check(
    pool: &PgPool,
    id: Uuid,
    access: Option<&str>,
    error: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update oauth_accounts set access = coalesce($2, access), last_error = $3, checked_at = now(),
            updated_at = now() where id = $1",
    )
    .bind(id)
    .bind(access)
    .bind(error)
    .execute(pool)
    .await?;
    Ok(())
}

/// Removes the grant; returns it so the caller can revoke the token at Yandex.
pub async fn delete(
    pool: &PgPool,
    project_id: Uuid,
    source: &str,
) -> Result<Option<Account>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "delete from oauth_accounts a where a.project_id = $1 and a.source = $2 returning {COLUMNS}"
    )))
    .bind(project_id)
    .bind(source)
    .fetch_optional(pool)
    .await
}

#[derive(Debug, Clone, FromRow)]
pub struct State {
    pub binding_hash: Vec<u8>,
    pub project_id: Uuid,
    pub user_id: Uuid,
    pub source: String,
    pub code_verifier: String,
    pub frontend_origin: Option<String>,
    pub upgrade_grant_id: Option<Uuid>,
    pub upgrade_resource_id: Option<String>,
    pub upgrade_target: Option<String>,
    pub expires_at: DateTime<Utc>,
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_state(
    pool: &PgPool,
    state_hash: &[u8],
    binding_hash: &[u8],
    project_id: Uuid,
    user_id: Uuid,
    source: &str,
    code_verifier: &str,
    frontend_origin: Option<&str>,
    upgrade: Option<(Uuid, &str, &str)>,
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    let (grant, resource, target) = upgrade
        .map_or((None, None, None), |(grant, resource, target)| {
            (Some(grant), Some(resource), Some(target))
        });
    sqlx::query(
        "insert into oauth_states (state_hash, binding_hash, project_id, user_id, source, code_verifier,
          frontend_origin, upgrade_grant_id, upgrade_resource_id, upgrade_target, expires_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(state_hash)
    .bind(binding_hash)
    .bind(project_id)
    .bind(user_id)
    .bind(source)
    .bind(code_verifier)
    .bind(frontend_origin)
    .bind(grant)
    .bind(resource)
    .bind(target)
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(())
}

/// Takes a state once: it is deleted whether or not it is still valid.
pub async fn take_state(pool: &PgPool, state_hash: &[u8]) -> Result<Option<State>, sqlx::Error> {
    sqlx::query_as(
        "delete from oauth_states where state_hash = $1
         returning binding_hash, project_id, user_id, source, code_verifier, frontend_origin, upgrade_grant_id, upgrade_resource_id, upgrade_target, expires_at",
    )
    .bind(state_hash)
    .fetch_optional(pool)
    .await
}

/// Started authorizations of a user that are still open (limits parallel attempts).
pub async fn open_states(pool: &PgPool, user_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "select count(*) from oauth_states where user_id = $1 and expires_at > now()",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
}

pub async fn delete_expired_states(pool: &PgPool) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query("delete from oauth_states where expires_at <= now()")
            .execute(pool)
            .await?
            .rows_affected(),
    )
}
