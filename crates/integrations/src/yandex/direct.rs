//! Yandex Direct API v5 (legacy `directPrincipal`, `discoverDirectProject`, the report reads): the advertiser
//! behind the token, its campaigns and the TSV reports. Reports answer 201/202 while Direct builds them; polling
//! them is a background job ([`Yandex::direct_poll_report`]), never a user request. Ids are int64 and stay strings.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use guru_domain::direct_strategy::DirectCampaignStrategies;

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Campaign {
    pub id: String,
    pub name: String,
    pub state: String,
    pub status: String,
    pub kind: String,
    #[serde(default)]
    pub strategies: DirectCampaignStrategies,
    /// Serving placements explicitly identified in campaign settings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub placements: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_placements: Option<guru_domain::direct_gallery::DirectSearchPlacements>,
}

#[derive(Debug)]
pub struct CampaignTracking {
    pub id: String,
    pub counters: Option<Vec<String>>,
    pub goal: Option<String>,
}

fn tracking(row: &Value, id: String) -> CampaignTracking {
    let settings = match row["Type"].as_str() {
        Some("TEXT_CAMPAIGN") => &row["TextCampaign"],
        Some("UNIFIED_CAMPAIGN") => &row["UnifiedCampaign"],
        Some("CPM_BANNER_CAMPAIGN") => &row["CpmBannerCampaign"],
        _ => &Value::Null,
    };
    let counters = settings["CounterIds"]["Items"]
        .as_array()
        .and_then(|items| items.iter().map(positive_id).collect::<Option<Vec<_>>>());
    let goal = settings["PackageBiddingStrategy"]
        .is_null()
        .then(|| campaign_goal(&settings["BiddingStrategy"]))
        .flatten();
    CampaignTracking { id, counters, goal }
}

fn positive_id(value: &Value) -> Option<String> {
    value.as_u64().filter(|id| *id > 0).map(|id| id.to_string())
}

