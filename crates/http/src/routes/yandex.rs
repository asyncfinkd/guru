//! Passport «Подключение источников данных» (docs/integrations/yandex.md): Yandex OAuth (PKCE, state bound to a
//! cookie for 10 minutes, scope check), sealed token storage, resource discovery and binding, the access check,
//! disconnect, and the Webmaster summary read. Report imports into Gate 4 tables are not done here: the stored grant
//! and [`fresh_access`] are the hook for a later API import job.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use chrono::{DateTime, Duration, Utc};
use guru_db::oauth_accounts::{self as db, Account};
use guru_domain::yandex::{self as domain, AccountFacts, ConnectionState, GuideNote, Source};
use guru_integrations::secrets::{TokenCipher, aad};
use guru_integrations::yandex::direct::Campaign;
use guru_integrations::yandex::oauth::{Pkce, digest, random_token};
use guru_integrations::yandex::webmaster::HostSummary;
use guru_integrations::yandex::{YandexError, YandexResult};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::{company_site, metrika_fields};

/// The redirect URI path; `YANDEX_REDIRECT_URI` must point here.
pub const CALLBACK_PATH: &str = "/api/integrations/yandex/callback";
const COOKIE_PREFIX: &str = "guru_yandex_oauth_";
const STATE_MINUTES: i64 = 10;
const OPEN_STATES: i64 = 20;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/projects/{id}/yandex", get(get_yandex_sources))
        .route(
            "/projects/{id}/yandex/{source}/connect",
            post(connect_yandex_source),
        )
        .route(
            "/projects/{id}/yandex/{source}/discover",
            post(discover_yandex_resource),
        )
        .route(
            "/projects/{id}/yandex/{source}/resource",
            put(bind_yandex_resource),
        )
        .route(
            "/projects/{id}/yandex/{source}/check",
            post(check_yandex_access),
        )
        .route(
            "/projects/{id}/yandex/{source}",
            delete(disconnect_yandex_source),
        )
        .route(
            "/projects/{id}/yandex/webmaster/summary",
            get(get_webmaster_summary),
        )
        .route(
            "/projects/{id}/yandex/direct/advertiser",
            put(set_direct_advertiser),
        )
        .route("/integrations/yandex/callback", get(yandex_callback))
}

