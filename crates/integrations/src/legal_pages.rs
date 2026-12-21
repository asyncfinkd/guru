//! «Проверить страницы» (legacy `diagnose` with `pageOnly` + `legalTerms`): each document URL is fetched on the
//! site's own names (≤ 6 hops, HTTPS never downgraded), at most 40 pages, 80 requests and 30 s in all, 5 s a
//! hop, three at a time. The body (≤ 1 MiB, identity encoding) is read only from a 200 answer and reduced to
//! marker booleans by `guru_domain::legal_check`. Rules: docs/domain/01-gates-0-2.md «Проверка страниц».

use std::future::Future;
use std::net::IpAddr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use chrono::Utc;
use guru_domain::legal_check::{self as domain, HOP_MS, MAX_BYTES, PageCheck, Response, TOTAL_MS};
use guru_domain::site_check::{self as site, FailureCode, MAX_HOPS, Target};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use url::Url;

use crate::site_check::{Conn, Fetch, MAX_HEAD, Net, request_text};

/// One answered GET: the body is there only for a 200 that could be read whole and decoded.
#[derive(Debug, Clone, Default)]
pub struct Page {
    pub code: u16,
    pub location: String,
    pub content_type: String,
    pub body: Option<String>,
    /// The `X-Robots-Tag` header.
    pub robots: String,
}

/// The network of the page check; tests replace it.
pub trait PageFetch: Sync {
    fn resolve(&self, host: &str) -> impl Future<Output = Result<Vec<IpAddr>, FailureCode>> + Send;
    fn get(&self, url: &Url, ip: IpAddr) -> impl Future<Output = Result<Page, FailureCode>> + Send;
}

impl PageFetch for Net {
    async fn resolve(&self, host: &str) -> Result<Vec<IpAddr>, FailureCode> {
        Fetch::resolve(self, host).await
    }

    async fn get(&self, url: &Url, ip: IpAddr) -> Result<Page, FailureCode> {
        let host = url.host_str().ok_or(FailureCode::Network)?.to_owned();
        match self.connect(url, ip).await? {
            (_, None) => Err(FailureCode::TlsInvalid),
            (_, Some(Conn::Plain(s))) => read_page(s, url, &host).await,
            (_, Some(Conn::Tls(s))) => read_page(*s, url, &host).await,
        }
    }
}

/// A single public page read for content comparison, using the same pinned public-address and redirect policy.
pub async fn read_public_page(home: &str, page: &str) -> Result<Response, FailureCode> {
    let target = site::target(home)?;
    let run = Run {
        fetch: &Net::new(),
        target: &target,
        started: Instant::now(),
        total: Duration::from_millis(TOTAL_MS),
        hop: Duration::from_millis(HOP_MS),
        requests: AtomicU32::new(0),
    };
    Ok(run.walk(page).await)
}

/// Checks `urls` (already on the site of `home`, the passport website). Fails only when `home` is unusable.
pub async fn check(home: &str, urls: &[String]) -> Result<Vec<(String, PageCheck)>, FailureCode> {
    check_with(
        &Net::new(),
        home,
        urls,
        Duration::from_millis(TOTAL_MS),
        Duration::from_millis(HOP_MS),
    )
    .await
}

pub async fn check_with<F: PageFetch>(
    fetch: &F,
    home: &str,
    urls: &[String],
    total: Duration,
    hop: Duration,
) -> Result<Vec<(String, PageCheck)>, FailureCode> {
    let target = site::target(home)?;
    let urls: Vec<&String> = urls.iter().take(domain::MAX_PAGES).collect();
    let run = Run {
        fetch,
        target: &target,
        started: Instant::now(),
        total,
        hop,
        requests: AtomicU32::new(0),
    };
    let cursor = AtomicUsize::new(0);
    let out: Mutex<Vec<Option<PageCheck>>> = Mutex::new(vec![None; urls.len()]);
    let worker = || async {
        loop {
            let i = cursor.fetch_add(1, Ordering::SeqCst);
            let Some(url) = urls.get(i) else { break };
            let response = run.walk(url).await;
            let check = domain::page_check(&response, Utc::now());
            out.lock().unwrap_or_else(|p| p.into_inner())[i] = Some(check);
        }
    };
    tokio::join!(worker(), worker(), worker());
    let out = out.into_inner().unwrap_or_else(|p| p.into_inner());
    Ok(urls
        .into_iter()
        .cloned()
        .zip(out)
        .filter_map(|(u, c)| c.map(|c| (u, c)))
        .collect())
}

