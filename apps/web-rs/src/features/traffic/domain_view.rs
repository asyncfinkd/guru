//! Pure rules of «Домен и HTTPS» and «Сверка страницы». Port of `domain-view.ts`
//! and the raw check as `JSON.stringify` prints it.

use chrono::{DateTime, Utc};
use guru_contracts::{
    DomainService, SiteCheckCertificate, SiteCheckChain, SiteCheckHop, SiteCheckIssue,
    SiteCheckLimits, SiteCheckObservation, SiteCheckUrlCertificate, SiteCheckVerdict,
};
use serde::ser::{Serialize, SerializeMap, Serializer};

/// The key of «Общий результат».
pub fn domain_result(domain: &DomainService) -> &'static str {
    match &domain.latest {
        None => "not_checked",
        Some(_) if !domain.current => "stale",
        Some(check) => check_result(check.result),
    }
}

pub const fn check_result(result: SiteCheckVerdict) -> &'static str {
    match result {
        SiteCheckVerdict::Passed => "ready",
        SiteCheckVerdict::Failed => "attention",
        SiteCheckVerdict::Unknown => "unknown",
    }
}

/// A fact line: yes, «Проблема» or «Не проверено» (`None`).
pub const fn verdict(value: SiteCheckVerdict) -> Option<bool> {
    match value {
        SiteCheckVerdict::Passed => Some(true),
        SiteCheckVerdict::Failed => Some(false),
        SiteCheckVerdict::Unknown => None,
    }
}

/// «Действителен» needs dates and trust; a failure of either is a problem.
pub fn certificate_fact(certificate: Option<&SiteCheckCertificate>) -> Option<bool> {
    let certificate = certificate?;
    match (certificate.valid, certificate.trust) {
        (Some(true), Some(true)) => Some(true),
        (Some(false), _) | (_, Some(false)) => Some(false),
        _ => None,
    }
}

/// «N дн.» counted to now; none when not known.
pub fn days_left(certificate: Option<&SiteCheckCertificate>, now: DateTime<Utc>) -> Option<i64> {
    let end = certificate?.valid_to?;
    Some((end - now).num_milliseconds().div_euclid(86_400_000))
}

/// The issue messages once each.
pub fn issue_messages(check: &SiteCheckObservation) -> Vec<String> {
    check.issues.iter().fold(Vec::new(), |mut messages, issue| {
        if !messages.contains(&issue.message) {
            messages.push(issue.message.clone());
        }
        messages
    })
}

/// A part of the check with its keys in the order of the API answer, which React
/// prints as received; the generated types sort them.
struct Ordered<'a, T>(&'a T);

fn ordered<T>(items: &[T]) -> Vec<Ordered<'_, T>> {
    items.iter().map(Ordered).collect()
}

fn certificate_entries<M: SerializeMap>(
    map: &mut M,
    certificate: &SiteCheckCertificate,
) -> Result<(), M::Error> {
    map.serialize_entry("valid", &certificate.valid)?;
    map.serialize_entry("match", &certificate.r#match)?;
    map.serialize_entry("trust", &certificate.trust)?;
    map.serialize_entry("valid_from", &certificate.valid_from)?;
    map.serialize_entry("valid_to", &certificate.valid_to)?;
    map.serialize_entry("days", &certificate.days)?;
    map.serialize_entry("fingerprint", &certificate.fingerprint)?;
    map.serialize_entry("issuer", &certificate.issuer)?;
    map.serialize_entry("subject", &certificate.subject)?;
    map.serialize_entry("san", &certificate.san)?;
    map.serialize_entry("authorized", &certificate.authorized)?;
    map.serialize_entry("error", &certificate.error)?;
    map.serialize_entry("protocol", &certificate.protocol)
}

impl Serialize for Ordered<'_, SiteCheckCertificate> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        certificate_entries(&mut map, self.0)?;
        map.end()
    }
}

impl Serialize for Ordered<'_, SiteCheckUrlCertificate> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("url", &self.0.url)?;
        certificate_entries(&mut map, &self.0.certificate)?;
        map.end()
    }
}

macro_rules! in_order {
    ($type:ty, $it:ident, $($key:literal: $value:expr),* $(,)?) => {
        impl Serialize for Ordered<'_, $type> {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let $it = self.0;
                let mut map = serializer.serialize_map(None)?;
                $(map.serialize_entry($key, &$value)?;)*
                map.end()
            }
        }
    };
}

in_order!(SiteCheckHop, hop,
    "url": hop.url, "code": hop.code, "location": hop.location,
    "certificate": hop.certificate.as_ref().map(Ordered), "ip": hop.ip, "error": hop.error);
in_order!(SiteCheckIssue, issue,
    "code": issue.code, "message": issue.message, "url": issue.url);
in_order!(SiteCheckChain, chain,
    "start": chain.start, "hops": ordered(&chain.hops), "result": chain.result,
    "final_url": chain.final_url, "code": chain.code, "error": chain.error.as_ref().map(Ordered));