/// Read only an explicit goal of the active bidding strategies. PriorityGoals and
/// package/multi-goal strategies do not establish a single campaign goal.
fn campaign_goal(strategy: &Value) -> Option<String> {
    let mut goal = None;
    for placement in ["Search", "Network"] {
        let settings = &strategy[placement];
        let field = match settings["BiddingStrategyType"].as_str()? {
            "SERVING_OFF" => continue,
            "AVERAGE_CPA" => "AverageCpa",
            "AVERAGE_CRR" => "AverageCrr",
            "WB_MAXIMUM_CONVERSION_RATE" => "WbMaximumConversionRate",
            "PAY_FOR_CONVERSION" => "PayForConversion",
            "PAY_FOR_CONVERSION_CRR" => "PayForConversionCrr",
            _ => return None,
        };
        let id = positive_id(&settings[field]["GoalId"])?;
        if goal.as_ref().is_some_and(|current| current != &id) {
            return None;
        }
        goal = Some(id);
    }
    goal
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
    /// Only these campaigns (`CampaignId IN`, plus `ClientLogin EQUALS` for a managed advertiser); empty: all.
    pub campaigns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportOutcome {
    Ready(String),
    /// Direct is building the report; ask again after this many seconds (30…900).
    Pending {
        retry_after: u64,
    },
}

/// The report `SelectionCriteria`: the dates, and the campaign filter of the passport (legacy `dateFilter`).
fn selection(r: &ReportRequest) -> serde_json::Value {
    let mut filter = Vec::new();
    if !r.campaigns.is_empty() {
        filter.push(json!({"Field": "CampaignId", "Operator": "IN", "Values": r.campaigns}));
        if let Some(l) = r.client_login.as_deref() {
            filter.push(json!({"Field": "ClientLogin", "Operator": "EQUALS", "Values": [l]}));
        }
    }
    let mut v = json!({"DateFrom": r.date_from, "DateTo": r.date_to});
    if !filter.is_empty() {
        v["Filter"] = serde_json::Value::Array(filter);
    }
    v
}

/// Direct error codes (legacy `authorizedRead`): 53 → the grant is gone; 54, 58, 3000, 3001 → no API access;
/// 513 → the advertiser is outside this account; 152, 506 → limits.
pub fn map_error(raw: &Raw) -> YandexError {
    let code = raw.value()["error"]["error_code"].as_i64().or_else(|| {
        raw.value()["error"]["error_code"]
            .as_str()
            .and_then(|s| s.parse().ok())
    });
    tracing::warn!(provider = "direct", status = raw.status, error_code = ?code, "yandex api error");
    match (raw.status, code) {
        (401, _) | (_, Some(53)) => YandexError::AuthorizationRevoked,
        (403, _) | (_, Some(54 | 58 | 3000 | 3001)) => YandexError::DirectAccessRequired,
        (_, Some(513)) => YandexError::AdvertiserOutsideAccount,
        (429, _) | (_, Some(152 | 506)) => YandexError::RateLimit {
            retry_after: raw.retry_after.clamp(60, 3600),
        },
        (_, Some(1000)) => YandexError::ApiUnavailable,
        (_, Some(4000..=4006 | 8000 | 8312)) => YandexError::DirectRequestRejected,
        (400, _) if raw.retry_after > 0 => YandexError::RateLimit {
            retry_after: raw.retry_after.clamp(60, 3600),
        },
        (400, _) => YandexError::DirectRequestRejected,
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
    #[serde(rename = "TextCampaign", default)]
    text_campaign: Value,
    #[serde(rename = "UnifiedCampaign", default)]
    unified_campaign: Value,
}

fn campaign(c: CampaignRow) -> Campaign {
    let settings = match c.kind.as_deref() {
        Some("TEXT_CAMPAIGN") => &c.text_campaign,
        Some("UNIFIED_CAMPAIGN") => &c.unified_campaign,
        _ => &Value::Null,
    };
    let search_placements = if c.kind.as_deref() == Some("UNIFIED_CAMPAIGN") {
        let package = &settings["PackageBiddingStrategy"];
        let (places, search_field) = if package.is_object() {
            (&package["Platforms"], "SearchResult")
        } else {
            (
                &settings["BiddingStrategy"]["Search"]["PlacementTypes"],
                "SearchResults",
            )
        };
        let yes_no = |key| match places[key].as_str() {
            Some("YES") => Some(true),
            Some("NO") => Some(false),
            _ => None,
        };
        let search_results = yes_no(search_field);
        let product_gallery = yes_no("ProductGallery");
        (search_results.is_some() || product_gallery.is_some()).then_some(
            guru_domain::direct_gallery::DirectSearchPlacements {
                search_results,
                product_gallery,
            },
        )
    } else {
        None
    };
    let mut placements = Vec::new();
    let package = &settings["PackageBiddingStrategy"];
    if package.is_object() {
        let platforms = &package["Platforms"];
        if [
            "SearchResult",
            "ProductGallery",
            "DynamicPlaces",
            "SearchOrganizationList",
        ]
        .iter()
        .any(|field| platforms[field] == "YES")
        {
            placements.push("yandex_search".to_owned());
        }
        if platforms["Network"] == "YES" {
            placements.push("yandex_rsya".to_owned());
        }
    } else {
        let active = |name| {
            settings["BiddingStrategy"][name]["BiddingStrategyType"]
                .as_str()
                .is_some_and(|code| !matches!(code, "UNKNOWN" | "SERVING_OFF"))
        };
        if active("Search") {
            placements.push("yandex_search".to_owned());
        }
        if active("Network") {
            placements.push("yandex_rsya".to_owned());
        }
    }
    Campaign {
        id: c.id,
        name: bounded(c.name, 256),
        state: bounded(c.state, 40),
        status: bounded(c.status, 40),
        kind: bounded(c.kind, 64),
        strategies: strategy::strategies(settings),
        placements,
        search_placements,
    }
}

/// An int64 id as a string (number or string in the JSON).
fn id_of(v: &serde_json::Value) -> Option<String> {
    let s = match v {
        serde_json::Value::Number(n) if n.is_u64() => n.to_string(),
        serde_json::Value::String(s) => s.clone(),
        _ => return None,
    };
    (!s.is_empty() && s.len() <= 20 && s.bytes().all(|b| b.is_ascii_digit()) && !s.starts_with('0'))
        .then_some(s)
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

/// `campaigns`, `reports`, `changes` and `ads` go to API v501 (legacy `DIRECT_EXTENDED`): v5 does not return «Единая
/// перфоманс-кампания» (UNIFIED_CAMPAIGN), the default campaign type of new Direct accounts, nor its ads or reports.
/// `clients` with `Client-Login` (a managed advertiser) is v501 too; the token's own `clients` and `agencyclients`
/// stay on v5.
mod search_group;
mod strategy;

fn api_version(service: &str, client_login: Option<&str>) -> &'static str {
    match service {
        "campaigns" | "reports" | "changes" | "ads" | "adgroups" | "keywords" | "sitelinks"
        | "adextensions" => "v501",
        "clients" if client_login.is_some() => "v501",
        _ => "v5",
    }
}

/// Ad types whose `Href` is read for the ad-URL proof (legacy `DIRECT_HREF_TYPES`).
const HREF_TYPES: [&str; 7] = [
    "TextAd",
    "TextImageAd",
    "TextAdBuilderAd",
    "CpcVideoAdBuilderAd",
    "CpmBannerAdBuilderAd",
    "CpmVideoAdBuilderAd",
    "ResponsiveAd",
];

const CLIENT_FIELDS: [&str; 5] = ["ClientId", "Login", "Currency", "Type", "Representatives"];

/// An ad of a campaign with its single link (empty when it has none or several).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdLink {
    pub id: String,
    pub campaign: String,
    pub group: String,
    pub href: String,
    pub title: Option<String>,
    pub text: Option<String>,
}

/// Int64 ids as JSON numbers (they fit `u64`).
fn id_json(ids: &[String]) -> Vec<serde_json::Value> {
    ids.iter()
        .filter_map(|i| i.parse::<u64>().ok())
        .map(serde_json::Value::from)
        .collect()
}

fn ad_text(row: &Value, responsive_list: &str, field: &str) -> Option<String> {
    use guru_domain::direct_ad_comparison::single;
    if let Some(responsive) = row["ResponsiveAd"].as_object() {
        let values = responsive.get(responsive_list)?.as_array()?;
        let texts = values
            .iter()
            .map(|value| value[field].as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()?;
        return single(texts);
    }
    single(
        ["TextAd", "DynamicTextAd"]
            .iter()
            .filter_map(|kind| row[*kind][field].as_str().map(str::to_owned)),
    )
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
                &format!("/json/{}/{service}", api_version(service, client_login)),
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

    /// `Clients.get` with `Client-Login`: the advertiser that invited this login to manage it (legacy `directDiscover`
    /// managed path). It must answer for exactly that login, be another client and not an agency.
    pub async fn direct_managed_client(
        &self,
        token: &str,
        own_client_id: &str,
        login: &str,
    ) -> YandexResult<Advertiser> {
        let r = self
            .direct_call(
                token,
                "clients",
                json!({ "FieldNames": CLIENT_FIELDS }),
                Some(login),
            )
            .await
            .map_err(|e| match e {
                YandexError::AdvertiserOutsideAccount | YandexError::DirectAccessRequired => {
                    YandexError::AdvertiserNotDelegated
                }
                e => e,
            })?;
        let mut rows: Vec<ClientRow> =
            serde_json::from_value(r["Clients"].clone()).map_err(|_| YandexError::ApiSchema)?;
        if rows.len() != 1 {
            return Err(YandexError::AdvertiserNotDelegated);
        }
        let client = advertiser(rows.remove(0))?;
        if client.login != login || client.client_id == own_client_id || client.role == "AGENCY" {
            return Err(YandexError::AdvertiserNotDelegated);
        }
        Ok(client)
    }

    /// `AgencyClients.get`: the sub-client named by login or ClientId (at most 4 pages of 100; legacy
    /// `directDiscover` agency path). `None` when the agency has no such sub-client.
    pub async fn direct_agency_client(
        &self,
        token: &str,
        account: &str,
    ) -> YandexResult<Option<Advertiser>> {
        let numeric = account.bytes().all(|b| b.is_ascii_digit());
        let criteria = if numeric {
            json!({})
        } else {
            json!({ "Logins": [account] })
        };
        let mut found: Vec<Advertiser> = Vec::new();
        let mut offset = 0u64;
        for page in 0..4 {
            let r = self
                .direct_call(
                    token,
                    "agencyclients",
                    json!({"SelectionCriteria": criteria, "FieldNames": CLIENT_FIELDS,
                           "Page": {"Limit": 100, "Offset": offset}}),
                    None,
                )
                .await?;
            let rows: Vec<ClientRow> =
                serde_json::from_value(r["Clients"].clone()).map_err(|_| YandexError::ApiSchema)?;
            for row in rows {
                let a = advertiser(row)?;
                if a.role == "SUBCLIENT"
                    && (a.client_id == account || a.login == account)
                    && !found.iter().any(|f| f.client_id == a.client_id)
                {
                    found.push(a);
                }
            }
            if r["LimitedBy"].is_null() {
                break;
            }
            match r["LimitedBy"].as_u64() {
                Some(next) if next > offset && page < 3 => offset = next,
                _ => return Err(YandexError::InventoryPartial),
            }
        }
        Ok(if found.len() == 1 { found.pop() } else { None })
    }

    /// The ads of the campaigns with their links (`Ads.get` v501, 10 campaigns per request, at most 4 pages of
    /// 250; legacy `directProjectAds`).
    pub async fn direct_ads(
        &self,
        token: &str,
        campaign_ids: &[String],
        client_login: Option<&str>,
    ) -> YandexResult<Vec<AdLink>> {
        let mut out: Vec<AdLink> = Vec::new();
        for members in campaign_ids.chunks(10) {
            let mut offset = 0u64;
            for page in 0..4 {
                let mut params = json!({
                    "SelectionCriteria": {"CampaignIds": id_json(members)},
                    "FieldNames": ["Id", "CampaignId", "AdGroupId", "Type"],
                    "Page": {"Limit": 250, "Offset": offset}
                });
                for t in HREF_TYPES {
                    params[format!("{t}FieldNames")] = json!(["Href"]);
                }
                params["TextAdFieldNames"] = json!(["Href", "Title", "Text"]);
                params["DynamicTextAdFieldNames"] = json!(["Text"]);
                params["ResponsiveAdFieldNames"] = json!(["Href", "Titles", "Texts"]);
                let r = self.direct_call(token, "ads", params, client_login).await?;
                let rows = r["Ads"].as_array().ok_or(YandexError::ApiSchema)?;
                for row in rows {
                    let id = id_of(&row["Id"]).ok_or(YandexError::ApiSchema)?;
                    let campaign = id_of(&row["CampaignId"]).ok_or(YandexError::ApiSchema)?;
                    let group = id_of(&row["AdGroupId"]).ok_or(YandexError::ApiSchema)?;
                    if !members.contains(&campaign) || out.iter().any(|a| a.id == id) {
                        return Err(YandexError::ApiSchema);
                    }
                    let mut hrefs: Vec<&str> = HREF_TYPES
                        .iter()
                        .filter_map(|t| row[*t]["Href"].as_str())
                        .filter(|h| !h.is_empty())
                        .collect();
                    hrefs.sort_unstable();
                    hrefs.dedup();
                    let href = match hrefs.as_slice() {
                        [one] => (*one).to_owned(),
                        _ => String::new(),
                    };
                    out.push(AdLink {
                        id,
                        campaign,
                        group,
                        href,
                        title: ad_text(row, "Titles", "Title"),
                        text: ad_text(row, "Texts", "Text"),
                    });
                }
                if r["LimitedBy"].is_null() {
                    break;
                }
                match r["LimitedBy"].as_u64() {
                    Some(next) if next > offset && page < 3 => offset = next,
                    _ => return Err(YandexError::InventoryPartial),
                }
            }
        }
        Ok(out)
    }

    /// The named campaigns (`Campaigns.get` v501 by ids); only the ones this account can see come back.
    pub async fn direct_campaigns_by_ids(
        &self,
        token: &str,
        ids: &[String],
        client_login: Option<&str>,
    ) -> YandexResult<Vec<Campaign>> {
        let r = self
            .direct_call(
                token,
                "campaigns",
                json!({"SelectionCriteria": {"Ids": id_json(ids)},
                       "FieldNames": ["Id", "Name", "State", "Status", "Type"],
                       "TextCampaignFieldNames": ["BiddingStrategy", "PackageBiddingStrategy"],
                       "UnifiedCampaignFieldNames": ["BiddingStrategy", "PackageBiddingStrategy"],
                       "UnifiedCampaignSearchStrategyPlacementTypesFieldNames": ["SearchResults", "ProductGallery"],
                       "UnifiedCampaignPackageBiddingStrategyPlatformsFieldNames": ["SearchResult", "ProductGallery", "DynamicPlaces", "SearchOrganizationList", "Network"]}),
                client_login,
            )
            .await?;
        let rows: Vec<CampaignRow> =
            serde_json::from_value(r["Campaigns"].clone()).map_err(|_| YandexError::ApiSchema)?;
        let mut out: Vec<Campaign> = Vec::new();
        for c in rows {
            if !ids.contains(&c.id) || out.iter().any(|o| o.id == c.id) {
                return Err(YandexError::ApiSchema);
            }
            out.push(campaign(c));
        }
        Ok(out)
    }

    /// Metrika counters and the explicit goal of previously verified campaign IDs.
    pub async fn direct_campaign_tracking(
        &self,
        token: &str,
        ids: &[String],
        client_login: Option<&str>,
    ) -> YandexResult<Vec<CampaignTracking>> {
        let requested = id_json(ids);
        if requested.is_empty() || requested.len() != ids.len() {
            return Err(YandexError::ApiSchema);
        }
        let result = self.direct_call(
            token,
            "campaigns",
            json!({
                "SelectionCriteria": {"Ids": requested},
                "FieldNames": ["Id", "Type"],
                "UnifiedCampaignFieldNames": ["CounterIds", "BiddingStrategy", "PackageBiddingStrategy"],
                "TextCampaignFieldNames": ["CounterIds", "BiddingStrategy", "PackageBiddingStrategy"],
                "CpmBannerCampaignFieldNames": ["CounterIds"],
            }),
            client_login,
        ).await?;
        let rows = result["Campaigns"]
            .as_array()
            .ok_or(YandexError::ApiSchema)?;
        let mut seen = std::collections::BTreeSet::new();
        rows.iter()
            .map(|row| {
                let id = positive_id(&row["Id"]).ok_or(YandexError::ApiSchema)?;
                if !ids.contains(&id) || !seen.insert(id.clone()) {
                    return Err(YandexError::ApiSchema);
                }
                Ok(tracking(row, id))
            })
            .collect()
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
                       "TextCampaignFieldNames": ["BiddingStrategy", "PackageBiddingStrategy"],
                       "UnifiedCampaignFieldNames": ["BiddingStrategy", "PackageBiddingStrategy"],
                       "UnifiedCampaignSearchStrategyPlacementTypesFieldNames": ["SearchResults", "ProductGallery"],
                       "UnifiedCampaignPackageBiddingStrategyPlatformsFieldNames": ["SearchResult", "ProductGallery", "DynamicPlaces", "SearchOrganizationList", "Network"],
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
                Ok(campaign(c))
            })
            .collect()
    }

    /// Asks for a report once: 200 → the TSV, 201/202 → pending with `retryIn`.
    pub async fn direct_report(
        &self,
        token: &str,
        r: &ReportRequest,
    ) -> YandexResult<ReportOutcome> {
        self.direct_report_with_goal(token, r, None).await
    }

    pub async fn direct_report_with_goal(
        &self,
        token: &str,
        r: &ReportRequest,
        goal: Option<&str>,
    ) -> YandexResult<ReportOutcome> {
        self.direct_report_request(token, r, goal, None).await
    }

    /// Retrieve a bounded page of a main report, ordered by all grouping fields.
    pub async fn direct_report_page(
        &self,
        token: &str,
        r: &ReportRequest,
        kind: guru_domain::evaluation_api::DirectApiReport,
        offset: usize,
        limit: usize,
    ) -> YandexResult<ReportOutcome> {
        self.direct_report_request(token, r, None, Some((kind, offset, limit)))
            .await
    }

    async fn direct_report_request(
        &self,
        token: &str,
        r: &ReportRequest,
        goal: Option<&str>,
        page: Option<(guru_domain::evaluation_api::DirectApiReport, usize, usize)>,
    ) -> YandexResult<ReportOutcome> {
        let mut params = json!({
            "SelectionCriteria": selection(r),
            "FieldNames": r.fields,
            "ReportName": r.name,
            "ReportType": r.report_type,
            "DateRangeType": "CUSTOM_DATE",
            "Format": "TSV",
            "IncludeVAT": guru_domain::evaluation_api::DIRECT_REPORT_INCLUDE_VAT
        });
        if let Some((kind, offset, limit)) = page {
            use guru_domain::evaluation_api::DirectApiReport;
            let fields: &[&str] = match kind {
                DirectApiReport::Perf => &["CampaignId", "AdGroupId", "AdId", "AdNetworkType"],
                DirectApiReport::Queries => &["CampaignId", "AdGroupId", "Query"],
            };
            params["Page"] = json!({"Limit": limit, "Offset": offset});
            params["OrderBy"] = json!(
                fields
                    .iter()
                    .map(|field| json!({"Field": field}))
                    .collect::<Vec<_>>()
            );
        }
        if let Some(goal) = goal {
            params["Goals"] = json!([goal]);
            params["AttributionModels"] = json!([guru_domain::direct_goal_report::ATTRIBUTION]);
        }
        let mut req = self
            .http()
            .post(self.url(
                Provider::Direct,
                &format!(
                    "/json/{}/reports",
                    api_version("reports", r.client_login.as_deref())
                ),
            ))
            .header("Authorization", format!("Bearer {token}"))
            .header("Accept-Language", "en")
            .header(
                "processingMode",
                if r.report_type == "SEARCH_QUERY_PERFORMANCE_REPORT" {
                    "offline"
                } else {
                    "auto"
                },
            )
            .header("returnMoneyInMicros", "false")
            .header("skipReportHeader", "true")
            .header("skipReportSummary", "true")
            .json(&json!({"params": params}));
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
    #[test]
    fn product_gallery_placement_reports_explicit_selection_for_standard_and_package_strategies() {
        let read = |campaign_settings| {
            let raw = serde_json::json!({"Id": 10, "Type": "UNIFIED_CAMPAIGN", "UnifiedCampaign": campaign_settings});
            let row = serde_json::from_value::<super::CampaignRow>(raw).unwrap();
            super::campaign(row).search_placements
        };
        let settings = serde_json::json!({"BiddingStrategy":{"Search":{"PlacementTypes":{
            "SearchResults":"YES","ProductGallery":"NO"
        }}}});
        let ordinary = read(settings.clone()).unwrap();
        assert_eq!(ordinary.search_results, Some(true));
        assert_eq!(ordinary.product_gallery, Some(false));

        let mut package = settings;
        package["PackageBiddingStrategy"] = serde_json::json!({"StrategyId":3,"Platforms":{
            "SearchResult":"NO","ProductGallery":"YES"
        }});
        let package = read(package).unwrap();
        assert_eq!(package.search_results, Some(false));
        assert_eq!(package.product_gallery, Some(true));
        assert_eq!(read(serde_json::json!({})), None);
    }

    use super::super::test_support::client;
    use super::*;
    use wiremock::matchers::{body_partial_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn tracking_requires_one_explicit_goal_across_active_strategies() {
        let mut row = json!({
            "Type":"UNIFIED_CAMPAIGN",
            "UnifiedCampaign":{
                "CounterIds":{"Items":[125]},
                "PriorityGoals":{"Items":[{"GoalId":99}]},
                "BiddingStrategy":{
                    "Search":{"BiddingStrategyType":"AVERAGE_CPA","AverageCpa":{"GoalId":10}},
                    "Network":{"BiddingStrategyType":"SERVING_OFF"}
                }
            }
        });
        let evidence = tracking(&row, "72".into());
        assert_eq!(evidence.counters, Some(vec!["125".into()]));
        assert_eq!(evidence.goal.as_deref(), Some("10"));
        row["UnifiedCampaign"]["BiddingStrategy"]["Network"] =
            json!({"BiddingStrategyType":"AVERAGE_CPA","AverageCpa":{"GoalId":11}});
        assert_eq!(tracking(&row, "72".into()).goal, None);
        row["UnifiedCampaign"]["BiddingStrategy"]["Search"] =
            json!({"BiddingStrategyType":"WB_MAXIMUM_CLICKS"});
        assert_eq!(tracking(&row, "72".into()).goal, None);
        row["UnifiedCampaign"]["CounterIds"] = json!({"Items":[125,"invalid"]});
        assert_eq!(tracking(&row, "72".into()).counters, None);
    }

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
    async fn agency_sub_client_and_ad_links() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/json/v5/agencyclients"))
            .and(body_partial_json(
                json!({"params": {"SelectionCriteria": {"Logins": ["sub-one"]}}}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{"result":{"Clients":[{"ClientId":5,"Login":"sub-one","Currency":"RUB","Type":"SUBCLIENT"}]}}"#,
            ))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/json/v501/ads"))
            .and(header("Client-Login", "sub-one"))
            .and(body_partial_json(
                json!({"params": {"SelectionCriteria": {"CampaignIds": [71]}}}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{"result":{"Ads":[
                    {"Id":1,"CampaignId":71,"AdGroupId":5,"TextAd":{"Href":"https://shop.ru/a"}},
                    {"Id":2,"CampaignId":71,"AdGroupId":5,"TextAd":{"Href":"https://shop.ru/a"},
                     "ResponsiveAd":{"Href":"https://shop.ru/b"}}]}}"#,
            ))
            .mount(&server)
            .await;
        let y = client(&server.uri());
        let sub = y
            .direct_agency_client("tok", "sub-one")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            (sub.client_id.as_str(), sub.role.as_str()),
            ("5", "SUBCLIENT")
        );
        let ads = y
            .direct_ads("tok", &["71".into()], Some("sub-one"))
            .await
            .unwrap();
        assert_eq!(ads[0].href, "https://shop.ru/a");
        assert_eq!(ads[1].href, "", "two different links prove nothing");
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
            (
                400,
                r#"{"error":{"error_code":4001}}"#,
                YandexError::DirectRequestRejected,
            ),
            (
                400,
                r#"{"error":{"error_code":8000}}"#,
                YandexError::DirectRequestRejected,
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
            campaigns: Vec::new(),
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

    #[tokio::test]
    async fn passport_campaign_report_filters_project_campaigns() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/json/v501/reports"))
            .and(header("Client-Login", "shop"))
            .and(body_partial_json(json!({"params": {"SelectionCriteria": {
                "DateFrom": "2026-03-11", "DateTo": "2026-03-19",
                "Filter": [{"Field": "CampaignId", "Operator": "IN", "Values": ["11"]},
                           {"Field": "ClientLogin", "Operator": "EQUALS", "Values": ["shop"]}]}}})))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                "CampaignId\tImpressions\tClicks\tCost\tClientLogin\n11\t10\t1\t5\tshop\n",
            ))
            .mount(&server)
            .await;
        let r = ReportRequest {
            name: "GURU_C_test".into(),
            report_type: "CAMPAIGN_PERFORMANCE_REPORT".into(),
            fields: ["CampaignId", "Impressions", "Clicks", "Cost", "ClientLogin"]
                .map(String::from)
                .to_vec(),
            date_from: "2026-03-11".into(),
            date_to: "2026-03-19".into(),
            client_login: Some("shop".into()),
            campaigns: vec!["11".into()],
        };
        assert!(matches!(
            client(&server.uri()).direct_report("tok", &r).await.unwrap(),
            ReportOutcome::Ready(t) if t.contains("11\t10\t1\t5")
        ));
    }
}