/// One bounded run: a shared deadline and request budget for every walk.
pub(crate) struct Run<'a, F> {
    pub(crate) fetch: &'a F,
    pub(crate) target: &'a Target,
    pub(crate) started: Instant,
    pub(crate) total: Duration,
    pub(crate) hop: Duration,
    pub(crate) requests: AtomicU32,
}

impl<F: PageFetch> Run<'_, F> {
    /// GETs `start` following redirects on the site's own names.
    pub(crate) async fn walk(&self, start: &str) -> Response {
        let mut current = match Url::parse(start) {
            Ok(mut u) => {
                u.set_fragment(None);
                u
            }
            Err(_) => return failed(start, FailureCode::RedirectTarget),
        };
        let mut seen: Vec<String> = Vec::new();
        for _ in 0..MAX_HOPS {
            if let Err(e) = site::may_request(self.target, &current, &seen) {
                return failed(current.as_str(), e);
            }
            if self.requests.load(Ordering::SeqCst) >= domain::MAX_REQUESTS {
                return Response {
                    deferred: seen.is_empty(),
                    ..failed(current.as_str(), FailureCode::RequestLimit)
                };
            }
            let elapsed = self.started.elapsed();
            if elapsed >= self.total {
                return Response {
                    deferred: seen.is_empty(),
                    ..failed(current.as_str(), FailureCode::Timeout)
                };
            }
            seen.push(current.as_str().to_owned());
            self.requests.fetch_add(1, Ordering::SeqCst);
            let budget = self.hop.min(self.total - elapsed);
            let host = current.host_str().unwrap_or_default().to_owned();
            let answer = tokio::time::timeout(budget, async {
                let addresses = self.fetch.resolve(&host).await?;
                match addresses.first() {
                    Some(ip) if addresses.iter().all(|a| site::public_address(*a)) => {
                        self.fetch.get(&current, *ip).await
                    }
                    _ => Err(FailureCode::PrivateAddress),
                }
            })
            .await
            .unwrap_or(Err(FailureCode::Timeout));
            let page = match answer {
                Ok(p) => p,
                Err(e) => return failed(current.as_str(), e),
            };
            if matches!(page.code, 301 | 302 | 303 | 307 | 308) {
                let mut next = match current.join(&page.location) {
                    Ok(n) => n,
                    Err(_) => return failed(current.as_str(), FailureCode::RedirectTarget),
                };
                next.set_fragment(None);
                if !site::within(self.target, &next) {
                    return failed(current.as_str(), FailureCode::RedirectTarget);
                }
                if current.scheme() == "https" && next.scheme() != "https" {
                    return failed(current.as_str(), FailureCode::RedirectWrong);
                }
                current = next;
                continue;
            }
            return Response {
                url: current.as_str().to_owned(),
                code: Some(page.code),
                error: None,
                deferred: false,
                content_type: page.content_type,
                body: page.body,
                robots: page.robots,
            };
        }
        failed(current.as_str(), FailureCode::RedirectLimit)
    }
}

fn failed(url: &str, e: FailureCode) -> Response {
    Response {
        url: url.to_owned(),
        error: Some(e),
        ..Default::default()
    }
}

