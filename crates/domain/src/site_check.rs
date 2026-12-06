//! Gate 2 «Домен и HTTPS · Компания»: the automatic site check of the passport website.
//! Rules: docs/domain/01-gates-0-2.md «Домен и HTTPS». The network walk lives in `guru-integrations`;
//! everything that decides (the target, the address policy, a hop's outcome, the verdict, the freshness) is here.

use std::net::IpAddr;

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::traffic_services::ServiceStatus;

/// The check policy; an observation made under another policy is never current.
pub const POLICY: &str = "public-site-v1";
/// Budgets of one check (legacy `probe`).
pub const TOTAL_MS: u64 = 20_000;
pub const HOP_MS: u64 = 4_000;
pub const MAX_REQUESTS: u32 = 20;
pub const MAX_HOPS: usize = 6;
/// An observation is trusted for 24 hours: TLS changes cannot be discovered without a new check.
pub const FRESH_HOURS: i64 = 24;
pub const NOTE: &str = "Проверка доверия средствами rustls и корневых сертификатов Mozilla. Это не оценка безопасности сервера, не проверка отзыва сертификата и не сканирование TLS 1.0/1.1. Старые URL страниц не проверяются без их списка.";
pub const NO_ANSWER_NOTE: &str = "Достоверный ответ не получен.";

/// Why a chain stopped (legacy `failure` codes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SiteCheckFailure)]
pub enum FailureCode {
    TlsInvalid,
    HttpError,
    RedirectLoop,
    RedirectLimit,
    RedirectTarget,
    RedirectWrong,
    PrivateAddress,
    InvalidDomain,
    Timeout,
    Network,
    RequestLimit,
}

impl FailureCode {
    pub fn message(self) -> &'static str {
        match self {
            Self::TlsInvalid => {
                "Сертификат не прошёл проверку TLS. Проверьте домен, срок и полную цепочку на хостинге."
            }
            Self::HttpError => {
                "Сайт вернул ошибку HTTP. Исправьте публикацию страницы или ошибку сервера на хостинге."
            }
            Self::RedirectLoop => {
                "Обнаружен цикл переадресаций. Уберите взаимные переходы HTTP/HTTPS или WWW на хостинге."
            }
            Self::RedirectLimit => {
                "Слишком много переходов. Сократите цепочку переадресаций на хостинге."
            }
            Self::RedirectTarget => {
                "Переадресация ведёт за пределы домена проекта или использует небезопасный адрес. Проверьте правила на хостинге."
            }
            Self::RedirectWrong => {
                "Варианты адреса не сходятся к основному HTTPS-адресу из Паспорта. Согласуйте основной адрес и правила переадресаций."
            }
            Self::PrivateAddress => {
                "DNS содержит непубличный адрес: безопасная проверка остановлена. Проверьте публичную DNS-запись."
            }
            Self::InvalidDomain => {
                "Укажите публичный домен без логина и нестандартного порта в Паспорте проекта."
            }
            Self::Timeout => {
                "Время проверки истекло. Проверьте подключение к сети и повторите проверку."
            }
            Self::Network => {
                "Сеть или DNS недоступны для проверки. Проверьте подключение и повторите."
            }
            Self::RequestLimit => {
                "Достигнут лимит запросов. Проверьте длинные цепочки и повторите."
            }
        }
    }

    /// The stored code (`tls_invalid`, `timeout`, …), as serde writes it.
    pub fn key(self) -> &'static str {
        match self {
            Self::TlsInvalid => "tls_invalid",
            Self::HttpError => "http_error",
            Self::RedirectLoop => "redirect_loop",
            Self::RedirectLimit => "redirect_limit",
            Self::RedirectTarget => "redirect_target",
            Self::RedirectWrong => "redirect_wrong",
            Self::PrivateAddress => "private_address",
            Self::InvalidDomain => "invalid_domain",
            Self::Timeout => "timeout",
            Self::Network => "network",
            Self::RequestLimit => "request_limit",
        }
    }

    /// The site itself is wrong (the chain failed) rather than the check being inconclusive.
    pub fn fails(self) -> bool {
        matches!(
            self,
            Self::TlsInvalid
                | Self::HttpError
                | Self::RedirectLoop
                | Self::RedirectLimit
                | Self::RedirectWrong
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SiteCheckVerdict)]
pub enum Verdict {
    Passed,
    Failed,
    Unknown,
}

