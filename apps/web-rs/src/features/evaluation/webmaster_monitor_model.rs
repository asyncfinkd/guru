//! Evidence behind the three company Webmaster checks.
use std::collections::BTreeSet;

use guru_contracts::{
    EvalWebmasterAttempt, EvalWebmasterIndexPage, EvalWebmasterLanding, IndexSource,
    ProductIndexed, QueryCoverage, WebmasterQueryResult,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Status {
    Missing,
    Partial,
    Confirmed,
    Empty,
    Failed,
}

impl Status {
    pub fn key(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Partial => "partial",
            Self::Confirmed => "confirmed",
            Self::Empty => "empty",
            Self::Failed => "failed",
        }
    }
}

pub(super) fn company_pages(
    pages: &[EvalWebmasterLanding],
) -> impl Iterator<Item = &EvalWebmasterLanding> {
    pages
        .iter()
        .filter(|page| !page.key.starts_with("product:"))
}

pub(super) struct Index<'a> {
    pub status: Status,
    pub total: usize,
    pub yes: usize,
    pub no: usize,
    pub rows: Vec<&'a EvalWebmasterIndexPage>,
}

pub(super) fn index<'a>(
    pages: &[EvalWebmasterLanding],
    rows: &'a [EvalWebmasterIndexPage],
    important: bool,
) -> Index<'a> {
    let own: BTreeSet<_> = company_pages(pages).map(|p| p.url.as_str()).collect();
    let rows: Vec<_> = rows
        .iter()
        .filter(|row| {
            own.contains(row.url.as_str())
                && match row.evidence.source {
                    IndexSource::ImportantPages => true,
                    IndexSource::SearchList => !important,
                    IndexSource::Manual => false,
                }
        })
        .collect();
    let yes = rows
        .iter()
        .filter(|row| row.evidence.indexed == ProductIndexed::Yes)
        .count();
    let no = rows.len() - yes;
    let status = if rows.is_empty() {
        Status::Missing
    } else if rows.len() == own.len() && rows.iter().all(|row| row.verified) {
        Status::Confirmed
    } else {
        Status::Partial
    };
    Index {
        status,
        total: own.len(),
        yes,
        no,
        rows,
    }
}

fn matching_query(page: &EvalWebmasterLanding) -> Option<&WebmasterQueryResult> {
    let period = page.query_period.as_ref()?;
    page.queries.iter().find(|query| {
        query
            .urls
            .iter()
            .any(|row| row.matches_page && row.url == page.url && &row.current.period == period)
    })
}

pub(super) struct Visibility<'a> {
    pub status: Status,
    pub page: Option<&'a EvalWebmasterLanding>,
    pub query: Option<&'a WebmasterQueryResult>,
    pub attempts: Vec<&'a EvalWebmasterAttempt>,
    pub checked_pages: usize,
    pub total: usize,
}

