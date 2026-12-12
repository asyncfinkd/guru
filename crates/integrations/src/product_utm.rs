use std::sync::atomic::AtomicU32;
use std::time::{Duration, Instant};

use chrono::Utc;
use guru_domain::legal_check::{HOP_MS, Response};
use guru_domain::product_utm::{self as domain, ProductUtmCheck};

use crate::legal_pages::{PageFetch, Run};
use crate::site_check::Net;

pub async fn check(input: &str) -> ProductUtmCheck {
    check_with(&Net::new(), input).await
}

async fn check_with<F: PageFetch>(fetch: &F, input: &str) -> ProductUtmCheck {
    let response = match domain::request_url(input) {
        Ok((target, url)) => {
            let run = Run {
                fetch,
                target: &target,
                started: Instant::now(),
                total: Duration::from_secs(22),
                hop: Duration::from_millis(HOP_MS),
                requests: AtomicU32::new(0),
            };
            run.walk(url.as_str()).await
        }
        Err(error) => Response {
            error: Some(error),
            ..Default::default()
        },
    };
    domain::observe(input, &response, Utc::now())
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;

    use guru_domain::product_utm::ProductUtmIssue;
    use guru_domain::site_check::{FailureCode, Verdict};
    use url::Url;

    use super::*;
    use crate::legal_pages::Page;

    #[derive(Clone, Copy)]
    enum Landing {
        Same,
        LostTags,
        OtherPage,
        OtherVariant,
        Missing,
        OtherHost,
    }

    impl PageFetch for Landing {
        async fn resolve(&self, host: &str) -> Result<Vec<IpAddr>, FailureCode> {
            assert!(matches!(host, "shop.ru" | "www.shop.ru"));
            Ok(vec!["93.184.216.34".parse().unwrap()])
        }

        async fn get(&self, url: &Url, _ip: IpAddr) -> Result<Page, FailureCode> {
            if url.path() != "/item" {
                return Ok(Page {
                    code: 200,
                    ..Page::default()
                });
            }
            assert_eq!(
                url.query_pairs().filter(|(k, _)| k == "utm_source").count(),
                1
            );
            assert!(
                url.query_pairs()
                    .any(|(k, v)| k == "utm_source" && v == "guru_test")
            );
            assert!(url.query_pairs().any(|(k, v)| k == "variant" && v == "red"));
            assert!(url.fragment().is_none());
            if matches!(self, Self::Missing) {
                return Ok(Page {
                    code: 404,
                    ..Page::default()
                });
            }
            let query = url.query().unwrap();
            let location = match self {
                Self::Same => format!("https://www.shop.ru/item/?{query}"),
                Self::LostTags => "/item/?variant=red".to_owned(),
                Self::OtherPage => format!("/other?{query}"),
                Self::OtherVariant => {
                    format!("/item/?{}", query.replace("variant=red", "variant=blue"))
                }
                Self::OtherHost => "https://other.ru/".to_owned(),
                Self::Missing => unreachable!(),
            };
            Ok(Page {
                code: 302,
                location,
                ..Page::default()
            })
        }
    }

    #[tokio::test]
    async fn product_utm_checks_the_final_response_and_keeps_the_saved_url() {
        use Landing::*;
        use ProductUtmIssue::*;
        let input = "https://shop.ru/item?variant=red&utm_source=existing#section";
        for (landing, verdict, status, tags, issues) in [
            (Same, Verdict::Passed, 200, true, vec![]),
            (LostTags, Verdict::Failed, 200, false, vec![UtmChanged]),
            (OtherPage, Verdict::Failed, 200, true, vec![LandingChanged]),
            (
                OtherVariant,
                Verdict::Failed,
                200,
                true,
                vec![LandingChanged],
            ),
            (Missing, Verdict::Failed, 404, true, vec![HttpStatus]),
        ] {
            let result = check_with(&landing, input).await;
            assert_eq!(result.product_url, input);
            assert_eq!(result.result, verdict);
            assert_eq!(result.http_status, Some(status));
            assert_eq!(result.utm_preserved, Some(tags));
            assert_eq!(result.issues, issues);
            assert!(result.final_url.is_some());
        }

        let blocked = check_with(&OtherHost, input).await;
        assert_eq!(blocked.result, Verdict::Unknown);
        assert_eq!(blocked.error, Some(FailureCode::RedirectTarget));
        assert_eq!(blocked.utm_preserved, None);
        assert_eq!(blocked.final_url, None);
    }

    #[tokio::test]
    async fn product_utm_rejects_an_invalid_saved_url_before_requesting_it() {
        let result = check_with(&Landing::Same, "https://127.0.0.1/item").await;
        assert_eq!(result.result, Verdict::Unknown);
        assert_eq!(result.error, Some(FailureCode::InvalidDomain));
        assert_eq!(result.http_status, None);
    }
}
