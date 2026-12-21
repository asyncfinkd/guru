//! Yandex providers (docs/integrations/yandex.md): Yandex ID OAuth with PKCE, Webmaster, Metrika, Direct and the
//! Yandex Cloud Search API (Wordstat). Every call has a 12 s timeout, a 1 MiB response cap, a per-provider rate
//! limiter, never follows redirects and maps provider failures to the legacy error codes ([`YandexError::code`]).
//! Tokens and secrets are never logged: `Debug` of the config and of tokens is redacted.

pub mod direct;
pub mod metrika;
pub mod oauth;
pub mod webmaster;
pub mod wordstat;

use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

use governor::{DefaultDirectRateLimiter, Quota, RateLimiter};
use serde::Deserialize;

pub use guru_domain::yandex::Source;

/// Response bodies above this size are refused (TECH.md «Integrations»).
pub const RESPONSE_CAP: usize = 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(12);

/// A Yandex OAuth application.
#[derive(Clone)]
pub struct OAuthApp {
    pub client_id: String,
    pub client_secret: String,
}

impl std::fmt::Debug for OAuthApp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OAuthApp")
            .field("client_id", &self.client_id)
            .field("client_secret", &"***")
            .finish()
    }
}

/// Yandex Cloud Search API access for Wordstat.
#[derive(Clone)]
pub struct CloudSearch {
    pub api_key: String,
    pub folder_id: String,
}

impl std::fmt::Debug for CloudSearch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CloudSearch")
            .field("api_key", &"***")
            .field("folder_id", &self.folder_id)
            .finish()
    }
}

/// Provider base URLs; tests point them at a wiremock server.
#[derive(Debug, Clone)]
pub struct Endpoints {
    pub oauth: String,
    pub login: String,
    pub webmaster: String,
    pub metrika: String,
    pub direct: String,
    pub cloud_search: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Self {
            oauth: "https://oauth.yandex.ru".into(),
            login: "https://login.yandex.ru".into(),
            webmaster: "https://api.webmaster.yandex.net".into(),
            metrika: "https://api-metrika.yandex.net".into(),
            direct: "https://api.direct.yandex.com".into(),
            cloud_search: "https://searchapi.api.cloud.yandex.net".into(),
        }
    }
}