// ---------- views ----------

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = YandexAccount)]
pub struct AccountView {
    /// The Yandex login; empty when the API gave only an id (Webmaster).
    pub login: String,
    pub id: String,
    /// Direct: `CLIENT`, `AGENCY` or `SUBCLIENT`.
    pub role: String,
    /// Direct: the representative role of the login (`CHIEF`, …).
    pub representative: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[schema(as = YandexResource)]
pub struct ResourceView {
    /// Webmaster host id, Metrika counter id or Direct ClientId (int64 as a string).
    pub id: String,
    pub name: String,
    /// The owner login (Metrika) or the advertiser login (Direct).
    pub owner: String,
    pub site: String,
    /// Direct: the `Client-Login` the API calls send for this advertiser; empty for the token's own account.
    pub client_login: String,
    /// Direct: the project campaigns proven by their ad URLs.
    pub campaigns: Vec<String>,
    /// Campaigns inspected but without a confirmed ad link to the current project domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unverified_campaign_count: Option<usize>,
    #[serde(skip)]
    campaign_status: Option<DirectCampaignSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct DirectCampaignSnapshot {
    pub checked_at: DateTime<Utc>,
    #[serde(default)]
    pub currency: Option<String>,
    pub campaigns: Vec<Campaign>,
    #[serde(default)]
    pub unverified_campaign_count: Option<usize>,
    #[serde(skip)]
    pub registry: Vec<db::DirectRegistryCandidate>,
}

impl ResourceView {
    fn plain(id: String, name: String, owner: String, site: String) -> Self {
        Self {
            id,
            name,
            owner,
            site,
            client_login: String::new(),
            campaigns: Vec::new(),
            unverified_campaign_count: None,
            campaign_status: None,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = YandexSourceView)]
pub struct SourceView {
    pub source: Source,
    pub state: ConnectionState,
    pub account: Option<AccountView>,
    /// Whether the stored Metrika OAuth grant includes the requested read scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrika_read_scope: Option<bool>,
    pub resource: Option<ResourceView>,
    /// `available` / `forbidden` from the last check of the bound resource.
    pub access: Option<String>,
    pub checked_at: Option<DateTime<Utc>>,
    /// The last failure code (legacy `GURU_PASSPORT_SOURCE_ACTIONS` key), shown as «Диагностика».
    pub error: Option<String>,
    pub note: GuideNote,
    /// Direct: the advertiser login the user named («Логин рекламодателя»); empty when none.
    pub advertiser: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DirectPassportStatus {
    Missing,
    Reauthorize,
    Unconfirmed,
    Denied,
    Confirmed,
    OtherUser,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectPassport {
    pub cabinet: DirectPassportStatus,
    pub personal: DirectPassportStatus,
    pub cabinet_id: Option<String>,
    pub checked_at: Option<DateTime<Utc>>,
    pub personal_role: Option<String>,
}

impl DirectPassport {
    fn from_source(source: SourceView, own_grant: bool) -> Self {
        use DirectPassportStatus::*;
        let cabinet_id = source.resource.map(|r| r.id).filter(|id| !id.is_empty());
        let checked = cabinet_id.is_some() && source.checked_at.is_some();
        let denied = checked
            && source.access.as_deref() == Some("forbidden")
            && source.error.as_deref().is_some_and(|code| {
                matches!(
                    code,
                    "permission_missing" | "direct_access_required" | "advertiser_not_delegated"
                )
            });
        let cabinet = match source.state {
            ConnectionState::NotConfigured | ConnectionState::NotConnected => Missing,
            ConnectionState::Reauthorize => Reauthorize,
            ConnectionState::Connected if checked && source.error.is_none() => Confirmed,
            _ if denied => Denied,
            _ => Unconfirmed,
        };
        let personal = if own_grant || matches!(cabinet, Missing | Reauthorize) {
            cabinet
        } else {
            OtherUser
        };
        let personal_role = if personal == Confirmed {
            source.account.and_then(|account| {
                [account.representative, account.role]
                    .into_iter()
                    .find(|role| !role.is_empty())
            })
        } else {
            None
        };
        Self {
            cabinet,
            personal,
            cabinet_id,
            checked_at: (cabinet == Confirmed)
                .then_some(source.checked_at)
                .flatten(),
            personal_role,
        }
    }
}

#[cfg(test)]
mod direct_passport_tests {
    use super::*;
    use DirectPassportStatus::*;

    fn cabinet() -> SourceView {
        SourceView {
            source: Source::Direct,
            state: ConnectionState::Connected,
            account: Some(AccountView {
                login: "representative".into(),
                id: "10".into(),
                role: "AGENCY".into(),
                representative: "READONLY".into(),
            }),
            metrika_read_scope: None,
            resource: Some(ResourceView::plain(
                "12".into(),
                String::new(),
                String::new(),
                "https://shop.ru".into(),
            )),
            access: Some("available".into()),
            checked_at: Some(Utc::now()),
            error: None,
            note: GuideNote::Confirmed,
            advertiser: String::new(),
        }
    }

    #[test]
    fn direct_passport_confirms_only_the_owner_of_the_grant() {
        let own = DirectPassport::from_source(cabinet(), true);
        assert_eq!((own.cabinet, own.personal), (Confirmed, Confirmed));
        assert_eq!(own.personal_role.as_deref(), Some("READONLY"));
        assert!(own.checked_at.is_some());
        let other = DirectPassport::from_source(cabinet(), false);
        assert_eq!((other.cabinet, other.personal), (Confirmed, OtherUser));
        assert!(other.personal_role.is_none());
    }

    #[test]
    fn direct_passport_distinguishes_denial_from_an_unconfirmed_cabinet() {
        let mut source = cabinet();
        source.state = ConnectionState::Authorized;
        source.access = Some("forbidden".into());
        source.error = Some("binding_mismatch".into());
        assert_eq!(
            DirectPassport::from_source(source, true).personal,
            Unconfirmed
        );

        let mut source = cabinet();
        source.state = ConnectionState::Authorized;
        source.access = Some("forbidden".into());
        source.error = Some("permission_missing".into());
        assert_eq!(DirectPassport::from_source(source, true).personal, Denied);

        let mut source = cabinet();
        source.state = ConnectionState::Reauthorize;
        assert_eq!(
            DirectPassport::from_source(source, true).personal,
            Reauthorize
        );
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = YandexSources)]
pub struct Sources {
    /// The project target `https://<host>/`; empty without a site («Укажите адрес сайта проекта.»).
    pub target: String,
    /// «ID счётчика» of Gate 2 «Яндекс Метрика · Компания».
    pub counter: String,
    pub sources: Vec<SourceView>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = YandexConnectStart)]
pub struct ConnectStart {
    /// The Yandex authorize URL to open.
    pub url: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = YandexDiscovery)]
pub struct Discovery {
    pub view: SourceView,
    /// Several project resources: «Выберите ресурс проекта». Empty when one was bound or none was found.
    pub options: Vec<ResourceView>,
    /// Why nothing was bound (`host_not_found`, `resource_mismatch`, `direct_cabinet_empty`, …).
    pub error: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[schema(as = YandexBindInput)]
pub struct BindInput {
    pub resource_id: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(as = YandexHostSummary)]
pub struct SummaryView {
    pub sqi: Option<u64>,
    pub searchable_pages: Option<u64>,
    pub excluded_pages: Option<u64>,
    pub fatal: Option<u64>,
    pub critical: Option<u64>,
    pub possible_problem: Option<u64>,
    pub recommendation: Option<u64>,
}

impl From<HostSummary> for SummaryView {
    fn from(s: HostSummary) -> Self {
        Self {
            sqi: s.sqi,
            searchable_pages: s.searchable_pages,
            excluded_pages: s.excluded_pages,
            fatal: s.fatal,
            critical: s.critical,
            possible_problem: s.possible_problem,
            recommendation: s.recommendation,
        }
    }
}

// ---------- helpers ----------

/// Provider failures as HTTP errors with the legacy code.
pub(crate) fn yerr(e: YandexError) -> ApiError {
    let status = match e {
        YandexError::NotConfigured | YandexError::CloudSetupRequired => {
            StatusCode::SERVICE_UNAVAILABLE
        }
        YandexError::RateLimit { .. }
        | YandexError::ReportPending { .. }
        | YandexError::RecrawlQuotaExceeded => StatusCode::TOO_MANY_REQUESTS,
        YandexError::ApiSchema
        | YandexError::ApiUnavailable
        | YandexError::NetworkUnavailable
        | YandexError::DirectRequestRejected
        | YandexError::ResponseTooLarge => StatusCode::BAD_GATEWAY,
        _ => StatusCode::CONFLICT,
    };
    ApiError::Yandex {
        status,
        code: e.code(),
        retry_after: e.retry_after(),
    }
}

fn code_error(status: StatusCode, code: &'static str) -> ApiError {
    ApiError::Yandex {
        status,
        code,
        retry_after: None,
    }
}

fn source_param(raw: &str, oauth_only: bool) -> ApiResult<Source> {
    match Source::parse(raw) {
        Some(Source::Wordstat) if oauth_only => Err(ApiError::NotFound),
        Some(s) => Ok(s),
        None => Err(ApiError::NotFound),
    }
}

fn cipher(state: &AppState) -> ApiResult<&TokenCipher> {
    state
        .integrations
        .token_cipher
        .as_ref()
        .ok_or_else(|| yerr(YandexError::NotConfigured))
}

fn configured(state: &AppState, source: Source) -> bool {
    let y = state.integrations.yandex.config();
    match source {
        Source::Wordstat => y.configured(source),
        s => y.configured(s) && state.integrations.token_cipher.is_some(),
    }
}

async fn target_of(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<Option<String>> {
    Ok(domain::target(&company_site(&state.pool, user, pid).await?))
}

fn counter_matches(account: &Account, expected_counter: Option<&str>) -> bool {
    account.source != Source::Metrika.key()
        || expected_counter
            .filter(|id| !id.is_empty())
            .is_none_or(|id| account.resource_id.as_deref() == Some(id))
}

fn view(
    state: &AppState,
    source: Source,
    acc: Option<&Account>,
    target: Option<&str>,
    expected_counter: Option<&str>,
) -> SourceView {
    let configured = configured(state, source);
    let mut cs = domain::connection_state(
        configured,
        acc.map(|a| AccountFacts {
            reauthorize: a.status == "reauthorize",
            resource_target: a
                .resource_target
                .as_deref()
                .filter(|_| counter_matches(a, expected_counter)),
            access_available: a.access.as_deref() == Some("available"),
        }),
        target,
    );
    if source == Source::Wordstat && configured {
        // A server key is an authorization, never a proof of access (legacy `guruPassportSourceModel`).
        cs = ConnectionState::Authorized;
    }
    let bound = acc.filter(|a| {
        a.resource_target.as_deref() == target
            && a.resource_id.is_some()
            && counter_matches(a, expected_counter)
    });
    let error = acc.and_then(|a| {
        a.last_error.clone().or_else(|| {
            (a.resource_id.is_some() && !counter_matches(a, expected_counter))
                .then(|| "binding_mismatch".to_owned())
        })
    });
    SourceView {
        source,
        state: cs,
        account: acc.map(|a| AccountView {
            login: a.login.clone(),
            id: a.account_id.clone(),
            role: a.role.clone(),
            representative: a.representative.clone(),
        }),
        metrika_read_scope: acc.filter(|_| source == Source::Metrika).map(|a| {
            a.scopes
                .split_whitespace()
                .any(|scope| scope == "metrika:read")
        }),
        resource: bound.map(|a| ResourceView {
            id: a.resource_id.clone().unwrap_or_default(),
            name: a.resource_name.clone().unwrap_or_default(),
            owner: a.resource_owner.clone().unwrap_or_default(),
            site: a.resource_target.clone().unwrap_or_default(),
            client_login: a.resource_client_login.clone().unwrap_or_default(),
            campaigns: a.resource_campaigns.clone(),
            unverified_campaign_count: a
                .direct_campaign_status
                .as_ref()
                .and_then(|snapshot| snapshot.0["unverified_campaign_count"].as_u64())
                .and_then(|count| usize::try_from(count).ok()),
            campaign_status: None,
        }),
        access: bound.and_then(|a| a.access.clone()),
        checked_at: acc.and_then(|a| a.checked_at),
        note: domain::guide_note(target, cs, error.as_deref()),
        error,
        advertiser: acc.map(|a| a.direct_advertiser.clone()).unwrap_or_default(),
    }
}

pub(crate) async fn account(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    source: Source,
) -> ApiResult<Account> {
    db::get(&state.pool, user.id, pid, source.key())
        .await?
        .ok_or_else(|| code_error(StatusCode::CONFLICT, "authorization_required"))
}

pub(crate) async fn reload_view(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    source: Source,
) -> ApiResult<SourceView> {
    let target = target_of(state, user, pid).await?;
    let acc = db::get(&state.pool, user.id, pid, source.key()).await?;
    let counter = if source == Source::Metrika {
        metrika_fields(&state.pool, user, pid).await?.counter_id
    } else {
        None
    };
    Ok(view(
        state,
        source,
        acc.as_ref(),
        target.as_deref(),
        counter.as_deref(),
    ))
}

pub(crate) async fn direct_passport(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    website: &str,
) -> ApiResult<DirectPassport> {
    let target = domain::target(website);
    let acc = db::get(&state.pool, user.id, pid, Source::Direct.key()).await?;
    let own_grant = acc.as_ref().and_then(|a| a.connected_by) == Some(user.id);
    let source = view(state, Source::Direct, acc.as_ref(), target.as_deref(), None);
    Ok(DirectPassport::from_source(source, own_grant))
}

/// A usable access token of the grant: refreshed when it expires within a minute (or when `force`), the new
/// tokens sealed again; a refused refresh marks the grant «Авторизовать заново». This is the hook a later import
/// job uses to read statistics with the project's grant.
pub(crate) async fn fresh_access(
    state: &AppState,
    acc: &Account,
    force: bool,
) -> ApiResult<String> {
    let cipher = cipher(state)?;
    if acc.status == "reauthorize" {
        return Err(yerr(YandexError::AuthorizationRevoked));
    }
    let id = acc.id.as_bytes();
    let corrupt = |_| ApiError::Internal("sealed token did not open".into());
    if !force && acc.expires_at > Utc::now() + Duration::seconds(60) {
        return cipher
            .open(&acc.access_token, &aad(id, "access"))
            .map_err(corrupt);
    }
    let source = Source::parse(&acc.source).ok_or(ApiError::NotFound)?;
    let refresh = cipher
        .open(&acc.refresh_token, &aad(id, "refresh"))
        .map_err(corrupt)?;
    match state
        .integrations
        .yandex
        .refresh_with_scope(source, &acc.client_id, &refresh, &acc.scopes)
        .await
    {
        Ok(t) => {
            db::update_tokens(
                &state.pool,
                acc.id,
                &cipher.seal(&t.access, &aad(id, "access")),
                &cipher.seal(&t.refresh, &aad(id, "refresh")),
                Utc::now() + Duration::seconds(t.expires_in),
                &t.scope,
                None,
            )
            .await?;
            Ok(t.access)
        }
        Err(YandexError::AuthorizationRevoked) => {
            db::mark_reauthorize(&state.pool, acc.id).await?;
            Err(yerr(YandexError::AuthorizationRevoked))
        }
        Err(e) => Err(yerr(e)),
    }
}

/// Runs a provider read with the grant; a 401 refreshes once and retries (legacy `authorizedRead`).
pub(crate) async fn with_token<T, F, Fut>(state: &AppState, acc: &Account, f: F) -> ApiResult<T>
where
    F: Fn(String) -> Fut,
    Fut: std::future::Future<Output = YandexResult<T>> + Send,
{
    let token = fresh_access(state, acc, false).await?;
    match f(token).await {
        Err(YandexError::AuthorizationRevoked) => {
            let token = fresh_access(state, acc, true).await?;
            match f(token).await {
                Err(YandexError::AuthorizationRevoked) => {
                    db::mark_reauthorize(&state.pool, acc.id).await?;
                    Err(yerr(YandexError::AuthorizationRevoked))
                }
                other => other.map_err(yerr),
            }
        }
        other => other.map_err(yerr),
    }
}

/// The project resources the grant can see (legacy `passportDiscoverResources`), and why there is none.
async fn find_resources(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    acc: &Account,
    target: &str,
) -> ApiResult<(Vec<ResourceView>, &'static str)> {
    let y = &state.integrations.yandex;
    match Source::parse(&acc.source) {
        Some(Source::Webmaster) => {
            let uid = acc.account_id.clone();
            let hosts = with_token(state, acc, |t| {
                let (y, uid, target) = (y.clone(), uid.clone(), target.to_owned());
                async move { y.webmaster_discover(&t, &uid, &target).await }
            })
            .await?;
            Ok((
                hosts
                    .into_iter()
                    .map(|h| ResourceView::plain(h.host_id, String::new(), h.user_id, h.site))
                    .collect(),
                "host_not_found",
            ))
        }
        Some(Source::Metrika) => {
            let counter = metrika_fields(&state.pool, user, pid)
                .await?
                .counter_id
                .filter(|c| {
                    !c.is_empty() && c.len() <= 20 && c.bytes().all(|b| b.is_ascii_digit())
                });
            let found = with_token(state, acc, |t| {
                let (y, counter, target) = (y.clone(), counter.clone(), target.to_owned());
                async move { y.metrika_discover(&t, &target, counter.as_deref()).await }
            })
            .await?;
            Ok((
                found
                    .into_iter()
                    .map(|c| ResourceView::plain(c.id, c.name, c.owner, c.site))
                    .collect(),
                "resource_mismatch",
            ))
        }
        Some(Source::Direct) => {
            // The named advertiser, else the one account of the Gate 4 registry, with its registry campaigns
            // (legacy `guruPassportDirectInputs`).
            let registry = db::direct_registry(&state.pool, user.id, pid).await?;
            let named = acc.direct_advertiser.trim().to_ascii_lowercase();
            let account = if named.is_empty() {
                let mut accounts: Vec<&str> = registry.iter().map(|(a, _)| a.as_str()).collect();
                accounts.dedup();
                match accounts.as_slice() {
                    [one] => (*one).to_owned(),
                    _ => String::new(),
                }
            } else {
                named
            };
            let account = if account.is_empty() {
                acc.resource_client_login.clone().unwrap_or_default()
            } else {
                account
            };
            let out = with_token(state, acc, |t| {
                let (y, account, registry, target, own, bound) = (
                    y.clone(),
                    account.clone(),
                    registry.clone(),
                    target.to_owned(),
                    acc.account_id.clone(),
                    acc.resource_id
                        .clone()
                        .filter(|_| acc.resource_target.as_deref() == Some(target)),
                );
                async move {
                    direct_project(&y, &t, &own, &account, &registry, &target, bound.as_deref())
                        .await
                }
            })
            .await?;
            match out {
                DirectOutcome::Found(r) => Ok((vec![*r], "")),
                DirectOutcome::Reason(code) => Ok((Vec::new(), code)),
            }
        }
        _ => Err(ApiError::NotFound),
    }
}

enum DirectOutcome {
    Found(Box<ResourceView>),
    Reason(&'static str),
}

/// The Direct advertiser of the project and its campaigns (legacy `directDiscover` / `discoverDirectProject`):
/// the token's own account, an agency sub-client (`AgencyClients.get`) or an advertiser that invited the `CHIEF`
/// representative to manage it (`Clients.get` with `Client-Login`); then the named registry campaigns
/// on first binding, or the whole inventory on discovery for an already bound advertiser
/// (`direct_cabinet_empty`, more than 50 → `inventory_partial`); then the ad-URL proof: only campaigns whose ads link to the project site count
/// (`direct_project_campaigns_not_found`). Every call for another advertiser sends its `Client-Login`.
async fn direct_project(
    y: &guru_integrations::yandex::Yandex,
    token: &str,
    own_id: &str,
    account: &str,
    registry: &[(String, String)],
    target: &str,
    bound_advertiser: Option<&str>,
) -> YandexResult<DirectOutcome> {
    use domain::DirectRoute;
    let me = y.direct_principal(token).await?;
    // Diagnostics: roles and counts only (no logins, ids or tokens).
    tracing::info!(role = %me.role, representative = %me.representative_role, named = !account.is_empty(),
        registry = registry.len(), "yandex direct discover");
    if me.client_id != own_id {
        return Err(YandexError::AccountMismatch);
    }
    let (advertiser, client_login) = match domain::direct_route(
        &me.role,
        &me.representative_role,
        &me.client_id,
        &me.login,
        account,
    ) {
        DirectRoute::Refused(code) => return Ok(DirectOutcome::Reason(code)),
        DirectRoute::Own => (me, None),
        DirectRoute::AgencyClient(name) => match y.direct_agency_client(token, &name).await? {
            Some(c) => {
                let login = c.login.clone();
                (c, Some(login))
            }
            None => return Ok(DirectOutcome::Reason("advertiser_not_delegated")),
        },
        DirectRoute::Managed(login) => {
            let c = y
                .direct_managed_client(token, &me.client_id, &login)
                .await?;
            (c, Some(login))
        }
    };
    if advertiser.currency.is_empty() {
        return Err(YandexError::ApiSchema);
    }
    let cl = client_login.as_deref();
    // Reports may name the same proved advertiser by login or numeric client ID.
    let mut registry_ids: Vec<_> = registry
        .iter()
        .filter(|(account, _)| {
            advertiser.login.eq_ignore_ascii_case(account) || advertiser.client_id == *account
        })
        .map(|(_, campaign)| campaign.clone())
        .collect();
    registry_ids.sort_unstable();
    registry_ids.dedup();
    let strict = !registry_ids.is_empty();
    let refresh = bound_advertiser == Some(advertiser.client_id.as_str());
    let (selected, inventory): (Vec<String>, Vec<Campaign>) = if strict && !refresh {
        let found = y.direct_campaigns_by_ids(token, &registry_ids, cl).await?;
        if found.len() != registry_ids.len() {
            return Ok(DirectOutcome::Reason("campaign_access_missing"));
        }
        (
            found.iter().map(|campaign| campaign.id.clone()).collect(),
            found,
        )
    } else {
        // The registry contains historical report campaigns only. A proved advertiser
        // must be checked against its current inventory to discover newly created campaigns.
        let all = y.direct_campaigns(token, cl).await?;
        tracing::info!(campaigns = all.len(), "yandex direct inventory");
        if all.is_empty() {
            return Ok(DirectOutcome::Reason("direct_cabinet_empty"));
        }
        if all.len() > domain::DIRECT_PROJECT_CAMPAIGNS {
            return Err(YandexError::InventoryPartial);
        }
        (all.iter().map(|c| c.id.clone()).collect(), all)
    };
    let ads = y.direct_ads(token, &selected, cl).await?;
    let mut proven: Vec<String> = ads
        .iter()
        .filter(|a| domain::direct_project_href(&a.href, target))
        .map(|a| a.campaign.clone())
        .collect();
    proven.sort();
    proven.dedup();
    if strict && !refresh && selected.iter().any(|c| !proven.contains(c)) {
        return Ok(DirectOutcome::Reason("direct_project_campaigns_not_found"));
    }
    let project = proven;
    if project.is_empty() {
        return Ok(DirectOutcome::Reason("direct_project_campaigns_not_found"));
    }
    if project.len() > domain::DIRECT_PROJECT_CAMPAIGNS {
        return Err(YandexError::InventoryPartial);
    }
    let unverified_campaign_count = Some(inventory.len().saturating_sub(project.len()));
    let registry = inventory
        .iter()
        .filter(|campaign| project.contains(&campaign.id))
        .filter_map(|campaign| {
            if campaign.placements.is_empty() {
                return None;
            }
            let ads: Vec<_> = ads
                .iter()
                .filter(|ad| {
                    ad.campaign == campaign.id && domain::direct_project_href(&ad.href, target)
                })
                .collect();
            let urls = ads
                .iter()
                .filter_map(|ad| super::evaluation_landings::destination(&ad.href))
                .collect::<std::collections::BTreeSet<_>>();
            let groups = ads
                .iter()
                .map(|ad| &ad.group)
                .collect::<std::collections::BTreeSet<_>>()
                .len() as u64;
            Some(db::DirectRegistryCandidate {
                external_id: campaign.id.clone(),
                name: campaign.name.clone(),
                kind: campaign.kind.clone(),
                placements: campaign.placements.clone(),
                urls: urls.into_iter().collect(),
                groups,
                ads: ads.len() as u64,
            })
        })
        .collect();
    let campaign_status = DirectCampaignSnapshot {
        checked_at: Utc::now(),
        currency: Some(advertiser.currency),
        unverified_campaign_count,
        registry,
        campaigns: inventory
            .into_iter()
            .filter(|campaign| project.contains(&campaign.id))
            .collect(),
    };
    Ok(DirectOutcome::Found(Box::new(ResourceView {
        id: advertiser.client_id,
        name: String::new(),
        owner: advertiser.login,
        site: target.to_owned(),
        client_login: client_login.unwrap_or_default(),
        campaigns: project,
        unverified_campaign_count,
        campaign_status: Some(campaign_status),
    })))
}

async fn bind(state: &AppState, acc: &Account, r: &ResourceView, target: &str) -> ApiResult<()> {
    let campaign_status = r
        .campaign_status
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    db::bind_resource(
        &state.pool,
        acc.id,
        &db::Binding {
            resource_id: &r.id,
            name: &r.name,
            owner: &r.owner,
            target,
            client_login: (!r.client_login.is_empty()).then_some(r.client_login.as_str()),
            campaigns: &r.campaigns,
            direct_campaign_status: campaign_status.as_ref(),
            direct_registry: r
                .campaign_status
                .as_ref()
                .map(|snapshot| snapshot.registry.as_slice())
                .unwrap_or_default(),
        },
    )
    .await?;
    Ok(())
}

fn no_target() -> ApiError {
    code_error(StatusCode::UNPROCESSABLE_ENTITY, "invalid_site")
}

// ---------- handlers ----------

/// The four source cards with their connection state.
#[utoipa::path(get, path = "/api/projects/{id}/yandex", tag = "starting-point",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Sources), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_yandex_sources(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Sources>> {
    require_project(&state, &user, id).await?;
    let target = target_of(&state, &user, id).await?;
    let counter = metrika_fields(&state.pool, &user, id)
        .await?
        .counter_id
        .unwrap_or_default();
    let accounts = db::list(&state.pool, user.id, id).await?;
    let mut sources: Vec<SourceView> = Source::ALL
        .into_iter()
        .map(|s| {
            let acc = accounts.iter().find(|a| a.source == s.key());
            view(&state, s, acc, target.as_deref(), Some(&counter))
        })
        .collect();
    // Webmaster gives only the Yandex uid; its login is known when the Metrika grant has the same uid (legacy).
    let metrika = sources[1]
        .account
        .as_ref()
        .map(|a| (a.id.clone(), a.login.clone()));
    if let (Some(wm), Some((uid, login))) = (sources[0].account.as_mut(), metrika)
        && wm.login.is_empty()
        && wm.id == uid
    {
        wm.login = login;
    }
    Ok(Json(Sources {
        target: target.unwrap_or_default(),
        counter,
        sources,
    }))
}

/// Which OAuth sources are «Подключён» for the project (bound to its site with access confirmed), and the bound
/// resource id of each: for «Показатели проекта» and the passport fetch.
pub(crate) async fn connected_sources(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<Vec<(Source, Option<String>)>> {
    let (target, accounts, metrika) = tokio::try_join!(
        target_of(state, user, pid),
        async { Ok::<_, ApiError>(db::list(&state.pool, user.id, pid).await?) },
        metrika_fields(&state.pool, user, pid)
    )?;
    Ok([Source::Webmaster, Source::Metrika, Source::Direct]
        .into_iter()
        .map(|s| {
            let acc = accounts.iter().find(|a| a.source == s.key());
            let v = view(
                state,
                s,
                acc,
                target.as_deref(),
                metrika.counter_id.as_deref(),
            );
            let bound = (v.state == ConnectionState::Connected)
                .then(|| v.resource.map(|r| r.id))
                .flatten();
            (s, bound)
        })
        .collect())
}

#[derive(Debug, Deserialize)]
pub struct ConnectQuery {
    #[serde(default)]
    metrika_write: bool,
}

/// Starts «Подключить»: a 10-minute state bound to an HttpOnly cookie on the callback path, PKCE S256; returns
/// the Yandex authorize URL. Refused without the OAuth application, the redirect URI or `GURU_TOKEN_KEY`.
#[utoipa::path(post, path = "/api/projects/{id}/yandex/{source}/connect", tag = "starting-point",
    params(("id" = Uuid, Path), ("source" = String, Path, description = "webmaster | metrika | direct"), ("metrika_write" = Option<bool>, Query)),
    responses((status = 200, body = ConnectStart), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 429, body = ErrorBody), (status = 503, body = ErrorBody)))]
pub async fn connect_yandex_source(
    State(state): State<AppState>,
    user: CurrentUser,
    jar: CookieJar,
    headers: HeaderMap,
    Path((id, source)): Path<(Uuid, String)>,
    Query(query): Query<ConnectQuery>,
) -> ApiResult<(CookieJar, Json<ConnectStart>)> {
    let source = source_param(&source, true)?;
    require_project(&state, &user, id).await?;
    if !configured(&state, source) {
        return Err(yerr(YandexError::NotConfigured));
    }
    if target_of(&state, &user, id).await?.is_none() {
        return Err(no_target());
    }
    if db::open_states(&state.pool, user.id).await? >= OPEN_STATES {
        return Err(ApiError::Busy(
            "Открыто слишком много попыток входа. Подождите 10 минут и повторите подключение.",
        ));
    }
    let oauth_state = random_token(32);
    let binding = random_token(32);
    let pkce = Pkce::new();
    let upgrade = if query.metrika_write {
        if source != Source::Metrika {
            return Err(ApiError::validation("source", "expected metrika"));
        }
        let counter = crate::routes::metrika_goal::bound_counter(&state, &user, id).await?;
        let grant = account(&state, &user, id, source).await?;
        if grant.resource_id.as_deref() != Some(counter.as_str()) {
            return Err(ApiError::Conflict(serde_json::Value::Null));
        }
        let target = grant
            .resource_target
            .ok_or(ApiError::Conflict(serde_json::Value::Null))?;
        Some((grant.id, counter, target))
    } else {
        None
    };
    let yandex = &state.integrations.yandex;
    let url = if upgrade.is_some() {
        yandex.authorize_url_with_scope(source, &oauth_state, &pkce, "metrika:read metrika:write")
    } else {
        yandex.authorize_url(source, &oauth_state, &pkce)
    }
    .map_err(yerr)?;
    let state_hash = digest(&oauth_state);
    let frontend_origin = headers
        .get(header::ORIGIN)
        .and_then(|origin| origin.to_str().ok())
        .filter(|origin| trusted_frontend_origin(&state, origin));
    db::insert_state(
        &state.pool,
        &state_hash,
        &digest(&binding),
        id,
        user.id,
        source.key(),
        &pkce.verifier,
        frontend_origin,
        upgrade
            .as_ref()
            .map(|(grant, counter, target)| (*grant, counter.as_str(), target.as_str())),
        Utc::now() + Duration::minutes(STATE_MINUTES),
    )
    .await?;
    let cookie = Cookie::build((cookie_name(&state_hash), binding))
        .path(CALLBACK_PATH)
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(state.config.cookie_secure)
        .max_age(time::Duration::minutes(STATE_MINUTES));
    Ok((jar.add(cookie), Json(ConnectStart { url })))
}

/// Each attempt has its own cookie, so sources can be authorized in parallel tabs (legacy `oauthCookieName`).
fn cookie_name(state_hash: &[u8]) -> String {
    let hex: String = state_hash
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("{COOKIE_PREFIX}{hex}")
}

#[derive(Debug, Deserialize)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// The Yandex redirect: takes the state once, checks expiry, the browser cookie and the signed-in user, exchanges
/// the code with the PKCE verifier, checks the scope, identifies the account, stores the sealed grant and returns
/// to the passport with `?yandex=<source>&result=authorized|<code>`. Never logs the code or tokens.
pub async fn yandex_callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<CallbackQuery>,
) -> Response {
    let Some(raw_state) = q.state.filter(|s| !s.is_empty() && s.len() <= 256) else {
        return unknown_attempt();
    };
    let state_hash = digest(&raw_state);
    let taken = match db::take_state(&state.pool, &state_hash).await {
        Ok(Some(s)) => s,
        Ok(None) => return unknown_attempt(),
        Err(e) => return ApiError::from(e).into_response(),
    };
    let name = cookie_name(&state_hash);
    let jar = CookieJar::from_headers(&headers);
    let cookie = jar
        .get(&name)
        .map(|c| c.value().to_owned())
        .unwrap_or_default();
    let clear = Cookie::build((name, ""))
        .path(CALLBACK_PATH)
        .max_age(time::Duration::ZERO);
    let outcome = finish(
        &state,
        &headers,
        &taken,
        &cookie,
        q.code.as_deref(),
        q.error.as_deref(),
    )
    .await;
    let result = match outcome {
        Ok(()) => "authorized",
        Err(code) => {
            tracing::info!(source = %taken.source, code, "yandex authorization not completed");
            match (taken.upgrade_grant_id.is_some(), code) {
                (true, "invalid_scope") => "metrika_write_scope_unavailable",
                (true, "permission_missing") => "metrika_write_permission_missing",
                _ => code,
            }
        }
    };
    let frontend_origin = taken
        .frontend_origin
        .as_deref()
        .filter(|origin| trusted_frontend_origin(&state, origin))
        .unwrap_or(&state.integrations.web_origin);
    let location = format!(
        "{}/projects/{}/passport?yandex={}&result={}",
        frontend_origin.trim_end_matches('/'),
        taken.project_id,
        taken.source,
        result
    );
    (jar.remove(clear), no_store(), Redirect::to(&location)).into_response()
}

// The browser Origin is an origin tuple, never a return URL. Use the same
// explicitly configured allowlist as credentialed CORS, including on callback.
fn trusted_frontend_origin(state: &AppState, origin: &str) -> bool {
    let Ok(url) = url::Url::parse(origin) else {
        return false;
    };
    matches!(url.scheme(), "https" | "http")
        && url.origin().ascii_serialization() == origin
        && state
            .config
            .cors_origins
            .iter()
            .any(|allowed| allowed.trim().trim_end_matches('/') == origin)
}

fn no_store() -> [(header::HeaderName, &'static str); 2] {
    [
        (header::CACHE_CONTROL, "no-store"),
        (header::REFERRER_POLICY, "no-referrer"),
    ]
}

fn unknown_attempt() -> Response {
    (
        StatusCode::BAD_REQUEST,
        no_store(),
        Html(
            "<!doctype html><meta charset=\"utf-8\"><title>GURU · Авторизация Яндекса</title>\
             <main style=\"font:18px system-ui;max-width:650px;margin:60px auto;padding:24px\">\
             <h1>Авторизация Яндекса</h1><p>Не удалось связать ответ Яндекса с попыткой входа. Получите новую \
             ссылку и завершите вход в этом же браузере.</p><p>Вернитесь в Паспорт проекта GURU.</p></main>",
        ),
    )
        .into_response()
}

async fn session_user(state: &AppState, headers: &HeaderMap) -> Option<Uuid> {
    let token = CookieJar::from_headers(headers)
        .get(guru_auth::SESSION_COOKIE)?
        .value()
        .to_owned();
    let hash = guru_auth::hash_session_token(&token);
    let expires = Utc::now() + Duration::days(guru_auth::SESSION_TTL_DAYS);
    guru_db::sessions::touch(&state.pool, &hash, expires)
        .await
        .ok()
        .flatten()
        .map(|u| u.user_id)
}

async fn finish(
    state: &AppState,
    headers: &HeaderMap,
    taken: &db::State,
    cookie: &str,
    code: Option<&str>,
    provider_error: Option<&str>,
) -> Result<(), &'static str> {
    if taken.expires_at <= Utc::now() {
        return Err("authorization_expired");
    }
    if cookie.is_empty() || digest(cookie) != taken.binding_hash {
        return Err("invalid_state");
    }
    if session_user(state, headers).await != Some(taken.user_id) {
        return Err("invalid_state");
    }
    let member = guru_db::projects::get_for_user(&state.pool, taken.user_id, taken.project_id)
        .await
        .map_err(|_| "oauth_callback_failed")?;
    if member.is_none() {
        return Err("invalid_state");
    }
    if let Some(e) = provider_error {
        return Err(match e {
            "access_denied" => "authorization_denied",
            "invalid_scope" => "invalid_scope",
            "invalid_client" => "invalid_client",
            _ => "oauth_callback_failed",
        });
    }
    let code = code
        .filter(|c| !c.is_empty() && c.len() <= 2048)
        .ok_or("invalid_code")?;
    let source = Source::parse(&taken.source).ok_or("oauth_callback_failed")?;
    let cipher = state
        .integrations
        .token_cipher
        .as_ref()
        .ok_or("not_configured")?;
    let y = &state.integrations.yandex;
    let (client_id, tokens) = if taken.upgrade_grant_id.is_some() {
        y.exchange_code_with_scope(
            source,
            code,
            &taken.code_verifier,
            "metrika:read metrika:write",
        )
        .await
    } else {
        y.exchange_code(source, code, &taken.code_verifier).await
    }
    .map_err(|e| e.code())?;
    let (account_id, login, role, representative) = match source {
        Source::Webmaster => (
            y.webmaster_user(&tokens.access)
                .await
                .map_err(|e| e.code())?,
            String::new(),
            String::new(),
            String::new(),
        ),
        Source::Metrika => {
            let who = y.identity(&tokens.access).await.map_err(|e| e.code())?;
            (who.id, who.login, String::new(), String::new())
        }
        Source::Direct => {
            let a = y
                .direct_principal(&tokens.access)
                .await
                .map_err(|e| e.code())?;
            (a.client_id, a.login, a.role, a.representative_role)
        }
        Source::Wordstat => return Err("oauth_callback_failed"),
    };
    if let Some(grant_id) = taken.upgrade_grant_id {
        let grant = db::get(&state.pool, taken.user_id, taken.project_id, source.key())
            .await
            .map_err(|_| "oauth_callback_failed")?
            .filter(|g| g.id == grant_id && g.account_id == account_id && g.client_id == client_id)
            .ok_or("binding_mismatch")?;
        if !domain::scope_covers(&tokens.scope, "metrika:read metrika:write") {
            return Err("permission_missing");
        }
        let counter = taken
            .upgrade_resource_id
            .as_deref()
            .ok_or("binding_mismatch")?;
        let target = taken.upgrade_target.as_deref().ok_or("binding_mismatch")?;
        if grant.resource_id.as_deref() != Some(counter)
            || grant.resource_target.as_deref() != Some(target)
        {
            return Err("binding_mismatch");
        }
        if !y
            .metrika_counter_goal_access(&tokens.access, counter, target)
            .await
            .map_err(|e| e.code())?
            .0
        {
            return Err("permission_missing");
        }
        let updated = db::update_tokens(
            &state.pool,
            grant_id,
            &cipher.seal(&tokens.access, &aad(grant_id.as_bytes(), "access")),
            &cipher.seal(&tokens.refresh, &aad(grant_id.as_bytes(), "refresh")),
            Utc::now() + Duration::seconds(tokens.expires_in),
            &tokens.scope,
            Some((counter, target)),
        )
        .await
        .map_err(|_| "oauth_callback_failed")?;
        if !updated {
            return Err("binding_mismatch");
        }
        return Ok(());
    }
    let id = guru_db::new_id();
    db::replace(
        &state.pool,
        &db::NewGrant {
            id,
            project_id: taken.project_id,
            source: source.key(),
            connected_by: taken.user_id,
            client_id: &client_id,
            account_id: &account_id,
            login: &login,
            role: &role,
            representative: &representative,
            scopes: &tokens.scope,
            access_token: &cipher.seal(&tokens.access, &aad(id.as_bytes(), "access")),
            refresh_token: &cipher.seal(&tokens.refresh, &aad(id.as_bytes(), "refresh")),
            expires_at: Utc::now() + Duration::seconds(tokens.expires_in),
        },
    )
    .await
    .map_err(|_| "oauth_callback_failed")?;
    Ok(())
}

/// Finds the project resource with the grant (no statistics are read): one is bound at once, several are offered,
/// none leaves the reason.
#[utoipa::path(post, path = "/api/projects/{id}/yandex/{source}/discover", tag = "starting-point",
    params(("id" = Uuid, Path), ("source" = String, Path, description = "webmaster | metrika | direct")),
    responses((status = 200, body = Discovery), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody),
        (status = 502, body = ErrorBody), (status = 503, body = ErrorBody)))]
