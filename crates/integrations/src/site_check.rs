//! The read-only HTTP/TLS walk of «Домен и HTTPS» (legacy `probe`): five entry addresses, ≤ 6 hops each,
//! ≤ 20 requests and 20 s in all, 4 s per hop. DNS is resolved once per hop and the connection goes to that
//! pinned, public address; no request is sent until the certificate is trusted, in date and names the host.
//! No cookies, proxy or cache. Rules: docs/domain/01-gates-0-2.md «Домен и HTTPS».

use std::future::Future;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use guru_domain::site_check::{
    self as domain, Certificate, Chain, FailureCode, HOP_MS, Hop, MAX_HOPS, MAX_REQUESTS, Next,
    Observation, TOTAL_MS, Target, Verdict,
};
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme,
};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use url::{Position, Url};

/// The response head is read up to this size (legacy `maxHeaderSize`).
pub(crate) const MAX_HEAD: usize = 16 * 1024;

/// The two network operations of a hop; tests replace them.
pub trait Fetch: Sync {
    fn resolve(&self, host: &str) -> impl Future<Output = Result<Vec<IpAddr>, FailureCode>> + Send;
    /// One GET of `url` from `ip`. A certificate that fails yields a hop with `tls_invalid` and no request.
    fn request(
        &self,
        url: &Url,
        ip: IpAddr,
    ) -> impl Future<Output = Result<Hop, FailureCode>> + Send;
}

/// Checks the site at `raw` (the passport website). Fails only when it is not a usable public address.
pub async fn probe(raw: &str) -> Result<Observation, FailureCode> {
    probe_with(
        &Net::new(),
        raw,
        Duration::from_millis(TOTAL_MS),
        Duration::from_millis(HOP_MS),
    )
    .await
}

pub async fn probe_with<F: Fetch>(
    fetch: &F,
    raw: &str,
    total: Duration,
    hop: Duration,
) -> Result<Observation, FailureCode> {
    let t = domain::target(raw)?;
    let started = Instant::now();
    let checked_at = Utc::now();
    let mut count = 0;
    let mut chains = Vec::new();
    for start in domain::entry_urls(&t) {
        let mut chain = Chain::new(&start);
        let mut walk = Walk {
            fetch,
            target: &t,
            count: &mut count,
            started,
            total,
            hop,
        };
        if let Err((code, host)) = walk.run(&mut chain).await {
            domain::stop(&mut chain, code, &host, Utc::now());
        }
        chains.push(chain);
    }
    Ok(domain::finish(&t, chains, count, checked_at, Utc::now()))
}

struct Walk<'a, F> {
    fetch: &'a F,
    target: &'a Target,
    count: &'a mut u32,
    started: Instant,
    total: Duration,
    hop: Duration,
}

impl<F: Fetch> Walk<'_, F> {
    /// Follows one entry address; an error carries the host it stopped on.
    async fn run(&mut self, chain: &mut Chain) -> Result<(), (FailureCode, String)> {
        let mut current = Url::parse(&chain.start)
            .map_err(|_| (FailureCode::RedirectTarget, self.target.host.clone()))?;
        let mut seen: Vec<String> = Vec::new();
        for _ in 0..MAX_HOPS {
            let host = current.host_str().unwrap_or_default().to_owned();
            let fail = |code| (code, host.clone());
            domain::may_request(self.target, &current, &seen).map_err(fail)?;
            seen.push(current.as_str().to_owned());
            if *self.count >= MAX_REQUESTS {
                return Err(fail(FailureCode::RequestLimit));
            }
            let elapsed = self.started.elapsed();
            if elapsed >= self.total {
                return Err(fail(FailureCode::Timeout));
            }
            *self.count += 1;
            let budget = self.hop.min(self.total - elapsed);
            let answer = tokio::time::timeout(budget, async {
                let addresses = self.fetch.resolve(&host).await?;
                match addresses.first() {
                    Some(ip) if addresses.iter().all(|a| domain::public_address(*a)) => {
                        self.fetch.request(&current, *ip).await
                    }
                    _ => Err(FailureCode::PrivateAddress),
                }
            })
            .await
            .map_err(|_| fail(FailureCode::Timeout))?
            .map_err(fail)?;
            chain.hops.push(answer.clone());
            if answer.error.is_none() && !matches!(answer.code, Some(301 | 302 | 303 | 307 | 308)) {
                chain.final_url = Some(current.as_str().to_owned());
                chain.code = answer.code;
            }
            match domain::after_hop(self.target, &current, &answer).map_err(fail)? {
                Next::Redirect(next) => current = next,
                Next::Done => {
                    chain.result = Verdict::Passed;
                    return Ok(());
                }
            }
        }
        Err((
            FailureCode::RedirectLimit,
            current.host_str().unwrap_or_default().to_owned(),
        ))
    }
}

