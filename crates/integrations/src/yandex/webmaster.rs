//! Yandex Webmaster API v4 (legacy `discoverWebmaster`, `identify`, `searchPages` summary): the user, the exact
//! verified host of the project, its verification and the indexing summary.

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use guru_domain::product_yandex::{RecrawlStatus, normalized_webmaster_url};
use guru_domain::webmaster_audit::{self as audit, Reports};
use guru_domain::webmaster_landing::{DEVICE, LOCATION, WebmasterLandingDay};
use guru_domain::webmaster_product_index::{MonitoredStatus, exact_url};
use guru_domain::webmaster_queries::{QueryCoverage, WebmasterQueryPair, query_key};

use super::{Provider, Raw, Yandex, YandexError, YandexResult};

/// Request one side of the query/URL pair and group statistics by the other.
#[derive(Debug, Clone, Copy)]
pub enum WebmasterQueryFilter<'a> {
    Page(&'a str),
    Query(&'a str),
}

/// A Webmaster host confirmed for the project target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WebmasterHost {
    pub host_id: String,
    /// The Webmaster user id (the account).
    pub user_id: String,
    pub site: String,
}

/// The indexing basics of a host (`/summary`); `None` where the API gave no valid count.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct HostSummary {
    pub sqi: Option<u64>,
    pub searchable_pages: Option<u64>,
    pub excluded_pages: Option<u64>,
    pub fatal: Option<u64>,
    pub critical: Option<u64>,
    pub possible_problem: Option<u64>,
    pub recommendation: Option<u64>,
}

#[derive(Deserialize)]
struct HostRow {
    host_id: Option<String>,
    ascii_host_url: Option<String>,
    verified: Option<bool>,
    main_mirror: Option<Box<HostRow>>,
}

#[derive(Debug, Deserialize)]
pub struct RecrawlTask {
    pub task_id: Uuid,
    pub url: String,
    #[serde(rename = "state")]
    pub status: RecrawlStatus,
}

pub struct RecrawlSubmission {
    pub task_id: Uuid,
    pub reused: bool,
}

#[derive(Deserialize)]
struct SearchUrl {
    url: String,
}

#[derive(Deserialize)]
struct SearchSamples {
    count: usize,
    samples: Vec<SearchUrl>,
}

#[derive(Deserialize)]
struct MonitoredUrl {
    url: String,
    search_status: Option<MonitoredStatus>,
}

#[derive(Deserialize)]
struct MonitoredUrls {
    urls: Vec<MonitoredUrl>,
}

fn recrawl_path(user_id: &str, host_id: &str) -> String {
    format!(
        "/v4/user/{}/hosts/{}/recrawl/queue",
        encode(user_id),
        encode(host_id)
    )
}