pub async fn discover_yandex_resource(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, source)): Path<(Uuid, String)>,
) -> ApiResult<Json<Discovery>> {
    let source = source_param(&source, true)?;
    require_project(&state, &user, id).await?;
    let target = target_of(&state, &user, id).await?.ok_or_else(no_target)?;
    let acc = account(&state, &user, id, source).await?;
    let found = find_resources(&state, &user, id, &acc, &target).await;
    let (mut options, reason) = match found {
        Ok(v) => v,
        Err(e) => {
            if let ApiError::Yandex { code, .. } = &e {
                let access = (matches!(source, Source::Metrika | Source::Direct)
                    && acc.resource_id.is_some()
                    && acc.resource_target.as_deref() == Some(target.as_str())
                    && domain::DENIALS.contains(code))
                .then_some("forbidden");
                db::note_check(&state.pool, acc.id, access, Some(*code)).await?;
            }
            return Err(e);
        }
    };
    let mut error = None;
    match options.len() {
        0 => {
            let access = (matches!(source, Source::Metrika | Source::Direct)
                && acc.resource_id.is_some()
                && acc.resource_target.as_deref() == Some(target.as_str()))
            .then_some("forbidden");
            db::note_check(&state.pool, acc.id, access, Some(reason)).await?;
            error = Some(reason.to_owned());
        }
        1 => {
            let r = options.remove(0);
            bind(&state, &acc, &r, &target).await?;
        }
        _ => {}
    }
    Ok(Json(Discovery {
        view: reload_view(&state, &user, id, source).await?,
        options,
        error,
    }))
}

