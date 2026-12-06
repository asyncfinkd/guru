//! Yandex Direct API v5 (legacy `directPrincipal`, `discoverDirectProject`, the report reads): the advertiser
//! behind the token, its campaigns and the TSV reports. Reports answer 201/202 while Direct builds them; polling
//! them is a background job ([`Yandex::direct_poll_report`]), never a user request. Ids are int64 and stay strings.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{Provider, Raw, Yandex, YandexError, YandexResult, bounded, id_string};

/// The advertiser the token acts for (`Clients.get`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Advertiser {
    pub client_id: String,
    pub login: String,
    /// `CLIENT`, `AGENCY` or `SUBCLIENT`.
    pub role: String,
    pub currency: String,
    /// The representative role of the login itself (`CHIEF`, …), empty when unknown.
    pub representative_role: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Campaign {
    pub id: String,
    pub name: String,
    pub state: String,
    pub status: String,
    pub kind: String,
}

/// A report request (`reports` service, TSV, custom dates, without VAT).
#[derive(Debug, Clone)]
pub struct ReportRequest {
    pub name: String,
    pub report_type: String,
    pub fields: Vec<String>,
    pub date_from: String,
    pub date_to: String,
    /// `Client-Login` for agency / managed accounts.
    pub client_login: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportOutcome {
    Ready(String),
    /// Direct is building the report; ask again after this many seconds (30…900).
    Pending {
        retry_after: u64,
    },
}

/// Direct error codes (legacy `authorizedRead`): 53 → the grant is gone; 54, 58, 3000, 3001 → no API access;
/// 513 → the advertiser is outside this account; 152, 506 → limits.
pub fn map_error(raw: &Raw) -> YandexError {
    let code = raw.value()["error"]["error_code"].as_i64().or_else(|| {
        raw.value()["error"]["error_code"]
            .as_str()
            .and_then(|s| s.parse().ok())
    });
    match (raw.status, code) {
        (401, _) | (_, Some(53)) => YandexError::AuthorizationRevoked,
        (403, _) | (_, Some(54 | 58 | 3000 | 3001)) => YandexError::DirectAccessRequired,
        (_, Some(513)) => YandexError::AdvertiserOutsideAccount,
        (429, _) | (_, Some(152 | 506)) => YandexError::RateLimit {
            retry_after: raw.retry_after.clamp(60, 3600),
        },
        _ => YandexError::ApiUnavailable,
    }
}

#[derive(Deserialize)]
struct ClientRow {
    #[serde(rename = "ClientId", deserialize_with = "id_string")]
    client_id: String,
    #[serde(rename = "Login")]
    login: Option<String>,
    #[serde(rename = "Currency")]
    currency: Option<String>,
    #[serde(rename = "Type")]
    kind: Option<String>,
    #[serde(rename = "Representatives")]
    representatives: Option<Vec<Representative>>,
}

#[derive(Deserialize)]
struct Representative {
    #[serde(rename = "Login")]
    login: Option<String>,
    #[serde(rename = "Role")]
    role: Option<String>,
}

#[derive(Deserialize)]
struct CampaignRow {
    #[serde(rename = "Id", deserialize_with = "id_string")]
    id: String,
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "State")]
    state: Option<String>,
    #[serde(rename = "Status")]
    status: Option<String>,
    #[serde(rename = "Type")]
    kind: Option<String>,
}

fn login(raw: &str) -> Option<String> {
    let ok = !raw.is_empty()
        && raw.len() <= 100
        && raw
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric())
        && raw
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    ok.then(|| raw.to_ascii_lowercase())
}

fn advertiser(row: ClientRow) -> YandexResult<Advertiser> {
    let account = row
        .login
        .as_deref()
        .and_then(login)
        .ok_or(YandexError::ApiSchema)?;
    let role = row.kind.unwrap_or_default().to_ascii_uppercase();
    if !matches!(role.as_str(), "AGENCY" | "CLIENT" | "SUBCLIENT") {
        return Err(YandexError::ApiSchema);
    }
    let currency = row
        .currency
        .filter(|c| c.len() == 3 && c.bytes().all(|b| b.is_ascii_uppercase()))
        .unwrap_or_default();
    let representative_role = row
        .representatives
        .unwrap_or_default()
        .into_iter()
        .find(|r| r.login.as_deref().and_then(login).as_deref() == Some(account.as_str()))
        .map(|r| bounded(r.role, 32))
        .unwrap_or_default();
    Ok(Advertiser {
        client_id: row.client_id,
        login: account,
        role,
        currency,
        representative_role,
    })
}

/// `campaigns`, `reports` and `changes` go to API v501 (legacy `DIRECT_EXTENDED`): v5 does not return «Единая
/// перфоманс-кампания» (UNIFIED_CAMPAIGN), the default campaign type of new Direct accounts, so a v5 inventory or
/// report of such a cabinet misses it. Other services stay on v5.
fn api_version(service: &str) -> &'static str {
    if matches!(service, "campaigns" | "reports" | "changes") {
        "v501"
    } else {
        "v5"
    }
}

