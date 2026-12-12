//! The public crawl of «Яндекс Вебмастер · Компания» 2.1 / 2.2 / 3.4 (legacy `diagnose` with `discover` in
//! `site-check.cjs`): robots.txt, the Sitemap files it declares (else `/sitemap.xml`, at most 8, indexes
//! expanded), then the Passport home, the published Gate 0 pages and the Sitemap locations (in batches of 40),
//! all on the site's own names, with bounded discovery and per-batch budgets, three pages at a time.
//! Every decision is in `guru_domain::webmaster_audit`. Rules: docs/domain/01-gates-0-2.md
//! «Яндекс Вебмастер · автоматические проверки».

use std::future::Future;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use chrono::Utc;
use guru_domain::legal_check::{HOP_MS, MAX_PAGES, Response, TOTAL_MS};
use guru_domain::site_check::{self as site, FailureCode};
use guru_domain::webmaster_audit::{self as domain, KnownPage, MAX_FILES, PageObservation};
use url::Url;

use crate::legal_pages::{PageFetch, Run};
use crate::site_check::Net;

#[derive(Debug, thiserror::Error)]
pub enum CrawlError<E> {
    #[error("invalid crawl target: {0:?}")]
    Target(FailureCode),
    #[error("could not save crawl progress")]
    Checkpoint(E),
}

pub async fn crawl<E, Fut: Future<Output = Result<(), E>> + Send>(
    home: &str,
    known: &[KnownPage],
    previous: Option<&PageObservation>,
    save: impl FnMut(PageObservation) -> Fut + Send,
) -> Result<(), CrawlError<E>> {
    crawl_with(
        &Net::new(),
        home,
        known,
        previous,
        Duration::from_millis(TOTAL_MS),
        Duration::from_millis(HOP_MS),
        save,
    )
    .await
}

async fn crawl_with<F: PageFetch, E, Fut: Future<Output = Result<(), E>> + Send>(
    fetch: &F,
    home: &str,
    known: &[KnownPage],
    previous: Option<&PageObservation>,
    total: Duration,
    hop: Duration,
    mut save: impl FnMut(PageObservation) -> Fut + Send,
) -> Result<(), CrawlError<E>> {
    let target = site::target(home).map_err(CrawlError::Target)?;
    let run = Run {
        fetch,
        target: &target,
        started: Instant::now(),
        total,
        hop,
        requests: AtomicU32::new(0),
    };
    let origin =
        Url::parse(&target.url).map_err(|_| CrawlError::Target(FailureCode::InvalidDomain))?;
    let robots_url = origin
        .join("/robots.txt")
        .map_err(|_| CrawlError::Target(FailureCode::InvalidDomain))?;
    let robots = domain::robots_from(&run.walk(robots_url.as_str()).await);

    // Sitemap files: declared in robots.txt, else the conventional address; indexes add their children.
    let mut queue: Vec<String> = robots
        .as_ref()
        .map(|r| r.sitemaps.clone())
        .unwrap_or_default();
    if queue.is_empty()
        && let Ok(u) = origin.join("/sitemap.xml")
    {
        queue.push(u.as_str().to_owned());
    }
    let mut files = Vec::new();
    let mut locations: Vec<String> = Vec::new();
    let mut i = 0;
    while i < queue.len() && files.len() < MAX_FILES {
        let input = queue[i].clone();
        i += 1;
        if queue[..i - 1].contains(&input) {
            continue;
        }
        let response = match Url::parse(&input) {
            Ok(u) if site::within(&target, &u) => run.walk(&input).await,
            _ => Response {
                url: input.clone(),
                error: Some(FailureCode::RedirectTarget),
                ..Default::default()
            },
        };
        let (file, locs) = domain::read_sitemap(&input, &response, robots.as_ref(), &target);
        if file.kind == "sitemapindex" {
            queue.extend(locs);
        } else {
            for l in locs {
                if !locations.contains(&l) {
                    locations.push(l);
                }
            }
        }
        files.push(file);
    }
    let skipped = queue[i.min(queue.len())..]
        .iter()
        .filter(|u| !queue[..i].contains(u))
        .count();

    let (pages, known_total) = domain::page_set(&target, known, &locations, usize::MAX);
    let settings = domain::settings(&target.url, known);
    let resumable = previous.filter(|o| {
        domain::crawl_current(o, &target.url, &settings, Utc::now())
            && !o.pages.is_empty()
            && o.pages.len() < known_total
            && o.coverage.total == known_total
            && o.pages
                .iter()
                .zip(&pages)
                .all(|(checked, page)| checked.input == page.url)
    });
    let mut checked: Vec<_> = resumable
        .into_iter()
        .flat_map(|o| o.pages.iter().cloned())
        .zip(&pages)
        .map(|(result, p)| (p.indexable, result))
        .collect();
    let mut metrika_ids = resumable.and_then(|o| o.metrika_ids.clone());
    let remaining = &pages[checked.len()..];
    let batches = remaining
        .chunks(MAX_PAGES)
        .chain(remaining.is_empty().then_some(remaining));
    for batch in batches {
        let run = Run {
            fetch,
            target: &target,
            started: Instant::now(),
            total,
            hop,
            requests: AtomicU32::new(0),
        };
        let cursor = AtomicUsize::new(0);
        let out: Mutex<Vec<Option<Response>>> = Mutex::new(vec![None; batch.len()]);
        let worker = || async {
            loop {
                let n = cursor.fetch_add(1, Ordering::SeqCst);
                let Some(p) = batch.get(n) else { break };
                let r = run.walk(&p.url).await;
                out.lock().unwrap_or_else(|e| e.into_inner())[n] = Some(r);
            }
        };
        tokio::join!(worker(), worker(), worker());
        let responses = out.into_inner().unwrap_or_else(|e| e.into_inner());
        for (page, response) in batch.iter().zip(responses) {
            let response = response.expect("each batch slot is assigned once");
            domain::capture_metrika(&mut metrika_ids, &target.url, page, &response);
            let mut result = domain::page_result(page, &response, robots.as_ref());
            if response.deferred {
                result.not_started = response.error;
            }
            checked.push((page.indexable, result));
        }
        let observation = domain::summarize(
            domain::Crawl {
                target: &target,
                settings: settings.clone(),
                robots: robots.as_ref(),
                files: files.clone(),
                skipped,
                locations: &locations,
                pages: vec![],
                remaining: &pages[checked.len()..],
                total: known_total,
                at: Utc::now(),
            },
            &checked,
            metrika_ids.clone(),
        );
        save(observation).await.map_err(CrawlError::Checkpoint)?;
    }
    Ok(())
}