/// Binds the chosen resource after finding it again with the grant.
#[utoipa::path(put, path = "/api/projects/{id}/yandex/{source}/resource", tag = "starting-point",
    request_body = BindInput,
    params(("id" = Uuid, Path), ("source" = String, Path, description = "webmaster | metrika | direct")),
    responses((status = 200, body = SourceView), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody), (status = 502, body = ErrorBody)))]
pub async fn bind_yandex_resource(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, source)): Path<(Uuid, String)>,
    Json(input): Json<BindInput>,
) -> ApiResult<Json<SourceView>> {
    let source = source_param(&source, true)?;
    require_project(&state, &user, id).await?;
    let target = target_of(&state, &user, id).await?.ok_or_else(no_target)?;
    let acc = account(&state, &user, id, source).await?;
    let (options, _) = find_resources(&state, &user, id, &acc, &target).await?;
    let chosen = options
        .into_iter()
        .find(|r| r.id == input.resource_id)
        .ok_or_else(|| code_error(StatusCode::CONFLICT, "binding_proof_invalid"))?;
    bind(&state, &acc, &chosen, &target).await?;
    Ok(Json(reload_view(&state, &user, id, source).await?))
}

/// «Проверить права»: confirms through the API that the bound resource is still accessible. Denials mark the
/// access «Отклонён»; provider outages only record the code.
#[utoipa::path(post, path = "/api/projects/{id}/yandex/{source}/check", tag = "starting-point",
    params(("id" = Uuid, Path), ("source" = String, Path, description = "webmaster | metrika | direct")),
    responses((status = 200, body = SourceView), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn check_yandex_access(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, source)): Path<(Uuid, String)>,
) -> ApiResult<Json<SourceView>> {
    let source = source_param(&source, true)?;
    require_project(&state, &user, id).await?;
    let target = target_of(&state, &user, id).await?.ok_or_else(no_target)?;
    let acc = account(&state, &user, id, source).await?;
    let counter = if source == Source::Metrika {
        metrika_fields(&state.pool, &user, id).await?.counter_id
    } else {
        None
    };
    let bound = acc.resource_id.clone().filter(|_| {
        acc.resource_target.as_deref() == Some(target.as_str())
            && counter_matches(&acc, counter.as_deref())
    });
    let result = match &bound {
        None => find_resources(&state, &user, id, &acc, &target)
            .await
            .map(|(o, reason)| match o.as_slice() {
                [one] => Ok(one.clone()),
                [] => Err(reason),
                _ => Err("binding_ambiguous"),
            }),
        Some(resource) => {
            find_resources(&state, &user, id, &acc, &target)
                .await
                .map(|(o, reason)| {
                    o.into_iter()
                        .find(|r| &r.id == resource)
                        .ok_or(if reason.is_empty() {
                            "binding_mismatch"
                        } else {
                            reason
                        })
                })
        }
    };
    match result {
        Ok(Ok(r)) => bind(&state, &acc, &r, &target).await?,
        Ok(Err(code)) => {
            let access = bound.as_ref().map(|_| "forbidden");
            db::note_check(&state.pool, acc.id, access, Some(code)).await?
        }
        Err(ApiError::Yandex { code, .. }) => {
            let access = domain::DENIALS
                .contains(&code)
                .then_some("forbidden")
                .filter(|_| bound.is_some());
            db::note_check(&state.pool, acc.id, access, Some(code)).await?
        }
        Err(e) => return Err(e),
    }
    Ok(Json(reload_view(&state, &user, id, source).await?))
}

