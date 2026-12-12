//! The automatic checks of «Яндекс Вебмастер · Компания» (legacy `readSetupAudit`, `g2wmSetupApiStatus`,
//! `g2wmSetupSitemapIssue` in `gate2-webmaster-unified.js`; `diagnose` with `discover` in `site-check.cjs`;
//! `g2wmDiagnosticResult`, `g2wmAutomaticStepStatus`). Two sources, read by «Проверить Вебмастер» / «Проверить
//! Яндекс» together:
//!
//! - the Webmaster API (`/diagnostics`, `/sitemaps` of the bound host) decides 1.1, 1.2 and can lower 2.2 / 3.4;
//! - the public crawl (robots.txt, Sitemap files, the published pages) decides 2.1, 2.2 and 3.4.
//!
//! Everything that decides lives here; the network walk is in `guru-integrations`.
//! Rules: docs/domain/01-gates-0-2.md «Яндекс Вебмастер · автоматические проверки».

use std::collections::BTreeSet;
use std::sync::LazyLock;

use chrono::{DateTime, Duration, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;
use utoipa::ToSchema;

use crate::legal_check::{Response, decode_entities};
use crate::site_check::{FailureCode, Target, Verdict, within};
use crate::traffic_services::StepState;

/// The crawl policy; an observation made under another policy is never current.
pub const POLICY: &str = "webmaster-pages-v3";
/// Both observations are trusted for 24 hours (legacy `86400000`).
pub const FRESH_HOURS: i64 = 24;
/// At most this many Sitemap files a run (legacy `files.length>=8`).
pub const MAX_FILES: usize = 8;
/// At most this many diagnostics / Sitemap rows of the API are kept (legacy `slice(0, 100)`).
pub const MAX_API_ROWS: usize = 100;

fn re(p: &str) -> Regex {
    Regex::new(p).expect("a fixed pattern compiles")
}

// ---------- Webmaster API ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = WebmasterPartStatus)]
pub enum PartStatus {
    /// The API answered and the answer had the expected shape.
    Data,
    Unavailable,
}

/// An active problem of the site in Webmaster «Диагностика» (`state = PRESENT`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterDiagnosticIssue)]
pub struct DiagnosticIssue {
    /// `NO_SITEMAPS`, `ERRORS_IN_SITEMAPS`, `MAIN_PAGE_ERROR`, …
    pub code: String,
    /// `FATAL`, `CRITICAL`, `POSSIBLE_PROBLEM`, `RECOMMENDATION`; empty when Yandex gave none.
    pub severity: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterDiagnostics)]
pub struct Diagnostics {
    pub status: PartStatus,
    /// Why the part is unavailable (`api_schema`, `permission_missing`, …).
    pub error: String,
    pub issues: Vec<DiagnosticIssue>,
    /// No diagnostics at all, one of them `UNDEFINED`, or more than 100 problems.
    pub incomplete: bool,
}

/// A Sitemap file Yandex knows for the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterSitemapFile)]
pub struct SitemapFile {
    pub url: String,
    /// When the robot last read it; none → «чтение не подтверждено».
    pub checked_at: Option<DateTime<Utc>>,
    /// Errors Yandex found in it; none when not reported.
    pub errors: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterSitemaps)]
pub struct Sitemaps {
    pub status: PartStatus,
    pub error: String,
    pub files: Vec<SitemapFile>,
    /// 100 files or more, or a row outside the project site.
    pub incomplete: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterReports)]
pub struct Reports {
    pub diagnostics: Diagnostics,
    pub sitemaps: Sitemaps,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = WebmasterApiStatus)]
pub enum ApiStatus {
    /// The bound host is verified and was read.
    Connected,
    Unavailable,
}

/// One read of the Webmaster API for the setup (legacy `reviews.s12.setupApiV1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterApiAudit)]
pub struct ApiAudit {
    /// The site the read was made for (`https://host/`).
    pub target: String,
    pub checked_at: DateTime<Utc>,
    pub status: ApiStatus,
    /// The provider or connection code when the host could not be read (`authorization_required`,
    /// `host_not_found`, `host_not_verified`, `permission_missing`, `rate_limit`, …).
    pub error: String,
    /// The diagnostics and Sitemap parts; none when the host could not be read.
    pub reports: Option<Reports>,
}

/// An address the API returned, kept only when it is on the project site (legacy `pageUrl`).
fn site_url(value: Option<&str>, target: &str) -> Option<String> {
    let u = Url::parse(value?).ok()?;
    let t = Url::parse(target).ok()?;
    (u.origin() == t.origin() && u.username().is_empty() && u.password().is_none())
        .then(|| u.as_str().chars().take(2048).collect())
}

static CODE: LazyLock<Regex> = LazyLock::new(|| re(r"^[A-Z][A-Z_0-9]{0,79}$"));
static SEVERITY: LazyLock<Regex> = LazyLock::new(|| re(r"^[A-Z_]{1,30}$"));