impl Yandex {
    async fn direct_call(
        &self,
        token: &str,
        service: &str,
        params: serde_json::Value,
        client_login: Option<&str>,
    ) -> YandexResult<serde_json::Value> {
        let mut req = self
            .http()
            .post(self.url(
                Provider::Direct,
                &format!("/json/{}/{service}", api_version(service)),
            ))
            .header("Authorization", format!("Bearer {token}"))
            .header("Accept-Language", "ru")
            .json(&json!({ "method": "get", "params": params }));
        if let Some(l) = client_login {
            req = req.header("Client-Login", l);
        }
        let raw = self.send(Provider::Direct, req).await?;
        let v = raw.value();
        if raw.status != 200 || !v["error"].is_null() {
            return Err(map_error(&raw));
        }
        Ok(v["result"].clone())
    }

    /// `Clients.get` for the token itself: exactly one advertiser (legacy `directPrincipal`).
    pub async fn direct_principal(&self, token: &str) -> YandexResult<Advertiser> {
        let r = self
            .direct_call(
                token,
                "clients",
                json!({"FieldNames": ["ClientId", "Login", "Currency", "Type", "Representatives"]}),
                None,
            )
            .await?;
        let mut rows: Vec<ClientRow> =
            serde_json::from_value(r["Clients"].clone()).map_err(|_| YandexError::ApiSchema)?;
        if rows.len() != 1 {
            return Err(YandexError::AccountRequired);
        }
        advertiser(rows.remove(0))
    }

    /// The campaigns of the account (at most 500; more is a partial inventory).
    pub async fn direct_campaigns(
        &self,
        token: &str,
        client_login: Option<&str>,
    ) -> YandexResult<Vec<Campaign>> {
        let r = self
            .direct_call(
                token,
                "campaigns",
                json!({"SelectionCriteria": {}, "FieldNames": ["Id", "Name", "State", "Status", "Type"],
                       "Page": {"Limit": 500, "Offset": 0}}),
                client_login,
            )
            .await?;
        if !r["LimitedBy"].is_null() {
            return Err(YandexError::InventoryPartial);
        }
        let rows: Vec<CampaignRow> =
            serde_json::from_value(r["Campaigns"].clone()).map_err(|_| YandexError::ApiSchema)?;
        let mut seen = std::collections::HashSet::new();
        rows.into_iter()
            .map(|c| {
                if !seen.insert(c.id.clone()) {
                    return Err(YandexError::ApiSchema);
                }
                Ok(Campaign {
                    id: c.id,
                    name: bounded(c.name, 256),
                    state: bounded(c.state, 40),
                    status: bounded(c.status, 40),
                    kind: bounded(c.kind, 64),
                })
            })
            .collect()
    }

    /// Asks for a report once: 200 → the TSV, 201/202 → pending with `retryIn`.
    pub async fn direct_report(
        &self,
        token: &str,
        r: &ReportRequest,
    ) -> YandexResult<ReportOutcome> {
        let mut req = self
            .http()
            .post(self.url(
                Provider::Direct,
                &format!("/json/{}/reports", api_version("reports")),
            ))
            .header("Authorization", format!("Bearer {token}"))
            .header("Accept-Language", "en")
            .header("processingMode", "auto")
            .header("returnMoneyInMicros", "false")
            .header("skipReportHeader", "true")
            .header("skipReportSummary", "true")
            .json(&json!({"params": {
                "SelectionCriteria": {"DateFrom": r.date_from, "DateTo": r.date_to},
                "FieldNames": r.fields,
                "ReportName": r.name,
                "ReportType": r.report_type,
                "DateRangeType": "CUSTOM_DATE",
                "Format": "TSV",
                "IncludeVAT": "NO"
            }}));
        if let Some(l) = r.client_login.as_deref() {
            req = req.header("Client-Login", l);
        }
        let raw = self.send(Provider::Direct, req).await?;
        match raw.status {
            200 => String::from_utf8(raw.body)
                .map(ReportOutcome::Ready)
                .map_err(|_| YandexError::ApiSchema),
            201 | 202 => Ok(ReportOutcome::Pending {
                retry_after: raw.retry_after.clamp(30, 900),
            }),
            _ => Err(map_error(&raw)),
        }
    }