impl Endpoints {
    /// Every provider at one base URL (wiremock).
    pub fn all_at(base: &str) -> Self {
        let b = base.trim_end_matches('/').to_owned();
        Self {
            oauth: b.clone(),
            login: b.clone(),
            webmaster: b.clone(),
            metrika: b.clone(),
            direct: b.clone(),
            cloud_search: b,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct YandexConfig {
    /// `YANDEX_CLIENT_ID` + `YANDEX_CLIENT_SECRET`; `None`: the sources report «не настроено».
    pub app: Option<OAuthApp>,
    /// `YANDEX_DIRECT_CLIENT_ID` + `YANDEX_DIRECT_CLIENT_SECRET` when Direct API access was approved for a separate
    /// application (as in legacy); falls back to [`YandexConfig::app`].
    pub direct_app: Option<OAuthApp>,
    /// `YANDEX_REDIRECT_URI`: registered at Yandex, served by `GET /api/integrations/yandex/callback`.
    pub redirect_uri: String,
    /// `YANDEX_CLOUD_API_KEY` + `YANDEX_CLOUD_FOLDER_ID`.
    pub cloud: Option<CloudSearch>,
    pub endpoints: Endpoints,
}

impl YandexConfig {
    /// The OAuth application a source authorizes with.
    pub fn app_for(&self, source: Source) -> Option<&OAuthApp> {
        match source {
            Source::Direct => self.direct_app.as_ref().or(self.app.as_ref()),
            Source::Wordstat => None,
            _ => self.app.as_ref(),
        }
    }

    /// The application that issued a stored grant (by its client id), for refresh and revoke.
    pub fn app_with_id(&self, client_id: &str) -> Option<&OAuthApp> {
        [self.app.as_ref(), self.direct_app.as_ref()]
            .into_iter()
            .flatten()
            .find(|a| a.client_id == client_id)
    }

    pub fn configured(&self, source: Source) -> bool {
        match source {
            Source::Wordstat => self.cloud.is_some(),
            s => self.app_for(s).is_some() && !self.redirect_uri.is_empty(),
        }
    }
}

/// Provider failures with the legacy codes the UI explains (`passportSources.actions.<code>` in ru.json).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum YandexError {
    #[error("not_configured")]
    NotConfigured,
    #[error("authorization_revoked")]
    AuthorizationRevoked,
    #[error("invalid_scope")]
    InvalidScope,
    #[error("invalid_client")]
    InvalidClient,
    #[error("oauth_exchange_failed")]
    OAuthExchangeFailed,
    #[error("oauth_invalid_tokens")]
    OAuthInvalidTokens,
    #[error("permission_missing")]
    PermissionMissing,
    #[error("account_identity_required")]
    AccountIdentityRequired,
    #[error("account_required")]
    AccountRequired,
    #[error("direct_access_required")]
    DirectAccessRequired,
    #[error("advertiser_outside_account")]
    AdvertiserOutsideAccount,
    #[error("account_mismatch")]
    AccountMismatch,
    #[error("advertiser_not_delegated")]
    AdvertiserNotDelegated,
    #[error("host_not_found")]
    HostNotFound,
    #[error("host_not_verified")]
    HostNotVerified,
    #[error("recrawl_quota_exceeded")]
    RecrawlQuotaExceeded,
    #[error("recrawl_already_queued")]
    RecrawlAlreadyQueued,
    #[error("recrawl_invalid_url")]
    RecrawlInvalidUrl,
    #[error("main_mirror_mismatch")]
    MainMirrorMismatch,
    #[error("resource_mismatch")]
    ResourceMismatch,
    #[error("no_statistics")]
    NoStatistics,
    #[error("inventory_partial")]
    InventoryPartial,
    #[error("cloud_setup_required")]
    CloudSetupRequired,
    #[error("rate_limit")]
    RateLimit { retry_after: u64 },
    #[error("report_pending")]
    ReportPending { retry_after: u64 },
    #[error("api_schema")]
    ApiSchema,
    #[error("api_unavailable")]
    ApiUnavailable,
    #[error("direct_request_rejected")]
    DirectRequestRejected,
    #[error("response_too_large")]
    ResponseTooLarge,
    #[error("network_unavailable")]
    NetworkUnavailable,
}

impl YandexError {
    /// The stable snake_case code (legacy `GURU_PASSPORT_SOURCE_ACTIONS` keys).
    pub fn code(&self) -> &'static str {
        match self {
            YandexError::NotConfigured => "not_configured",
            YandexError::AuthorizationRevoked => "authorization_revoked",
            YandexError::InvalidScope => "invalid_scope",
            YandexError::InvalidClient => "invalid_client",
            YandexError::OAuthExchangeFailed => "oauth_exchange_failed",
            YandexError::OAuthInvalidTokens => "oauth_invalid_tokens",
            YandexError::PermissionMissing => "permission_missing",
            YandexError::AccountIdentityRequired => "account_identity_required",
            YandexError::AccountRequired => "account_required",
            YandexError::DirectAccessRequired => "direct_access_required",
            YandexError::AdvertiserOutsideAccount => "advertiser_outside_account",
            YandexError::AdvertiserNotDelegated => "advertiser_not_delegated",
            YandexError::AccountMismatch => "account_mismatch",
            YandexError::HostNotFound => "host_not_found",
            YandexError::HostNotVerified => "host_not_verified",
            YandexError::RecrawlQuotaExceeded => "recrawl_quota_exceeded",
            YandexError::RecrawlAlreadyQueued => "recrawl_already_queued",
            YandexError::RecrawlInvalidUrl => "recrawl_invalid_url",
            YandexError::MainMirrorMismatch => "main_mirror_mismatch",
            YandexError::ResourceMismatch => "resource_mismatch",
            YandexError::NoStatistics => "no_statistics",
            YandexError::InventoryPartial => "inventory_partial",
            YandexError::CloudSetupRequired => "cloud_setup_required",
            YandexError::RateLimit { .. } => "rate_limit",
            YandexError::ReportPending { .. } => "report_pending",
            YandexError::ApiSchema => "api_schema",
            YandexError::ApiUnavailable => "api_unavailable",
            YandexError::DirectRequestRejected => "direct_request_rejected",
            YandexError::ResponseTooLarge => "response_too_large",
            YandexError::NetworkUnavailable => "network_unavailable",
        }
    }

    pub fn retry_after(&self) -> Option<u64> {
        match self {
            YandexError::RateLimit { retry_after } | YandexError::ReportPending { retry_after } => {
                Some(*retry_after)
            }
            _ => None,
        }
    }
}

pub type YandexResult<T> = Result<T, YandexError>;

/// A provider answer read under the size cap.
#[derive(Debug)]
pub struct Raw {
    pub status: u16,
    pub body: Vec<u8>,
    /// `retryIn` (Direct reports) or `Retry-After`, seconds; 0 when absent.
    pub retry_after: u64,
}

impl Raw {
    pub fn json<T: for<'de> Deserialize<'de>>(&self) -> YandexResult<T> {
        serde_json::from_slice(&self.body).map_err(|_| YandexError::ApiSchema)
    }