pub(super) fn visibility<'a>(
    pages: &'a [EvalWebmasterLanding],
    attempts: &'a [EvalWebmasterAttempt],
) -> Visibility<'a> {
    let own: Vec<_> = company_pages(pages).collect();
    let total = own
        .iter()
        .map(|p| p.url.as_str())
        .collect::<BTreeSet<_>>()
        .len();
    let checked_pages = own
        .iter()
        .filter(|page| page.totals.is_some())
        .map(|p| p.url.as_str())
        .collect::<BTreeSet<_>>()
        .len();
    let attempts: Vec<_> = attempts
        .iter()
        .filter(|attempt| own.iter().any(|page| page.key == attempt.page_key))
        .collect();
    let technical_failure = attempts.iter().any(|attempt| {
        attempt
            .issue
            .as_deref()
            .is_some_and(|code| code != "no_statistics")
    });
    let query_failure = own.iter().any(|page| {
        matches!(
            page.query_coverage,
            Some(QueryCoverage::Unavailable | QueryCoverage::RateLimited)
        ) || page.queries.iter().any(|row| {
            matches!(
                row.coverage,
                Some(QueryCoverage::Unavailable | QueryCoverage::RateLimited)
            )
        })
    });
    let all_complete = total > 0
        && own.iter().all(|page| {
            page.expected_days > 0
                && page.days.len() as i64 == page.expected_days
                && page.query_coverage == Some(QueryCoverage::Complete)
                && matching_query(page).is_some_and(|query| {
                    query.coverage == Some(QueryCoverage::Complete)
                        && query
                            .urls
                            .iter()
                            .any(|row| row.url == page.url && row.current.complete)
                })
        });
    let page = own
        .iter()
        .copied()
        .max_by_key(|page| (matching_query(page).is_some(), page.days.len()))
        .filter(|page| page.totals.is_some() || matching_query(page).is_some());
    let all_empty = total > 0
        && own.iter().all(|page| {
            attempts.iter().any(|attempt| {
                attempt.page_key == page.key && attempt.issue.as_deref() == Some("no_statistics")
            })
        });
    let status = if technical_failure || query_failure {
        Status::Failed
    } else if all_complete {
        Status::Confirmed
    } else if page.is_some() {
        Status::Partial
    } else if all_empty {
        Status::Empty
    } else {
        Status::Missing
    };
    Visibility {
        status,
        page,
        query: page.and_then(matching_query),
        attempts,
        checked_pages,
        total,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn page(key: &str, url: &str) -> EvalWebmasterLanding {
        serde_json::from_value(json!({
            "key":key, "name":key, "url":url, "host_id":"https:shop.example:443",
            "device":"ALL","region":"ALL","location":"WEB_LOCATION",
            "start":"2026-12-20","end":"2026-12-20","expected_days":1,
            "days":[],"queries":[],"query_exports":[],
            "query_period":{"start":"2026-12-20","end":"2026-12-20"},
        }))
        .unwrap()
    }

    fn result(url: &str, source: &str, verified: bool) -> EvalWebmasterIndexPage {
        serde_json::from_value(json!({
            "name":"Test","url":url,"verified":verified,
            "evidence":{"checked_at":"2026-12-20T10:00:00Z","indexed":"yes","source":source}
        }))
        .unwrap()
    }

    #[test]
    fn search_and_important_pages_do_not_borrow_product_or_manual_evidence() {
        let home = page("fixed:home", "https://shop.example/");
        let about = page("fixed:about", "https://shop.example/about");
        let product = page("product:other", "https://shop.example/koza");
        let saved = [
            result(&home.url, "search_list", true),
            result(&about.url, "manual", false),
            result(&product.url, "important_pages", true),
        ];
        let pages = [home, about, product];
        let search = index(&pages, &saved, false);
        assert_eq!(search.rows.len(), 1);
        assert_eq!(
            (search.status, search.total, search.yes, search.no),
            (Status::Partial, 2, 1, 0)
        );
        assert_eq!(index(&pages, &saved, true).status, Status::Missing);

        let complete = [
            result(&pages[0].url, "important_pages", true),
            result(&pages[1].url, "important_pages", true),
        ];
        assert_eq!(index(&pages, &complete, true).status, Status::Confirmed);
    }

    #[test]
    fn site_pages_distinguish_zero_missing_and_failed_and_scope_the_query() {
        let mut own = page("fixed:home", "https://shop.example/");
        assert_eq!(Status::Missing.key(), "missing");
        assert_eq!(
            visibility(std::slice::from_ref(&own), &[]).status,
            Status::Missing
        );
        let attempt = |issue: &str| {
            serde_json::from_value::<EvalWebmasterAttempt>(json!({
                "page_key":"fixed:home","checked_at":"2026-12-21T11:00:00Z","issue":issue
            }))
            .unwrap()
        };
        assert_eq!(
            visibility(std::slice::from_ref(&own), &[attempt("no_statistics")]).status,
            Status::Empty
        );
        let metric = json!({"impressions":0,"clicks":0,"position":null,"ctr":null});
        own.days.push(
            serde_json::from_value(json!({
                "impressions":0,"clicks":0,"date":"2026-12-20"
            }))
            .unwrap(),
        );
        own.totals = Some(serde_json::from_value(metric.clone()).unwrap());
        own.query_coverage = Some(QueryCoverage::Complete);
        let query = |url: &str, start: &str| {
            serde_json::from_value(json!({
            "key":"dress","phrase":"платье","status":"insufficient","coverage":"complete",
            "urls":[{"url":url,"matches_page":true,"current":{
                "period":{"start":start,"end":start},"covered_days":1,"complete":true,"totals":metric
            }}]
        })).unwrap()
        };
        own.queries = vec![
            query("https://shop.example/other", "2026-12-20"),
            query(&own.url, "2026-12-19"),
        ];
        assert_eq!(
            visibility(std::slice::from_ref(&own), &[]).status,
            Status::Partial
        );
        own.queries.push(query(&own.url, "2026-12-20"));
        let selected = [own];
        let exact = visibility(&selected, &[]);
        assert_eq!(exact.status, Status::Confirmed);
        assert_eq!((exact.checked_pages, exact.total), (1, 1));
        assert_eq!(exact.query.unwrap().urls[0].url, selected[0].url);
        let failures = [attempt("network_unavailable")];
        let failed = visibility(&selected, &failures);
        assert_eq!(failed.status, Status::Failed);
        assert_eq!(failed.attempts.len(), 1);
        assert_eq!(failed.page.unwrap().totals.as_ref().unwrap().impressions, 0);
    }
}
