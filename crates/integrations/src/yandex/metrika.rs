//! Yandex Metrika management and reporting API (legacy `metrikaDiscover`, `metrika`): the counters of the
//! project's site, one counter, its goals and the visits / users totals of a period.

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use guru_domain::metrika_landing::EcommerceTraffic;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Provider, Raw, Yandex, YandexError, YandexResult, bounded, id_string};

#[derive(Debug, PartialEq, Eq)]
pub enum ControlPageview {
    Confirmed(NaiveDateTime),
    Waiting,
    Missing,
}

/// A counter that belongs to the project site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MetrikaCounter {
    pub id: String,
    pub name: String,
    /// The owner login.
    pub owner: String,
    pub site: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MetrikaGoal {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub criteria: Map<String, Value>,
}

/// `ym:s:visits`, `ym:s:users` totals of a period.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct MetrikaTotals {
    pub visits: f64,
    pub users: f64,
    pub sampled: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct EcommerceVisits {
    pub detail: Option<u64>,
    pub add: Option<u64>,
    pub purchase: Option<u64>,
    pub sampled: bool,
    pub data_lag: Option<u64>,
}

pub struct EcommerceQuery<'a> {
    pub counter: &'a str,
    pub item: &'a str,
    pub host: &'a str,
    pub start: &'a str,
    pub end: &'a str,
    pub traffic: EcommerceTraffic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedEcommerceItem {
    pub item_id: String,
    pub names: Vec<String>,
}

pub struct EcommerceMultiQuery<'a> {
    pub counter: &'a str,
    pub items: &'a [String],
    pub host: &'a str,
    pub start: &'a str,
    pub end: &'a str,
    pub traffic: EcommerceTraffic,
}

#[derive(Deserialize)]
struct CounterRow {
    #[serde(deserialize_with = "id_string")]
    id: String,
    name: Option<String>,
    site: Option<String>,
    site2: Option<Site2>,
    mirrors2: Option<Vec<Site2>>,
    status: Option<String>,
    owner_login: Option<String>,
}

#[derive(Deserialize)]
struct Site2 {
    site: Option<String>,
}

#[derive(Deserialize)]
struct GoalRow {
    #[serde(deserialize_with = "id_string")]
    id: String,
    name: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    status: Option<String>,
    #[serde(flatten)]
    fields: Map<String, Value>,
}

fn has_criterion(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(value) => !value.trim().is_empty(),
        Value::Array(values) => values.iter().any(has_criterion),
        Value::Object(fields) => fields.values().any(has_criterion),
        _ => true,
    }
}

/// Keep only settings that describe when the goal is reached. Composite steps keep their order and labels.
fn goal_criteria(fields: &Map<String, Value>) -> Map<String, Value> {
    let mut criteria = Map::new();
    for key in ["conditions", "depth", "duration"] {
        if let Some(value) = fields.get(key).filter(|v| has_criterion(v)) {
            criteria.insert(key.to_owned(), value.clone());
        }
    }
    if let Some(steps) = fields.get("steps").and_then(Value::as_array) {
        let steps: Vec<Value> = steps
            .iter()
            .map(|step| {
                let Some(fields) = step.as_object() else {
                    return Value::Null;
                };
                let mut step = goal_criteria(fields);
                for key in ["name", "type"] {
                    if let Some(value) = fields.get(key).filter(|v| has_criterion(v)) {
                        step.insert(key.to_owned(), value.clone());
                    }
                }
                Value::Object(step)
            })
            .collect();
        let value = Value::Array(steps);
        if has_criterion(&value) {
            criteria.insert("steps".into(), value);
        }
    }
    criteria
}

fn resource(row: CounterRow, target: &str) -> Option<MetrikaCounter> {
    let mut sites: Vec<&str> = Vec::new();
    if let Some(s) = row.site.as_deref() {
        sites.push(s);
    }
    if let Some(s) = row.site2.as_ref().and_then(|s| s.site.as_deref()) {
        sites.push(s);
    }
    for m in row.mirrors2.iter().flatten() {
        if let Some(s) = m.site.as_deref() {
            sites.push(s);
        }
    }
    if row.status.as_deref() == Some("Deleted")
        || !guru_domain::yandex::metrika_site_matches(&sites, target)
    {
        return None;
    }
    Some(MetrikaCounter {
        id: row.id,
        name: bounded(row.name, 240),
        owner: bounded(row.owner_login, 100),
        site: target.to_owned(),
    })
}