/// The canonical address checked: `https://{host}/` and the two names a redirect may stay within.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub url: String,
    pub host: String,
    /// The bare name and its `www.` form.
    pub hosts: [String; 2],
}

const RESERVED_SUFFIXES: [&str; 9] = [
    ".localhost",
    ".local",
    ".internal",
    ".lan",
    ".home",
    ".test",
    ".invalid",
    ".onion",
    ".arpa",
];

fn label_ok(l: &str) -> bool {
    let b = l.as_bytes();
    let alnum = |c: &u8| c.is_ascii_lowercase() || c.is_ascii_digit();
    !b.is_empty()
        && b.len() <= 63
        && alnum(&b[0])
        && alnum(&b[b.len() - 1])
        && b.iter().all(|c| alnum(c) || *c == b'-')
}

/// The passport website as a check target: a public domain name (IDN → punycode), no login, no port.
pub fn target(raw: &str) -> Result<Target, FailureCode> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > 2048 {
        return Err(FailureCode::InvalidDomain);
    }
    let lower = raw.to_ascii_lowercase();
    let full = if lower.starts_with("http://") || lower.starts_with("https://") {
        raw.to_owned()
    } else {
        format!("https://{raw}")
    };
    let u = Url::parse(&full).map_err(|_| FailureCode::InvalidDomain)?;
    let host = match u.host() {
        Some(url::Host::Domain(h)) => h.to_ascii_lowercase(),
        _ => return Err(FailureCode::InvalidDomain),
    };
    if !matches!(u.scheme(), "http" | "https")
        || !u.username().is_empty()
        || u.password().is_some()
        || u.port().is_some()
        || host.len() > 253
        || !host.contains('.')
        || !host.split('.').all(label_ok)
        || RESERVED_SUFFIXES.iter().any(|s| host.ends_with(s))
    {
        return Err(FailureCode::InvalidDomain);
    }
    let bare = host.strip_prefix("www.").unwrap_or(&host).to_owned();
    Ok(Target {
        url: format!("https://{host}/"),
        hosts: [bare.clone(), format!("www.{bare}")],
        host,
    })
}

/// The five entry addresses, the canonical one first, without repeats.
pub fn entry_urls(t: &Target) -> Vec<String> {
    let bare = &t.hosts[0];
    let mut out = vec![t.url.clone()];
    for u in [
        format!("http://{bare}/"),
        format!("https://{bare}/"),
        format!("http://www.{bare}/"),
        format!("https://www.{bare}/"),
    ] {
        if !out.contains(&u) {
            out.push(u);
        }
    }
    out
}

fn in_v4(ip: [u8; 4], net: [u8; 4], bits: u32) -> bool {
    let mask = if bits == 0 {
        0
    } else {
        u32::MAX << (32 - bits)
    };
    u32::from_be_bytes(ip) & mask == u32::from_be_bytes(net) & mask
}

fn in_v6(ip: u128, net: u128, bits: u32) -> bool {
    let mask = if bits == 0 {
        0
    } else {
        u128::MAX << (128 - bits)
    };
    ip & mask == net & mask
}

/// Only public addresses are ever connected to (the SSRF denylist of legacy `publicAddress`).
pub fn public_address(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            const DENIED: [([u8; 4], u32); 15] = [
                ([0, 0, 0, 0], 8),
                ([10, 0, 0, 0], 8),
                ([100, 64, 0, 0], 10),
                ([127, 0, 0, 0], 8),
                ([169, 254, 0, 0], 16),
                ([172, 16, 0, 0], 12),
                ([192, 0, 0, 0], 24),
                ([192, 0, 2, 0], 24),
                ([192, 88, 99, 0], 24),
                ([192, 168, 0, 0], 16),
                ([198, 18, 0, 0], 15),
                ([198, 51, 100, 0], 24),
                ([203, 0, 113, 0], 24),
                ([224, 0, 0, 0], 4),
                ([240, 0, 0, 0], 4),
            ];
            !DENIED.iter().any(|(n, b)| in_v4(v4.octets(), *n, *b))
        }
        IpAddr::V6(v6) => {
            const DENIED: [(u128, u32); 4] = [
                (0x2001 << 112, 23),
                ((0x2001 << 112) | (0x0db8 << 96), 32),
                (0x2002 << 112, 16),
                (0x3fff << 112, 20),
            ];
            let bits = u128::from(v6);
            // Conservative global unicast only (2000::/3): also excludes mapped IPv4, NAT64 and link-local.
            let first = v6.segments()[0];
            (0x2000..=0x3fff).contains(&first) && !DENIED.iter().any(|(n, b)| in_v6(bits, *n, *b))
        }
    }
}