/// `GET …/diagnostics` → the active problems (legacy `readSetupAudit` «diagnostics»). `Err(code)` is a failed
/// read; an answer of another shape is unavailable with `api_schema`.
pub fn diagnostics_part(answer: Result<&Value, &str>) -> Diagnostics {
    let unavailable = |error: &str| Diagnostics {
        status: PartStatus::Unavailable,
        error: error.to_owned(),
        issues: Vec::new(),
        incomplete: false,
    };
    let v = match answer {
        Ok(v) => v,
        Err(code) => return unavailable(code),
    };
    let Some(problems) = v.get("problems").and_then(Value::as_object) else {
        return unavailable("api_schema");
    };
    let mut present = Vec::new();
    let mut undefined = false;
    for (code, item) in problems {
        let state = item.get("state").and_then(Value::as_str).unwrap_or("");
        if !CODE.is_match(code) || !["PRESENT", "ABSENT", "UNDEFINED"].contains(&state) {
            return unavailable("api_schema");
        }
        undefined |= state == "UNDEFINED";
        if state == "PRESENT" {
            let severity = item.get("severity").and_then(Value::as_str).unwrap_or("");
            present.push(DiagnosticIssue {
                code: code.clone(),
                severity: if SEVERITY.is_match(severity) {
                    severity.to_owned()
                } else {
                    String::new()
                },
            });
        }
    }
    Diagnostics {
        status: PartStatus::Data,
        error: String::new(),
        incomplete: problems.is_empty() || undefined || present.len() > MAX_API_ROWS,
        issues: present.into_iter().take(MAX_API_ROWS).collect(),
    }
}

/// `GET …/sitemaps?limit=100` → the files on the project site (legacy `readSetupAudit` «sitemaps»).
pub fn sitemaps_part(answer: Result<&Value, &str>, target: &str) -> Sitemaps {
    let unavailable = |error: &str| Sitemaps {
        status: PartStatus::Unavailable,
        error: error.to_owned(),
        files: Vec::new(),
        incomplete: false,
    };
    let v = match answer {
        Ok(v) => v,
        Err(code) => return unavailable(code),
    };
    let Some(rows) = v.get("sitemaps").and_then(Value::as_array) else {
        return unavailable("api_schema");
    };
    let mut outside = false;
    let files: Vec<SitemapFile> = rows
        .iter()
        .take(MAX_API_ROWS)
        .filter_map(|row| {
            let url = site_url(row.get("sitemap_url").and_then(Value::as_str), target);
            let id = row
                .get("sitemap_id")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty());
            let Some(url) = url.filter(|_| id) else {
                outside = true;
                return None;
            };
            Some(SitemapFile {
                url,
                checked_at: row
                    .get("last_access_date")
                    .and_then(Value::as_str)
                    .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                    .map(|d| d.with_timezone(&Utc)),
                errors: row.get("errors_count").and_then(Value::as_u64),
            })
        })
        .collect();
    Sitemaps {
        status: PartStatus::Data,
        error: String::new(),
        incomplete: rows.len() >= MAX_API_ROWS || outside,
        files,
    }
}

/// What the API says about the Sitemap (legacy `g2wmSetupSitemapIssue`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SitemapIssue {
    /// `ERRORS_IN_SITEMAPS`, or a file with errors.
    Errors,
    /// `NO_SITEMAPS`: Yandex has not found one.
    Undiscovered,
}

pub fn sitemap_issue(audit: &ApiAudit) -> Option<SitemapIssue> {
    let r = audit.reports.as_ref()?;
    let has = |code: &str| r.diagnostics.issues.iter().any(|i| i.code == code);
    if has("ERRORS_IN_SITEMAPS") || r.sitemaps.files.iter().any(|f| f.errors > Some(0)) {
        Some(SitemapIssue::Errors)
    } else if has("NO_SITEMAPS") {
        Some(SitemapIssue::Undiscovered)
    } else {
        None
    }
}

/// The read still describes the project: same site, under 24 hours (legacy `g2wmSetupApiCurrent`).
pub fn api_current<'a>(
    audit: Option<&'a ApiAudit>,
    target: &str,
    now: DateTime<Utc>,
) -> Option<&'a ApiAudit> {
    audit.filter(|a| {
        let age = now - a.checked_at;
        a.target == target && age >= Duration::zero() && age < Duration::hours(FRESH_HOURS)
    })
}