/// «Отключить»: removes the grant of the project and revokes the token at Yandex (best effort).
#[utoipa::path(delete, path = "/api/projects/{id}/yandex/{source}", tag = "starting-point",
    params(("id" = Uuid, Path), ("source" = String, Path, description = "webmaster | metrika | direct")),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn disconnect_yandex_source(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, source)): Path<(Uuid, String)>,
) -> ApiResult<StatusCode> {
    let source = source_param(&source, true)?;
    require_project(&state, &user, id).await?;
    if let Some(acc) = db::delete(&state.pool, id, source.key()).await?
        && let Some(cipher) = state.integrations.token_cipher.as_ref()
        && let Ok(token) = cipher.open(&acc.access_token, &aad(acc.id.as_bytes(), "access"))
        && let Err(e) = state
            .integrations
            .yandex
            .revoke(&acc.client_id, &token)
            .await
    {
        tracing::info!(
            source = source.key(),
            code = e.code(),
            "yandex token revoke not confirmed"
        );
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize, ToSchema)]
#[schema(as = YandexDirectAdvertiserInput)]
pub struct AdvertiserInput {
    /// The advertiser login in Direct (an agency sub-client or the advertiser this login manages); empty = the
    /// authorized account itself.
    pub login: String,
}

/// «Логин рекламодателя» of the Direct card: stores the advertiser the project's campaigns belong to and finds
/// the project resource for it again (`Client-Login` for another advertiser).
#[utoipa::path(put, path = "/api/projects/{id}/yandex/direct/advertiser", tag = "starting-point",
    request_body = AdvertiserInput,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Discovery), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody), (status = 429, body = ErrorBody),
        (status = 502, body = ErrorBody), (status = 503, body = ErrorBody)))]