/// Non-200 Metrika answers.
pub fn map_error(raw: &Raw) -> YandexError {
    // Diagnostics: the provider's status and error type only (never tokens or bodies).
    let kind = raw.value()["errors"][0]["error_type"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    tracing::warn!(provider = "metrika", status = raw.status, error_type = %kind, "yandex api error");
    match raw.status {
        401 => YandexError::AuthorizationRevoked,
        403 => YandexError::PermissionMissing,
        404 => YandexError::ResourceMismatch,
        429 => YandexError::RateLimit {
            retry_after: raw.retry_after.clamp(60, 3600),
        },
        _ => YandexError::ApiUnavailable,
    }
}

impl Yandex {
    /// Independent counts of visits by event type for one exact Ecommerce item.
    pub async fn metrika_ecommerce_visits(
        &self,
        token: &str,
        q: &EcommerceQuery<'_>,
    ) -> YandexResult<EcommerceVisits> {
        let dimensions = "ym:s:productID,ym:s:productEventType";
        let traffic_filter = ecommerce_traffic_filter(q.traffic);
        let filter = format!(
            "ym:s:productID=='{}' AND ym:s:startURLDomain=='{}'{}",
            filter_value(q.item),
            filter_value(q.host),
            traffic_filter,
        );
        let query = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("ids", q.counter)
            .append_pair("dimensions", dimensions)
            .append_pair("metrics", "ym:s:visits")
            .append_pair("date1", q.start)
            .append_pair("date2", q.end)
            .append_pair("filters", &filter)
            .append_pair("accuracy", "full")
            .append_pair("attribution", "last")
            .append_pair("limit", "100")
            .finish();
        let response = self
            .metrika_get(token, &format!("/stat/v1/data?{query}"))
            .await?;
        let issued = &response["query"];
        let counter_matches = issued["ids"].as_array().is_some_and(|ids| {
            ids.len() == 1
                && (ids[0].as_str() == Some(q.counter)
                    || ids[0]
                        .as_u64()
                        .is_some_and(|id| id.to_string() == q.counter))
        });
        if !counter_matches
            || issued["date1"].as_str() != Some(q.start)
            || issued["date2"].as_str() != Some(q.end)
            || issued["dimensions"]
                != serde_json::json!(["ym:s:productID", "ym:s:productEventType"])
            || issued["metrics"] != serde_json::json!(["ym:s:visits"])
            || issued["filters"].as_str() != Some(&filter)
        {
            return Err(YandexError::ApiSchema);
        }
        ecommerce_visits(&response, q.item)
    }

    /// One observed product ID, backed by an unsampled source inventory. Names are evidence only,
    /// never a fallback for an ID or a product assignment.
    pub async fn metrika_ecommerce_inventory(
        &self,
        token: &str,
        counter: &str,
        ids: &[String],
        host: &str,
        start: &str,
        end: &str,
    ) -> YandexResult<Vec<ObservedEcommerceItem>> {
        let filter = format!(
            "{} AND ym:s:startURLDomain=='{}'",
            item_id_filter(ids),
            filter_value(host)
        );
        let dimensions = "ym:s:productID,ym:s:productName";
        let query = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("ids", counter)
            .append_pair("dimensions", dimensions)
            .append_pair("metrics", "ym:s:visits")
            .append_pair("date1", start)
            .append_pair("date2", end)
            .append_pair("filters", &filter)
            .append_pair("accuracy", "full")
            .append_pair("limit", "1000")
            .finish();
        let response = self
            .metrika_get(token, &format!("/stat/v1/data?{query}"))
            .await?;
        validate_ecommerce_report(
            &response,
            counter,
            start,
            end,
            &filter,
            &["ym:s:productID", "ym:s:productName"],
        )?;
        if response["sampled"].as_bool() != Some(false) {
            return Err(YandexError::ApiSchema);
        }
        let rows = response["data"].as_array().ok_or(YandexError::ApiSchema)?;
        if response["total_rows"].as_u64() != Some(rows.len() as u64) {
            return Err(YandexError::InventoryPartial);
        }
        let mut found =
            std::collections::BTreeMap::<String, std::collections::BTreeSet<String>>::new();
        for row in rows {
            let dims = row["dimensions"]
                .as_array()
                .filter(|dims| dims.len() == 2)
                .ok_or(YandexError::ApiSchema)?;
            let id = dims[0]["id"]
                .as_str()
                .or_else(|| dims[0]["name"].as_str())
                .ok_or(YandexError::ApiSchema)?;
            if !ids.iter().any(|requested| requested == id) {
                return Err(YandexError::ResourceMismatch);
            }
            if counts(&row["metrics"], 1)?[0] == 0 {
                continue;
            }
            let names = found.entry(id.to_owned()).or_default();
            if let Some(name) = dims[1]["name"]
                .as_str()
                .filter(|name| !name.trim().is_empty())
            {
                names.insert(name.to_owned());
            }
        }
        Ok(found
            .into_iter()
            .map(|(item_id, names)| ObservedEcommerceItem {
                item_id,
                names: names.into_iter().collect(),
            })
            .collect())
    }

    /// Independent, distinct visit totals for a confirmed set of IDs. EXISTS matches ID and
    /// event type within the same item event; the visit metric is counted once across aliases.
    pub async fn metrika_ecommerce_multi_visits(
        &self,
        token: &str,
        q: &EcommerceMultiQuery<'_>,
    ) -> YandexResult<EcommerceVisits> {
        let mut result = EcommerceVisits::default();
        for (event, slot) in [
            ("detail", &mut result.detail),
            ("add", &mut result.add),
            ("purchase", &mut result.purchase),
        ] {
            let filter = format!(
                "EXISTS({} AND ym:s:productEventType=='{}') AND ym:s:startURLDomain=='{}'{}",
                item_id_filter(q.items),
                event,
                filter_value(q.host),
                ecommerce_traffic_filter(q.traffic)
            );
            let query = url::form_urlencoded::Serializer::new(String::new())
                .append_pair("ids", q.counter)
                .append_pair("metrics", "ym:s:visits")
                .append_pair("date1", q.start)
                .append_pair("date2", q.end)
                .append_pair("filters", &filter)
                .append_pair("attribution", "last")
                .append_pair("accuracy", "full")
                .finish();
            let response = self
                .metrika_get(token, &format!("/stat/v1/data?{query}"))
                .await?;
            validate_ecommerce_report(&response, q.counter, q.start, q.end, &filter, &[])?;
            if response["sampled"]
                .as_bool()
                .ok_or(YandexError::ApiSchema)?
            {
                return Ok(EcommerceVisits {
                    sampled: true,
                    ..Default::default()
                });
            }
            let rows = response["data"].as_array().ok_or(YandexError::ApiSchema)?;
            if response["total_rows"].as_u64() != Some(rows.len() as u64) || rows.len() > 1 {
                return Err(YandexError::ApiSchema);
            }
            if let Some(row) = rows.first() {
                if row["dimensions"] != serde_json::json!([]) {
                    return Err(YandexError::ApiSchema);
                }
                let count = counts(&row["metrics"], 1)?[0];
                if counts(&response["totals"], 1)?[0] != count {
                    return Err(YandexError::ApiSchema);
                }
                *slot = Some(count);
            }
            if let Some(lag) = response["data_lag"].as_u64() {
                result.data_lag = Some(result.data_lag.unwrap_or(0).max(lag));
            }
        }
        Ok(result)
    }

    async fn metrika_get(
        &self,
        token: &str,
        path_and_query: &str,
    ) -> YandexResult<serde_json::Value> {
        let raw = self
            .send(
                Provider::Metrika,
                self.http()
                    .get(self.url(Provider::Metrika, path_and_query))
                    .header("Authorization", format!("OAuth {token}")),
            )
            .await?;
        if raw.status != 200 {
            return Err(map_error(&raw));
        }
        raw.json()
    }

    /// The counters of the target site: the given counter only (it must belong to the site), else every
    /// accessible counter whose site or mirror has the target host, up to 400 (legacy `metrikaDiscover`).
    pub async fn metrika_discover(
        &self,
        token: &str,
        target: &str,
        counter: Option<&str>,
    ) -> YandexResult<Vec<MetrikaCounter>> {
        if let Some(id) = counter {
            let v = self
                .metrika_get(token, &format!("/management/v1/counter/{id}"))
                .await?;
            let row: CounterRow =
                serde_json::from_value(v["counter"].clone()).map_err(|_| YandexError::ApiSchema)?;
            return match resource(row, target) {
                Some(c) if c.id == id => Ok(vec![c]),
                _ => Err(YandexError::ResourceMismatch),
            };
        }
        let mut out: Vec<MetrikaCounter> = Vec::new();
        let mut offset = 1;
        loop {
            let v = self
                .metrika_get(
                    token,
                    &format!("/management/v1/counters?per_page=100&offset={offset}"),
                )
                .await?;
            let rows: Vec<CounterRow> = serde_json::from_value(v["counters"].clone())
                .map_err(|_| YandexError::ApiSchema)?;
            if rows.len() > 100 {
                return Err(YandexError::ApiSchema);
            }
            let full = rows.len() == 100;
            for c in rows.into_iter().filter_map(|r| resource(r, target)) {
                if !out.iter().any(|o| o.id == c.id) {
                    out.push(c);
                }
            }
            let total = v["rows"].as_u64();
            if !full || total.is_some_and(|t| offset + 99 >= t) {
                break;
            }
            if offset == 301 {
                return Err(YandexError::InventoryPartial);
            }
            offset += 100;
        }
        Ok(out)
    }

    /// Recheck both the counter's target and its current management permission.
    pub async fn metrika_counter_goal_access(
        &self,
        token: &str,
        counter: &str,
        target: &str,
    ) -> YandexResult<(bool, i64)> {
        let v = self
            .metrika_get(token, &format!("/management/v1/counter/{counter}"))
            .await?;
        let row: CounterRow =
            serde_json::from_value(v["counter"].clone()).map_err(|_| YandexError::ApiSchema)?;
        if !resource(row, target).is_some_and(|c| c.id == counter) {
            return Err(YandexError::ResourceMismatch);
        }
        let can_write = matches!(v["counter"]["permission"].as_str(), Some("own" | "edit"));
        let timeout = v["counter"]["visit_threshold"]
            .as_i64()
            .filter(|n| (1800..=21600).contains(n))
            .unwrap_or(21600);
        Ok((can_write, timeout))
    }

    /// Create a URL goal. An ambiguous response is resolved by a subsequent goals read.
    pub async fn metrika_create_page_goal(
        &self,
        token: &str,
        counter: &str,
        name: &str,
        expression: &str,
    ) -> YandexResult<String> {
        let raw = self
            .send(
                Provider::Metrika,
                self.http()
                    .post(self.url(
                        Provider::Metrika,
                        &format!("/management/v1/counter/{counter}/goals"),
                    ))
                    .header("Authorization", format!("OAuth {token}"))
                    .json(&serde_json::json!({"goal": {"name": name, "type": "url",
                    "conditions": [{"type": "regexp", "url": expression}]}})),
            )
            .await?;
        if !matches!(raw.status, 200 | 201) {
            return Err(map_error(&raw));
        }
        let answer: Value = raw.json()?;
        let id = answer["goal"]["id"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| answer["goal"]["id"].as_u64().map(|n| n.to_string()))
            .filter(|id| guru_domain::metrika_company::goal_id_valid(id))
            .ok_or(YandexError::ApiSchema)?;
        Ok(id)
    }

    /// Count visits and the exact goal reaches in visits containing the uniquely marked URL.
    pub async fn metrika_control_goal(
        &self,
        token: &str,
        counter: &str,
        goal: &str,
        test_url: &str,
        started_at: DateTime<Utc>,
        zero_confirmation: (DateTime<Utc>, i64),
    ) -> YandexResult<Option<u64>> {
        let value = test_url.replace('\\', "\\\\").replace('\'', "\\'");
        let earliest = started_at
            .date_naive()
            .pred_opt()
            .unwrap_or(started_at.date_naive());
        let metric = format!("ym:s:goal{goal}reaches");
        let filter = format!("ym:pv:URL=='{value}'");
        let query = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("ids", counter)
            .append_pair("metrics", &format!("ym:s:visits,{metric}"))
            .append_pair("filters", &filter)
            .append_pair("date1", &earliest.to_string())
            .append_pair("date2", "today")
            .append_pair("accuracy", "full")
            .finish();
        let v = self
            .metrika_get(token, &format!("/stat/v1/data?{query}"))
            .await?;
        let q = &v["query"];
        let ids = q["ids"].as_array().ok_or(YandexError::ApiSchema)?;
        if ids.len() != 1
            || ids[0].to_string().trim_matches('"') != counter
            || q["metrics"] != serde_json::json!(["ym:s:visits", metric])
            || q["filters"].as_str() != Some(filter.as_str())
            || v["sampled"].as_bool() != Some(false)
        {
            return Err(YandexError::ApiSchema);
        }
        // Zero reaches is conclusive only once the marked visit is present and stats are current.
        if v["totals"][0].as_f64() != Some(1.0) {
            return Ok(None);
        }
        let count = v["totals"][1]
            .as_f64()
            .filter(|n| *n >= 0.0 && n.fract() == 0.0)
            .ok_or(YandexError::ApiSchema)?;
        // The negative sample can only settle after the visit timeout plus processing lag.
        // Never infer failure/success from zero while the visit is still being processed.
        let (first_seen_at, visit_timeout) = zero_confirmation;
        let age = (Utc::now() - first_seen_at).num_seconds();
        if count == 0.0
            && !v["data_lag"]
                .as_i64()
                .is_some_and(|lag| lag >= 0 && age >= lag.saturating_add(visit_timeout))
        {
            return Ok(None);
        }
        Ok(Some(count as u64))
    }

    /// Active goals of a counter.
    pub async fn metrika_goals(
        &self,
        token: &str,
        counter: &str,
    ) -> YandexResult<Vec<MetrikaGoal>> {
        let v = self
            .metrika_get(token, &format!("/management/v1/counter/{counter}/goals"))
            .await?;
        let rows: Vec<GoalRow> =
            serde_json::from_value(v["goals"].clone()).map_err(|_| YandexError::ApiSchema)?;
        Ok(rows
            .into_iter()
            .filter(|g| !matches!(g.status.as_deref(), Some("Deleted" | "Archived")))
            .map(|g| MetrikaGoal {
                id: g.id,
                name: bounded(g.name, 240),
                kind: bounded(g.kind, 40),
                criteria: goal_criteria(&g.fields),
            })
            .collect())
    }

    /// Read one exact, uniquely marked pageview. Metrika returns the hit time in the counter's timezone.
    pub async fn metrika_control_pageview(
        &self,
        token: &str,
        counter: &str,
        test_url: &str,
        earliest: NaiveDate,
    ) -> YandexResult<ControlPageview> {
        let value = test_url.replace('\\', "\\\\").replace('\'', "\\'");
        let query = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("ids", counter)
            .append_pair("metrics", "ym:pv:pageviews")
            .append_pair("dimensions", "ym:pv:URL,ym:pv:dateTime")
            .append_pair("filters", &format!("ym:pv:URL=='{value}'"))
            .append_pair("date1", &earliest.to_string())
            .append_pair("date2", "today")
            .append_pair("accuracy", "full")
            .append_pair("sort", "ym:pv:dateTime")
            .append_pair("limit", "1")
            .finish();
        let v = self
            .metrika_get(token, &format!("/stat/v1/data?{query}"))
            .await?;
        control_pageview(&v, counter, test_url)
    }

    /// Visits and users of the counter for `[date1, date2]` (YYYY-MM-DD), last-significant attribution, full
    /// accuracy; the answer must echo the query (legacy `metrikaValues`).
    pub async fn metrika_totals(
        &self,
        token: &str,
        counter: &str,
        date1: &str,
        date2: &str,
    ) -> YandexResult<MetrikaTotals> {
        let query: String = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("ids", counter)
            .append_pair("metrics", "ym:s:visits,ym:s:users")
            .append_pair("date1", date1)
            .append_pair("date2", date2)
            .append_pair("attribution", "lastsign")
            .append_pair("accuracy", "full")
            .append_pair("lang", "ru")
            .finish();
        let v = self
            .metrika_get(token, &format!("/stat/v1/data?{query}"))
            .await?;
        let totals = v["totals"].as_array().ok_or(YandexError::ApiSchema)?;
        let q = &v["query"];
        let echoed = q["ids"]
            .as_array()
            .and_then(|a| a.first())
            .map(|x| x.to_string().trim_matches('"').to_owned())
            .or_else(|| q["ids"].as_u64().map(|n| n.to_string()));
        let (Some(visits), Some(users)) = (
            totals.first().and_then(serde_json::Value::as_f64),
            totals.get(1).and_then(serde_json::Value::as_f64),
        ) else {
            return Err(YandexError::ApiSchema);
        };
        if totals.len() != 2
            || visits < 0.0
            || users < 0.0
            || echoed.as_deref() != Some(counter)
            || q["date1"].as_str() != Some(date1)
            || q["date2"].as_str() != Some(date2)
        {
            return Err(YandexError::ApiSchema);
        }
        Ok(MetrikaTotals {
            visits,
            users,
            sampled: v["sampled"].as_bool().ok_or(YandexError::ApiSchema)?,
        })
    }

    /// The time zone of a counter that belongs to the target site (legacy `metrika`: the counter is read first and
    /// must still be the site's).
    pub async fn metrika_zone(
        &self,
        token: &str,
        counter: &str,
        target: &str,
    ) -> YandexResult<String> {
        let v = self
            .metrika_get(token, &format!("/management/v1/counter/{counter}"))
            .await?;
        let zone = bounded(
            v["counter"]["time_zone_name"].as_str().map(str::to_owned),
            100,
        );
        let row: CounterRow =
            serde_json::from_value(v["counter"].clone()).map_err(|_| YandexError::ApiSchema)?;
        if row.id != counter {
            return Err(YandexError::ApiSchema);
        }
        if resource(row, target).is_none() {
            return Err(YandexError::ResourceMismatch);
        }
        if zone.is_empty() {
            return Err(YandexError::ApiSchema);
        }
        Ok(zone)
    }

    /// The passport statistics of the site for `[date1, date2]` (legacy `metrika` «visits» report): visits and users
    /// of the sessions that started on `host` (`ym:s:startURLDomain`), plus the goal's target visits and reaches,
    /// last-significant attribution, full accuracy. The answer must echo the query (legacy `metrikaValues`).
    pub async fn metrika_site_stat(
        &self,
        token: &str,
        q: &MetrikaStatQuery<'_>,
    ) -> YandexResult<MetrikaStat> {
        let mut fields = vec!["ym:s:visits".to_owned(), "ym:s:users".to_owned()];
        if let Some(g) = q.goal {
            fields.push(format!("ym:s:goal{g}visits"));
            fields.push(format!("ym:s:goal{g}reaches"));
        }
        let filter = format!("ym:s:startURLDomain=='{}'", q.host);
        let query: String = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("ids", q.counter)
            .append_pair("metrics", &fields.join(","))
            .append_pair("date1", q.date1)
            .append_pair("date2", q.date2)
            .append_pair("filters", &filter)
            .append_pair("attribution", "lastsign")
            .append_pair("accuracy", "full")
            .append_pair("lang", "ru")
            .finish();
        let v = self
            .metrika_get(token, &format!("/stat/v1/data?{query}"))
            .await?;
        let totals: Vec<f64> = v["totals"]
            .as_array()
            .ok_or(YandexError::ApiSchema)?
            .iter()
            .map(|x| x.as_f64().filter(|n| n.is_finite() && *n >= 0.0))
            .collect::<Option<_>>()
            .ok_or(YandexError::ApiSchema)?;
        let qv = &v["query"];
        let echoed = qv["ids"]
            .as_array()
            .and_then(|a| a.first())
            .map(|x| x.to_string().trim_matches('"').to_owned())
            .or_else(|| qv["ids"].as_u64().map(|n| n.to_string()));
        let metrics: Option<Vec<&str>> = qv["metrics"]
            .as_array()
            .map(|a| a.iter().filter_map(serde_json::Value::as_str).collect());
        let sampled = v["sampled"].as_bool().ok_or(YandexError::ApiSchema)?;
        let share = v["sample_share"].as_f64();
        if totals.len() != fields.len()
            || echoed.as_deref() != Some(q.counter)
            || qv["date1"].as_str() != Some(q.date1)
            || qv["date2"].as_str() != Some(q.date2)
            || metrics.is_some_and(|m| m != fields.iter().map(String::as_str).collect::<Vec<_>>())
            || qv["filters"].as_str().is_some_and(|f| f != filter)
            || sampled && !share.is_some_and(|s| s > 0.0 && s <= 1.0)
        {
            return Err(YandexError::ApiSchema);
        }
        Ok(MetrikaStat {
            visits: totals[0],
            users: totals[1],
            goal: q.goal.map(|_| (totals[2], totals[3])),
            sampled,
            data_lag: v["data_lag"].as_i64(),
        })
    }
    /// One host report grouped by entry URL. Refuse a partial, rounded or sampled response.
    pub async fn metrika_landing_rows(
        &self,
        token: &str,
        query: &MetrikaStatQuery<'_>,
    ) -> YandexResult<LandingReport> {
        let filter = format!("ym:s:startURLDomain=='{}'", filter_value(query.host));
        let fields = ["ym:s:visits".to_owned(), "ym:s:users".to_owned()];
        let response = self
            .landing_statistics(token, query, &filter, &fields, Some("ym:s:startURL"))
            .await?;
        let data = response["data"].as_array().ok_or(YandexError::ApiSchema)?;
        if response["total_rows_rounded"].as_bool() != Some(false)
            || response["total_rows"].as_u64() != Some(data.len() as u64)
        {
            return Err(YandexError::InventoryPartial);
        }
        let rows: Vec<LandingRow> = data
            .iter()
            .map(|row| {
                let url = row["dimensions"][0]["name"]
                    .as_str()
                    .filter(|url| !url.is_empty())
                    .ok_or(YandexError::InventoryPartial)?;
                let metrics = counts(&row["metrics"], 2)?;
                Ok(LandingRow {
                    url: url.to_owned(),
                    visits: metrics[0],
                    visitors: metrics[1],
                })
            })
            .collect::<YandexResult<_>>()?;
        let totals = counts(&response["totals"], 2)?;
        let visits = rows
            .iter()
            .try_fold(0_u64, |sum, row| sum.checked_add(row.visits));
        if visits != Some(totals[0])
            || response["contains_sensitive_data"].as_bool() == Some(true) && totals[1] < 10
        {
            return Err(YandexError::InventoryPartial);
        }
        Ok(LandingReport {
            contains_sensitive_data: response["contains_sensitive_data"]
                .as_bool()
                .unwrap_or(true),
            rows,
            data_lag: response["data_lag"].as_i64(),
        })
    }

    /// The totals over verified raw URLs. Unique visitors may appear in several URL groups.
    pub async fn metrika_landing_totals(
        &self,
        token: &str,
        query: &MetrikaStatQuery<'_>,
        urls: &[&str],
    ) -> YandexResult<LandingTotals> {
        if urls.is_empty() || urls.len() > 20 {
            return Err(YandexError::InventoryPartial);
        }
        let filter = urls
            .iter()
            .map(|url| format!("ym:s:startURL=='{}'", filter_value(url)))
            .collect::<Vec<_>>()
            .join(" OR ");
        if filter.len() > 10_000 {
            return Err(YandexError::InventoryPartial);
        }
        let mut fields = vec!["ym:s:visits".to_owned(), "ym:s:users".to_owned()];
        if let Some(goal) = query.goal {
            fields.push(format!("ym:s:goal{goal}visits"));
        }
        let response = self
            .landing_statistics(token, query, &filter, &fields, None)
            .await?;
        let totals = counts(&response["totals"], fields.len())?;
        if response["contains_sensitive_data"].as_bool() == Some(true) && totals[1] < 10 {
            return Err(YandexError::InventoryPartial);
        }
        Ok(LandingTotals {
            visits: totals[0],
            visitors: totals[1],
            target_visits: totals.get(2).copied(),
            data_lag: response["data_lag"].as_i64(),
        })
    }

    /// The entry sessions or actual URL hits for one canonical page. discover raw URL variants
    /// first so a different functional query or path can never enter the page totals.
    pub async fn metrika_page_metrics(
        &self,
        token: &str,
        query: &MetrikaStatQuery<'_>,
        page: &str,
        hits: bool,
    ) -> YandexResult<PageMetricRead> {
        use guru_domain::metrika_landing::page_identity;
        use guru_domain::passport_metrics::Metric;
        let canonical = page_identity(page).ok_or(YandexError::ApiSchema)?;
        let mut path = url::Url::parse(&canonical).map_err(|_| YandexError::ApiSchema)?;
        let no_query = path.query().is_none();
        path.set_query(None);
        let (dimension, first, second, base_metrics) = if hits {
            (
                "ym:pv:URL",
                Metric::Pageviews,
                Metric::PageUsers,
                ["ym:pv:pageviews", "ym:pv:users"],
            )
        } else {
            (
                "ym:s:startURL",
                Metric::Traffic,
                Metric::Visitors,
                ["ym:s:visits", "ym:s:users"],
            )
        };
        let path_pattern = format!("^{}([?#]|$)", regex::escape(path.as_str()));
        let filter = format!("{dimension}=~'{}'", filter_value(&path_pattern));
        let fields = base_metrics.map(str::to_owned);
        let grouped = self
            .landing_statistics(token, query, &filter, &fields, Some(dimension))
            .await?;
        let rows = grouped["data"].as_array().ok_or(YandexError::ApiSchema)?;
        if grouped["total_rows_rounded"].as_bool() != Some(false)
            || grouped["total_rows"].as_u64() != Some(rows.len() as u64)
        {
            return Err(YandexError::InventoryPartial);
        }
        let totals = counts(&grouped["totals"], 2)?;
        let mut seen = std::collections::BTreeSet::new();
        let mut urls = Vec::new();
        let mut entire = 0u64;
        let mut selected = 0u64;
        let mut grouped_users = 0u64;
        for row in rows {
            let raw = row["dimensions"][0]["name"]
                .as_str()
                .ok_or(YandexError::InventoryPartial)?;
            if !seen.insert(raw) {
                return Err(YandexError::InventoryPartial);
            }
            let values = counts(&row["metrics"], 2)?;
            entire = entire
                .checked_add(values[0])
                .ok_or(YandexError::ApiSchema)?;
            if page_identity(raw).as_deref() == Some(canonical.as_str()) {
                selected = selected
                    .checked_add(values[0])
                    .ok_or(YandexError::ApiSchema)?;
                grouped_users = values[1];
                urls.push(raw);
            }
        }
        if entire != totals[0]
            || grouped["contains_sensitive_data"].as_bool() == Some(true) && totals[1] < 10
        {
            return Err(YandexError::InventoryPartial);
        }
        let mut read = PageMetricRead {
            metrics: vec![(first, selected as f64)],
            data_lag: grouped["data_lag"].as_i64(),
            incomplete: false,
        };
        if urls.is_empty() {
            if grouped["contains_sensitive_data"].as_bool() != Some(false) {
                return Err(YandexError::InventoryPartial);
            }
            read.metrics.push((second, 0.0));
            if !hits && query.goal.is_some() {
                read.metrics
                    .extend([(Metric::TargetVisits, 0.0), (Metric::GoalReaches, 0.0)]);
            }
            return Ok(read);
        }
        if urls.len() == 1 {
            read.metrics.push((second, grouped_users as f64));
            if hits {
                return Ok(read);
            }
        }
        let exact = urls
            .iter()
            .map(|url| format!("{dimension}=='{}'", filter_value(url)))
            .collect::<Vec<_>>()
            .join(" OR ");
        let exact = if urls.len() <= 20 && exact.len() <= 10_000 {
            exact
        } else if no_query {
            // Every allowed parameter is ignored by page_identity. Reconcile the total with the
            // grouped rows before trusting a distinct-user or behaviour statistic.
            let tracking = "(utm_[^=&?#]+|yclid)=[^&#]*";
            let pattern = format!(
                "^{}([?]({tracking})(&({tracking}))*)?(#.*)?$",
                regex::escape(path.as_str())
            );
            format!("{dimension}=~'{}'", filter_value(&pattern))
        } else {
            read.incomplete = true;
            return Ok(read);
        };
        let mut fields = fields.to_vec();
        if !hits {
            fields.extend(
                [
                    "ym:s:bounceRate",
                    "ym:s:pageDepth",
                    "ym:s:avgVisitDurationSeconds",
                ]
                .map(str::to_owned),
            );
        }
        // Hits and entry users are separately deduplicated by the provider.
        let response = self
            .landing_statistics(token, query, &exact, &fields, None)
            .await;
        let Ok(response) = response else {
            read.incomplete = true;
            return Ok(read);
        };
        let values = response["totals"]
            .as_array()
            .filter(|v| v.len() == fields.len())
            .ok_or(YandexError::ApiSchema)?;
        let base = counts(&serde_json::json!(&values[..2]), 2)?;
        if base[0] != selected
            || response["contains_sensitive_data"].as_bool() == Some(true) && base[1] < 10
        {
            read.incomplete = true;
            return Ok(read);
        }
        read.data_lag = read
            .data_lag
            .zip(response["data_lag"].as_i64())
            .map(|(a, b)| a.max(b));
        read.metrics.retain(|(metric, _)| *metric != second);
        read.metrics.push((second, base[1] as f64));
        if !hits && selected > 0 {
            for (metric, value) in [
                Metric::BounceRate,
                Metric::VisitDepth,
                Metric::VisitDuration,
            ]
            .into_iter()
            .zip(&values[2..])
            {
                if let Some(value) = value.as_f64().filter(|v| {
                    v.is_finite() && *v >= 0.0 && (metric != Metric::BounceRate || *v <= 100.0)
                }) {
                    read.metrics.push((metric, value));
                } else {
                    read.incomplete = true;
                }
            }
        }
        if !hits && let Some(goal) = query.goal {
            let fields = [
                format!("ym:s:goal{goal}visits"),
                format!("ym:s:goal{goal}reaches"),
            ];
            let goal_data = self
                .landing_statistics(token, query, &exact, &fields, None)
                .await;
            if let Ok(goal_data) = goal_data
                && let Ok(counts) = counts(&goal_data["totals"], 2)
                && counts[0] <= selected
                && counts[1] >= counts[0]
                && (goal_data["contains_sensitive_data"].as_bool() != Some(true) || base[1] >= 10)
                && read
                    .data_lag
                    .zip(goal_data["data_lag"].as_i64())
                    .is_some_and(|(base, goal)| goal <= base)
            {
                read.metrics.extend([
                    (Metric::TargetVisits, counts[0] as f64),
                    (Metric::GoalReaches, counts[1] as f64),
                ]);
                if selected > 0 {
                    read.metrics.push((
                        Metric::MetrikaConversion,
                        100.0 * counts[0] as f64 / selected as f64,
                    ));
                }
            } else {
                read.incomplete = true;
            }
        }
        Ok(read)
    }

    async fn landing_statistics(
        &self,
        token: &str,
        q: &MetrikaStatQuery<'_>,
        filter: &str,
        fields: &[String],
        dimension: Option<&str>,
    ) -> YandexResult<Value> {
        let query = {
            let mut query = url::form_urlencoded::Serializer::new(String::new());
            query
                .append_pair("ids", q.counter)
                .append_pair("metrics", &fields.join(","))
                .append_pair("date1", q.date1)
                .append_pair("date2", q.date2)
                .append_pair("filters", filter)
                .append_pair("attribution", "lastsign")
                .append_pair("accuracy", "full")
                .append_pair("lang", "ru");
            if let Some(dimension) = dimension {
                query
                    .append_pair("dimensions", dimension)
                    .append_pair("limit", "10000");
            }
            query.finish()
        };
        let response = self
            .metrika_get(token, &format!("/stat/v1/data?{query}"))
            .await?;
        let echo = &response["query"];
        let counter_id = |id: &Value| {
            id.as_str()
                .map(str::to_owned)
                .or_else(|| id.as_u64().map(|number| number.to_string()))
        };
        let ids = match echo["ids"].as_array() {
            Some(ids) if ids.len() == 1 => counter_id(&ids[0]),
            Some(_) => None,
            None => counter_id(&echo["ids"]),
        };
        let metrics = echo["metrics"].as_array().and_then(|metrics| {
            metrics
                .iter()
                .map(Value::as_str)
                .collect::<Option<Vec<_>>>()
        });
        if ids.as_deref() != Some(q.counter)
            || echo["date1"].as_str() != Some(q.date1)
            || echo["date2"].as_str() != Some(q.date2)
            || echo["filters"].as_str() != Some(filter)
            || metrics.as_deref()
                != Some(
                    fields
                        .iter()
                        .map(String::as_str)
                        .collect::<Vec<_>>()
                        .as_slice(),
                )
            || dimension
                .is_some_and(|dimension| echo["dimensions"] != serde_json::json!([dimension]))
        {
            return Err(YandexError::ApiSchema);
        }
        if response["sampled"].as_bool() != Some(false) {
            return Err(YandexError::InventoryPartial);
        }
        Ok(response)
    }
}

/// One `stat/v1/data` read of the passport.
#[derive(Debug, Clone, Copy)]
pub struct MetrikaStatQuery<'a> {
    pub counter: &'a str,
    /// The project site host (`shop.ru`).
    pub host: &'a str,
    pub date1: &'a str,
    pub date2: &'a str,
    /// A confirmed goal id.
    pub goal: Option<&'a str>,
}