    /// The job side of a report: asks again after each `retryIn` (scaled by `unit`, one second in production)
    /// until it is ready or `attempts` run out (`report_pending` with the last delay).
    pub async fn direct_poll_report(
        &self,
        token: &str,
        r: &ReportRequest,
        attempts: u32,
        unit: Duration,
    ) -> YandexResult<String> {
        let mut last = 30;
        for i in 0..attempts.max(1) {
            match self.direct_report(token, r).await? {
                ReportOutcome::Ready(tsv) => return Ok(tsv),
                ReportOutcome::Pending { retry_after } => {
                    last = retry_after;
                    if i + 1 < attempts {
                        tokio::time::sleep(unit * u32::try_from(retry_after).unwrap_or(900)).await;
                    }
                }
            }
        }
        Err(YandexError::ReportPending { retry_after: last })
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::client;
    use super::*;
    use wiremock::matchers::{body_partial_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn principal_and_campaigns_keep_int64_ids() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/json/v5/clients"))
            .and(header("Authorization", "Bearer tok"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{"result":{"Clients":[{"ClientId":9007199254740993,"Login":"Shop-Ads","Currency":"RUB","Type":"CLIENT",
                    "Representatives":[{"Login":"shop-ads","Role":"CHIEF"}]}]}}"#,
            ))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/json/v501/campaigns"))
            .and(body_partial_json(json!({"method": "get"})))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{"result":{"Campaigns":[{"Id":72057594037927937,"Name":"Поиск","State":"ON","Status":"ACCEPTED","Type":"TEXT_CAMPAIGN"}]}}"#,
            ))
            .mount(&server)
            .await;
        let y = client(&server.uri());
        let a = y.direct_principal("tok").await.unwrap();
        assert_eq!(a.client_id, "9007199254740993");
        assert_eq!(
            (
                a.login.as_str(),
                a.role.as_str(),
                a.representative_role.as_str()
            ),
            ("shop-ads", "CLIENT", "CHIEF")
        );
        let c = y.direct_campaigns("tok", None).await.unwrap();
        assert_eq!(c[0].id, "72057594037927937");
        assert_eq!(c[0].name, "Поиск");
    }

    #[tokio::test]
    async fn direct_error_codes() {
        for (status, body, expected) in [
            (
                200,
                r#"{"error":{"error_code":53,"error_string":"Authorization error"}}"#,
                YandexError::AuthorizationRevoked,
            ),
            (
                200,
                r#"{"error":{"error_code":58,"error_string":"Incomplete registration"}}"#,
                YandexError::DirectAccessRequired,
            ),
            (
                200,
                r#"{"error":{"error_code":3000,"error_string":"No access"}}"#,
                YandexError::DirectAccessRequired,
            ),
            (
                200,
                r#"{"error":{"error_code":513,"error_string":"Not a client"}}"#,
                YandexError::AdvertiserOutsideAccount,
            ),
            (
                200,
                r#"{"error":{"error_code":152,"error_string":"Not enough units"}}"#,
                YandexError::RateLimit { retry_after: 60 },
            ),
            (
                500,
                r#"{"error":{"error_code":1000}}"#,
                YandexError::ApiUnavailable,
            ),
            (401, "", YandexError::AuthorizationRevoked),
        ] {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .and(path("/json/v5/clients"))
                .respond_with(ResponseTemplate::new(status).set_body_string(body))
                .mount(&server)
                .await;
            assert_eq!(
                client(&server.uri()).direct_principal("tok").await,
                Err(expected),
                "{body}"
            );
        }
    }

    #[tokio::test]
    async fn reports_poll_201_202_until_ready() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/json/v501/reports"))
            .and(header("processingMode", "auto"))
            .and(header("Client-Login", "sub-client"))
            .respond_with(ResponseTemplate::new(201).insert_header("retryIn", "5"))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/json/v501/reports"))
            .respond_with(ResponseTemplate::new(202).insert_header("retryIn", "2000"))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/json/v501/reports"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string("CampaignId\tImpressions\n72057594037927937\t10\n"),
            )
            .mount(&server)
            .await;
        let y = client(&server.uri());
        let r = ReportRequest {
            name: "GURU_test".into(),
            report_type: "CAMPAIGN_PERFORMANCE_REPORT".into(),
            fields: vec!["CampaignId".into(), "Impressions".into()],
            date_from: "2026-11-01".into(),
            date_to: "2026-11-30".into(),
            client_login: Some("sub-client".into()),
        };
        assert_eq!(
            y.direct_report("tok", &r).await.unwrap(),
            ReportOutcome::Pending { retry_after: 30 }
        );
        assert_eq!(
            y.direct_report("tok", &r).await.unwrap(),
            ReportOutcome::Pending { retry_after: 900 }
        );
        let tsv = y
            .direct_poll_report("tok", &r, 3, Duration::ZERO)
            .await
            .unwrap();
        assert!(tsv.contains("72057594037927937\t10"));

        let pending = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/json/v501/reports"))
            .respond_with(ResponseTemplate::new(202).insert_header("retryIn", "60"))
            .mount(&pending)
            .await;
        assert_eq!(
            client(&pending.uri())
                .direct_poll_report("tok", &r, 2, Duration::ZERO)
                .await,
            Err(YandexError::ReportPending { retry_after: 60 })
        );
    }
}
