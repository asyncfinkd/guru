//! docs/domain/01-gates-0-2.md «Яндекс Вебмастер · автоматические проверки».

use chrono::TimeZone;
use serde_json::json;

use super::*;
use crate::site_check::target;

fn at(h: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 6, h, 0, 0).unwrap()
}

fn audit(status: ApiStatus, error: &str, reports: Option<Reports>) -> ApiAudit {
    ApiAudit {
        target: "https://a.ru/".into(),
        checked_at: at(10),
        status,
        error: error.into(),
        reports,
    }
}

fn reports(diag: &[&str], file_errors: Option<u64>) -> Reports {
    Reports {
        diagnostics: Diagnostics {
            status: PartStatus::Data,
            error: String::new(),
            issues: diag
                .iter()
                .map(|c| DiagnosticIssue {
                    code: (*c).into(),
                    severity: String::new(),
                })
                .collect(),
            incomplete: false,
        },
        sitemaps: Sitemaps {
            status: PartStatus::Data,
            error: String::new(),
            files: vec![SitemapFile {
                url: "https://a.ru/sitemap.xml".into(),
                checked_at: None,
                errors: file_errors,
            }],
            incomplete: false,
        },
    }
}

#[test]
fn webmaster_automatic_checks_api_parts() {
    let d = diagnostics_part(Ok(&json!({"problems": {
        "NO_SITEMAPS": {"severity": "CRITICAL", "state": "PRESENT"},
        "DNS_ERROR": {"severity": "FATAL", "state": "UNDEFINED"},
        "SSL_CERTIFICATE_ERROR": {"severity": "bad severity", "state": "PRESENT"}
    }})));
    assert_eq!(d.status, PartStatus::Data);
    assert_eq!(d.issues.len(), 2);
    assert_eq!(d.issues[0].severity, "CRITICAL");
    assert_eq!(d.issues[1].severity, "", "an unknown severity is dropped");
    assert!(d.incomplete, "an UNDEFINED diagnostic");
    assert!(diagnostics_part(Ok(&json!({"problems": {}}))).incomplete);
    let bad = diagnostics_part(Ok(&json!({"problems": {"lower": {"state": "PRESENT"}}})));
    assert_eq!(
        (bad.status, bad.error.as_str()),
        (PartStatus::Unavailable, "api_schema")
    );
    assert_eq!(diagnostics_part(Err("rate_limit")).error, "rate_limit");

    let s = sitemaps_part(
        Ok(&json!({"sitemaps": [
            {"sitemap_id": "1", "sitemap_url": "https://a.ru/s.xml", "last_access_date": "2026-12-01T10:00:00Z",
             "errors_count": 0},
            {"sitemap_id": "", "sitemap_url": "https://a.ru/t.xml"}
        ]})),
        "https://a.ru/",
    );
    assert_eq!(s.files.len(), 1);
    assert_eq!(
        s.files[0].checked_at,
        Some(Utc.with_ymd_and_hms(2026, 12, 1, 10, 0, 0).unwrap())
    );
    assert!(s.incomplete);
    assert_eq!(
        sitemaps_part(Ok(&json!({})), "https://a.ru/").error,
        "api_schema"
    );
}