/// The site totals of a period.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct MetrikaStat {
    pub visits: f64,
    pub users: f64,
    /// The goal's target visits and reaches.
    pub goal: Option<(f64, f64)>,
    pub sampled: bool,
    /// Seconds the data lags behind now (`data_lag`).
    pub data_lag: Option<i64>,
}

#[derive(Debug)]
pub struct LandingRow {
    pub url: String,
    pub visits: u64,
    pub visitors: u64,
}

#[derive(Debug)]
pub struct LandingReport {
    pub contains_sensitive_data: bool,
    pub rows: Vec<LandingRow>,
    pub data_lag: Option<i64>,
}

#[derive(Debug)]
pub struct LandingTotals {
    pub visits: u64,
    pub visitors: u64,
    pub target_visits: Option<u64>,
    pub data_lag: Option<i64>,
}

#[derive(Debug)]
pub struct PageMetricRead {
    pub metrics: Vec<(guru_domain::passport_metrics::Metric, f64)>,
    pub data_lag: Option<i64>,
    pub incomplete: bool,
}

fn ecommerce_traffic_filter(traffic: EcommerceTraffic) -> &'static str {
    match traffic {
        EcommerceTraffic::All => "",
        EcommerceTraffic::Search => " AND ym:s:lastDirectPlatformType=='search'",
        EcommerceTraffic::Network => " AND ym:s:lastDirectPlatformType=='context'",
        EcommerceTraffic::Organic => " AND ym:s:lastTrafficSource=='organic'",
    }
}