/// What the TLS handshake showed about the server certificate (legacy `certificate`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = SiteCheckCertificate)]
pub struct Certificate {
    /// Now is within the validity dates (null: dates unreadable).
    pub valid: Option<bool>,
    /// The certificate names the host.
    #[serde(rename = "match")]
    pub matches: bool,
    /// The chain leads to a trusted root (null: the verifier stopped on another error first).
    pub trust: Option<bool>,
    pub valid_from: Option<DateTime<Utc>>,
    pub valid_to: Option<DateTime<Utc>>,
    /// Whole days left.
    pub days: Option<i64>,
    /// SHA-256 of the certificate, `AB:CD:…`.
    pub fingerprint: String,
    pub issuer: String,
    pub subject: String,
    /// `DNS:a, DNS:b`.
    pub san: String,
    /// The verifier accepted the certificate for this host.
    pub authorized: bool,
    /// The verifier's error, empty when authorized.
    pub error: String,
    pub protocol: String,
}

/// One answered request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = SiteCheckHop)]
pub struct Hop {
    pub url: String,
    /// The HTTP status; null when TLS stopped the request.
    pub code: Option<u16>,
    pub location: String,
    pub certificate: Option<Certificate>,
    pub ip: String,
    /// `tls_invalid` when no request was sent because the certificate failed.
    pub error: Option<FailureCode>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = SiteCheckIssue)]
pub struct Issue {
    pub code: FailureCode,
    pub message: String,
    /// The entry address of the chain.
    pub url: String,
}

/// The walk from one entry address.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = SiteCheckChain)]
pub struct Chain {
    pub start: String,
    pub hops: Vec<Hop>,
    pub result: Verdict,
    pub final_url: Option<String>,
    pub code: Option<u16>,
    pub error: Option<Issue>,
}

impl Chain {
    pub fn new(start: &str) -> Self {
        Chain {
            start: start.to_owned(),
            hops: Vec::new(),
            result: Verdict::Unknown,
            final_url: None,
            code: None,
            error: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = SiteCheckUrlCertificate)]
pub struct UrlCertificate {
    pub url: String,
    #[serde(flatten)]
    pub certificate: Certificate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = SiteCheckLimits)]
pub struct Limits {
    pub total_ms: u64,
    pub max_requests: u32,
    pub max_hops: usize,
}

/// One check of the site: «Общий результат» and «Детали проверки».
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = SiteCheckObservation)]
pub struct Observation {
    pub version: u8,
    pub policy: String,
    /// The canonical `https://host/` checked.
    pub target: String,
    pub checked_at: DateTime<Utc>,
    pub completed_at: DateTime<Utc>,
    pub result: Verdict,
    pub https: Verdict,
    pub redirects: Verdict,
    /// The canonical address' certificate.
    pub certificate: Option<Certificate>,
    pub certificates: Vec<UrlCertificate>,
    pub http_code: Option<u16>,
    pub chains: Vec<Chain>,
    pub issues: Vec<Issue>,
    pub requests: u32,
    pub duration_ms: u64,
    pub limits: Limits,
    pub note: String,
}

/// Where a request goes next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    Redirect(Url),
    /// A 2xx on HTTPS: the chain passed.
    Done,
}

/// The URL stays on the two names of the project, over HTTP(S), without login or port.
pub fn within(t: &Target, u: &Url) -> bool {
    u.host_str().is_some_and(|h| t.hosts.iter().any(|x| x == h))
        && matches!(u.scheme(), "http" | "https")
        && u.username().is_empty()
        && u.password().is_none()
        && u.port().is_none()
}