/// The real network: the system resolver, pinned TCP connections, rustls with the Mozilla roots.
pub struct Net {
    verifier: Arc<WebPkiServerVerifier>,
    provider: Arc<rustls::crypto::CryptoProvider>,
}

impl Default for Net {
    fn default() -> Self {
        Self::new()
    }
}

impl Net {
    pub fn new() -> Self {
        // ring, as sqlx uses: no second crypto backend (aws-lc-rs needs a C toolchain). A check compares
        // certificates, it does not carry secrets, so the missing post-quantum key exchange does not matter here.
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let roots = RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        let verifier =
            WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider.clone())
                .build()
                .expect("the Mozilla roots build a verifier");
        Net { verifier, provider }
    }
}

impl Fetch for Net {
    async fn resolve(&self, host: &str) -> Result<Vec<IpAddr>, FailureCode> {
        let found = tokio::net::lookup_host((host, 0))
            .await
            .map_err(|_| FailureCode::Network)?;
        Ok(found.map(|a| a.ip()).collect())
    }

    async fn request(&self, url: &Url, ip: IpAddr) -> Result<Hop, FailureCode> {
        let host = url.host_str().ok_or(FailureCode::Network)?.to_owned();
        let (mut hop, conn) = self.connect(url, ip).await?;
        let (code, location) = match conn {
            None => return Ok(hop),
            Some(Conn::Plain(s)) => exchange(s, url, &host).await?,
            Some(Conn::Tls(s)) => exchange(*s, url, &host).await?,
        };
        hop.code = Some(code);
        hop.location = location;
        Ok(hop)
    }
}

/// An open connection to the pinned address, TLS when the URL is `https`.
pub(crate) enum Conn {
    Plain(TcpStream),
    Tls(Box<tokio_rustls::client::TlsStream<TcpStream>>),
}

impl Net {
    /// Connects to `ip` for `url`; a certificate that is not trusted, in date and for the host yields the hop
    /// with `tls_invalid` and no connection, so nothing is sent.
    pub(crate) async fn connect(
        &self,
        url: &Url,
        ip: IpAddr,
    ) -> Result<(Hop, Option<Conn>), FailureCode> {
        let host = url.host_str().ok_or(FailureCode::Network)?.to_owned();
        let secure = url.scheme() == "https";
        let tcp = TcpStream::connect((ip, if secure { 443 } else { 80 }))
            .await
            .map_err(|_| FailureCode::Network)?;
        if tcp.peer_addr().map(|a| a.ip()).ok() != Some(ip) {
            return Err(FailureCode::Network);
        }
        let mut hop = Hop {
            url: url.as_str().to_owned(),
            code: None,
            location: String::new(),
            certificate: None,
            ip: ip.to_string(),
            error: None,
        };
        if !secure {
            return Ok((hop, Some(Conn::Plain(tcp))));
        }
        let seen = Arc::new(Mutex::new(None));
        let mut config = ClientConfig::builder_with_provider(self.provider.clone())
            .with_safe_default_protocol_versions()
            .map_err(|_| FailureCode::Network)?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(Recording {
                inner: self.verifier.clone(),
                seen: seen.clone(),
            }))
            .with_no_client_auth();
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        let name = ServerName::try_from(host.clone()).map_err(|_| FailureCode::Network)?;
        let tls = TlsConnector::from(Arc::new(config))
            .connect(name.clone(), tcp)
            .await
            .map_err(|_| FailureCode::Network)?;
        let verdict = seen
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .take()
            .unwrap_or(Ok(()));
        let session = tls.get_ref().1;
        let protocol = match session.protocol_version() {
            Some(rustls::ProtocolVersion::TLSv1_3) => "TLSv1.3",
            Some(rustls::ProtocolVersion::TLSv1_2) => "TLSv1.2",
            _ => "",
        };
        let cert = session
            .peer_certificates()
            .and_then(|c| c.first())
            .and_then(|der| certificate(der, &name, &verdict, protocol, Utc::now()));
        let ok = cert
            .as_ref()
            .is_some_and(|c| c.authorized && c.valid == Some(true) && c.matches);
        hop.certificate = cert;
        if !ok {
            hop.error = Some(FailureCode::TlsInvalid);
            return Ok((hop, None));
        }
        Ok((hop, Some(Conn::Tls(Box::new(tls)))))
    }
}