#[test]
fn webmaster_automatic_checks_api_state() {
    let https = "https://a.ru";
    let ok = audit(ApiStatus::Connected, "", Some(reports(&[], Some(0))));
    assert_eq!(api_state("s11", Some(&ok), https), Some(StepState::Ready));
    assert_eq!(api_state("s12", Some(&ok), https), Some(StepState::Ready));
    assert_eq!(
        api_state("s11", Some(&ok), "http://a.ru"),
        Some(StepState::NeedsCheck)
    );
    assert_eq!(api_state("s22", Some(&ok), https), None, "no Sitemap issue");
    assert_eq!(api_state("s21", Some(&ok), https), None);

    let unverified = audit(ApiStatus::Unavailable, "host_not_verified", None);
    assert_eq!(
        api_state("s11", Some(&unverified), https),
        Some(StepState::Ready)
    );
    assert_eq!(
        api_state("s12", Some(&unverified), https),
        Some(StepState::Problem)
    );
    let missing = audit(ApiStatus::Unavailable, "host_not_found", None);
    assert_eq!(
        api_state("s11", Some(&missing), https),
        Some(StepState::Problem)
    );
    let none = audit(ApiStatus::Unavailable, "authorization_required", None);
    assert_eq!(api_state("s12", Some(&none), https), None);

    let errors = audit(ApiStatus::Connected, "", Some(reports(&[], Some(3))));
    assert_eq!(sitemap_issue(&errors), Some(SitemapIssue::Errors));
    assert_eq!(
        api_state("s22", Some(&errors), https),
        Some(StepState::Problem)
    );
    assert_eq!(
        api_state("s34", Some(&errors), https),
        Some(StepState::NeedsCheck)
    );
    let undiscovered = audit(
        ApiStatus::Connected,
        "",
        Some(reports(&["NO_SITEMAPS"], None)),
    );
    assert_eq!(
        sitemap_issue(&undiscovered),
        Some(SitemapIssue::Undiscovered)
    );
    assert_eq!(
        api_state("s22", Some(&undiscovered), https),
        Some(StepState::NeedsCheck)
    );

    // Current for 24 hours and for the same site only.
    assert!(api_current(Some(&ok), "https://a.ru/", at(20)).is_some());
    assert!(api_current(Some(&ok), "https://b.ru/", at(20)).is_none());
    assert!(api_current(Some(&ok), "https://a.ru/", at(10) + Duration::hours(24)).is_none());

    // A crawl problem wins over the API; otherwise the API decides before the crawl.
    use StepState::*;
    assert_eq!(automatic(Some(Problem), Some(Ready)), Some(Problem));
    assert_eq!(automatic(Some(Ready), Some(NeedsCheck)), Some(NeedsCheck));
    assert_eq!(automatic(Some(Ready), None), Some(Ready));
    assert_eq!(automatic(None, None), None);
}

#[test]
fn webmaster_automatic_checks_robots() {
    let r = robots_rules(
        "\u{feff}User-agent: *\nDisallow: /\n\nUser-agent: Yandex\nDisallow: /admin\nAllow: /admin/open$\n\
         Disallow: /*?sort=\n# Sitemap: https://a.ru/no.xml\nSitemap: https://a.ru/sitemap.xml\n",
    )
    .unwrap();
    assert_eq!(r.sitemaps, ["https://a.ru/sitemap.xml"]);
    let allowed = |u: &str| robots_allowed(&r, &Url::parse(u).unwrap());
    assert_eq!(
        allowed("https://a.ru/"),
        (true, String::new()),
        "the Yandex group wins over *"
    );
    assert_eq!(allowed("https://a.ru/admin/x"), (false, "/admin".into()));
    assert_eq!(
        allowed("https://a.ru/admin/open"),
        (true, "/admin/open$".into())
    );
    assert!(!allowed("https://a.ru/admin/open/2").0);
    assert!(!allowed("https://a.ru/cat?sort=price").0);
    assert!(robots_rules("<!DOCTYPE html><html>").is_none());
    let missing = Response {
        code: Some(404),
        ..Default::default()
    };
    assert_eq!(robots_from(&missing), Some(Robots::default()));
    let broken = Response {
        code: Some(500),
        ..Default::default()
    };
    assert_eq!(robots_from(&broken), None);
    let cyr = robots_rules("User-agent: *\nDisallow: /каталог").unwrap();
    assert!(!robots_allowed(&cyr, &Url::parse("https://a.ru/каталог/1").unwrap()).0);
}

#[test]
fn webmaster_automatic_checks_sitemap_xml() {
    let ns = r#"xmlns="http://www.sitemaps.org/schemas/sitemap/0.9""#;
    let (kind, locs) = sitemap_facts(&format!(
        "<?xml version=\"1.0\"?>\n<!-- x --><urlset {ns}><url><loc> https://a.ru/?a=1&amp;b=2 </loc></url>\
         <url><loc><![CDATA[https://a.ru/b]]></loc></url></urlset>\n"
    ))
    .unwrap();
    assert_eq!(kind, "urlset");
    assert_eq!(locs, ["https://a.ru/?a=1&b=2", "https://a.ru/b"]);
    assert_eq!(
        sitemap_facts("<urlset><url><loc>x</loc></url></urlset>"),
        Err("sitemap_namespace")
    );
    assert_eq!(
        sitemap_facts("<!DOCTYPE x><urlset/>"),
        Err("xml_unsupported")
    );
    assert_eq!(sitemap_facts("<html></html>"), Err("xml_format"));
    assert_eq!(
        sitemap_facts(&format!("<urlset {ns}><url><loc></loc></url></urlset>")),
        Err("xml_format")
    );
    assert_eq!(
        sitemap_facts(&format!("<urlset {ns}><url>")),
        Err("xml_format")
    );

    let t = target("a.ru").unwrap();
    let r = Response {
        url: "https://a.ru/sitemap.xml".into(),
        code: Some(200),
        body: Some(format!(
            "<urlset {ns}><url><loc>/x#top</loc></url><url><loc>https://b.ru/</loc></url></urlset>"
        )),
        ..Default::default()
    };
    let none = Robots::default();
    let (file, locs) = read_sitemap("https://a.ru/sitemap.xml", &r, Some(&none), &t);
    assert_eq!(locs, ["https://a.ru/x"]);
    assert_eq!((file.entries, file.result), (2, Verdict::Unknown));
    assert_eq!(file.error, "outside_project_entries");
    let closed = robots_rules("User-agent: *\nDisallow: /sitemap").unwrap();
    assert_eq!(
        read_sitemap("x", &r, Some(&closed), &t).0.error,
        "sitemap_blocked"
    );
    assert_eq!(read_sitemap("x", &r, None, &t).0.error, "robots_unknown");
}