/// Whether the walk may request `u` (it stays on the project's names, no repeats, no oversized URLs).
pub fn may_request(t: &Target, u: &Url, seen: &[String]) -> Result<(), FailureCode> {
    if !within(t, u) || u.as_str().len() > 4096 {
        return Err(FailureCode::RedirectTarget);
    }
    if seen.iter().any(|s| s == u.as_str()) {
        return Err(FailureCode::RedirectLoop);
    }
    Ok(())
}

/// The outcome of an answered request.
pub fn after_hop(t: &Target, current: &Url, hop: &Hop) -> Result<Next, FailureCode> {
    if let Some(e) = hop.error {
        return Err(e);
    }
    let code = hop.code.unwrap_or(0);
    if matches!(code, 301 | 302 | 303 | 307 | 308) {
        if hop.location.is_empty() {
            return Err(FailureCode::RedirectWrong);
        }
        let mut next = current
            .join(&hop.location)
            .map_err(|_| FailureCode::RedirectTarget)?;
        next.set_fragment(None);
        if !within(t, &next) {
            return Err(FailureCode::RedirectTarget);
        }
        if current.scheme() == "https" && next.scheme() != "https" {
            return Err(FailureCode::RedirectWrong);
        }
        return Ok(Next::Redirect(next));
    }
    if !(200..300).contains(&code) {
        return Err(FailureCode::HttpError);
    }
    if current.scheme() != "https" {
        return Err(FailureCode::RedirectWrong);
    }
    Ok(Next::Done)
}

/// Stops a chain on `code`: its verdict and the issue, with the certificate reasons of a TLS failure.
pub fn stop(chain: &mut Chain, code: FailureCode, host: &str, now: DateTime<Utc>) {
    let mut message = code.message().to_owned();
    if code == FailureCode::TlsInvalid {
        let cert = chain.hops.last().and_then(|h| h.certificate.as_ref());
        let mut reasons = Vec::new();
        if let Some(c) = cert {
            if c.valid == Some(false) {
                reasons.push(if c.valid_to.is_some_and(|t| t <= now) {
                    "Срок сертификата истёк. Продлите или переиздайте сертификат на хостинге.".to_owned()
                } else {
                    "Срок действия сертификата ещё не начался. Проверьте часы компьютера и даты сертификата на хостинге.".to_owned()
                });
            }
            if !c.matches {
                reasons.push(format!("Сертификат не соответствует домену {host}. Установите сертификат для этого имени или исправьте адрес в Паспорте."));
            }
            if c.trust == Some(false) {
                reasons.push("Цепочка сертификатов не доверена или неполна. Установите на хостинге сертификат доверенного УЦ с полной цепочкой.".to_owned());
            }
        }
        if !reasons.is_empty() {
            message = reasons.join(" ");
        }
    }
    chain.result = if code.fails() {
        Verdict::Failed
    } else {
        Verdict::Unknown
    };
    chain.error = Some(Issue {
        code,
        message,
        url: chain.start.clone(),
    });
}