/// Sends the GET and reads the answer; the body only of a 200.
async fn read_page<S: AsyncRead + AsyncWrite + Unpin>(
    mut stream: S,
    url: &Url,
    host: &str,
) -> Result<Page, FailureCode> {
    stream
        .write_all(request_text(url, host).as_bytes())
        .await
        .map_err(|_| FailureCode::Network)?;
    // Chunked framing adds a little to the body; anything past this is cut anyway.
    let cap = MAX_HEAD + MAX_BYTES + 64 * 1024;
    let mut buf = Vec::with_capacity(16 * 1024);
    let mut chunk = [0u8; 16 * 1024];
    let mut head: Option<Head> = None;
    let mut cut = false;
    loop {
        if head.is_none() {
            head = parse_head(&buf)?;
            if head.is_none() && buf.len() > MAX_HEAD {
                return Err(FailureCode::Network);
            }
            if let Some(h) = &head
                && h.code != 200
            {
                break;
            }
        }
        if let Some(h) = &head
            && h.length.is_some_and(|n| buf.len() >= h.size + n)
        {
            break;
        }
        if buf.len() > cap {
            cut = true;
            break;
        }
        let n = match stream.read(&mut chunk).await {
            Ok(n) => n,
            // A close without TLS close_notify ends the body as a plain close does.
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => 0,
            Err(_) => return Err(FailureCode::Network),
        };
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    let Some(h) = head.or(parse_head(&buf)?) else {
        return Err(FailureCode::Network);
    };
    let mut page = Page {
        code: h.code,
        location: h.location.clone(),
        content_type: h.content_type.clone(),
        body: None,
        robots: h.robots.clone(),
    };
    if h.code != 200 {
        return Ok(page);
    }
    let raw = &buf[h.size..];
    if let Some(n) = h.length
        && raw.len() < n
        && !cut
    {
        return Err(FailureCode::Network);
    }
    let identity = h.encoding.is_empty() || h.encoding.eq_ignore_ascii_case("identity");
    if cut || !identity {
        return Ok(page);
    }
    let bytes = if h.chunked {
        match dechunk(raw) {
            Some(b) => b,
            None => return Ok(page),
        }
    } else {
        raw[..h.length.unwrap_or(raw.len()).min(raw.len())].to_vec()
    };
    if bytes.len() > MAX_BYTES {
        return Ok(page);
    }
    page.body = decode(&bytes, &h.content_type);
    Ok(page)
}

#[derive(Debug, Clone)]
struct Head {
    size: usize,
    code: u16,
    location: String,
    content_type: String,
    robots: String,
    encoding: String,
    chunked: bool,
    length: Option<usize>,
}

fn parse_head(buf: &[u8]) -> Result<Option<Head>, FailureCode> {
    let mut headers = [httparse::EMPTY_HEADER; 96];
    let mut response = httparse::Response::new(&mut headers);
    match response.parse(buf) {
        Ok(httparse::Status::Complete(size)) => {
            let get = |name: &str| {
                response
                    .headers
                    .iter()
                    .find(|h| h.name.eq_ignore_ascii_case(name))
                    .map(|h| String::from_utf8_lossy(h.value).trim().to_owned())
                    .unwrap_or_default()
            };
            let chunked = get("transfer-encoding")
                .to_ascii_lowercase()
                .contains("chunked");
            Ok(Some(Head {
                size,
                code: response.code.ok_or(FailureCode::Network)?,
                location: get("location"),
                content_type: get("content-type"),
                robots: get("x-robots-tag"),
                encoding: get("content-encoding"),
                length: if chunked {
                    None
                } else {
                    get("content-length").parse().ok()
                },
                chunked,
            }))
        }
        Ok(httparse::Status::Partial) => Ok(None),
        Err(_) => Err(FailureCode::Network),
    }
}

/// The body of a chunked answer; `None` when the framing is broken or cut.
fn dechunk(mut raw: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    loop {
        let (start, size) = match httparse::parse_chunk_size(raw) {
            Ok(httparse::Status::Complete(x)) => x,
            _ => return None,
        };
        let size = usize::try_from(size).ok()?;
        if size == 0 {
            return Some(out);
        }
        let end = start.checked_add(size)?;
        out.extend_from_slice(raw.get(start..end)?);
        raw = raw.get(end..)?.strip_prefix(b"\r\n")?;
    }
}

/// Decodes by the `charset` of the content type (UTF-8 by default); `None` on an unknown label or bad bytes.
fn decode(bytes: &[u8], content_type: &str) -> Option<String> {
    let lower = content_type.to_ascii_lowercase();
    let label = lower
        .find("charset=")
        .map(|i| {
            lower[i + 8..]
                .trim_start_matches(['"', '\''])
                .split([';', '"', '\'', ' ', '\t'])
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .unwrap_or_else(|| "utf-8".into());
    let encoding = encoding_rs::Encoding::for_label(label.as_bytes())?;
    let bytes = if encoding == encoding_rs::UTF_8 {
        bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)
    } else {
        bytes
    };
    encoding
        .decode_without_bom_handling_and_without_replacement(bytes)
        .map(|s| s.into_owned())
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use guru_domain::legal_protection::Marker;

    use super::*;

    struct Fake {
        ip: IpAddr,
        pages: HashMap<&'static str, Page>,
    }

    impl PageFetch for Fake {
        async fn resolve(&self, _host: &str) -> Result<Vec<IpAddr>, FailureCode> {
            Ok(vec![self.ip])
        }

        async fn get(&self, url: &Url, _ip: IpAddr) -> Result<Page, FailureCode> {
            self.pages
                .get(url.as_str())
                .cloned()
                .ok_or(FailureCode::Network)
        }
    }

    fn html(body: &str) -> Page {
        Page {
            code: 200,
            content_type: "text/html; charset=utf-8".into(),
            body: Some(format!("<html><body>{body}</body></html>")),
            ..Default::default()
        }
    }

    fn moved(to: &str) -> Page {
        Page {
            code: 301,
            location: to.into(),
            ..Default::default()
        }
    }

    fn run(f: &Fake, urls: &[&str]) -> Vec<(String, PageCheck)> {
        let urls: Vec<String> = urls.iter().map(|u| (*u).to_owned()).collect();
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap()
            .block_on(check_with(
                f,
                "site.ru",
                &urls,
                Duration::from_secs(30),
                Duration::from_secs(5),
            ))
            .unwrap()
    }

    /// docs/domain/01-gates-0-2.md «Проверка страниц»: redirects on the site, markers, failures.
    #[test]
    fn legal_check_walk() {
        let f = Fake {
            ip: "93.184.216.34".parse().unwrap(),
            pages: [
                (
                    "https://site.ru/policy",
                    html("Персональные данные, cookie"),
                ),
                ("https://site.ru/old", moved("/policy")),
                ("https://site.ru/away", moved("https://other.ru/")),
                ("https://site.ru/down", moved("http://site.ru/down")),
                (
                    "https://site.ru/missing",
                    Page {
                        code: 404,
                        ..Default::default()
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };
        let out = run(
            &f,
            &[
                "https://site.ru/policy",
                "https://site.ru/old#x",
                "https://site.ru/away",
                "https://site.ru/down",
                "https://site.ru/missing",
                "https://site.ru/none",
            ],
        );
        assert_eq!(out.len(), 6);
        let c = &out[0].1;
        assert!(c.available);
        assert_eq!(c.legal, Some(vec![Marker::Pd, Marker::Cookies]));
        assert_eq!(out[1].1.url, "https://site.ru/policy");
        assert!(out[1].1.available);
        assert_eq!(out[2].1.error, Some(FailureCode::RedirectTarget));
        assert_eq!(out[3].1.error, Some(FailureCode::RedirectWrong));
        assert!(!out[3].1.available && out[3].1.code.is_none());
        assert_eq!(out[4].1.code, Some(404));
        assert!(!out[4].1.available);
        assert_eq!(out[5].1.error, Some(FailureCode::Network));

        let private = Fake {
            ip: "10.0.0.1".parse().unwrap(),
            pages: HashMap::new(),
        };
        let out = run(&private, &["https://site.ru/policy"]);
        assert_eq!(out[0].1.error, Some(FailureCode::PrivateAddress));
    }

    /// docs/domain/01-gates-0-2.md «Проверка страниц»: framing, encodings, size.
    #[test]
    fn legal_check_body() {
        assert_eq!(
            dechunk(b"4\r\nWiki\r\n5;x=1\r\npedia\r\n0\r\n\r\n").as_deref(),
            Some(&b"Wikipedia"[..])
        );
        assert_eq!(dechunk(b"4\r\nWi"), None);
        assert_eq!(
            decode(b"\xEF\xBB\xBFok", "text/html").as_deref(),
            Some("ok")
        );
        assert_eq!(
            decode(
                b"\xcf\xf0\xe8\xe2\xe5\xf2",
                "text/html; charset=windows-1251"
            )
            .as_deref(),
            Some("Привет")
        );
        assert_eq!(decode(b"\xff", "text/html; charset=UTF-8"), None);
        assert_eq!(decode(b"a", "text/html; charset=x-unknown"), None);
        let h = parse_head(
            b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 5\r\n\r\nhello",
        )
        .unwrap()
        .unwrap();
        assert_eq!((h.code, h.length, h.chunked), (200, Some(5), false));
        assert_eq!(
            &b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 5\r\n\r\nhello"
                [h.size..],
            b"hello"
        );
    }

    #[tokio::test]
    async fn legal_check_reads_stream() {
        let (mut server, client) = tokio::io::duplex(64 * 1024);
        let url = Url::parse("https://site.ru/p").unwrap();
        let reply = tokio::spawn(async move {
            let mut req = [0u8; 1024];
            let _ = server.read(&mut req).await;
            server
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nTransfer-Encoding: chunked\r\n\r\n\
                      6\r\n<html>\r\n7\r\n</html>\r\n0\r\n\r\n",
                )
                .await
                .unwrap();
        });
        let page = read_page(client, &url, "site.ru").await.unwrap();
        reply.await.unwrap();
        assert_eq!(page.body.as_deref(), Some("<html></html>"));
    }
}

#[cfg(test)]
mod live {
    /// `SITE=site.ru PAGES=https://site.ru/policy,… cargo test -p guru-integrations live_legal -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "network"]
    async fn live_legal() {
        let home = std::env::var("SITE").unwrap();
        let pages: Vec<String> = std::env::var("PAGES")
            .unwrap()
            .split(',')
            .map(str::to_owned)
            .collect();
        for (url, c) in super::check(&home, &pages).await.unwrap() {
            println!(
                "{url}: {:?} {} {:?} {:?}",
                c.code, c.available, c.error, c.legal
            );
        }
    }
}