in_order!(SiteCheckLimits, limits,
    "total_ms": limits.total_ms, "max_requests": limits.max_requests, "max_hops": limits.max_hops);
in_order!(SiteCheckObservation, check,
    "version": check.version, "policy": check.policy, "target": check.target,
    "checked_at": check.checked_at, "completed_at": check.completed_at, "result": check.result,
    "https": check.https, "redirects": check.redirects,
    "certificate": check.certificate.as_ref().map(Ordered),
    "certificates": ordered(&check.certificates), "http_code": check.http_code,
    "chains": ordered(&check.chains), "issues": ordered(&check.issues),
    "requests": check.requests, "duration_ms": check.duration_ms,
    "limits": Ordered(&check.limits), "note": check.note);

/// `JSON.stringify(observation, null, 2)`.
pub fn check_json(check: &SiteCheckObservation) -> String {
    serde_json::to_string_pretty(&Ordered(check)).unwrap_or_default()
}

pub fn certificates_json(check: &SiteCheckObservation) -> String {
    serde_json::to_string_pretty(&ordered(&check.certificates)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the API sends it (`guru_domain::site_check::Observation`).
    const CHECK: &str = r#"{
  "version": 1,
  "policy": "p",
  "target": "https://example.com/",
  "checked_at": "2026-12-06T12:00:00.123456Z",
  "completed_at": "2026-12-06T12:00:01Z",
  "result": "failed",
  "https": "passed",
  "redirects": "unknown",
  "certificate": null,
  "certificates": [
    {
      "url": "https://example.com/",
      "valid": true,
      "match": true,
      "trust": null,
      "valid_from": null,
      "valid_to": "2026-12-11T00:00:00Z",
      "days": 4,
      "fingerprint": "f",
      "issuer": "i",
      "subject": "s",
      "san": "«n»",
      "authorized": true,
      "error": "",
      "protocol": "TLSv1.3"
    }
  ],
  "http_code": 200,
  "chains": [
    {
      "start": "http://example.com/",
      "hops": [
        {
          "url": "http://example.com/",
          "code": 301,
          "location": "https://example.com/",
          "certificate": null,
          "ip": "93.184.216.34",
          "error": "timeout"
        }
      ],
      "result": "passed",
      "final_url": null,
      "code": 200,
      "error": {
        "code": "redirect_wrong",
        "message": "m",
        "url": "a"
      }
    }
  ],
  "issues": [
    {
      "code": "redirect_wrong",
      "message": "m",
      "url": "a"
    },
    {
      "code": "redirect_wrong",
      "message": "m",
      "url": "b"
    }
  ],
  "requests": 3,
  "duration_ms": 420,
  "limits": {
    "total_ms": 20000,
    "max_requests": 12,
    "max_hops": 5
  },
  "note": "n"
}"#;

    fn check() -> SiteCheckObservation {
        serde_json::from_str(CHECK).expect("check")
    }

    #[test]
    fn prints_the_check_as_received() {
        assert_eq!(check_json(&check()), CHECK);
        let mut check = check();
        assert!(certificates_json(&check).starts_with("[\n  {\n    \"url\""));
        check.certificates.clear();
        assert_eq!(certificates_json(&check), "[]");
    }

    #[test]
    fn names_the_overall_result() {
        let domain = |latest: Option<SiteCheckVerdict>, current| DomainService {
            address: String::new(),
            current,
            history: Vec::new(),
            history_count: 0,
            latest: latest.map(|result| SiteCheckObservation { result, ..check() }),
            status: guru_contracts::ServiceStatus::NotStarted,
        };
        use SiteCheckVerdict::*;
        assert_eq!(domain_result(&domain(None, false)), "not_checked");
        assert_eq!(domain_result(&domain(Some(Passed), false)), "stale");
        assert_eq!(domain_result(&domain(Some(Passed), true)), "ready");
        assert_eq!(domain_result(&domain(Some(Failed), true)), "attention");
        assert_eq!(domain_result(&domain(Some(Unknown), true)), "unknown");
    }

    #[test]
    fn reads_the_facts() {
        let of = |valid, trust| SiteCheckCertificate {
            valid,
            trust,
            ..check().certificates.remove(0).certificate
        };
        let fact = |valid, trust| certificate_fact(Some(&of(valid, trust)));
        assert_eq!(fact(Some(true), Some(true)), Some(true));
        assert_eq!(fact(Some(true), Some(false)), Some(false));
        assert_eq!(fact(Some(true), None), None);
        assert_eq!(certificate_fact(None), None);
        let certificate = of(None, None);
        let days = |now: &str| days_left(Some(&certificate), now.parse().expect("time"));
        assert_eq!(days("2026-12-06T12:00:00Z"), Some(4));
        assert_eq!(days("2026-12-11T00:00:01Z"), Some(-1));
        assert_eq!(days_left(None, Utc::now()), None);
        assert_eq!(issue_messages(&check()), ["m"]);
    }
}