/// The state the API read gives a step (legacy `g2wmSetupApiStatus`): 2.2 / 3.4 only when the Sitemap has a
/// problem (errors → 2.2 «Проблема», 3.4 «Требует проверки»; not found → both «Требует проверки»); 1.1 / 1.2
/// «Готово» for a connected host (1.1 «Требует проверки» without an https main address; 1.1 is also «Готово»
/// when the host exists but rights are not confirmed), «Проблема» for a host not found / not verified / no
/// permission. `None` leaves the step to the other sources.
pub fn api_state(step_id: &str, audit: Option<&ApiAudit>, address: &str) -> Option<StepState> {
    let a = audit?;
    match step_id {
        "s22" | "s34" => match sitemap_issue(a)? {
            SitemapIssue::Errors if step_id == "s22" => Some(StepState::Problem),
            _ => Some(StepState::NeedsCheck),
        },
        "s11" | "s12" => {
            if a.status == ApiStatus::Connected
                || step_id == "s11" && a.error == "host_not_verified"
            {
                Some(if step_id == "s11" && !is_https(address) {
                    StepState::NeedsCheck
                } else {
                    StepState::Ready
                })
            } else if ["host_not_found", "host_not_verified", "permission_missing"]
                .contains(&a.error.as_str())
            {
                Some(StepState::Problem)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn is_https(address: &str) -> bool {
    address
        .get(..8)
        .is_some_and(|p| p.eq_ignore_ascii_case("https://"))
}

/// The automatic state of a step (legacy `g2wmStepStatus`): a crawl problem wins, else the API state, else the
/// crawl state.
pub fn automatic(crawl: Option<StepState>, api: Option<StepState>) -> Option<StepState> {
    if crawl == Some(StepState::Problem) {
        crawl
    } else {
        api.or(crawl)
    }
}

// ---------- robots.txt ----------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Group {
    agents: Vec<String>,
    rules: Vec<(bool, String)>,
}

/// The parsed robots.txt (legacy `robotsRules`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Robots {
    groups: Vec<Group>,
    /// The `Sitemap:` lines as written.
    pub sitemaps: Vec<String>,
}

static HTML: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)<\s*(?:!doctype|html)\b"));
static LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*([^:#\s]+)\s*:\s*(.*?)\s*$"));

/// Parses robots.txt; `None` for an HTML page or a rule longer than 1024 characters.
pub fn robots_rules(text: &str) -> Option<Robots> {
    if HTML.is_match(text) {
        return None;
    }
    let mut out = Robots::default();
    let mut has_rules = false;
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.split('#').next().unwrap_or("");
        let Some(m) = LINE.captures(line) else {
            continue;
        };
        let key = m[1].to_ascii_lowercase();
        let value = m[2].trim().to_owned();
        match key.as_str() {
            "sitemap" => out.sitemaps.push(value),
            "user-agent" => {
                if out.groups.is_empty() || has_rules {
                    out.groups.push(Group::default());
                    has_rules = false;
                }
                if let Some(g) = out.groups.last_mut() {
                    g.agents.push(value.to_ascii_lowercase());
                }
            }
            "allow" | "disallow" if !out.groups.is_empty() => {
                has_rules = true;
                if !value.is_empty() {
                    if value.len() > 1024 {
                        return None;
                    }
                    if let Some(g) = out.groups.last_mut() {
                        g.rules.push((key == "allow", value));
                    }
                }
            }
            _ => {}
        }
    }
    Some(out)
}

/// The rules of the answer for `/robots.txt`: 404 / 410 → no rules; a readable 200 → parsed; else unknown.
pub fn robots_from(r: &Response) -> Option<Robots> {
    match (r.error, r.code) {
        (None, Some(404 | 410)) => Some(Robots::default()),
        (None, Some(200)) => r.body.as_deref().and_then(robots_rules),
        _ => None,
    }
}

/// `%xx` of unreserved characters decoded, other escapes upper-cased, non-ASCII escaped.
fn normalize_path(s: &str) -> String {
    let mut ascii = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii() {
            ascii.push(c);
        } else {
            let mut buf = [0u8; 4];
            for b in c.encode_utf8(&mut buf).bytes() {
                ascii.push_str(&format!("%{b:02X}"));
            }
        }
    }
    let b = ascii.as_bytes();
    let mut out = String::with_capacity(ascii.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && b.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
            && b.get(i + 2).is_some_and(u8::is_ascii_hexdigit)
        {
            let v = u8::from_str_radix(&ascii[i + 1..i + 3], 16).unwrap_or(0);
            if v.is_ascii_alphanumeric() || b"._~-".contains(&v) {
                out.push(v as char);
            } else {
                out.push('%');
                out.push_str(&ascii[i + 1..i + 3].to_ascii_uppercase());
            }
            i += 3;
        } else {
            out.push(b[i] as char);
            i += 1;
        }
    }
    out
}

/// `*` matches anything, a trailing `$` anchors the end; otherwise a prefix match.
fn rule_matches(rule: &str, path: &str) -> bool {
    let (rule, anchored) = match rule.strip_suffix('$') {
        Some(r) => (r, true),
        None => (rule, false),
    };
    let parts: Vec<&str> = rule.split('*').collect();
    let mut at = 0;
    for (i, part) in parts.iter().enumerate() {
        if i == 0 {
            if !path.starts_with(part) {
                return false;
            }
            at = part.len();
        } else if i == parts.len() - 1 && anchored {
            return path.len() >= at + part.len() && path.ends_with(part);
        } else {
            match path[at..].find(part) {
                Some(p) => at += p + part.len(),
                None => return false,
            }
        }
    }
    !anchored || at == path.len()
}

/// Whether YandexBot may crawl `url` (legacy `robotsAllowed`): the `YandexBot` group, else `Yandex`, else `*`;
/// the longest matching rule wins, `Allow` on a tie. Returns the deciding rule.
pub fn robots_allowed(r: &Robots, url: &Url) -> (bool, String) {
    let pick = |agent: &str| -> Vec<&Group> {
        r.groups
            .iter()
            .filter(|g| g.agents.iter().any(|a| a == agent))
            .collect()
    };
    let mut groups = pick("yandexbot");
    if groups.is_empty() {
        groups = pick("yandex");
    }
    if groups.is_empty() {
        groups = pick("*");
    }
    let path = normalize_path(&format!(
        "{}{}",
        url.path(),
        url.query().map(|q| format!("?{q}")).unwrap_or_default()
    ));
    let mut winner: Option<(bool, &str, usize)> = None;
    for g in groups {
        for (allow, rule) in &g.rules {
            let v = normalize_path(rule);
            if rule_matches(&v, &path) {
                let size = v.trim_end_matches('$').replace('*', "").len();
                if winner.is_none_or(|(_, _, s)| size > s || size == s && *allow) {
                    winner = Some((*allow, rule, size));
                }
            }
        }
    }
    winner.map_or((true, String::new()), |(a, rule, _)| (a, rule.to_owned()))
}

// ---------- Sitemap XML ----------

/// A Sitemap file read by the crawl.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterMapFile)]
pub struct MapFile {
    /// The address asked for.
    pub input: String,
    /// Where the redirects ended.
    pub url: String,
    pub code: Option<u16>,
    /// `urlset` or `sitemapindex`; empty when unread.
    pub kind: String,
    /// `<loc>` entries.
    pub entries: usize,
    pub result: Verdict,
    /// `sitemap_unavailable`, `sitemap_blocked`, `xml_format`, `xml_unsupported`, `sitemap_namespace`, a
    /// transport code, …; empty when read.
    pub error: String,
}

const SITEMAP_NS: &str = "http://www.sitemaps.org/schemas/sitemap/0.9";

/// The kind and `<loc>` values of a Sitemap file (a strict, bounded subset of legacy `sitemapFacts`): no DTD or
/// entities, the root `urlset` / `sitemapindex` in the Sitemap namespace, every `<loc>` non-empty.
pub fn sitemap_facts(xml: &str) -> Result<(String, Vec<String>), &'static str> {
    static ROOT: LazyLock<Regex> = LazyLock::new(|| {
        re(r#"<([A-Za-z_][\w.-]*)((?:\s+[\w.:-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*)\s*>"#)
    });
    static XMLNS: LazyLock<Regex> =
        LazyLock::new(|| re(r#"\sxmlns\s*=\s*(?:"([^"]*)"|'([^']*)')"#));
    static LOC: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<loc\s*>(.*?)</loc\s*>"));
    static CDATA: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<!\[CDATA\[(.*?)\]\]>"));
    static PROLOG: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<\?.*?\?>|<!--.*?-->"));
    if xml.contains("<!DOCTYPE") || xml.contains("<!ENTITY") {
        return Err("xml_unsupported");
    }
    let body = PROLOG.replace_all(xml.trim_start_matches('\u{feff}'), "");
    let root = ROOT.captures(&body).ok_or("xml_format")?;
    let kind = root[1].to_owned();
    if kind != "urlset" && kind != "sitemapindex" {
        return Err("xml_format");
    }
    if !body[..root.get(0).map_or(0, |m| m.start())]
        .trim()
        .is_empty()
    {
        return Err("xml_format");
    }
    let ns = XMLNS
        .captures(&root[2])
        .and_then(|c| c.get(1).or(c.get(2)))
        .map(|m| m.as_str());
    if ns != Some(SITEMAP_NS) {
        return Err("sitemap_namespace");
    }
    if !body.trim_end().ends_with(&format!("</{kind}>")) {
        return Err("xml_format");
    }
    let mut locs = Vec::new();
    for c in LOC.captures_iter(&body) {
        let raw = CDATA.replace_all(&c[1], "$1");
        let v = decode_entities(raw.trim());
        if v.is_empty() || v.contains('<') {
            return Err("xml_format");
        }
        locs.push(v);
        if locs.len() > 50_000 {
            return Err("xml_limit");
        }
    }
    Ok((kind, locs))
}

/// A fetched Sitemap file: the file record and its locations resolved on the project site (blocked entries make
/// the file «unknown»). `robots` are the site rules; a file closed to YandexBot fails.
pub fn read_sitemap(
    input: &str,
    r: &Response,
    robots: Option<&Robots>,
    target: &Target,
) -> (MapFile, Vec<String>) {
    let mut file = MapFile {
        input: input.to_owned(),
        url: r.url.clone(),
        code: r.code,
        kind: String::new(),
        entries: 0,
        result: Verdict::Unknown,
        error: String::new(),
    };
    let fail = |mut f: MapFile, code: &str, verdict: Verdict| {
        f.error = code.to_owned();
        f.result = verdict;
        (f, Vec::new())
    };
    if let Some(e) = r.error {
        let failed = matches!(
            e,
            FailureCode::TlsInvalid
                | FailureCode::RedirectLoop
                | FailureCode::RedirectLimit
                | FailureCode::RedirectWrong
        );
        return fail(
            file,
            e.key(),
            if failed {
                Verdict::Failed
            } else {
                Verdict::Unknown
            },
        );
    }
    let Some(body) = r.body.as_deref().filter(|_| r.code == Some(200)) else {
        let failed = r.code.is_some_and(|c| c != 200);
        return fail(
            file,
            "sitemap_unavailable",
            if failed {
                Verdict::Failed
            } else {
                Verdict::Unknown
            },
        );
    };
    let Some(robots) = robots else {
        return fail(file, "robots_unknown", Verdict::Unknown);
    };
    if let Ok(u) = Url::parse(&r.url)
        && !robots_allowed(robots, &u).0
    {
        return fail(file, "sitemap_blocked", Verdict::Failed);
    }
    let (kind, locs) = match sitemap_facts(body) {
        Ok(x) => x,
        Err(code) => {
            let verdict = if code == "xml_format" {
                Verdict::Failed
            } else {
                Verdict::Unknown
            };
            return fail(file, code, verdict);
        }
    };
    let base = Url::parse(&r.url).ok();
    let mut blocked = 0;
    let mut out = Vec::new();
    for loc in &locs {
        match base.as_ref().and_then(|b| b.join(loc).ok()) {
            Some(mut u) if within(target, &u) => {
                u.set_fragment(None);
                out.push(u.as_str().to_owned());
            }
            _ => blocked += 1,
        }
    }
    file.kind = kind;
    file.entries = locs.len();
    if blocked > 0 {
        file.result = Verdict::Unknown;
        file.error = "outside_project_entries".into();
    } else {
        file.result = Verdict::Passed;
    }
    (file, out)
}

// ---------- pages ----------

/// A page the project knows (Passport, Gate 0 «Платформа»).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownPage {
    pub url: String,
    pub name: String,
    /// Technical pages (404, thank you, policies) are not for search: no noindex / robots / Sitemap issues.
    pub indexable: bool,
    pub service_404: bool,
}

/// What the HTML says about indexing (legacy `htmlFacts`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HtmlFacts {
    pub noindex: bool,
    pub canonicals: Vec<String>,
}

/// `<meta name=robots|yandex|yandexbot>` noindex / none and `<link rel=canonical>` (resolved against `<base>`),
/// ignoring comments and script / style / textarea / title bodies; the `X-Robots-Tag` header counts for robots and
/// Yandex scopes.
pub fn html_facts(body: &str, url: &str, header: &str) -> HtmlFacts {
    static COMMENT: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)<!--.*?(?:-->|$)"));
    static BLOCK: LazyLock<Regex> =
        LazyLock::new(|| re(r"(?i)<(script|style|textarea|title)\b[^>]*>"));
    static TAG: LazyLock<Regex> =
        LazyLock::new(|| re(r#"(?i)<(meta|link|base)\b(?:[^>"']|"[^"]*"|'[^']*')*>"#));
    static ATTR: LazyLock<Regex> =
        LazyLock::new(|| re(r#"([^\s=<>/'"]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#));
    static SCOPE: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*([\w-]+)\s*:\s*(.*)$"));
    let source = COMMENT.replace_all(body, "");
    let source = crate::legal_check::strip_blocks(&source, &BLOCK);
    let mut directives: Vec<String> = Vec::new();
    let mut canonicals = Vec::new();
    let mut base = Url::parse(url).ok();
    let mut base_seen = false;
    for tag in TAG.captures_iter(&source) {
        let name = tag[1].to_ascii_lowercase();
        let whole = &tag[0];
        let mut attrs: Vec<(String, String)> = Vec::new();
        for a in ATTR.captures_iter(&whole[name.len() + 1..]) {
            let key = a[1].to_ascii_lowercase();
            if attrs.iter().any(|(k, _)| *k == key) {
                continue;
            }
            let v = a
                .get(2)
                .or(a.get(3))
                .or(a.get(4))
                .map_or("", |m| m.as_str());
            attrs.push((key, decode_entities(v)));
        }
        let get = |k: &str| attrs.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
        match name.as_str() {
            "base" if !base_seen => {
                if let Some(href) = get("href") {
                    base_seen = true;
                    base = base.as_ref().and_then(|b| b.join(href).ok()).or(base);
                }
            }
            "meta" => {
                let n = get("name").unwrap_or("").to_ascii_lowercase();
                if ["robots", "yandex", "yandexbot"].contains(&n.as_str()) {
                    directives.push(get("content").unwrap_or("").to_owned());
                }
            }
            "link" => {
                let canonical = get("rel")
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .split_whitespace()
                    .any(|r| r == "canonical");
                if let (true, Some(href)) = (canonical, get("href"))
                    && let Some(u) = base.as_ref().and_then(|b| b.join(href).ok())
                {
                    let u = u.as_str().to_owned();
                    if !canonicals.contains(&u) {
                        canonicals.push(u);
                    }
                }
            }
            _ => {}
        }
    }
    let mut applies = true;
    for part in header.split(',') {
        if let Some(s) = SCOPE.captures(part) {
            applies =
                ["robots", "yandex", "yandexbot"].contains(&s[1].to_ascii_lowercase().as_str());
            if applies {
                directives.push(s[2].to_owned());
            }
        } else if applies {
            directives.push(part.to_owned());
        }
    }
    let noindex = directives.iter().any(|d| {
        d.to_ascii_lowercase()
            .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
            .any(|x| x == "noindex" || x == "none")
    });
    HtmlFacts {
        noindex,
        canonicals,
    }
}

/// The Metrika counters started in the home page HTML (legacy `cookieSignals` `ym(N, 'init'`), at most 30.
pub fn metrika_ids(body: &str) -> Vec<String> {
    static SCRIPT: LazyLock<Regex> =
        LazyLock::new(|| re(r"(?is)<script\b([^>]*)>(.*?)</script\s*>"));
    static TYPE: LazyLock<Regex> =
        LazyLock::new(|| re(r#"(?i)\btype\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#));
    static INIT: LazyLock<Regex> =
        LazyLock::new(|| re(r#"\bym\s*\(\s*([1-9]\d{0,15})\s*,\s*['"]init['"]"#));
    static JS: LazyLock<Regex> =
        LazyLock::new(|| re(r"(?i)^(?:text/(?:plain|javascript)|application/javascript|module)$"));
    let mut out: Vec<String> = Vec::new();
    for s in SCRIPT.captures_iter(body) {
        let ty = TYPE
            .captures(&s[1])
            .and_then(|c| c.get(1).or(c.get(2)).or(c.get(3)))
            .map(|m| m.as_str().to_owned());
        if ty.as_deref().is_some_and(|t| !JS.is_match(t)) {
            continue;
        }
        for m in INIT.captures_iter(&s[2]) {
            if out.len() < 30 && !out.contains(&m[1].to_owned()) {
                out.push(m[1].to_owned());
            }
        }
    }
    out
}

/// One checked page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterPageResult)]
pub struct PageResult {
    /// The address checked.
    pub input: String,
    /// Where the redirects ended.
    pub url: String,
    pub name: String,
    pub code: Option<u16>,
    /// HTTP 200 over HTTPS.
    pub available: bool,
    /// `http_error`, `not_html`, `body_unavailable`, `robots_blocked`, `robots_unknown`, `noindex`,
    /// `canonical_multiple`, `canonical_other`, `https_required`, or a transport code.
    pub issues: Vec<String>,
    /// The deciding `robots.txt` rule of `robots_blocked`.
    pub rule: String,
    pub canonical: String,
    pub result: Verdict,
    /// The run could not start this URL within its budget (company crawl).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_started: Option<FailureCode>,
}

/// Issues that leave a page «unknown» instead of failed.
const UNKNOWN: [&str; 9] = [
    "network",
    "timeout",
    "private_address",
    "redirect_target",
    "request_limit",
    "body_unavailable",
    "robots_unknown",
    "canonical_other",
    "invalid_domain",
];

/// The verdict on one page (legacy `diagnose` per page).
pub fn page_result(page: &KnownPage, r: &Response, robots: Option<&Robots>) -> PageResult {
    let mut issues: Vec<String> = Vec::new();
    let mut rule = String::new();
    let mut canonical = String::new();
    let https = r.url.starts_with("https://");
    if let Some(e) = r.error {
        issues.push(e.key().to_owned());
    } else if r.code != Some(200) {
        issues.push("http_error".into());
    } else if let Some(body) = &r.body {
        static TAG: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)<(?:html|head|body)\b"));
        let t = r.content_type.to_ascii_lowercase();
        if !(t.contains("text/html") || t.contains("application/xhtml+xml")) || !TAG.is_match(body)
        {
            issues.push("not_html".into());
        } else {
            let facts = html_facts(body, &r.url, &r.robots);
            match (robots, Url::parse(&r.url)) {
                (Some(rb), Ok(u)) => {
                    let (allowed, by) = robots_allowed(rb, &u);
                    if !allowed && page.indexable {
                        issues.push("robots_blocked".into());
                        rule = by;
                    }
                }
                _ => issues.push("robots_unknown".into()),
            }
            if page.indexable {
                if facts.noindex {
                    issues.push("noindex".into());
                }
                match facts.canonicals.as_slice() {
                    [] => {}
                    [one] => {
                        let same = Url::parse(one).is_ok_and(|mut c| {
                            c.set_fragment(None);
                            c.as_str() == r.url
                        });
                        if !same {
                            issues.push("canonical_other".into());
                            canonical = one.clone();
                        }
                    }
                    _ => issues.push("canonical_multiple".into()),
                }
            }
            if !https {
                issues.push("https_required".into());
            }
        }
    } else {
        issues.push("body_unavailable".into());
    }
    let result = if issues.iter().any(|i| !UNKNOWN.contains(&i.as_str())) {
        Verdict::Failed
    } else if issues.is_empty() {
        Verdict::Passed
    } else {
        Verdict::Unknown
    };
    PageResult {
        input: page.url.clone(),
        url: r.url.clone(),
        name: page.name.clone(),
        code: r.code,
        available: r.error.is_none() && r.code == Some(200) && https,
        issues,
        rule,
        canonical,
        result,
        not_started: None,
    }
}

/// The pages a run checks (legacy `discover`): the Passport home, the published Gate 0 pages, then the Sitemap
/// locations, without duplicates, at most `limit`. Returns them and the size of the whole known set.
pub fn page_set(
    target: &Target,
    known: &[KnownPage],
    locations: &[String],
    limit: usize,
) -> (Vec<KnownPage>, usize) {
    let mut seen = BTreeSet::new();
    let mut all = Vec::new();
    let home = KnownPage {
        url: target.url.clone(),
        name: String::new(),
        indexable: true,
        service_404: false,
    };
    let from_map = locations.iter().map(|u| KnownPage {
        url: u.clone(),
        name: String::new(),
        indexable: true,
        service_404: false,
    });
    let excluded: BTreeSet<_> = known
        .iter()
        .filter(|p| p.service_404)
        .filter_map(|p| Url::parse(p.url.trim()).ok())
        .map(|mut u| {
            u.set_fragment(None);
            String::from(u)
        })
        .collect();
    for p in std::iter::once(home)
        .chain(known.iter().cloned())
        .chain(from_map)
    {
        let Ok(mut u) = Url::parse(p.url.trim()) else {
            continue;
        };
        u.set_fragment(None);
        if !within(target, &u) {
            continue;
        }
        let url = u.as_str().to_owned();
        if !excluded.contains(&url) && seen.insert(url.clone()) {
            all.push(KnownPage { url, ..p });
        }
    }
    let total = all.len();
    all.truncate(limit);
    (all, total)
}

/// One Sitemap problem of the crawl.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterMapIssue)]
pub struct MapIssue {
    /// A file error, `maps_unchecked`, `empty_sitemap`, `url_missing`, `listed_robots_blocked`, `listed_noindex`.
    pub code: String,
    pub url: String,
    pub result: Verdict,
}

/// The Sitemap side of the crawl (legacy `observation.sitemap`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterSitemapCheck)]
pub struct SitemapCheck {
    pub files: Vec<MapFile>,
    pub total_locations: usize,
    pub issues: Vec<MapIssue>,
    pub result: Verdict,
    /// Not every file could be read.
    pub partial: bool,
}

/// «Проверено N из M»: the reach of the crawl.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterCoverage)]
pub struct Coverage {
    pub total: usize,
    pub checked: usize,
    pub available: usize,
    pub problems: usize,
    pub unknown: usize,
    /// Every Sitemap read and every known page answered.
    pub complete: bool,
}

/// One run of the public crawl (legacy `reviews.s21.observation`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterPageObservation)]
pub struct PageObservation {
    pub policy: String,
    pub target: String,
    /// What the run was made for ([`settings`]); other inputs make it stale.
    pub settings: String,
    pub checked_at: DateTime<Utc>,
    pub robots_readable: bool,
    pub pages: Vec<PageResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<PendingPages>,
    pub sitemap: SitemapCheck,
    pub coverage: Coverage,
    /// Metrika counters started in the home page HTML; none when the home page was not read.
    pub metrika_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = WebmasterPendingPages)]
pub struct PendingPages {
    pub urls: Vec<String>,
    /// True for a saved crawl queue; false for addresses recovered from older settings.
    pub known_not_started: bool,
}

impl PageObservation {
    /// Older checkpoints only saved the published page settings and their completed rows.
    pub fn restore_pending_from_settings(&mut self) {
        let missing = self.coverage.total.saturating_sub(self.pages.len());
        if self.pending.is_some() || missing == 0 {
            return;
        }
        type SavedSettings = (String, String, Vec<(String, bool, bool)>);
        let Ok((policy, address, urls)) = serde_json::from_str::<SavedSettings>(&self.settings)
        else {
            return;
        };
        if policy != self.policy || address != self.target {
            return;
        }
        let Ok(target) = crate::site_check::target(&address) else {
            return;
        };
        let known: Vec<_> = urls
            .into_iter()
            .map(|(url, indexable, service_404)| KnownPage {
                url,
                name: String::new(),
                indexable,
                service_404,
            })
            .collect();
        let recorded: BTreeSet<_> = self.pages.iter().map(|p| p.input.as_str()).collect();
        let (pages, _) = page_set(&target, &known, &[], usize::MAX);
        self.pending = Some(PendingPages {
            urls: pages
                .into_iter()
                .filter(|page| !recorded.contains(page.url.as_str()))
                .take(missing)
                .map(|page| page.url)
                .collect(),
            known_not_started: false,
        });
    }
}

/// What a crawl depends on: the site and the known pages (legacy `g2wmDiagnosticSettings`).
pub fn settings(target: &str, known: &[KnownPage]) -> String {
    let mut urls: Vec<(&str, bool, bool)> = known
        .iter()
        .map(|p| (p.url.as_str(), p.indexable, p.service_404))
        .collect();
    urls.sort();
    serde_json::to_string(&(POLICY, target, urls)).expect("strings serialize")
}

/// What the crawl fetched, for [`observe`].
pub struct Crawl<'a> {
    pub target: &'a Target,
    pub settings: String,
    pub robots: Option<&'a Robots>,
    pub files: Vec<MapFile>,
    /// Sitemap files declared but not read (over [`MAX_FILES`]).
    pub skipped: usize,
    pub locations: &'a [String],
    pub pages: Vec<(KnownPage, Response)>,
    pub remaining: &'a [KnownPage],
    pub total: usize,
    pub at: DateTime<Utc>,
}

/// The observation of a run (legacy `diagnose` result with `discover`).
pub fn observe(c: Crawl<'_>) -> PageObservation {
    let mut metrika_ids = None;
    let pages: Vec<_> = c
        .pages
        .iter()
        .map(|(p, r)| {
            capture_metrika(&mut metrika_ids, &c.target.url, p, r);
            (p.indexable, page_result(p, r, c.robots))
        })
        .collect();
    summarize(c, &pages, metrika_ids)
}

pub fn capture_metrika(ids: &mut Option<Vec<String>>, home: &str, p: &KnownPage, r: &Response) {
    if p.url == home
        && r.code == Some(200)
        && let Some(body) = &r.body
    {
        *ids = Some(metrika_ids(body));
    }
}

/// Summarize fetched pages without retaining their HTML between batches.
pub fn summarize(
    c: Crawl<'_>,
    checked: &[(bool, PageResult)],
    metrika_ids: Option<Vec<String>>,
) -> PageObservation {
    let robots = c.robots;
    let mut issues: Vec<MapIssue> = c
        .files
        .iter()
        .filter(|f| f.result != Verdict::Passed)
        .map(|f| MapIssue {
            code: if f.error.is_empty() {
                "sitemap_unavailable".into()
            } else {
                f.error.clone()
            },
            url: f.input.clone(),
            result: f.result,
        })
        .collect();
    if c.skipped > 0 {
        issues.push(MapIssue {
            code: "maps_unchecked".into(),
            url: String::new(),
            result: Verdict::Unknown,
        });
    }
    let maps_read = !c.files.is_empty()
        && c.files.iter().all(|f| f.result == Verdict::Passed)
        && c.skipped == 0;
    if maps_read && c.locations.is_empty() {
        issues.push(MapIssue {
            code: "empty_sitemap".into(),
            url: c.files[0].input.clone(),
            result: Verdict::Failed,
        });
    }
    let listed = |p: &PageResult| c.locations.iter().any(|l| *l == p.input || *l == p.url);
    for (indexable, p) in checked {
        if !indexable {
            continue;
        }
        if let Some(block) = p
            .issues
            .iter()
            .find(|i| *i == "robots_blocked" || *i == "noindex")
            && listed(p)
        {
            issues.push(MapIssue {
                code: format!("listed_{block}"),
                url: p.input.clone(),
                result: Verdict::Failed,
            });
            continue;
        }
        if p.result == Verdict::Passed && maps_read && !listed(p) {
            issues.push(MapIssue {
                code: "url_missing".into(),
                url: p.url.clone(),
                result: Verdict::Failed,
            });
        }
    }
    let map_result = if issues.iter().any(|i| i.result == Verdict::Failed) {
        Verdict::Failed
    } else if maps_read && issues.is_empty() {
        Verdict::Passed
    } else {
        Verdict::Unknown
    };
    let pages: Vec<_> = checked.iter().map(|(_, p)| p.clone()).collect();
    let deferred = c.total.saturating_sub(pages.len());
    let unknown = pages
        .iter()
        .filter(|p| p.result == Verdict::Unknown)
        .count()
        + deferred;
    let coverage = Coverage {
        total: c.total,
        checked: pages
            .iter()
            .filter(|p| p.result != Verdict::Unknown)
            .count(),
        available: pages.iter().filter(|p| p.available).count(),
        problems: pages.iter().filter(|p| p.result == Verdict::Failed).count(),
        unknown,
        complete: maps_read && unknown == 0,
    };
    PageObservation {
        policy: POLICY.into(),
        target: c.target.url.clone(),
        settings: c.settings,
        checked_at: c.at,
        robots_readable: robots.is_some(),
        pages,
        pending: Some(PendingPages {
            urls: c.remaining.iter().map(|p| p.url.clone()).collect(),
            known_not_started: true,
        }),
        sitemap: SitemapCheck {
            files: c.files,
            total_locations: c.locations.len(),
            issues,
            result: map_result,
            partial: !maps_read,
        },
        coverage,
        metrika_ids,
    }
}

/// The observation still describes the project: same policy, site and inputs, under 24 hours (legacy
/// `g2wmDiagnosticCurrent`).
pub fn crawl_current(
    o: &PageObservation,
    target: &str,
    settings: &str,
    now: DateTime<Utc>,
) -> bool {
    let age = now - o.checked_at;
    o.policy == POLICY
        && o.target == target
        && o.settings == settings
        && age >= Duration::zero()
        && age < Duration::hours(FRESH_HOURS)
}

/// The verdict of 2.1, 2.2 or 3.4 from a current observation (legacy `g2wmDiagnosticResult`): 2.1 — the pages;
/// 2.2 — the Sitemap; 3.4 — both. Any failure fails; «passed» needs a complete run with every result passed.
pub fn step_verdict(step_id: &str, o: &PageObservation) -> Verdict {
    let pages = o.pages.iter().map(|p| p.result);
    let statuses: Vec<Verdict> = match step_id {
        "s21" => pages.collect(),
        "s22" => vec![o.sitemap.result],
        _ => pages.chain([o.sitemap.result]).collect(),
    };
    if statuses.contains(&Verdict::Failed) {
        return Verdict::Failed;
    }
    let complete = if step_id == "s22" {
        !o.sitemap.partial
    } else {
        o.coverage.complete
    };
    if complete && !statuses.is_empty() && statuses.iter().all(|v| *v == Verdict::Passed) {
        Verdict::Passed
    } else {
        Verdict::Unknown
    }
}

/// The state the crawl gives 2.1 / 2.2 / 3.4 (legacy `g2wmAutomaticStepStatus`): none before the first run;
/// «Требует повторной проверки» when stale; else passed → «Готово», failed → «Проблема», unknown → «Требует
/// проверки».
pub fn crawl_state(
    step_id: &str,
    o: Option<&PageObservation>,
    target: &str,
    settings: &str,
    now: DateTime<Utc>,
) -> Option<StepState> {
    if !["s21", "s22", "s34"].contains(&step_id) {
        return None;
    }
    let o = o?;
    if !crawl_current(o, target, settings, now) {
        return Some(StepState::Recheck);
    }
    Some(match step_verdict(step_id, o) {
        Verdict::Passed => StepState::Ready,
        Verdict::Failed => StepState::Problem,
        Verdict::Unknown => StepState::NeedsCheck,
    })
}

#[cfg(test)]
mod tests;
