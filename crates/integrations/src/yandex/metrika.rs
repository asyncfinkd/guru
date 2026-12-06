//! Yandex Metrika management and reporting API (legacy `metrikaDiscover`, `metrika`): the counters of the
//! project's site, one counter, its goals and the visits / users totals of a period.

use serde::{Deserialize, Serialize};

use super::{Provider, Raw, Yandex, YandexError, YandexResult, bounded, id_string};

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
}

/// `ym:s:visits`, `ym:s:users` totals of a period.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct MetrikaTotals {
    pub visits: f64,
    pub users: f64,
    pub sampled: bool,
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
            })
            .collect())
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
}

#[cfg(test)]
mod tests {
    use super::super::test_support::client;
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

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
                {"id": 101, "name": "Заявка", "type": "action", "status": "Active"},
                {"id": 102, "name": "Старая", "type": "url", "status": "Archived"}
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
        assert_eq!(goals.len(), 1);
        assert_eq!(goals[0].id, "101");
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
