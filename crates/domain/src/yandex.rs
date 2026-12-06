//! Project passport «Подключение источников данных» (docs/integrations/yandex.md, docs/domain/01-gates-0-2.md
//! «Project passport · Подключение источников данных»): the four Yandex sources, the OAuth scope each needs, the
//! project target the resources are matched against and the state a card shows.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// A data source of the passport, in the order of the cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = YandexSource)]
pub enum Source {
    Webmaster,
    Metrika,
    Wordstat,
    Direct,
}

impl Source {
    pub const ALL: [Source; 4] = [
        Source::Webmaster,
        Source::Metrika,
        Source::Wordstat,
        Source::Direct,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Source::Webmaster => "webmaster",
            Source::Metrika => "metrika",
            Source::Wordstat => "wordstat",
            Source::Direct => "direct",
        }
    }

    pub fn parse(raw: &str) -> Option<Source> {
        Source::ALL.into_iter().find(|s| s.key() == raw)
    }

    /// The Yandex OAuth scope the source asks for and must get back (legacy `OAUTH_SCOPE`). Wordstat does not use
    /// Yandex ID OAuth: it is the Yandex Cloud Search API with a server key.
    pub fn oauth_scope(self) -> Option<&'static str> {
        match self {
            Source::Webmaster => Some("webmaster:hostinfo webmaster:verify"),
            Source::Metrika => Some("metrika:read"),
            Source::Direct => Some("direct:api"),
            Source::Wordstat => None,
        }
    }
}

/// The project target of the sources (legacy `g2AutoSiteTarget`): the host of the project site as
/// `https://<host>/`, with or without a scheme typed; empty site, other schemes, a port or credentials give none.
pub fn target(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    let lower = raw.to_ascii_lowercase();
    let with_scheme = if lower.starts_with("http://") || lower.starts_with("https://") {
        raw.to_owned()
    } else if lower.contains("://") {
        return None;
    } else {
        format!("https://{raw}")
    };
    let url = url::Url::parse(&with_scheme).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    Some(format!("https://{}/", url.host_str()?))
}

/// A site address as Yandex Webmaster lists it, accepted only when it is exactly an `https` root of a public host
/// (legacy `site()`): no credentials, port, query, fragment or path; an IP or `.localhost` is never a project.
pub fn exact_site(raw: &str) -> Option<String> {
    let url = url::Url::parse(raw.trim()).ok()?;
    let host = url.host_str()?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || !host.contains('.')
        || host.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        || host.ends_with(".localhost")
        || url.query().is_some()
        || url.fragment().is_some()
        || url.path() != "/"
    {
        return None;
    }
    Some(format!("https://{host}/"))
}

/// The Yandex token answer must hold every scope the source asked for (legacy `tokens()` scope check).
pub fn scope_covers(granted: &str, required: &str) -> bool {
    let granted: Vec<&str> = granted.split_whitespace().collect();
    required.split_whitespace().all(|s| granted.contains(&s))
}

/// A Metrika counter belongs to the project when its site, its second site or one of its mirrors has the target's
/// host (legacy `metrikaDomain`). Values may come with or without a scheme.
pub fn metrika_site_matches(sites: &[&str], target: &str) -> bool {
    let Some(host) = url::Url::parse(target)
        .ok()
        .and_then(|u| u.host_str().map(str::to_owned))
    else {
        return false;
    };
    sites.iter().any(|raw| {
        let raw = raw.trim();
        if raw.is_empty() {
            return false;
        }
        let with_scheme = if raw.contains("://") {
            raw.to_owned()
        } else {
            format!("https://{raw}")
        };
        url::Url::parse(&with_scheme)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.eq_ignore_ascii_case(&host)))
            .unwrap_or(false)
    })
}