/// The whole observation from the walked chains (the canonical chain first).
pub fn finish(
    t: &Target,
    mut chains: Vec<Chain>,
    requests: u32,
    checked_at: DateTime<Utc>,
    completed_at: DateTime<Utc>,
) -> Observation {
    // The main page may redirect to /ru/ or another path: every passing variant must end on that same URL.
    if let Some(main_final) = chains
        .first()
        .filter(|c| c.result == Verdict::Passed)
        .and_then(|c| c.final_url.clone())
    {
        for c in chains.iter_mut().skip(1) {
            if c.result == Verdict::Passed && c.final_url.as_deref() != Some(&main_final) {
                c.result = Verdict::Failed;
                c.error = Some(Issue {
                    code: FailureCode::RedirectWrong,
                    message: FailureCode::RedirectWrong.message().to_owned(),
                    url: c.start.clone(),
                });
            }
        }
    }
    let issues: Vec<Issue> = chains.iter().filter_map(|c| c.error.clone()).collect();
    let main = chains
        .first()
        .cloned()
        .unwrap_or_else(|| Chain::new(&t.url));
    let certificate = main.hops.iter().find_map(|h| h.certificate.clone());
    let certificates = chains
        .iter()
        .flat_map(|c| c.hops.iter())
        .filter_map(|h| {
            h.certificate.clone().map(|certificate| UrlCertificate {
                url: h.url.clone(),
                certificate,
            })
        })
        .collect();
    let failed = chains.iter().any(|c| c.result == Verdict::Failed);
    let all = chains.iter().all(|c| c.result == Verdict::Passed);
    let main_ok = main.code.is_some_and(|c| (200..300).contains(&c));
    let https = if !main.hops.is_empty()
        && main.hops.iter().all(|h| {
            h.certificate
                .as_ref()
                .is_some_and(|c| c.authorized && c.valid == Some(true) && c.matches)
        })
        && main_ok
    {
        Verdict::Passed
    } else if main.result == Verdict::Failed {
        Verdict::Failed
    } else {
        Verdict::Unknown
    };
    let redirects = if main.result == Verdict::Passed
        && chains.iter().skip(1).all(|c| c.result == Verdict::Passed)
    {
        Verdict::Passed
    } else if failed {
        Verdict::Failed
    } else {
        Verdict::Unknown
    };
    Observation {
        version: 1,
        policy: POLICY.to_owned(),
        target: t.url.clone(),
        checked_at,
        completed_at,
        result: if failed {
            Verdict::Failed
        } else if all {
            Verdict::Passed
        } else {
            Verdict::Unknown
        },
        https,
        redirects,
        certificate,
        certificates,
        http_code: main.code.or_else(|| main.hops.last().and_then(|h| h.code)),
        requests,
        duration_ms: u64::try_from((completed_at - checked_at).num_milliseconds()).unwrap_or(0),
        limits: Limits {
            total_ms: TOTAL_MS,
            max_requests: MAX_REQUESTS,
            max_hops: MAX_HOPS,
        },
        note: NOTE.to_owned(),
        issues,
        chains,
    }
}

/// A check that got no trustworthy answer at all (an unusable address, the network): kept in the history.
pub fn inconclusive(target_url: &str, code: FailureCode, at: DateTime<Utc>) -> Observation {
    Observation {
        version: 1,
        policy: POLICY.to_owned(),
        target: target_url.to_owned(),
        checked_at: at,
        completed_at: at,
        result: Verdict::Unknown,
        https: Verdict::Unknown,
        redirects: Verdict::Unknown,
        certificate: None,
        certificates: Vec::new(),
        http_code: None,
        chains: Vec::new(),
        issues: vec![Issue {
            code,
            message: code.message().to_owned(),
            url: target_url.to_owned(),
        }],
        requests: 0,
        duration_ms: 0,
        limits: Limits {
            total_ms: TOTAL_MS,
            max_requests: MAX_REQUESTS,
            max_hops: MAX_HOPS,
        },
        note: NO_ANSWER_NOTE.to_owned(),
    }
}

/// The canonical target of the passport website as legacy keeps it (`https://host/`), or empty.
pub fn passport_target(website: &str) -> String {
    target(website).map(|t| t.url).unwrap_or_default()
}

/// The observation still describes the site: same policy and address, under 24 hours old, and a passed
/// check holds no certificate that has expired since.
pub fn current(o: &Observation, target_url: &str, now: DateTime<Utc>) -> bool {
    if o.policy != POLICY || target_url.is_empty() || o.target != target_url {
        return false;
    }
    let age = now - o.checked_at;
    if age < Duration::zero() || age >= Duration::hours(FRESH_HOURS) {
        return false;
    }
    o.result != Verdict::Passed
        || !o
            .certificates
            .iter()
            .any(|c| c.certificate.valid_to.is_some_and(|t| t <= now))
}