#[test]
fn webmaster_automatic_checks_html_facts() {
    let f = html_facts(
        "<!-- <meta name=robots content=noindex> --><script>'<meta name=\"robots\" content=\"none\">'</script>\
         <base href=\"/sub/\"><link rel=\"alternate canonical\" href=\"page\"><meta name=\"description\" content=\"noindex\">",
        "https://a.ru/x",
        "",
    );
    assert!(!f.noindex);
    assert_eq!(f.canonicals, ["https://a.ru/sub/page"]);
    assert!(
        html_facts(
            "<meta name='YandexBot' content='NOINDEX, follow'>",
            "https://a.ru/",
            ""
        )
        .noindex
    );
    assert!(html_facts("", "https://a.ru/", "googlebot: none, yandex: noindex").noindex);
    assert!(!html_facts("", "https://a.ru/", "googlebot: noindex").noindex);
    assert_eq!(
        metrika_ids(
            "<script>ym(123, 'init', {}); ym(123,\"init\")</script><script type=\"text/x\">ym(9,'init')</script>"
        ),
        ["123"]
    );
}

fn page(url: &str, indexable: bool) -> KnownPage {
    KnownPage {
        url: url.into(),
        name: String::new(),
        indexable,
        service_404: false,
    }
}

fn html(url: &str, head: &str) -> Response {
    Response {
        url: url.into(),
        code: Some(200),
        content_type: "text/html".into(),
        body: Some(format!("<html><head>{head}</head></html>")),
        ..Default::default()
    }
}

#[test]
fn webmaster_automatic_checks_page_result() {
    let none = Robots::default();
    let p = page("https://a.ru/", true);
    assert_eq!(
        page_result(&p, &html("https://a.ru/", ""), Some(&none)).result,
        Verdict::Passed
    );
    let r = page_result(
        &p,
        &html("https://a.ru/", "<link rel=canonical href=/b>"),
        Some(&none),
    );
    assert_eq!(
        (r.issues.as_slice(), r.result),
        (["canonical_other".to_owned()].as_slice(), Verdict::Unknown)
    );
    assert_eq!(r.canonical, "https://a.ru/b");
    let r = page_result(
        &p,
        &html("https://a.ru/", "<meta name=robots content=noindex>"),
        None,
    );
    assert_eq!(r.issues, ["robots_unknown", "noindex"]);
    assert_eq!(r.result, Verdict::Failed);
    let tech = page("https://a.ru/404", false);
    let r = page_result(
        &tech,
        &html("https://a.ru/404", "<meta name=robots content=noindex>"),
        Some(&none),
    );
    assert_eq!(r.result, Verdict::Passed, "a technical page may be noindex");
    let gone = Response {
        url: "https://a.ru/".into(),
        code: Some(404),
        ..Default::default()
    };
    assert_eq!(page_result(&p, &gone, Some(&none)).issues, ["http_error"]);
    let slow = Response {
        url: "https://a.ru/".into(),
        error: Some(FailureCode::Timeout),
        ..Default::default()
    };
    assert_eq!(page_result(&p, &slow, Some(&none)).result, Verdict::Unknown);
    let plain = html("http://a.ru/", "");
    assert_eq!(
        page_result(&p, &plain, Some(&none)).issues,
        ["https_required"]
    );
}

fn file(result: Verdict) -> MapFile {
    MapFile {
        input: "https://a.ru/sitemap.xml".into(),
        url: "https://a.ru/sitemap.xml".into(),
        code: Some(200),
        kind: "urlset".into(),
        entries: 1,
        result,
        error: String::new(),
    }
}