fn item_id_filter(items: &[String]) -> String {
    if let [item] = items {
        return format!("(ym:s:productID=='{}')", filter_value(item));
    }
    let members = items
        .iter()
        .map(|item| format!("'{}'", filter_value(item)))
        .collect::<Vec<_>>()
        .join(",");
    format!("(ym:s:productID=.({members}))")
}

fn validate_ecommerce_report(
    response: &Value,
    counter: &str,
    start: &str,
    end: &str,
    filter: &str,
    dimensions: &[&str],
) -> YandexResult<()> {
    let issued = &response["query"];
    let counter_matches = issued["ids"].as_array().is_some_and(|ids| {
        ids.len() == 1
            && (ids[0].as_str() == Some(counter)
                || ids[0].as_u64().is_some_and(|id| id.to_string() == counter))
    });
    let groups_match = issued["dimensions"] == serde_json::json!(dimensions)
        || (dimensions.is_empty() && issued["dimensions"].is_null());
    if !counter_matches
        || issued["date1"].as_str() != Some(start)
        || issued["date2"].as_str() != Some(end)
        || issued["metrics"] != serde_json::json!(["ym:s:visits"])
        || !groups_match
        || issued["filters"].as_str() != Some(filter)
    {
        return Err(YandexError::ApiSchema);
    }
    Ok(())
}