pub async fn set_direct_advertiser(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<AdvertiserInput>,
) -> ApiResult<Json<Discovery>> {
    require_project(&state, &user, id).await?;
    let raw = input.login.trim();
    let login = if raw.is_empty() {
        String::new()
    } else if raw.bytes().all(|b| b.is_ascii_digit()) && raw.len() <= 20 {
        raw.to_owned()
    } else {
        domain::direct_login(raw).ok_or_else(|| {
            code_error(StatusCode::UNPROCESSABLE_ENTITY, "advertiser_login_invalid")
        })?
    };
    let acc = account(&state, &user, id, Source::Direct).await?;
    db::set_direct_advertiser(&state.pool, acc.id, &login).await?;
    discover_yandex_resource(State(state), user, Path((id, "direct".to_owned()))).await
}

/// Indexing basics of the bound Webmaster host (SQI, pages in search, excluded pages, problems).
#[utoipa::path(get, path = "/api/projects/{id}/yandex/webmaster/summary", tag = "starting-point",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = SummaryView), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 502, body = ErrorBody)))]
pub async fn get_webmaster_summary(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<SummaryView>> {
    require_project(&state, &user, id).await?;
    let target = target_of(&state, &user, id).await?.ok_or_else(no_target)?;
    let acc = account(&state, &user, id, Source::Webmaster).await?;
    let host = acc
        .resource_id
        .clone()
        .filter(|_| acc.resource_target.as_deref() == Some(target.as_str()))
        .ok_or_else(|| code_error(StatusCode::CONFLICT, "binding_required"))?;
    let uid = acc.account_id.clone();
    let y = &state.integrations.yandex;
    let s = with_token(&state, &acc, |t| {
        let (y, uid, host) = (y.clone(), uid.clone(), host.clone());
        async move { y.webmaster_summary(&t, &uid, &host).await }
    })
    .await?;
    Ok(Json(s.into()))
}

/// «Проверить Вебмастер» (legacy `check` with `audit`): the host of the project in the stored Webmaster grant (the
/// bound one, else the single exact verified host), its verification and the setup reads (diagnostics, Sitemap).
/// Every connection or provider failure is the read's `error` (`authorization_required`, `host_not_found`,
/// `host_not_verified`, `permission_missing`, …), never an HTTP error; only storage failures propagate.
pub(crate) async fn webmaster_api_audit(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    target: &str,
) -> ApiResult<guru_domain::webmaster_audit::ApiAudit> {
    use guru_domain::webmaster_audit::{ApiAudit, ApiStatus};
    let read = async {
        let acc = db::get(&state.pool, user.id, pid, Source::Webmaster.key())
            .await?
            .ok_or_else(|| code_error(StatusCode::CONFLICT, "authorization_required"))?;
        let uid = acc.account_id.clone();
        let y = &state.integrations.yandex;
        let host = match acc
            .resource_id
            .clone()
            .filter(|_| acc.resource_target.as_deref() == Some(target))
        {
            Some(h) => h,
            None => {
                let hosts = with_token(state, &acc, |t| {
                    let (y, uid, target) = (y.clone(), uid.clone(), target.to_owned());
                    async move { y.webmaster_discover(&t, &uid, &target).await }
                })
                .await?;
                match hosts.as_slice() {
                    [one] => one.host_id.clone(),
                    [] => return Err(code_error(StatusCode::CONFLICT, "host_not_found")),
                    _ => return Err(code_error(StatusCode::CONFLICT, "binding_ambiguous")),
                }
            }
        };
        let proof = with_token(state, &acc, |t| {
            let (y, uid, host) = (y.clone(), uid.clone(), host.clone());
            async move { y.webmaster_verification(&t, &uid, &host).await }
        })
        .await?;
        if proof != "VERIFIED" {
            return Err(code_error(StatusCode::CONFLICT, "host_not_verified"));
        }
        with_token(state, &acc, |t| {
            let (y, uid, host, target) = (y.clone(), uid.clone(), host.clone(), target.to_owned());
            async move { y.webmaster_setup_audit(&t, &uid, &host, &target).await }
        })
        .await
    };
    let checked_at = Utc::now();
    let (status, error, reports) = match read.await {
        Ok(r) => (ApiStatus::Connected, String::new(), Some(r)),
        Err(ApiError::Yandex { code, .. }) => (ApiStatus::Unavailable, code.to_owned(), None),
        Err(e) => return Err(e),
    };
    Ok(ApiAudit {
        target: target.to_owned(),
        checked_at,
        status,
        error,
        reports,
    })
}