/// What a card says about its source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = YandexConnectionState)]
pub enum ConnectionState {
    /// The server has no OAuth application (or, for Wordstat, no Cloud key): «не настроено».
    NotConfigured,
    /// No authorized account: «Не подключён», «Подключить».
    NotConnected,
    /// The grant expired or was revoked: «Не подключён», «Авторизовать заново».
    Reauthorize,
    /// Authorized, but no resource of this project is bound and confirmed yet.
    Authorized,
    /// Authorized and the project resource is bound with access confirmed through the API: «Подключён».
    Connected,
}

/// The stored account facts the state depends on.
#[derive(Debug, Clone, Copy, Default)]
pub struct AccountFacts<'a> {
    pub reauthorize: bool,
    /// The project target the bound resource was confirmed for.
    pub resource_target: Option<&'a str>,
    pub access_available: bool,
}

/// The card state (legacy `guruPassportSourceModel`: available = authorized ∧ bound ∧ access confirmed for the
/// current target). A resource bound for another site no longer counts.
pub fn connection_state(
    configured: bool,
    account: Option<AccountFacts<'_>>,
    target: Option<&str>,
) -> ConnectionState {
    if !configured {
        return ConnectionState::NotConfigured;
    }
    let Some(a) = account else {
        return ConnectionState::NotConnected;
    };
    if a.reauthorize {
        return ConnectionState::Reauthorize;
    }
    match (a.resource_target, target) {
        (Some(bound), Some(t)) if bound == t && a.access_available => ConnectionState::Connected,
        _ => ConnectionState::Authorized,
    }
}

/// Codes that say the account has no access to the project resource (legacy `GURU_PASSPORT_DELEGATION_DENIALS`):
/// the guide then asks to grant the rights again.
pub const DENIALS: [&str; 11] = [
    "authorization_required",
    "authorization_revoked",
    "permission_missing",
    "resource_mismatch",
    "host_not_found",
    "host_not_verified",
    "main_mirror_mismatch",
    "direct_access_required",
    "advertiser_not_delegated",
    "advertiser_outside_account",
    "campaign_access_missing",
];

/// The status line of «Как предоставить доступ» (legacy `guruPassportDelegationStatusHtml`, without the live
/// in-flight check).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = YandexGuideNote)]
pub enum GuideNote {
    /// «Укажите адрес сайта проекта.»
    NoSite,
    /// «Права подтверждены через API. Повторно предоставлять их не нужно.» (the last check confirmed them)
    Confirmed,
    /// «Текущая проверка не подтвердила доступ. <action>»
    Denied,
    /// «Права ещё не проверены для текущих настроек.»
    NotChecked,
    /// «Для проверки нужен авторизованный аккаунт в «Подключении источников данных».»
    NeedsAccount,
}