fn filter_value(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\'', "\\'")
}

fn ecommerce_visits(response: &Value, item: &str) -> YandexResult<EcommerceVisits> {
    let sampled = response["sampled"]
        .as_bool()
        .ok_or(YandexError::ApiSchema)?;
    if sampled {
        return Ok(EcommerceVisits {
            sampled: true,
            ..EcommerceVisits::default()
        });
    }
    let rows = response["data"].as_array().ok_or(YandexError::ApiSchema)?;
    if response["total_rows"].as_u64() != Some(rows.len() as u64) {
        return Err(YandexError::ApiSchema);
    }
    let mut result = EcommerceVisits {
        data_lag: response["data_lag"].as_u64(),
        ..EcommerceVisits::default()
    };
    for row in rows {
        let dims = row["dimensions"]
            .as_array()
            .filter(|dimensions| dimensions.len() == 2)
            .ok_or(YandexError::ApiSchema)?;
        let dimension = |index: usize| {
            dims[index]["id"]
                .as_str()
                .or_else(|| dims[index]["name"].as_str())
        };
        if dimension(0) != Some(item) {
            return Err(YandexError::ResourceMismatch);
        }
        let value = match dimension(1) {
            Some("detail") => &mut result.detail,
            Some("add") => &mut result.add,
            Some("purchase") => &mut result.purchase,
            Some(_) => continue,
            None => return Err(YandexError::ApiSchema),
        };
        if value.replace(counts(&row["metrics"], 1)?[0]).is_some() {
            return Err(YandexError::ApiSchema);
        }
    }
    Ok(result)
}