#[test]
fn webmaster_automatic_checks_verdicts() {
    let t = target("a.ru").unwrap();
    let known = [
        page("https://a.ru/about#team", true),
        page("https://b.ru/x", true),
    ];
    let (set, total) = page_set(
        &t,
        &known,
        &["https://a.ru/".into(), "https://a.ru/c".into()],
        2,
    );
    assert_eq!(
        total, 3,
        "home, about, c; other sites and duplicates dropped"
    );
    assert_eq!(
        set.iter().map(|p| p.url.as_str()).collect::<Vec<_>>(),
        ["https://a.ru/", "https://a.ru/about"]
    );

    let none = Robots::default();
    let locations = ["https://a.ru/".to_owned()];
    let o = observe(Crawl {
        target: &t,
        settings: settings(&t.url, &known),
        robots: Some(&none),
        files: vec![file(Verdict::Passed)],
        skipped: 0,
        locations: &locations,
        pages: vec![
            (
                page("https://a.ru/", true),
                html("https://a.ru/", "<script>ym(5,'init')</script>"),
            ),
            (
                page("https://a.ru/about", true),
                html("https://a.ru/about", ""),
            ),
        ],
        remaining: &[],
        total: 2,
        at: at(10),
    });
    assert_eq!(o.metrika_ids, Some(vec!["5".to_owned()]));
    assert_eq!(o.sitemap.issues.len(), 1);
    assert_eq!(o.sitemap.issues[0].code, "url_missing");
    assert_eq!(o.sitemap.result, Verdict::Failed);
    assert_eq!(step_verdict("s21", &o), Verdict::Passed);
    assert_eq!(step_verdict("s22", &o), Verdict::Failed);
    assert_eq!(step_verdict("s34", &o), Verdict::Failed);
    assert_eq!(
        (
            o.coverage.total,
            o.coverage.checked,
            o.coverage.available,
            o.coverage.complete
        ),
        (2, 2, 2, true)
    );

    let s = o.settings.clone();
    assert_eq!(
        crawl_state("s21", Some(&o), &t.url, &s, at(11)),
        Some(StepState::Ready)
    );
    assert_eq!(
        crawl_state("s22", Some(&o), &t.url, &s, at(11)),
        Some(StepState::Problem)
    );
    assert_eq!(
        crawl_state("s21", Some(&o), &t.url, "other", at(11)),
        Some(StepState::Recheck)
    );
    assert_eq!(
        crawl_state("s21", Some(&o), &t.url, &s, at(10) + Duration::hours(25)),
        Some(StepState::Recheck)
    );
    assert_eq!(crawl_state("s21", None, &t.url, &s, at(11)), None);
    assert_eq!(crawl_state("s11", Some(&o), &t.url, &s, at(11)), None);

    // A deferred page or an unread Sitemap leaves the steps «Требует проверки».
    let partial = observe(Crawl {
        target: &t,
        settings: s.clone(),
        robots: Some(&none),
        files: vec![file(Verdict::Passed)],
        skipped: 1,
        locations: &locations,
        pages: vec![(page("https://a.ru/", true), html("https://a.ru/", ""))],
        remaining: &[
            page("https://a.ru/about", true),
            page("https://a.ru/from-sitemap", true),
        ],
        total: 3,
        at: at(10),
    });
    assert_eq!(partial.coverage.unknown, 2);
    assert_eq!(partial.sitemap.issues[0].code, "maps_unchecked");
    assert_eq!(
        crawl_state("s21", Some(&partial), &t.url, &s, at(11)),
        Some(StepState::NeedsCheck)
    );
    assert_eq!(
        crawl_state("s22", Some(&partial), &t.url, &s, at(11)),
        Some(StepState::NeedsCheck)
    );

    // Older observations recover published URLs, but do not claim that they were never attempted.
    let mut legacy = serde_json::to_value(&partial).unwrap();
    legacy.as_object_mut().unwrap().remove("pending");
    let mut legacy: PageObservation = serde_json::from_value(legacy).unwrap();
    legacy.restore_pending_from_settings();
    let pending = legacy.pending.as_ref().unwrap();
    assert!(!pending.known_not_started);
    assert_eq!(pending.urls, ["https://a.ru/about"]);
    assert_eq!(legacy.coverage, partial.coverage);
    assert_eq!(step_verdict("s21", &legacy), Verdict::Unknown);
}

#[test]
fn webmaster_crawl_excludes_only_gate_0_service_404_from_page_set() {
    let target = crate::site_check::target("example.com").unwrap();
    let mut service = page("https://example.com/error", false);
    service.service_404 = true;
    let ordinary = page("https://example.com/articles/404", true);
    let known = [service.clone(), ordinary.clone()];
    let (selected, total) = page_set(&target, &known, &[service.url], 40);
    assert_eq!(total, 2);
    assert_eq!(selected[1], ordinary);
}