/// The block status: not started without a check, «В работе» while stale or inconclusive.
pub fn status(o: Option<&Observation>, target_url: &str, now: DateTime<Utc>) -> ServiceStatus {
    let Some(o) = o else {
        return ServiceStatus::NotStarted;
    };
    if !current(o, target_url, now) {
        return ServiceStatus::InProgress;
    }
    match o.result {
        Verdict::Failed => ServiceStatus::Problem,
        Verdict::Passed => ServiceStatus::Ready,
        Verdict::Unknown => ServiceStatus::InProgress,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> DateTime<Utc> {
        "2026-12-06T12:00:00Z".parse().unwrap()
    }

    fn cert(ok: bool) -> Certificate {
        Certificate {
            valid: Some(ok),
            matches: true,
            trust: Some(true),
            valid_from: Some("2026-10-01T00:00:00Z".parse().unwrap()),
            valid_to: Some(if ok {
                "2027-01-01T00:00:00Z".parse().unwrap()
            } else {
                "2026-12-01T00:00:00Z".parse().unwrap()
            }),
            days: Some(26),
            fingerprint: "AB".into(),
            issuer: "R3".into(),
            subject: "site.ru".into(),
            san: "DNS:site.ru".into(),
            authorized: ok,
            error: String::new(),
            protocol: "TLSv1.3".into(),
        }
    }

    fn hop(url: &str, code: u16, location: &str) -> Hop {
        Hop {
            url: url.into(),
            code: Some(code),
            location: location.into(),
            certificate: url.starts_with("https").then(|| cert(true)),
            ip: "93.184.216.34".into(),
            error: None,
        }
    }

    /// «Домен и HTTPS»: the address is the passport website as a public `https://host/`.
    #[test]
    fn domain_https_target() {
        let t = target("Site.RU/path?x").unwrap();
        assert_eq!(t.url, "https://site.ru/");
        assert_eq!(t.hosts, ["site.ru".to_owned(), "www.site.ru".to_owned()]);
        assert_eq!(target("http://www.site.ru").unwrap().host, "www.site.ru");
        assert_eq!(target("пример.рф").unwrap().host, "xn--e1afmkfd.xn--p1ai");
        for bad in [
            "",
            "localhost",
            "site.local",
            "1.2.3.4",
            "https://user:pw@site.ru",
            "site.ru:8443",
            "ftp://site.ru",
            "-a.ru",
        ] {
            assert_eq!(target(bad), Err(FailureCode::InvalidDomain), "{bad}");
        }
        assert_eq!(
            entry_urls(&t),
            vec![
                "https://site.ru/",
                "http://site.ru/",
                "http://www.site.ru/",
                "https://www.site.ru/"
            ]
        );
    }

    /// «Домен и HTTPS»: only public addresses are connected to.
    #[test]
    fn domain_https_public_addresses() {
        for ip in [
            "10.1.2.3",
            "127.0.0.1",
            "169.254.1.1",
            "172.20.0.1",
            "192.168.1.1",
            "100.64.0.1",
            "0.1.2.3",
            "224.0.0.1",
            "::1",
            "fe80::1",
            "::ffff:8.8.8.8",
            "2001:db8::1",
            "64:ff9b::1",
            "fc00::1",
        ] {
            assert!(!public_address(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["8.8.8.8", "93.184.216.34", "2a00:1450:4010::64"] {
            assert!(public_address(ip.parse().unwrap()), "{ip}");
        }
    }

    /// «Домен и HTTPS»: redirects stay on the project's names and never go back to HTTP.
    #[test]
    fn domain_https_hops() {
        let t = target("site.ru").unwrap();
        let http = Url::parse("http://site.ru/").unwrap();
        let https = Url::parse("https://site.ru/").unwrap();
        assert_eq!(
            after_hop(&t, &http, &hop("http://site.ru/", 301, "https://site.ru/")),
            Ok(Next::Redirect(https.clone()))
        );
        assert_eq!(
            after_hop(&t, &https, &hop("https://site.ru/", 302, "http://site.ru/")),
            Err(FailureCode::RedirectWrong)
        );
        assert_eq!(
            after_hop(
                &t,
                &https,
                &hop("https://site.ru/", 301, "https://evil.ru/")
            ),
            Err(FailureCode::RedirectTarget)
        );
        assert_eq!(
            after_hop(&t, &https, &hop("https://site.ru/", 301, "")),
            Err(FailureCode::RedirectWrong)
        );
        assert_eq!(
            after_hop(&t, &https, &hop("https://site.ru/", 500, "")),
            Err(FailureCode::HttpError)
        );
        assert_eq!(
            after_hop(&t, &http, &hop("http://site.ru/", 200, "")),
            Err(FailureCode::RedirectWrong)
        );
        assert_eq!(
            after_hop(&t, &https, &hop("https://site.ru/", 200, "")),
            Ok(Next::Done)
        );
        assert_eq!(
            may_request(&t, &https, &["https://site.ru/".into()]),
            Err(FailureCode::RedirectLoop)
        );
    }

    fn passed(start: &str, end: &str) -> Chain {
        let mut c = Chain::new(start);
        c.hops.push(hop(end, 200, ""));
        c.result = Verdict::Passed;
        c.final_url = Some(end.into());
        c.code = Some(200);
        c
    }

    /// «Домен и HTTPS»: every variant must converge on the canonical final URL.
    #[test]
    fn domain_https_verdict() {
        let t = target("site.ru").unwrap();
        let chains: Vec<Chain> = entry_urls(&t)
            .iter()
            .map(|u| passed(u, "https://site.ru/ru/"))
            .collect();
        let o = finish(&t, chains.clone(), 8, now(), now());
        assert_eq!(
            (o.result, o.https, o.redirects),
            (Verdict::Passed, Verdict::Passed, Verdict::Passed)
        );
        assert_eq!(o.http_code, Some(200));

        let mut split = chains.clone();
        split[3] = passed(&split[3].start.clone(), "https://www.site.ru/");
        let o = finish(&t, split, 8, now(), now());
        assert_eq!(o.result, Verdict::Failed);
        assert_eq!(o.redirects, Verdict::Failed);
        assert_eq!(o.https, Verdict::Passed);
        assert_eq!(o.issues[0].code, FailureCode::RedirectWrong);

        let mut tls = chains;
        let mut bad = Chain::new("https://site.ru/");
        bad.hops.push(Hop {
            code: None,
            certificate: Some(cert(false)),
            error: Some(FailureCode::TlsInvalid),
            ..hop("https://site.ru/", 0, "")
        });
        stop(&mut bad, FailureCode::TlsInvalid, "site.ru", now());
        assert!(
            bad.error
                .as_ref()
                .unwrap()
                .message
                .starts_with("Срок сертификата истёк")
        );
        tls[0] = bad;
        let o = finish(&t, tls, 8, now(), now());
        assert_eq!((o.result, o.https), (Verdict::Failed, Verdict::Failed));

        let mut net = Chain::new("https://site.ru/");
        stop(&mut net, FailureCode::Timeout, "site.ru", now());
        assert_eq!(net.result, Verdict::Unknown);
    }

    /// «Домен и HTTPS»: status from the latest check, which is trusted for 24 hours.
    #[test]
    fn domain_https_status() {
        let t = target("site.ru").unwrap();
        let chains: Vec<Chain> = entry_urls(&t)
            .iter()
            .map(|u| passed(u, "https://site.ru/"))
            .collect();
        let o = finish(&t, chains, 5, now(), now());
        assert_eq!(status(None, &t.url, now()), ServiceStatus::NotStarted);
        assert_eq!(status(Some(&o), &t.url, now()), ServiceStatus::Ready);
        assert_eq!(
            status(Some(&o), &t.url, now() + Duration::hours(24)),
            ServiceStatus::InProgress
        );
        assert_eq!(
            status(Some(&o), "https://other.ru/", now()),
            ServiceStatus::InProgress
        );
        let expired = now() + Duration::days(30);
        let mut late = o.clone();
        late.checked_at = expired - Duration::hours(1);
        assert_eq!(
            status(Some(&late), &t.url, expired),
            ServiceStatus::InProgress
        );
        let failed = Observation {
            result: Verdict::Failed,
            ..o.clone()
        };
        assert_eq!(status(Some(&failed), &t.url, now()), ServiceStatus::Problem);
        let unknown = inconclusive(&t.url, FailureCode::Network, now());
        assert_eq!(
            status(Some(&unknown), &t.url, now()),
            ServiceStatus::InProgress
        );
        assert_eq!(passport_target(" www.Site.ru "), "https://www.site.ru/");
    }
}