fn counts(raw: &Value, size: usize) -> YandexResult<Vec<u64>> {
    let values = raw
        .as_array()
        .filter(|values| values.len() == size)
        .ok_or(YandexError::ApiSchema)?;
    values
        .iter()
        .map(|value| {
            value
                .as_u64()
                .or_else(|| {
                    value
                        .as_f64()
                        .filter(|count| {
                            *count >= 0.0 && *count < (1_u64 << 53) as f64 && count.fract() == 0.0
                        })
                        .map(|count| count as u64)
                })
                .ok_or(YandexError::ApiSchema)
        })
        .collect()
}

fn control_pageview(
    payload: &Value,
    counter: &str,
    test_url: &str,
) -> YandexResult<ControlPageview> {
    let ids = &payload["query"]["ids"];
    let id = match ids.as_array() {
        Some(ids) if ids.len() == 1 => &ids[0],
        Some(_) => return Err(YandexError::ApiSchema),
        None => ids,
    };
    let echoed = id
        .as_str()
        .map(str::to_owned)
        .or_else(|| id.as_u64().map(|n| n.to_string()));
    if echoed.as_deref() != Some(counter) || payload["sampled"].as_bool() != Some(false) {
        return Err(YandexError::ApiSchema);
    }
    let rows = payload["data"].as_array().ok_or(YandexError::ApiSchema)?;
    let Some(row) = rows.first() else {
        return Ok(if payload["data_lag"].as_u64().unwrap_or_default() > 0 {
            ControlPageview::Waiting
        } else {
            ControlPageview::Missing
        });
    };
    if row["dimensions"][0]["name"].as_str() != Some(test_url)
        || !row["metrics"][0].as_f64().is_some_and(|count| count >= 1.0)
    {
        return Err(YandexError::ApiSchema);
    }
    let hit = row["dimensions"][1]["name"]
        .as_str()
        .and_then(|date| NaiveDateTime::parse_from_str(date, "%Y-%m-%d %H:%M:%S").ok())
        .ok_or(YandexError::ApiSchema)?;
    Ok(ControlPageview::Confirmed(hit))
}