/// The GET sent on every hop (legacy `requestOnce` headers).
pub(crate) fn request_text(url: &Url, host: &str) -> String {
    let path = &url[Position::BeforePath..Position::AfterQuery];
    format!(
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: GURU-Site-Check/1\r\n\
         Cache-Control: no-cache, no-store, max-age=0\r\nPragma: no-cache\r\n\
         Accept: text/html,application/xml,text/plain,*/*;q=0.1\r\nAccept-Encoding: identity\r\n\
         Connection: close\r\n\r\n"
    )
}

/// Sends the GET and reads the status and `Location` of the response head; the body is never read.
async fn exchange<S: AsyncRead + AsyncWrite + Unpin>(
    mut stream: S,
    url: &Url,
    host: &str,
) -> Result<(u16, String), FailureCode> {
    stream
        .write_all(request_text(url, host).as_bytes())
        .await
        .map_err(|_| FailureCode::Network)?;
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    loop {
        let n = stream
            .read(&mut chunk)
            .await
            .map_err(|_| FailureCode::Network)?;
        if n == 0 {
            return Err(FailureCode::Network);
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(head) = parse_head(&buf)? {
            return Ok(head);
        }
        if buf.len() > MAX_HEAD {
            return Err(FailureCode::Network);
        }
    }
}

/// The status and `Location` once the head is complete.
fn parse_head(buf: &[u8]) -> Result<Option<(u16, String)>, FailureCode> {
    let mut headers = [httparse::EMPTY_HEADER; 96];
    let mut response = httparse::Response::new(&mut headers);
    match response.parse(buf) {
        Ok(httparse::Status::Complete(_)) => {
            let location = response
                .headers
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case("location"))
                .map(|h| String::from_utf8_lossy(h.value).trim().to_owned())
                .unwrap_or_default();
            Ok(Some((response.code.ok_or(FailureCode::Network)?, location)))
        }
        Ok(httparse::Status::Partial) => Ok(None),
        Err(_) => Err(FailureCode::Network),
    }
}

/// Lets every handshake finish (so a bad certificate can be described) while keeping the verifier's verdict.
#[derive(Debug)]
struct Recording {
    inner: Arc<WebPkiServerVerifier>,
    seen: Arc<Mutex<Option<Result<(), rustls::Error>>>>,
}

impl ServerCertVerifier for Recording {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let verdict = self
            .inner
            .verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)
            .map(|_| ());
        *self.seen.lock().unwrap_or_else(|p| p.into_inner()) = Some(verdict);
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }
}

/// The verifier's error as legacy names it, and whether it speaks about the chain's trust.
fn tls_error(e: &rustls::Error) -> (String, Option<bool>) {
    let rustls::Error::InvalidCertificate(c) = e else {
        return (e.to_string(), None);
    };
    let (name, trust) = match c {
        CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. } => {
            ("ERR_TLS_CERT_ALTNAME_INVALID", Some(true))
        }
        CertificateError::UnknownIssuer => ("UNABLE_TO_GET_ISSUER_CERT_LOCALLY", Some(false)),
        CertificateError::Expired | CertificateError::ExpiredContext { .. } => {
            ("CERT_HAS_EXPIRED", None)
        }
        CertificateError::NotValidYet | CertificateError::NotValidYetContext { .. } => {
            ("CERT_NOT_YET_VALID", None)
        }
        CertificateError::Revoked => ("CERT_REVOKED", None),
        other => return (format!("{other:?}"), None),
    };
    (name.to_owned(), trust)
}

/// Describes the server certificate (legacy `certificate`).
fn certificate(
    der: &CertificateDer<'_>,
    name: &ServerName<'_>,
    verdict: &Result<(), rustls::Error>,
    protocol: &str,
    now: DateTime<Utc>,
) -> Option<Certificate> {
    let (_, x) = x509_parser::parse_x509_certificate(der).ok()?;
    let from = DateTime::from_timestamp(x.validity().not_before.timestamp(), 0);
    let until = DateTime::from_timestamp(x.validity().not_after.timestamp(), 0);
    let matches = webpki::EndEntityCert::try_from(der)
        .is_ok_and(|ee| ee.verify_is_valid_for_subject_name(name).is_ok());
    let (error, trust) = match verdict {
        Ok(()) => (String::new(), Some(true)),
        Err(e) => tls_error(e),
    };
    let first = |it: &mut dyn Iterator<Item = &x509_parser::x509::AttributeTypeAndValue<'_>>| {
        it.next()
            .and_then(|a| a.as_str().ok())
            .unwrap_or_default()
            .to_owned()
    };
    let issuer = {
        let o = first(&mut x.issuer().iter_organization());
        if o.is_empty() {
            first(&mut x.issuer().iter_common_name())
        } else {
            o
        }
    };
    let san = x
        .subject_alternative_name()
        .ok()
        .flatten()
        .map(|ext| {
            ext.value
                .general_names
                .iter()
                .filter_map(|n| match n {
                    x509_parser::extensions::GeneralName::DNSName(d) => Some(format!("DNS:{d}")),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let fingerprint = Sha256::digest(der.as_ref())
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":");
    Some(Certificate {
        valid: match (from, until) {
            (Some(f), Some(u)) => Some(now >= f && now < u),
            _ => None,
        },
        matches,
        trust,
        valid_from: from,
        valid_to: until,
        days: until.map(|u| (u - now).num_milliseconds().div_euclid(86_400_000)),
        fingerprint,
        issuer,
        subject: first(&mut x.subject().iter_common_name()),
        san,
        authorized: verdict.is_ok(),
        error,
        protocol: protocol.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    /// A scripted network: url → (status, location); hosts resolve to `ip`.
    struct Fake {
        ip: IpAddr,
        answers: HashMap<&'static str, (u16, &'static str)>,
    }

    impl Fetch for Fake {
        async fn resolve(&self, _host: &str) -> Result<Vec<IpAddr>, FailureCode> {
            Ok(vec![self.ip])
        }

        async fn request(&self, url: &Url, ip: IpAddr) -> Result<Hop, FailureCode> {
            let (code, location) = *self.answers.get(url.as_str()).ok_or(FailureCode::Network)?;
            Ok(Hop {
                url: url.as_str().to_owned(),
                code: Some(code),
                location: location.to_owned(),
                certificate: (url.scheme() == "https").then(|| Certificate {
                    valid: Some(true),
                    matches: true,
                    trust: Some(true),
                    valid_from: None,
                    valid_to: None,
                    days: None,
                    fingerprint: String::new(),
                    issuer: String::new(),
                    subject: String::new(),
                    san: String::new(),
                    authorized: true,
                    error: String::new(),
                    protocol: "TLSv1.3".into(),
                }),
                ip: ip.to_string(),
                error: None,
            })
        }
    }

    fn run(f: &Fake) -> Observation {
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap()
            .block_on(probe_with(
                f,
                "site.ru",
                Duration::from_secs(20),
                Duration::from_secs(4),
            ))
            .unwrap()
    }

    fn site(answers: &[(&'static str, (u16, &'static str))]) -> Fake {
        Fake {
            ip: "93.184.216.34".parse().unwrap(),
            answers: answers.iter().copied().collect(),
        }
    }

    /// «Домен и HTTPS»: every variant converges on the canonical HTTPS address.
    #[test]
    fn domain_https_walk_passes() {
        let o = run(&site(&[
            ("https://site.ru/", (200, "")),
            ("http://site.ru/", (301, "https://site.ru/")),
            ("http://www.site.ru/", (301, "https://www.site.ru/")),
            ("https://www.site.ru/", (301, "https://site.ru/")),
        ]));
        assert_eq!(o.result, Verdict::Passed, "{:?}", o.issues);
        assert_eq!(o.requests, 8);
        assert_eq!(o.chains.len(), 4);
        assert_eq!(o.chains[2].hops.len(), 3);
    }

    /// «Домен и HTTPS»: a loop and a private address stop their chains.
    #[test]
    fn domain_https_walk_stops() {
        let o = run(&site(&[
            ("https://site.ru/", (200, "")),
            ("http://site.ru/", (301, "https://site.ru/")),
            ("http://www.site.ru/", (301, "http://www.site.ru/")),
            ("https://www.site.ru/", (301, "https://site.ru/")),
        ]));
        assert_eq!(o.result, Verdict::Failed);
        assert_eq!(o.issues[0].code, FailureCode::RedirectLoop);
        assert_eq!(o.issues[0].url, "http://www.site.ru/");

        let mut private = site(&[]);
        private.ip = "10.0.0.1".parse().unwrap();
        let o = run(&private);
        assert_eq!(o.result, Verdict::Unknown);
        assert_eq!(o.requests, 4);
        assert!(
            o.issues
                .iter()
                .all(|i| i.code == FailureCode::PrivateAddress)
        );
    }
}

#[cfg(test)]
mod live {
    #[tokio::test]
    #[ignore = "network"]
    async fn live_probe() {
        for site in std::env::var("SITES").unwrap().split(',') {
            let o = super::probe(site).await;
            match o {
                Ok(o) => println!(
                    "{site}: {:?} https={:?} redirects={:?} code={:?} req={} ms={} cert={:?}\n  issues={:?}",
                    o.result,
                    o.https,
                    o.redirects,
                    o.http_code,
                    o.requests,
                    o.duration_ms,
                    o.certificate.map(|c| (
                        c.valid, c.matches, c.trust, c.days, c.issuer, c.error, c.protocol, c.san
                    )),
                    o.issues
                        .iter()
                        .map(|i| (&i.url, i.code))
                        .collect::<Vec<_>>()
                ),
                Err(e) => println!("{site}: {e:?}"),
            }
        }
    }
}