/// The same page and robots rules as the company crawl, without discovering or fetching other pages.
pub async fn check_product(home: &str, input: &str) -> Result<domain::PageResult, FailureCode> {
    check_product_with(&Net::new(), home, input).await
}

async fn check_product_with<F: PageFetch>(
    fetch: &F,
    home: &str,
    input: &str,
) -> Result<domain::PageResult, FailureCode> {
    let target = site::target(home)?;
    let mut url = Url::parse(input).map_err(|_| FailureCode::InvalidDomain)?;
    url.set_fragment(None);
    if !site::within(&target, &url) {
        return Err(FailureCode::RedirectTarget);
    }
    let robots_url = url
        .join("/robots.txt")
        .map_err(|_| FailureCode::InvalidDomain)?;
    let page = KnownPage {
        url: String::from(url),
        name: String::new(),
        indexable: true,
        service_404: false,
    };
    let run = Run {
        fetch,
        target: &target,
        started: Instant::now(),
        total: Duration::from_secs(22),
        hop: Duration::from_millis(HOP_MS),
        requests: AtomicU32::new(0),
    };
    let (mut robots, response) = tokio::join!(run.walk(robots_url.as_str()), run.walk(&page.url));
    if response.code == Some(200)
        && let Ok(final_url) = Url::parse(&response.url)
        && final_url.origin() != robots_url.origin()
        && let Ok(final_robots) = final_url.join("/robots.txt")
    {
        robots = run.walk(final_robots.as_str()).await;
    }
    Ok(guru_domain::product_yandex::webmaster_page(
        domain::page_result(&page, &response, domain::robots_from(&robots).as_ref()),
    ))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::net::IpAddr;

    use guru_domain::site_check::Verdict;

    use super::*;
    use crate::legal_pages::Page;

    struct Fake {
        pages: HashMap<&'static str, Page>,
    }

    impl PageFetch for Fake {
        async fn resolve(&self, _host: &str) -> Result<Vec<IpAddr>, FailureCode> {
            Ok(vec!["93.184.216.34".parse().unwrap()])
        }

        async fn get(&self, url: &Url, _ip: IpAddr) -> Result<Page, FailureCode> {
            if url.path() == "/network-error" {
                return Err(FailureCode::Network);
            }
            Ok(self.pages.get(url.as_str()).cloned().unwrap_or(Page {
                code: 404,
                ..Default::default()
            }))
        }
    }

    fn ok(content_type: &str, body: &str) -> Page {
        Page {
            code: 200,
            content_type: content_type.into(),
            body: Some(body.into()),
            ..Default::default()
        }
    }

    fn html(head: &str) -> Page {
        ok(
            "text/html; charset=utf-8",
            &format!("<html><head>{head}</head><body>ok</body></html>"),
        )
    }

    fn crawl(f: &Fake, known: &[KnownPage]) -> PageObservation {
        let mut observation = None;
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap()
            .block_on(crawl_with(
                f,
                "site.ru",
                known,
                None,
                Duration::from_secs(30),
                Duration::from_secs(5),
                |o| {
                    observation = Some(o);
                    std::future::ready(Ok::<_, ()>(()))
                },
            ))
            .unwrap();
        observation.unwrap()
    }

    const URLSET: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
<url><loc>https://site.ru/</loc></url><url><loc>https://site.ru/about</loc></url></urlset>"#;

    /// docs/domain/01-gates-0-2.md «Яндекс Вебмастер · автоматические проверки»: robots → Sitemap index → pages.
    #[test]
    fn webmaster_crawl_reads_robots_sitemaps_and_pages() {
        let index = r#"<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><sitemap><loc>/pages.xml</loc></sitemap></sitemapindex>"#;
        let f = Fake {
            pages: [
                (
                    "https://site.ru/robots.txt",
                    ok(
                        "text/plain",
                        "User-agent: *\nDisallow: /admin\nSitemap: https://site.ru/index.xml\n",
                    ),
                ),
                ("https://site.ru/index.xml", ok("application/xml", index)),
                ("https://site.ru/pages.xml", ok("application/xml", URLSET)),
                (
                    "https://site.ru/",
                    html("<meta name=\"yandex-verification\" content=\"x\">"),
                ),
                ("https://site.ru/about", html("")),
                (
                    "https://site.ru/contacts",
                    html("<meta name=\"robots\" content=\"noindex\">"),
                ),
            ]
            .into_iter()
            .collect(),
        };
        let known = [KnownPage {
            url: "https://site.ru/contacts".into(),
            name: "Контакты".into(),
            indexable: true,
            service_404: false,
        }];
        let o = crawl(&f, &known);
        assert!(o.robots_readable);
        assert_eq!(o.sitemap.files.len(), 2);
        assert_eq!(o.sitemap.total_locations, 2);
        assert_eq!(o.pages.len(), 3);
        assert_eq!(o.coverage.total, 3);
        let contacts = o.pages.iter().find(|p| p.name == "Контакты").unwrap();
        assert_eq!(contacts.issues, ["noindex"]);
        assert_eq!(contacts.result, Verdict::Failed);
        // A noindex page is not «missing» from the Sitemap; the two listed pages pass.
        assert_eq!(o.sitemap.result, Verdict::Passed);
        assert_eq!(domain::step_verdict("s21", &o), Verdict::Failed);
        assert_eq!(domain::step_verdict("s22", &o), Verdict::Passed);
        assert_eq!(o.metrika_ids, Some(vec![]));
    }

    /// Without robots.txt and Sitemap the pages are «unknown» and the Sitemap fails.
    #[test]
    fn webmaster_crawl_without_sitemap() {
        let f = Fake {
            pages: [("https://site.ru/", html(""))].into_iter().collect(),
        };
        let o = crawl(&f, &[]);
        assert!(o.robots_readable, "404 robots.txt means no rules");
        assert_eq!(o.sitemap.files[0].error, "sitemap_unavailable");
        assert_eq!(o.sitemap.result, Verdict::Failed);
        assert_eq!(o.pages[0].result, Verdict::Passed);
        assert!(!o.coverage.complete);
        assert_eq!(domain::step_verdict("s21", &o), Verdict::Unknown);
        assert_eq!(domain::step_verdict("s34", &o), Verdict::Failed);
    }
    #[tokio::test]
    async fn product_webmaster_rejects_noindex_and_robots_blocking() {
        let f = Fake {
            pages: [
                (
                    "https://site.ru/robots.txt",
                    ok("text/plain", "User-agent: *\nDisallow: /blocked"),
                ),
                ("https://site.ru/product", html("")),
                ("https://site.ru/blocked", html("")),
                (
                    "https://site.ru/noindex",
                    html(r#"<meta name="robots" content="noindex">"#),
                ),
            ]
            .into_iter()
            .collect(),
        };
        let product = check_product_with(&f, "site.ru", "https://site.ru/product")
            .await
            .unwrap();
        assert_eq!(product.result, Verdict::Passed);
        let blocked = check_product_with(&f, "site.ru", "https://site.ru/blocked")
            .await
            .unwrap();
        assert_eq!(blocked.result, Verdict::Failed);
        assert!(blocked.issues.contains(&"robots_blocked".to_owned()));
        let noindex = check_product_with(&f, "site.ru", "https://site.ru/noindex")
            .await
            .unwrap();
        assert_eq!(noindex.result, Verdict::Failed);
        assert!(noindex.issues.contains(&"noindex".to_owned()));
    }

    #[tokio::test]
    async fn webmaster_crawl_saves_and_resumes_batches() {
        let urls: Vec<_> = (1..92)
            .map(|i| format!("https://site.ru/page-{i}"))
            .collect();
        let locations: String = std::iter::once("https://site.ru/")
            .chain(urls.iter().map(String::as_str))
            .map(|url| format!("<url><loc>{url}</loc></url>"))
            .collect();
        let sitemap = format!(
            r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">{locations}</urlset>"#
        );
        let f = Fake {
            pages: [
                ("https://site.ru/", html("")),
                (
                    "https://site.ru/sitemap.xml",
                    ok("application/xml", &sitemap),
                ),
            ]
            .into_iter()
            .collect(),
        };
        let mut lengths = Vec::new();
        crawl_with(
            &f,
            "site.ru",
            &[],
            None,
            Duration::from_secs(30),
            Duration::from_secs(5),
            |o| {
                lengths.push(o.pages.len());
                std::future::ready(Ok::<_, ()>(()))
            },
        )
        .await
        .unwrap();
        assert_eq!(lengths, [40, 80, 92]);

        let mut interrupted = None;
        let result = crawl_with(
            &f,
            "site.ru",
            &[],
            None,
            Duration::from_secs(30),
            Duration::from_secs(5),
            |o| {
                interrupted = Some(o);
                std::future::ready(Err(()))
            },
        )
        .await;
        assert!(matches!(result, Err(CrawlError::Checkpoint(()))));
        let interrupted = interrupted.unwrap();
        assert_eq!(interrupted.pages.len(), 40);
        assert_eq!(interrupted.coverage.total, 92);
        assert!(!interrupted.coverage.complete);
        let pending = interrupted.pending.as_ref().unwrap();
        assert!(pending.known_not_started);
        assert_eq!(pending.urls, urls[39..]);
        let mut snapshots = Vec::new();
        crawl_with(
            &f,
            "site.ru",
            &[],
            Some(&interrupted),
            Duration::from_secs(30),
            Duration::from_secs(5),
            |o| {
                snapshots.push(o);
                std::future::ready(Ok::<_, ()>(()))
            },
        )
        .await
        .unwrap();
        assert_eq!(
            snapshots.iter().map(|o| o.pages.len()).collect::<Vec<_>>(),
            [80, 92]
        );
        assert_eq!(snapshots[1].pages[..40], interrupted.pages);
        assert_eq!(snapshots[0].pending.as_ref().unwrap().urls, urls[79..]);
        assert!(snapshots[1].pending.as_ref().unwrap().urls.is_empty());
    }

    #[tokio::test]
    async fn webmaster_crawl_distinguishes_budget_exhaustion_from_network_failure() {
        let f = Fake {
            pages: HashMap::new(),
        };
        let known = [KnownPage {
            url: "https://site.ru/network-error".into(),
            name: String::new(),
            indexable: true,
            service_404: false,
        }];
        let mut snapshots = Vec::new();
        for budget in [Duration::from_secs(30), Duration::ZERO] {
            crawl_with(
                &f,
                "site.ru",
                &known,
                None,
                budget,
                Duration::from_secs(5),
                |o| {
                    snapshots.push(o);
                    std::future::ready(Ok::<_, ()>(()))
                },
            )
            .await
            .unwrap();
        }
        let completed = &snapshots[0];
        assert_eq!(completed.pages[0].code, Some(404));
        assert_eq!(completed.pages[0].result, Verdict::Failed);
        assert_eq!(completed.pages[1].issues, ["network"]);
        assert_eq!(completed.pages[1].result, Verdict::Unknown);
        assert_eq!(completed.pages[1].not_started, None);
        let exhausted = &snapshots[1];
        assert_eq!(exhausted.pages[1].not_started, Some(FailureCode::Timeout));
        assert_eq!(domain::step_verdict("s21", exhausted), Verdict::Unknown);
    }
}