#[cfg(test)]
mod tests {
    use super::super::test_support::client;
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn exact_goal_reaches_require_unique_visit_and_settled_zero() {
        let server = MockServer::start().await;
        let y = client(&server.uri());
        let url = "https://shop.example/category?guru_control_view=1&utm_source=guru-test";
        let filter = format!("ym:pv:URL=='{url}'");
        let start = Utc::now() - chrono::TimeDelta::hours(2);
        for (visits, reaches, sampled, lag, seen, expected) in [
            (1, 1, false, 30, Utc::now(), Ok(Some(1))),
            (1, 0, false, 30, start, Ok(Some(0))),
            (1, 0, false, 30, Utc::now(), Ok(None)),
            (0, 0, false, 0, start, Ok(None)),
            (2, 1, false, 0, start, Ok(None)),
            (1, 1, true, 0, start, Err(YandexError::ApiSchema)),
        ] {
            let mock = Mock::given(method("GET")).and(path("/stat/v1/data"))
                .and(query_param("ids", "123"))
                .and(query_param("metrics", "ym:s:visits,ym:s:goal55reaches"))
                .and(query_param("filters", filter.as_str()))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "query":{"ids":[123],"metrics":["ym:s:visits","ym:s:goal55reaches"],"filters":filter},
                    "sampled":sampled, "totals":[visits,reaches], "data_lag":lag
                }))).mount_as_scoped(&server).await;
            assert_eq!(
                y.metrika_control_goal("token", "123", "55", url, start, (seen, 1800))
                    .await,
                expected
            );
            drop(mock);
        }
    }

    #[test]
    fn ecommerce_stages_keep_unknown_zero_and_sampled_counts_distinct() {
        let payload = json!({
            "sampled":false,
            "total_rows":2,
            "data":[
                {"dimensions":[{"name":"K-2"},{"name":"detail"}],"metrics":[25]},
                {"dimensions":[{"name":"K-2"},{"name":"add"}],"metrics":[0]}
            ]
        });
        assert_eq!(
            ecommerce_visits(&payload, "K-2").unwrap(),
            EcommerceVisits {
                detail: Some(25),
                add: Some(0),
                ..EcommerceVisits::default()
            }
        );
        assert!(matches!(
            ecommerce_visits(&payload, "K-1"),
            Err(YandexError::ResourceMismatch)
        ));
        assert_eq!(
            ecommerce_visits(&json!({"sampled":true}), "K-2").unwrap(),
            EcommerceVisits {
                sampled: true,
                ..EcommerceVisits::default()
            }
        );
    }

    #[tokio::test]
    async fn counters_of_the_site_goals_and_totals() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/management/v1/counters"))
            .and(query_param("offset", "1"))
            .and(header("Authorization", "OAuth tok"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"rows": 3, "counters": [
                {"id": 12345678, "name": "Магазин", "site": "shop.ru", "status": "Active", "owner_login": "owner"},
                {"id": 2, "name": "Старый", "site": "shop.ru", "status": "Deleted"},
                {"id": 3, "name": "Зеркало", "site": "other.ru", "mirrors2": [{"site": "https://shop.ru"}]},
                {"id": 4, "name": "Чужой", "site": "other.ru"}
            ]})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/management/v1/counter/12345678"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!({"counter": {"id": 12345678, "name": "Магазин", "site": "shop.ru", "owner_login": "owner"}}),
            ))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/management/v1/counter/12345678/goals"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"goals": [
                {"id": 101, "name": "Заявка", "type": "action", "status": "Active",
                    "conditions": [{"type": "exact", "url": "form_sent"}]},
                {"id": 102, "name": "Старая", "type": "url", "status": "Archived"},
                {"id": 103, "name": "Покупка", "type": "ecommerce", "conditions": [null, {}]},
                {"id": 104, "name": "Воронка", "type": "step", "steps": [
                    {"name": "Страница", "type": "url", "status": "Active", "conditions": [{"type": "contain", "url": "/cart"}]},
                    {"name": "Заказ", "type": "action", "conditions": [{"type": "exact", "url": "ordered"}]}
                ]},
                {"id": 105, "name": "Долгий визит", "type": "visit_duration", "duration": 30}
            ]})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/stat/v1/data"))
            .and(query_param("metrics", "ym:s:visits,ym:s:users"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "query": {"ids": [12345678], "date1": "2026-11-01", "date2": "2026-11-30"},
                "totals": [1500.0, 1200.0], "sampled": false
            })))
            .mount(&server)
            .await;
        let y = client(&server.uri());
        let found = y
            .metrika_discover("tok", "https://shop.ru/", None)
            .await
            .unwrap();
        assert_eq!(
            found.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
            ["12345678", "3"]
        );
        assert_eq!(found[0].owner, "owner");
        let one = y
            .metrika_discover("tok", "https://shop.ru/", Some("12345678"))
            .await
            .unwrap();
        assert_eq!(one.len(), 1);
        assert_eq!(
            y.metrika_discover("tok", "https://else.ru/", Some("12345678"))
                .await,
            Err(YandexError::ResourceMismatch)
        );
        let goals = y.metrika_goals("tok", "12345678").await.unwrap();
        assert_eq!(
            goals.iter().map(|g| g.id.as_str()).collect::<Vec<_>>(),
            ["101", "103", "104", "105"]
        );
        assert_eq!(
            goals[0].criteria["conditions"],
            json!([{"type": "exact", "url": "form_sent"}])
        );
        assert!(goals[1].criteria.is_empty());
        assert_eq!(
            goals[2].criteria["steps"],
            json!([
                {"name": "Страница", "type": "url", "conditions": [{"type": "contain", "url": "/cart"}]},
                {"name": "Заказ", "type": "action", "conditions": [{"type": "exact", "url": "ordered"}]}
            ])
        );
        assert_eq!(goals[3].criteria["duration"], json!(30));
        let t = y
            .metrika_totals("tok", "12345678", "2026-11-01", "2026-11-30")
            .await
            .unwrap();
        assert_eq!((t.visits, t.users, t.sampled), (1500.0, 1200.0, false));
        assert_eq!(
            y.metrika_totals("tok", "12345678", "2026-10-01", "2026-10-31")
                .await,
            Err(YandexError::ApiSchema),
            "the answer must echo the asked period"
        );
    }

    #[tokio::test]
    async fn passport_site_stat_and_zone() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/management/v1/counter/12345678"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"counter": {
                "id": 12345678, "name": "Магазин", "site": "shop.ru", "time_zone_name": "Europe/Moscow"}})))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/stat/v1/data"))
            .and(query_param("filters", "ym:s:startURLDomain=='shop.ru'"))
            .and(query_param("date1", "2026-02-10"))
            .and(query_param("attribution", "lastsign"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "query": {"ids": [12345678], "date1": "2026-02-10", "date2": "2026-03-09",
                    "metrics": ["ym:s:visits", "ym:s:users"], "filters": "ym:s:startURLDomain=='shop.ru'"},
                "totals": [2800.0, 2000.0], "sampled": false, "data_lag": 120
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/stat/v1/data"))
            .and(query_param("date1", "2026-03-11"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "query": {"ids": [12345678], "date1": "2026-03-11", "date2": "2026-03-19"},
                "totals": [990.0, 700.0, 12.0, 15.0], "sampled": true, "sample_share": 0.5
            })))
            .mount(&server)
            .await;
        let y = client(&server.uri());
        assert_eq!(
            y.metrika_zone("tok", "12345678", "https://shop.ru/")
                .await
                .unwrap(),
            "Europe/Moscow"
        );
        assert_eq!(
            y.metrika_zone("tok", "12345678", "https://other.ru/").await,
            Err(YandexError::ResourceMismatch)
        );
        let q = MetrikaStatQuery {
            counter: "12345678",
            host: "shop.ru",
            date1: "2026-02-10",
            date2: "2026-03-09",
            goal: None,
        };
        let s = y.metrika_site_stat("tok", &q).await.unwrap();
        assert_eq!(
            (s.visits, s.users, s.goal, s.sampled, s.data_lag),
            (2800.0, 2000.0, None, false, Some(120))
        );
        let g = y
            .metrika_site_stat(
                "tok",
                &MetrikaStatQuery {
                    date1: "2026-03-11",
                    date2: "2026-03-19",
                    goal: Some("101"),
                    ..q
                },
            )
            .await
            .unwrap();
        assert_eq!((g.goal, g.sampled), (Some((12.0, 15.0)), true));
        assert_eq!(
            y.metrika_site_stat(
                "tok",
                &MetrikaStatQuery {
                    date1: "2026-03-11",
                    date2: "2026-03-19",
                    ..q
                },
            )
            .await,
            Err(YandexError::ApiSchema),
            "two totals were asked, four came back"
        );
    }

    #[tokio::test]
    async fn metrika_errors() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/management/v1/counter/9/goals"))
            .respond_with(ResponseTemplate::new(403))
            .mount(&server)
            .await;
        let y = client(&server.uri());
        assert_eq!(
            y.metrika_goals("tok", "9").await,
            Err(YandexError::PermissionMissing)
        );
        assert_eq!(
            y.metrika_goals("tok", "8").await,
            Err(YandexError::ResourceMismatch)
        );
    }
}