    /// The body as JSON, or `null` when it is not JSON (error answers are inspected loosely).
    pub fn value(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap_or(serde_json::Value::Null)
    }
}

struct Limiters {
    oauth: DefaultDirectRateLimiter,
    webmaster: DefaultDirectRateLimiter,
    metrika: DefaultDirectRateLimiter,
    direct: DefaultDirectRateLimiter,
    cloud: DefaultDirectRateLimiter,
}

#[derive(Clone, Copy)]
pub(crate) enum Provider {
    OAuth,
    Webmaster,
    Metrika,
    Direct,
    Cloud,
}

/// The Yandex client: one HTTP connection pool, the config and the per-provider limiters.
#[derive(Clone)]
pub struct Yandex {
    http: reqwest::Client,
    config: Arc<YandexConfig>,
    limiters: Arc<Limiters>,
}

impl std::fmt::Debug for Yandex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Yandex")
            .field("config", &self.config)
            .finish()
    }
}

fn per_second(n: u32) -> DefaultDirectRateLimiter {
    RateLimiter::direct(Quota::per_second(NonZeroU32::new(n).expect("non-zero")))
}

impl Yandex {
    pub fn new(config: YandexConfig) -> Self {
        let http = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .user_agent("GURU")
            .build()
            .expect("reqwest client");
        Self {
            http,
            config: Arc::new(config),
            limiters: Arc::new(Limiters {
                oauth: per_second(5),
                webmaster: per_second(5),
                metrika: per_second(5),
                direct: per_second(5),
                cloud: per_second(2),
            }),
        }
    }

    pub fn config(&self) -> &YandexConfig {
        &self.config
    }

    pub(crate) fn url(&self, provider: Provider, path: &str) -> String {
        let e = &self.config.endpoints;
        let base = match provider {
            Provider::OAuth => &e.oauth,
            Provider::Webmaster => &e.webmaster,
            Provider::Metrika => &e.metrika,
            Provider::Direct => &e.direct,
            Provider::Cloud => &e.cloud_search,
        };
        format!("{}{path}", base.trim_end_matches('/'))
    }

    /// Sends one request: waits for the provider limiter, reads at most [`RESPONSE_CAP`] bytes.
    pub(crate) async fn send(
        &self,
        provider: Provider,
        req: reqwest::RequestBuilder,
    ) -> YandexResult<Raw> {
        let limiter = match provider {
            Provider::OAuth => &self.limiters.oauth,
            Provider::Webmaster => &self.limiters.webmaster,
            Provider::Metrika => &self.limiters.metrika,
            Provider::Direct => &self.limiters.direct,
            Provider::Cloud => &self.limiters.cloud,
        };
        limiter.until_ready().await;
        let mut res = req
            .send()
            .await
            .map_err(|_| YandexError::NetworkUnavailable)?;
        let status = res.status().as_u16();
        let header = |name: &str| {
            res.headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse::<u64>().ok())
        };
        let retry_after = header("retryIn")
            .or_else(|| header("Retry-After"))
            .unwrap_or(0);
        let mut body = Vec::new();
        while let Some(chunk) = res
            .chunk()
            .await
            .map_err(|_| YandexError::NetworkUnavailable)?
        {
            if body.len() + chunk.len() > RESPONSE_CAP {
                return Err(YandexError::ResponseTooLarge);
            }
            body.extend_from_slice(&chunk);
        }
        Ok(Raw {
            status,
            body,
            retry_after,
        })
    }

    pub(crate) fn http(&self) -> &reqwest::Client {
        &self.http
    }
}