/// Non-200 Webmaster answers (legacy `getApi`).
pub fn map_error(raw: &Raw) -> YandexError {
    let code = raw.value()["error_code"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    // Diagnostics: the provider's status and error code only (never tokens or bodies).
    tracing::warn!(provider = "webmaster", status = raw.status, error_code = %code, "yandex api error");
    match (raw.status, code.as_str()) {
        (_, "HOST_NOT_INDEXED" | "HOST_NOT_LOADED") => YandexError::NoStatistics,
        (_, "HOST_NOT_VERIFIED") => YandexError::HostNotVerified,
        (401, _) => YandexError::AuthorizationRevoked,
        (403, _) => YandexError::PermissionMissing,
        (429, _) => YandexError::RateLimit {
            retry_after: raw.retry_after.clamp(60, 3600),
        },
        _ => YandexError::ApiUnavailable,
    }
}

impl Yandex {
    pub async fn webmaster_monitored_index(
        &self,
        token: &str,
        host: &WebmasterHost,
        wanted: &BTreeSet<String>,
    ) -> YandexResult<BTreeMap<String, Vec<MonitoredStatus>>> {
        let path = format!(
            "/v4/user/{}/hosts/{}/important-urls",
            encode(&host.user_id),
            encode(&host.host_id),
        );
        let response = self.webmaster_get(token, &path).await?;
        let reply: MonitoredUrls =
            serde_json::from_value(response).map_err(|_| YandexError::ApiSchema)?;
        let mut results = BTreeMap::<_, Vec<_>>::new();
        for row in reply.urls {
            if let Some((url, status)) = exact_url(&host.site, &row.url).zip(row.search_status)
                && wanted.contains(&url)
            {
                results.entry(url).or_default().push(status);
            }
        }
        Ok(results)
    }

    /// Fetch the bound site's available pages in search once per refresh.
    pub async fn webmaster_index_samples(
        &self,
        token: &str,
        host: &WebmasterHost,
        wanted: &BTreeSet<String>,
    ) -> YandexResult<BTreeSet<String>> {
        let path = format!(
            "/v4/user/{}/hosts/{}/search-urls/in-search/samples",
            encode(&host.user_id),
            encode(&host.host_id),
        );
        let mut offset = 0;
        let mut count = None;
        let mut seen = BTreeSet::new();
        let mut results = BTreeSet::new();
        while offset < count.unwrap_or(50_000) {
            let response = self
                .webmaster_get(token, &format!("{path}?offset={offset}&limit=100"))
                .await?;
            let reply: SearchSamples =
                serde_json::from_value(response).map_err(|_| YandexError::ApiSchema)?;
            let available = reply.count.min(50_000);
            if count
                .replace(available)
                .is_some_and(|previous| previous != available)
                || reply.samples.len() > 100
                || offset + reply.samples.len() > available
                || (reply.samples.is_empty() && offset < available)
            {
                return Err(YandexError::InventoryPartial);
            }
            offset += reply.samples.len();
            for row in reply.samples {
                if let Some(url) = exact_url(&host.site, &row.url)
                    && wanted.contains(&url)
                {
                    results.insert(url);
                }
                if !seen.insert(row.url) {
                    return Err(YandexError::InventoryPartial);
                }
            }
            if results.len() == wanted.len() {
                break;
            }
        }
        Ok(results)
    }

    async fn webmaster_get_raw(&self, token: &str, path: &str) -> YandexResult<Raw> {
        self.send(
            Provider::Webmaster,
            self.http()
                .get(self.url(Provider::Webmaster, path))
                .header("Authorization", format!("OAuth {token}"))
                .header("Accept", "application/json"),
        )
        .await
    }

    async fn webmaster_get(&self, token: &str, path: &str) -> YandexResult<serde_json::Value> {
        let raw = self.webmaster_get_raw(token, path).await?;
        if raw.status != 200 {
            // Which call failed: `/v4/user`, or the last segment of a per-host call (no ids logged).
            let call = if path == "/v4/user" {
                "user"
            } else {
                path.split('?')
                    .next()
                    .and_then(|p| p.rsplit('/').next())
                    .unwrap_or("")
            };
            let call = if call.contains(':') || call.contains('%') {
                "host"
            } else {
                call
            };
            tracing::warn!(provider = "webmaster", call, "yandex webmaster call failed");
            return Err(map_error(&raw));
        }
        raw.json()
    }

    pub async fn webmaster_queued_recrawls(
        &self,
        token: &str,
        user_id: &str,
        host_id: &str,
        urls: &[&str],
    ) -> YandexResult<BTreeMap<String, Uuid>> {
        const PAGE_SIZE: usize = 100;
        let path = recrawl_path(user_id, host_id);
        let mut queued = BTreeMap::new();
        // Bound the lookup. If we cannot read the whole queue, fail before sending.
        for offset in (0..10_000).step_by(PAGE_SIZE) {
            let page = self
                .webmaster_get(token, &format!("{path}?limit={PAGE_SIZE}&offset={offset}"))
                .await?;
            let tasks = page["tasks"].as_array().ok_or(YandexError::ApiSchema)?;
            for task in tasks {
                if let Some(url) = task["url"].as_str().and_then(normalized_webmaster_url)
                    && urls.contains(&url.as_str())
                {
                    let task: RecrawlTask =
                        serde_json::from_value(task.clone()).map_err(|_| YandexError::ApiSchema)?;
                    if task.status == RecrawlStatus::Queued {
                        queued.entry(url).or_insert(task.task_id);
                    }
                }
            }
            if queued.len() == urls.len() || tasks.len() < PAGE_SIZE {
                return Ok(queued);
            }
        }
        Err(YandexError::ApiUnavailable)
    }

    /// Find a pending request for the exact URL before using the host's recrawl quota.
    pub async fn webmaster_enqueue_recrawl(
        &self,
        token: &str,
        user_id: &str,
        host_id: &str,
        url: &str,
    ) -> YandexResult<Uuid> {
        if let Some(task_id) = self
            .webmaster_queued_recrawls(token, user_id, host_id, &[url])
            .await?
            .remove(url)
        {
            return Ok(task_id);
        }
        Ok(self
            .webmaster_submit_recrawl(token, user_id, host_id, url)
            .await?
            .task_id)
    }

    /// Submit a URL after its queue was checked. Recover if another request queued it meanwhile.
    pub async fn webmaster_submit_recrawl(
        &self,
        token: &str,
        user_id: &str,
        host_id: &str,
        url: &str,
    ) -> YandexResult<RecrawlSubmission> {
        let path = recrawl_path(user_id, host_id);
        let raw = self
            .send(
                Provider::Webmaster,
                self.http()
                    .post(self.url(Provider::Webmaster, &path))
                    .header("Authorization", format!("OAuth {token}"))
                    .header("Accept", "application/json")
                    .json(&serde_json::json!({ "url": url })),
            )
            .await?;
        if raw.status == 202 {
            #[derive(Deserialize)]
            struct Accepted {
                task_id: Uuid,
            }
            return Ok(RecrawlSubmission {
                task_id: raw.json::<Accepted>()?.task_id,
                reused: false,
            });
        }
        match raw.value()["error_code"].as_str() {
            Some("URL_ALREADY_ADDED") => self
                .webmaster_queued_recrawls(token, user_id, host_id, &[url])
                .await?
                .remove(url)
                .map(|task_id| RecrawlSubmission {
                    task_id,
                    reused: true,
                })
                .ok_or(YandexError::RecrawlAlreadyQueued),
            Some("QUOTA_EXCEEDED") => Err(YandexError::RecrawlQuotaExceeded),
            Some("INVALID_URL") => Err(YandexError::RecrawlInvalidUrl),
            _ => Err(map_error(&raw)),
        }
    }

    pub async fn webmaster_recrawl_status(
        &self,
        token: &str,
        user_id: &str,
        host_id: &str,
        task_id: Uuid,
        url: &str,
    ) -> YandexResult<RecrawlStatus> {
        let path = format!("{}/{task_id}", recrawl_path(user_id, host_id));
        let raw = self.webmaster_get_raw(token, &path).await?;
        match raw.status {
            200 => {
                let task: RecrawlTask = raw.json()?;
                if task.task_id != task_id
                    || normalized_webmaster_url(&task.url).as_deref() != Some(url)
                {
                    return Err(YandexError::ApiSchema);
                }
                Ok(task.status)
            }
            404 if raw.value()["error_code"] == "TASK_NOT_FOUND" => Ok(RecrawlStatus::Expired),
            _ => Err(map_error(&raw)),
        }
    }

    /// `GET /v4/user` → the user id.
    pub async fn webmaster_user(&self, token: &str) -> YandexResult<String> {
        let v = self.webmaster_get(token, "/v4/user").await?;
        match v["user_id"].as_u64() {
            Some(id) if id > 0 => Ok(id.to_string()),
            _ => Err(YandexError::ApiSchema),
        }
    }

    /// The verified host of the target: exact `https` root, verified, its own main mirror, verification
    /// `VERIFIED` (legacy `discoverWebmaster`). Another main mirror is an error to fix in GURU, never substituted.
    pub async fn webmaster_discover(
        &self,
        token: &str,
        user_id: &str,
        target: &str,
    ) -> YandexResult<Vec<WebmasterHost>> {
        let base = format!("/v4/user/{user_id}/hosts");
        let list = self.webmaster_get(token, &base).await?;
        let hosts: Vec<HostRow> =
            serde_json::from_value(list["hosts"].clone()).map_err(|_| YandexError::ApiSchema)?;
        let exact: Vec<String> = hosts
            .into_iter()
            .filter(|h| {
                h.verified == Some(true)
                    && h.ascii_host_url
                        .as_deref()
                        .and_then(guru_domain::yandex::exact_site)
                        .is_some_and(|s| s == target)
            })
            .filter_map(|h| h.host_id.filter(|id| !id.is_empty() && id.len() <= 512))
            .take(8)
            .collect();
        let mut out = Vec::new();
        for host_id in exact {
            let path = format!("{base}/{}", encode(&host_id));
            let detail: HostRow = serde_json::from_value(self.webmaster_get(token, &path).await?)
                .map_err(|_| YandexError::ApiSchema)?;
            if detail.verified != Some(true) || detail.host_id.as_deref() != Some(host_id.as_str())
            {
                continue;
            }
            if let Some(mirror) = detail.main_mirror
                && mirror.host_id.as_deref() != Some(host_id.as_str())
            {
                return Err(YandexError::MainMirrorMismatch);
            }
            if self
                .webmaster_verification(token, user_id, &host_id)
                .await?
                == "VERIFIED"
            {
                out.push(WebmasterHost {
                    host_id,
                    user_id: user_id.to_owned(),
                    site: target.to_owned(),
                });
            }
        }
        Ok(out)
    }

    /// `GET …/hosts/{host}/verification` → `verification_state`.
    pub async fn webmaster_verification(
        &self,
        token: &str,
        user_id: &str,
        host_id: &str,
    ) -> YandexResult<String> {
        let v = self
            .webmaster_get(
                token,
                &format!("/v4/user/{user_id}/hosts/{}/verification", encode(host_id)),
            )
            .await?;
        v["verification_state"]
            .as_str()
            .map(str::to_owned)
            .ok_or(YandexError::ApiSchema)
    }

    /// The setup reads of the host (legacy `readSetupAudit`): `/diagnostics` and `/sitemaps?limit=100`, each part
    /// on its own — a failed part is «unavailable» with its code, only a revoked authorization stops the read.
    pub async fn webmaster_setup_audit(
        &self,
        token: &str,
        user_id: &str,
        host_id: &str,
        target: &str,
    ) -> YandexResult<Reports> {
        let base = format!("/v4/user/{user_id}/hosts/{}", encode(host_id));
        let diagnostics = self
            .webmaster_get(token, &format!("{base}/diagnostics"))
            .await;
        if let Err(YandexError::AuthorizationRevoked) = diagnostics {
            return Err(YandexError::AuthorizationRevoked);
        }
        let sitemaps = self
            .webmaster_get(token, &format!("{base}/sitemaps?limit=100"))
            .await;
        if let Err(YandexError::AuthorizationRevoked) = sitemaps {
            return Err(YandexError::AuthorizationRevoked);
        }
        Ok(Reports {
            diagnostics: audit::diagnostics_part(diagnostics.as_ref().map_err(|e| e.code())),
            sitemaps: audit::sitemaps_part(sitemaps.as_ref().map_err(|e| e.code()), target),
        })
    }

    /// `GET …/hosts/{host}/summary`: SQI, pages in search, excluded pages, site problems by severity.
    pub async fn webmaster_summary(
        &self,
        token: &str,
        user_id: &str,
        host_id: &str,
    ) -> YandexResult<HostSummary> {
        let v = self
            .webmaster_get(
                token,
                &format!("/v4/user/{user_id}/hosts/{}/summary", encode(host_id)),
            )
            .await?;
        let n = |x: &serde_json::Value| x.as_u64();
        let p = &v["site_problems"];
        Ok(HostSummary {
            sqi: n(&v["sqi"]),
            searchable_pages: n(&v["searchable_pages_count"]),
            excluded_pages: n(&v["excluded_pages_count"]),
            fatal: n(&p["FATAL"]),
            critical: n(&p["CRITICAL"]),
            possible_problem: n(&p["POSSIBLE_PROBLEM"]),
            recommendation: n(&p["RECOMMENDATION"]),
        })
    }
    /// The latest two weeks of standard organic results filtered to one exact URL.
    pub async fn webmaster_page_days(
        &self,
        token: &str,
        user_id: &str,
        host_id: &str,
        site: &str,
        page_url: &str,
        today: NaiveDate,
    ) -> YandexResult<Vec<WebmasterLandingDay>> {
        let path = format!(
            "/v4/user/{}/hosts/{}/query-analytics/list",
            encode(user_id),
            encode(host_id),
        );
        let raw = self
            .send(
                Provider::Webmaster,
                self.http()
                    .post(self.url(Provider::Webmaster, &path))
                    .header("Authorization", format!("OAuth {token}"))
                    .header("Accept", "application/json")
                    .json(&serde_json::json!({
                        "limit": 500,
                        "device_type_indicator": DEVICE,
                        "search_location": LOCATION,
                        "text_indicator": "URL",
                        "filters": {
                            "text_filters": [{
                                "text_indicator": "URL",
                                "operation": "TEXT_MATCH",
                                "value": page_url,
                            }],
                        },
                    })),
            )
            .await?;
        if raw.status != 200 {
            return Err(map_error(&raw));
        }
        page_days(raw.json()?, site, page_url, today)
    }

    pub async fn webmaster_query_pairs(
        &self,
        token: &str,
        user_id: &str,
        host_id: &str,
        site: &str,
        filter: WebmasterQueryFilter<'_>,
        today: NaiveDate,
    ) -> YandexResult<(Vec<WebmasterQueryPair>, QueryCoverage)> {
        // Each pair includes daily values for every statistic and must fit the response cap.
        const LIMIT: usize = 100;
        const MAX_PAGES: usize = 4;
        let path = format!(
            "/v4/user/{}/hosts/{}/query-analytics/list",
            encode(user_id),
            encode(host_id)
        );
        let (group, filtered, value) = match filter {
            WebmasterQueryFilter::Page(url) => ("QUERY", "URL", url),
            WebmasterQueryFilter::Query(phrase) => ("URL", "QUERY", phrase),
        };
        let mut pairs = BTreeMap::<(String, String), WebmasterQueryPair>::new();
        let mut seen = 0;
        let mut expected = None;
        let mut plausible = true;
        for offset in (0..MAX_PAGES).map(|page| page * LIMIT) {
            let raw = self.send(
                Provider::Webmaster,
                self.http().post(self.url(Provider::Webmaster, &path))
                    .header("Authorization", format!("OAuth {token}"))
                    .header("Accept", "application/json")
                    .json(&serde_json::json!({
                        "offset": offset,
                        "limit": LIMIT,
                        "device_type_indicator": DEVICE,
                        "search_location": LOCATION,
                        "text_indicator": group,
                        "filters": {"text_filters": [{
                            "text_indicator": filtered, "operation": "TEXT_MATCH", "value": value,
                        }]},
                    })),
            ).await?;
            if raw.status != 200 {
                return Err(map_error(&raw));
            }
            let response: PageAnalytics = raw.json()?;
            plausible &= expected.is_none_or(|count| count == response.count);
            expected = Some(response.count);
            let received = response.text_indicator_to_statistics.len();
            for row in response.text_indicator_to_statistics {
                let Some(pair) = query_pair(row, group, filter, site, today)? else {
                    plausible = false;
                    continue;
                };
                let key = (pair.key.clone(), pair.url.clone());
                if let Some(old) = pairs.get(&key) {
                    if old.days != pair.days {
                        return Err(YandexError::ApiSchema);
                    }
                    plausible = false;
                } else {
                    pairs.insert(key, pair);
                }
            }
            seen += received;
            if seen >= response.count || received < LIMIT {
                break;
            }
        }
        let coverage = if plausible && expected == Some(seen) {
            QueryCoverage::Complete
        } else {
            QueryCoverage::Partial
        };
        Ok((pairs.into_values().collect(), coverage))
    }

    /// `GET …/hosts/{host}/search-queries/all/history` (legacy passport `webmasterRead`): the daily `TOTAL_SHOWS`,
    /// `TOTAL_CLICKS` and `AVG_SHOW_POSITION` of all queries, all devices, for `date_from … date_to` (Moscow days).
    /// The answer is parsed by `passport_assessment::webmaster_days`; a host without statistics is `NoStatistics`.
    pub async fn webmaster_query_history(
        &self,
        token: &str,
        user_id: &str,
        host_id: &str,
        date_from: &str,
        date_to: &str,
    ) -> YandexResult<serde_json::Value> {
        let query: String = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("date_from", date_from)
            .append_pair("date_to", date_to)
            .append_pair("device_type_indicator", "ALL")
            .append_pair("query_indicator", "TOTAL_SHOWS")
            .append_pair("query_indicator", "TOTAL_CLICKS")
            .append_pair("query_indicator", "AVG_SHOW_POSITION")
            .finish();
        self.webmaster_get(
            token,
            &format!(
                "/v4/user/{user_id}/hosts/{}/search-queries/all/history?{query}",
                encode(host_id)
            ),
        )
        .await
    }
}

#[derive(Deserialize)]
struct PageAnalytics {
    count: usize,
    text_indicator_to_statistics: Vec<PageAnalyticsRow>,
}

#[derive(Deserialize)]
struct PageAnalyticsRow {
    text_indicator: PageIndicator,
    statistics: Vec<PageStatistic>,
}

#[derive(Deserialize)]
struct PageIndicator {
    #[serde(rename = "type")]
    kind: String,
    value: String,
}

#[derive(Deserialize)]
struct PageStatistic {
    date: NaiveDate,
    field: String,
    value: Option<f64>,
}

fn page_days(
    response: PageAnalytics,
    site: &str,
    page: &str,
    today: NaiveDate,
) -> YandexResult<Vec<WebmasterLandingDay>> {
    if response.count != response.text_indicator_to_statistics.len() {
        return Err(YandexError::InventoryPartial);
    }
    let mut matched = response
        .text_indicator_to_statistics
        .into_iter()
        .filter(|row| {
            row.text_indicator.kind == "URL"
                && exact_url(site, &row.text_indicator.value).as_deref() == Some(page)
        });
    let Some(row) = matched.next() else {
        return Ok(Vec::new());
    };
    if matched.next().is_some() {
        return Err(YandexError::ApiSchema);
    }
    statistic_days(row.statistics, today)
}

fn query_pair(
    row: PageAnalyticsRow,
    group: &str,
    filter: WebmasterQueryFilter<'_>,
    site: &str,
    today: NaiveDate,
) -> YandexResult<Option<WebmasterQueryPair>> {
    if row.text_indicator.kind != group {
        return Ok(None);
    }
    let (phrase, url) = match filter {
        WebmasterQueryFilter::Page(url) => (row.text_indicator.value, url.to_owned()),
        WebmasterQueryFilter::Query(phrase) => (phrase.to_owned(), row.text_indicator.value),
    };
    let Some(url) = exact_url(site, &url) else {
        return Ok(None);
    };
    let key = query_key(&phrase);
    if key.is_empty() {
        return Ok(None);
    }
    let days = statistic_days(row.statistics, today)?
        .into_iter()
        .map(|day| (day.date, day))
        .collect();
    Ok(Some(WebmasterQueryPair {
        key,
        phrase,
        url,
        days,
    }))
}

fn statistic_days(
    statistics: Vec<PageStatistic>,
    today: NaiveDate,
) -> YandexResult<Vec<WebmasterLandingDay>> {
    let mut days = BTreeMap::<_, BTreeMap<_, _>>::new();
    for statistic in statistics {
        if statistic.date >= today {
            continue;
        }
        if days
            .entry(statistic.date)
            .or_default()
            .insert(statistic.field, statistic.value)
            .is_some()
        {
            return Err(YandexError::ApiSchema);
        }
    }
    let count = |value: f64| {
        if (0.0..=9_007_199_254_740_991.0).contains(&value) && value.fract() == 0.0 {
            Ok(value as u64)
        } else {
            Err(YandexError::ApiSchema)
        }
    };
    let mut result = Vec::new();
    for (date, metrics) in days {
        let (Some(Some(impressions)), Some(Some(clicks))) =
            (metrics.get("IMPRESSIONS"), metrics.get("CLICKS"))
        else {
            continue;
        };
        let (impressions, clicks) = (count(*impressions)?, count(*clicks)?);
        if clicks > impressions {
            return Err(YandexError::ApiSchema);
        }
        let position = metrics
            .get("POSITION")
            .copied()
            .flatten()
            .filter(|value| *value >= 1.0 && impressions > 0);
        result.push(WebmasterLandingDay::new(
            date,
            impressions,
            clicks,
            position,
        ));
    }
    Ok(result)
}

fn encode(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::super::test_support::client;
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{body_json, header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    async fn mount(server: &MockServer, p: &str, status: u16, body: serde_json::Value) {
        Mock::given(method("GET"))
            .and(path(p))
            .and(header("Authorization", "OAuth tok"))
            .respond_with(ResponseTemplate::new(status).set_body_json(body))
            .mount(server)
            .await;
    }

    const QUEUE: &str = "/v4/user/77/hosts/https%3Ashop.ru%3A443/recrawl/queue";
    const PRODUCT: &str = "https://shop.ru/koza?color=white";
    const TASK: &str = "c7fe80c0-36e3-11e6-8b2d-df96aa592c0a";

    #[tokio::test]
    async fn recrawl_sends_only_the_requested_url_and_reads_its_status() {
        let server = MockServer::start().await;
        mount(
            &server,
            QUEUE,
            200,
            json!({"tasks": [{"url": "https://shop.ru/hat"}]}),
        )
        .await;
        Mock::given(method("POST"))
            .and(path(QUEUE))
            .and(header("Authorization", "OAuth tok"))
            .and(body_json(json!({ "url": PRODUCT })))
            .respond_with(
                ResponseTemplate::new(202)
                    .set_body_json(json!({"task_id": TASK, "quota_remainder": 0})),
            )
            .expect(1)
            .mount(&server)
            .await;
        mount(
            &server,
            &format!("{QUEUE}/{TASK}"),
            200,
            json!({"url": PRODUCT, "task_id": TASK, "state": "DONE"}),
        )
        .await;
        let y = client(&server.uri());
        let task = y
            .webmaster_enqueue_recrawl("tok", "77", "https:shop.ru:443", PRODUCT)
            .await
            .unwrap();
        assert_eq!(task.to_string(), TASK);
        assert_eq!(
            y.webmaster_recrawl_status("tok", "77", "https:shop.ru:443", task, PRODUCT)
                .await
                .unwrap(),
            RecrawlStatus::Done
        );
        assert_eq!(
            y.webmaster_recrawl_status(
                "tok",
                "77",
                "https:shop.ru:443",
                task,
                "https://shop.ru/hat"
            )
            .await,
            Err(YandexError::ApiSchema)
        );
    }

    #[tokio::test]
    async fn recrawl_reuses_a_queued_url_beyond_the_first_page() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(QUEUE))
            .and(query_param("offset", "0"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(
                    json!({"tasks": vec![json!({"url": "https://shop.ru/hat"}); 100]}),
                ),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET")).and(path(QUEUE)).and(query_param("offset", "100"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"tasks": [
                {"url": PRODUCT, "state": "DONE", "task_id": "d7fe80c0-36e3-11e6-8b2d-df96aa592c0a"},
                {"url": PRODUCT, "state": "IN_PROGRESS", "task_id": TASK}
            ]})))
            .mount(&server).await;
        Mock::given(method("POST"))
            .and(path(QUEUE))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&server)
            .await;
        let task = client(&server.uri())
            .webmaster_enqueue_recrawl("tok", "77", "https:shop.ru:443", PRODUCT)
            .await
            .unwrap();
        assert_eq!(task.to_string(), TASK);
    }

    #[tokio::test]
    async fn recrawl_distinguishes_quota_and_permission_errors() {
        for (status, code, error) in [
            (429, "QUOTA_EXCEEDED", YandexError::RecrawlQuotaExceeded),
            (403, "ACCESS_DENIED", YandexError::PermissionMissing),
            (409, "URL_ALREADY_ADDED", YandexError::RecrawlAlreadyQueued),
        ] {
            let server = MockServer::start().await;
            mount(&server, QUEUE, 200, json!({"tasks": []})).await;
            Mock::given(method("POST"))
                .and(path(QUEUE))
                .respond_with(
                    ResponseTemplate::new(status).set_body_json(json!({"error_code": code})),
                )
                .expect(1)
                .mount(&server)
                .await;
            assert_eq!(
                client(&server.uri())
                    .webmaster_enqueue_recrawl("tok", "77", "https:shop.ru:443", PRODUCT)
                    .await,
                Err(error)
            );
        }
    }

    #[tokio::test]
    async fn discovers_the_exact_verified_host() {
        let server = MockServer::start().await;
        mount(&server, "/v4/user", 200, json!({"user_id": 77})).await;
        mount(
            &server,
            "/v4/user/77/hosts",
            200,
            json!({"hosts": [
                {"host_id": "https:shop.ru:443", "ascii_host_url": "https://shop.ru/", "verified": true},
                {"host_id": "http:shop.ru:80", "ascii_host_url": "http://shop.ru/", "verified": true},
                {"host_id": "https:other.ru:443", "ascii_host_url": "https://other.ru/", "verified": true}
            ]}),
        )
        .await;
        mount(
            &server,
            "/v4/user/77/hosts/https%3Ashop.ru%3A443",
            200,
            json!({"host_id": "https:shop.ru:443", "verified": true}),
        )
        .await;
        mount(
            &server,
            "/v4/user/77/hosts/https%3Ashop.ru%3A443/verification",
            200,
            json!({"verification_state": "VERIFIED"}),
        )
        .await;
        mount(
            &server,
            "/v4/user/77/hosts/https%3Ashop.ru%3A443/summary",
            200,
            json!({"sqi": 40, "searchable_pages_count": 120, "excluded_pages_count": 3,
                   "site_problems": {"FATAL": 0, "CRITICAL": 1}}),
        )
        .await;
        let y = client(&server.uri());
        assert_eq!(y.webmaster_user("tok").await.unwrap(), "77");
        let found = y
            .webmaster_discover("tok", "77", "https://shop.ru/")
            .await
            .unwrap();
        assert_eq!(
            found,
            vec![WebmasterHost {
                host_id: "https:shop.ru:443".into(),
                user_id: "77".into(),
                site: "https://shop.ru/".into()
            }]
        );
        assert!(
            y.webmaster_discover("tok", "77", "https://none.ru/")
                .await
                .unwrap()
                .is_empty()
        );
        let s = y
            .webmaster_summary("tok", "77", "https:shop.ru:443")
            .await
            .unwrap();
        assert_eq!(
            (s.sqi, s.searchable_pages, s.critical, s.recommendation),
            (Some(40), Some(120), Some(1), None)
        );
    }

    /// docs/integrations/yandex.md «Webmaster setup audit»: diagnostics and Sitemap rows, each part on its own.
    #[tokio::test]
    async fn reads_the_setup_audit() {
        use guru_domain::webmaster_audit::PartStatus;
        let server = MockServer::start().await;
        let host = "/v4/user/7/hosts/https%3Ashop.ru%3A443";
        mount(
            &server,
            &format!("{host}/diagnostics"),
            200,
            json!({"problems": {
                "NO_SITEMAPS": {"severity": "POSSIBLE_PROBLEM", "state": "PRESENT"},
                "DNS_ERROR": {"severity": "FATAL", "state": "ABSENT"}
            }}),
        )
        .await;
        Mock::given(method("GET"))
            .and(path(format!("{host}/sitemaps")))
            .and(wiremock::matchers::query_param("limit", "100"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"sitemaps": [
                    {"sitemap_id": "a", "sitemap_url": "https://shop.ru/sitemap.xml",
                     "last_access_date": "2026-12-01T10:00:00.000+03:00", "errors_count": 2},
                    {"sitemap_id": "b", "sitemap_url": "https://other.ru/sitemap.xml"}
                ]})),
            )
            .mount(&server)
            .await;
        let y = client(&server.uri());
        let r = y
            .webmaster_setup_audit("tok", "7", "https:shop.ru:443", "https://shop.ru/")
            .await
            .unwrap();
        assert_eq!(r.diagnostics.status, PartStatus::Data);
        assert_eq!(r.diagnostics.issues.len(), 1);
        assert_eq!(r.diagnostics.issues[0].code, "NO_SITEMAPS");
        assert_eq!(r.sitemaps.files.len(), 1);
        assert_eq!(r.sitemaps.files[0].errors, Some(2));
        assert!(r.sitemaps.incomplete, "a row outside the site");

        // A part Yandex refuses is unavailable; a revoked token stops the read.
        let server = MockServer::start().await;
        mount(&server, &format!("{host}/diagnostics"), 403, json!({})).await;
        mount(&server, &format!("{host}/sitemaps"), 200, json!({"x": 1})).await;
        let r = client(&server.uri())
            .webmaster_setup_audit("tok", "7", "https:shop.ru:443", "https://shop.ru/")
            .await
            .unwrap();
        assert_eq!(
            (r.diagnostics.status, r.diagnostics.error.as_str()),
            (PartStatus::Unavailable, "permission_missing")
        );
        assert_eq!(r.sitemaps.error, "api_schema");
        let server = MockServer::start().await;
        mount(&server, &format!("{host}/diagnostics"), 401, json!({})).await;
        assert_eq!(
            client(&server.uri())
                .webmaster_setup_audit("tok", "7", "https:shop.ru:443", "https://shop.ru/")
                .await,
            Err(YandexError::AuthorizationRevoked)
        );
    }

    #[tokio::test]
    async fn another_main_mirror_is_refused() {
        let server = MockServer::start().await;
        mount(
            &server,
            "/v4/user/1/hosts",
            200,
            json!({"hosts": [{"host_id": "https:shop.ru:443", "ascii_host_url": "https://shop.ru/", "verified": true}]}),
        )
        .await;
        mount(
            &server,
            "/v4/user/1/hosts/https%3Ashop.ru%3A443",
            200,
            json!({"host_id": "https:shop.ru:443", "verified": true, "main_mirror": {"host_id": "https:www.shop.ru:443"}}),
        )
        .await;
        let y = client(&server.uri());
        assert_eq!(
            y.webmaster_discover("tok", "1", "https://shop.ru/").await,
            Err(YandexError::MainMirrorMismatch)
        );
    }

    #[tokio::test]
    async fn webmaster_error_codes() {
        let server = MockServer::start().await;
        mount(
            &server,
            "/v4/user/1/hosts/h/summary",
            404,
            json!({"error_code": "HOST_NOT_LOADED"}),
        )
        .await;
        mount(
            &server,
            "/v4/user/1/hosts/h/verification",
            403,
            json!({"error_code": "ACCESS_FORBIDDEN"}),
        )
        .await;
        mount(
            &server,
            "/v4/user/2/hosts/h/verification",
            400,
            json!({"error_code": "HOST_NOT_VERIFIED"}),
        )
        .await;
        mount(&server, "/v4/user", 401, json!({})).await;
        let y = client(&server.uri());
        assert_eq!(
            y.webmaster_summary("tok", "1", "h").await,
            Err(YandexError::NoStatistics)
        );
        assert_eq!(
            y.webmaster_verification("tok", "1", "h").await,
            Err(YandexError::PermissionMissing)
        );
        assert_eq!(
            y.webmaster_verification("tok", "2", "h").await,
            Err(YandexError::HostNotVerified)
        );
        assert_eq!(
            y.webmaster_user("tok").await,
            Err(YandexError::AuthorizationRevoked)
        );
        let limited = Raw {
            status: 429,
            body: vec![],
            retry_after: 5,
        };
        assert_eq!(
            map_error(&limited),
            YandexError::RateLimit { retry_after: 60 }
        );
    }
}