pub fn guide_note(
    target: Option<&str>,
    state: ConnectionState,
    last_error: Option<&str>,
) -> GuideNote {
    if state == ConnectionState::Reauthorize || last_error.is_some_and(|e| DENIALS.contains(&e)) {
        return GuideNote::Denied;
    }
    if target.is_none() {
        return GuideNote::NoSite;
    }
    match state {
        ConnectionState::Connected => GuideNote::Confirmed,
        ConnectionState::Authorized => GuideNote::NotChecked,
        _ => GuideNote::NeedsAccount,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yandex_guide_note() {
        let t = Some("https://shop.ru/");
        assert_eq!(
            guide_note(None, ConnectionState::NotConnected, None),
            GuideNote::NoSite
        );
        assert_eq!(
            guide_note(t, ConnectionState::NotConnected, None),
            GuideNote::NeedsAccount
        );
        assert_eq!(
            guide_note(t, ConnectionState::NotConfigured, None),
            GuideNote::NeedsAccount
        );
        assert_eq!(
            guide_note(t, ConnectionState::Authorized, None),
            GuideNote::NotChecked
        );
        assert_eq!(
            guide_note(t, ConnectionState::Connected, None),
            GuideNote::Confirmed
        );
        assert_eq!(
            guide_note(t, ConnectionState::Authorized, Some("host_not_verified")),
            GuideNote::Denied
        );
        assert_eq!(
            guide_note(t, ConnectionState::Authorized, Some("rate_limit")),
            GuideNote::NotChecked
        );
        assert_eq!(
            guide_note(t, ConnectionState::Reauthorize, None),
            GuideNote::Denied
        );
    }

    #[test]
    fn yandex_sources_order_and_scopes() {
        assert_eq!(
            Source::ALL.map(Source::key),
            ["webmaster", "metrika", "wordstat", "direct"]
        );
        assert_eq!(Source::parse("direct"), Some(Source::Direct));
        assert_eq!(Source::parse("vk"), None);
        assert_eq!(
            Source::Webmaster.oauth_scope(),
            Some("webmaster:hostinfo webmaster:verify")
        );
        assert_eq!(Source::Metrika.oauth_scope(), Some("metrika:read"));
        assert_eq!(Source::Direct.oauth_scope(), Some("direct:api"));
        assert_eq!(Source::Wordstat.oauth_scope(), None);
    }

    #[test]
    fn yandex_project_target() {
        assert_eq!(target("shop.ru").as_deref(), Some("https://shop.ru/"));
        assert_eq!(
            target("http://Shop.ru/catalog?x=1").as_deref(),
            Some("https://shop.ru/")
        );
        assert_eq!(target("test").as_deref(), Some("https://test/"));
        assert_eq!(target(" "), None);
        assert_eq!(target("https://shop.ru:8443/"), None);
        assert_eq!(target("https://u:p@shop.ru/"), None);
        assert_eq!(target("ftp://shop.ru/"), None);
    }

    #[test]
    fn yandex_exact_site() {
        assert_eq!(
            exact_site("https://shop.ru/").as_deref(),
            Some("https://shop.ru/")
        );
        assert_eq!(
            exact_site("https://shop.ru").as_deref(),
            Some("https://shop.ru/")
        );
        assert_eq!(exact_site("http://shop.ru/"), None);
        assert_eq!(exact_site("https://shop.ru/a"), None);
        assert_eq!(exact_site("https://shop.ru:444/"), None);
        assert_eq!(exact_site("https://1.2.3.4/"), None);
        assert_eq!(exact_site("https://a.localhost/"), None);
        assert_eq!(exact_site("https://test/"), None);
    }

    #[test]
    fn yandex_scope_check() {
        assert!(scope_covers("metrika:read login:info", "metrika:read"));
        assert!(scope_covers(
            "webmaster:verify webmaster:hostinfo",
            "webmaster:hostinfo"
        ));
        assert!(!scope_covers("metrika:write", "metrika:read"));
        assert!(!scope_covers("", "direct:api"));
    }

    #[test]
    fn yandex_metrika_counter_site() {
        let t = "https://shop.ru/";
        assert!(metrika_site_matches(&["shop.ru"], t));
        assert!(metrika_site_matches(&["", "https://SHOP.ru/path"], t));
        assert!(!metrika_site_matches(&["www.shop.ru"], t));
        assert!(!metrika_site_matches(&[], t));
    }

    #[test]
    fn yandex_connection_state() {
        let t = Some("https://shop.ru/");
        assert_eq!(
            connection_state(false, None, t),
            ConnectionState::NotConfigured
        );
        assert_eq!(
            connection_state(true, None, t),
            ConnectionState::NotConnected
        );
        let bound = AccountFacts {
            reauthorize: false,
            resource_target: Some("https://shop.ru/"),
            access_available: true,
        };
        assert_eq!(
            connection_state(true, Some(bound), t),
            ConnectionState::Connected
        );
        assert_eq!(
            connection_state(true, Some(bound), Some("https://other.ru/")),
            ConnectionState::Authorized
        );
        assert_eq!(
            connection_state(
                true,
                Some(AccountFacts {
                    access_available: false,
                    ..bound
                }),
                t
            ),
            ConnectionState::Authorized
        );
        assert_eq!(
            connection_state(
                true,
                Some(AccountFacts {
                    reauthorize: true,
                    ..bound
                }),
                t
            ),
            ConnectionState::Reauthorize
        );
    }
}
