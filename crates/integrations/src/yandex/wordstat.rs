//! Wordstat through the Yandex Cloud Search API (legacy `wordstat`): daily demand for one phrase, with the server
//! key `YANDEX_CLOUD_API_KEY` in folder `YANDEX_CLOUD_FOLDER_ID`. Without them the source is «не настроено»
//! (`cloud_setup_required`). Each request needs the user's explicit consent and an approved limit; the passport
//! does not run requests yet (docs/integrations/yandex.md).

use serde::Serialize;
use serde_json::json;

use super::{Provider, Yandex, YandexError, YandexResult};

/// The last date Wordstat history is available for (legacy `WORDSTAT_END`).
pub const LATEST_DATE: &str = "2026-10-07";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DemandDay {
    pub date: String,
    pub count: u64,
}

impl Yandex {
    /// `POST /v2/wordstat/dynamics` (daily) for `[from, to]`, optionally one region. Days are unique, inside the
    /// period and sorted.
    pub async fn wordstat_dynamics(
        &self,
        phrase: &str,
        from: &str,
        to: &str,
        region: Option<&str>,
    ) -> YandexResult<Vec<DemandDay>> {
        let cloud = self
            .config
            .cloud
            .as_ref()
            .ok_or(YandexError::CloudSetupRequired)?;
        let phrase = phrase.trim();
        if phrase.is_empty() || phrase.chars().count() > 400 || from > to || to > LATEST_DATE {
            return Err(YandexError::ApiSchema);
        }
        let body = json!({
            "folderId": cloud.folder_id,
            "phrase": phrase,
            "period": "PERIOD_DAILY",
            "fromDate": format!("{from}T00:00:00Z"),
            "toDate": format!("{to}T23:59:59Z"),
            "regions": region.map(|r| vec![r.to_owned()]).unwrap_or_default(),
        });
        let raw = self
            .send(
                Provider::Cloud,
                self.http()
                    .post(self.url(Provider::Cloud, "/v2/wordstat/dynamics"))
                    .header("Authorization", format!("Api-Key {}", cloud.api_key))
                    .json(&body),
            )
            .await?;
        match raw.status {
            200 => {}
            401 => return Err(YandexError::CloudSetupRequired),
            403 => return Err(YandexError::PermissionMissing),
            429 => {
                return Err(YandexError::RateLimit {
                    retry_after: raw.retry_after.clamp(60, 3600),
                });
            }
            _ => return Err(YandexError::ApiUnavailable),
        }
        let v = raw.value();
        let rows = v["results"].as_array().ok_or(YandexError::ApiSchema)?;
        if rows.len() > 91 {
            return Err(YandexError::ApiSchema);
        }
        let mut days: Vec<DemandDay> = Vec::with_capacity(rows.len());
        for row in rows {
            let date: String = row["date"]
                .as_str()
                .unwrap_or_default()
                .chars()
                .take(10)
                .collect();
            let count = match &row["count"] {
                serde_json::Value::String(s) => s.parse::<u64>().ok(),
                n => n.as_u64(),
            };
            let Some(count) = count else {
                return Err(YandexError::ApiSchema);
            };
            if date.len() != 10
                || date.as_str() < from
                || date.as_str() > to
                || days.iter().any(|d| d.date == date)
            {
                return Err(YandexError::ApiSchema);
            }
            days.push(DemandDay { date, count });
        }
        days.sort_by(|a, b| a.date.cmp(&b.date));
        Ok(days)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::client;
    use super::super::{Endpoints, YandexConfig};
    use super::*;
    use wiremock::matchers::{body_partial_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn daily_demand_with_the_cloud_key() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v2/wordstat/dynamics"))
            .and(header("Authorization", "Api-Key cloud-key"))
            .and(body_partial_json(
                json!({"folderId": "b1gfolder", "phrase": "купить пиццу"}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"results": [
                {"date": "2026-10-02T00:00:00Z", "count": "15"},
                {"date": "2026-10-01T00:00:00Z", "count": "12"}
            ]})))
            .mount(&server)
            .await;
        let y = client(&server.uri());
        let days = y
            .wordstat_dynamics("купить пиццу", "2026-10-01", "2026-10-02", None)
            .await
            .unwrap();
        assert_eq!(
            days,
            vec![
                DemandDay {
                    date: "2026-10-01".into(),
                    count: 12
                },
                DemandDay {
                    date: "2026-10-02".into(),
                    count: 15
                }
            ]
        );
        assert_eq!(
            y.wordstat_dynamics("x", "2026-10-01", "2026-10-09", None)
                .await,
            Err(YandexError::ApiSchema),
            "history only up to the latest date"
        );
        let unconfigured = Yandex::new(YandexConfig {
            endpoints: Endpoints::all_at(&server.uri()),
            ..Default::default()
        });
        assert_eq!(
            unconfigured
                .wordstat_dynamics("x", "2026-10-01", "2026-10-02", None)
                .await,
            Err(YandexError::CloudSetupRequired)
        );
    }
}