/// A positive integer id as a string: Direct and Metrika ids are int64 and never pass through a float.
pub(crate) fn id_string<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    use serde::de::Error;
    let v = serde_json::Value::deserialize(d)?;
    let s = match v {
        serde_json::Value::Number(n) if n.is_u64() => n.to_string(),
        serde_json::Value::String(s) => s,
        _ => return Err(D::Error::custom("id")),
    };
    if s.is_empty() || s.len() > 20 || !s.bytes().all(|b| b.is_ascii_digit()) || s.starts_with('0')
    {
        return Err(D::Error::custom("id"));
    }
    Ok(s)
}

/// Trims a provider string to at most `n` characters.
pub(crate) fn bounded(s: Option<String>, n: usize) -> String {
    s.map(|s| s.chars().take(n).collect()).unwrap_or_default()
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::*;

    pub fn client(base: &str) -> Yandex {
        Yandex::new(YandexConfig {
            app: Some(OAuthApp {
                client_id: "cid".into(),
                client_secret: "csecret".into(),
            }),
            direct_app: None,
            redirect_uri: "https://api.test/api/integrations/yandex/callback".into(),
            cloud: Some(CloudSearch {
                api_key: "cloud-key".into(),
                folder_id: "b1gfolder".into(),
            }),
            endpoints: Endpoints::all_at(base),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_debug_hides_secrets() {
        let c = YandexConfig {
            app: Some(OAuthApp {
                client_id: "cid".into(),
                client_secret: "very-secret".into(),
            }),
            cloud: Some(CloudSearch {
                api_key: "cloud-secret".into(),
                folder_id: "f".into(),
            }),
            ..Default::default()
        };
        let text = format!("{c:?}");
        assert!(!text.contains("very-secret") && !text.contains("cloud-secret"));
        assert!(text.contains("cid"));
    }

    #[test]
    fn configured_per_source() {
        let mut c = YandexConfig::default();
        assert!(!c.configured(Source::Metrika));
        c.app = Some(OAuthApp {
            client_id: "a".into(),
            client_secret: "b".into(),
        });
        assert!(!c.configured(Source::Metrika), "a redirect URI is needed");
        c.redirect_uri = "https://x/cb".into();
        assert!(c.configured(Source::Metrika) && c.configured(Source::Direct));
        assert!(!c.configured(Source::Wordstat));
        assert_eq!(c.app_for(Source::Direct).unwrap().client_id, "a");
        c.direct_app = Some(OAuthApp {
            client_id: "d".into(),
            client_secret: "e".into(),
        });
        assert_eq!(c.app_for(Source::Direct).unwrap().client_id, "d");
        assert_eq!(c.app_with_id("d").unwrap().client_secret, "e");
        assert!(c.app_with_id("z").is_none());
    }

    #[test]
    fn int64_ids_stay_strings() {
        #[derive(Deserialize)]
        struct R {
            #[serde(deserialize_with = "id_string")]
            id: String,
        }
        let r: R = serde_json::from_str(r#"{"id": 9007199254740993}"#).unwrap();
        assert_eq!(r.id, "9007199254740993");
        let r: R = serde_json::from_str(r#"{"id": "42"}"#).unwrap();
        assert_eq!(r.id, "42");
        assert!(serde_json::from_str::<R>(r#"{"id": -1}"#).is_err());
        assert!(serde_json::from_str::<R>(r#"{"id": 1.5}"#).is_err());
        assert!(serde_json::from_str::<R>(r#"{"id": "01"}"#).is_err());
    }
}
