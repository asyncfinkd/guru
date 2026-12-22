//! Direct landing confirmations and attributed detail on an existing Gate 4 registry entry.

use std::collections::{BTreeMap, BTreeSet};

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::evaluation::{CampaignRow, EvaluationData, ImportRow};
use guru_db::evaluation_landings::{self as db, Confirmation};
use guru_domain::evaluation_import::{Meta, Metric, Metrics, Record};
use guru_domain::evaluation_tools::Tool;
use guru_domain::platform::Platform;
use guru_domain::yandex::{ConnectionState, Source};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/evaluation/registry/{campaign_id}/landings",
            get(get_campaign_landings).put(confirm_campaign_landing),
        )
        .route(
            "/projects/{id}/evaluation/direct-report/{report_id}",
            get(get_exact_direct_report),
        )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvalLandingLevel {
    Campaign,
    Group,
    Ad,
}

impl EvalLandingLevel {
    fn key(self) -> &'static str {
        match self {
            Self::Campaign => "campaign",
            Self::Group => "group",
            Self::Ad => "ad",
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct EvalLandingPage {
    pub key: String,
    pub name: String,
    pub url: String,
    pub product_id: Option<Uuid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalLandingConfirmation {
    pub id: Uuid,
    pub page_key: String,
    pub page_url: String,
    pub product_id: Option<Uuid>,
    pub confirmed_at: DateTime<Utc>,
    pub effective_from: Option<NaiveDate>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalLandingTarget {
    pub level: EvalLandingLevel,
    pub id: String,
    pub group_id: String,
    pub source_urls: Vec<String>,
    /// A unique project page with the same destination.
    pub suggested_page: Option<String>,
    pub confirmed: Option<EvalLandingConfirmation>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalLandingResult {
    #[serde(skip)]
    pub(super) incomplete: BTreeSet<Metric>,
    #[serde(skip)]
    pub(super) complete_scope: bool,
    #[serde(skip)]
    pub(super) page_key: Option<String>,
    pub report_id: Uuid,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub source: String,
    pub page_url: String,
    pub product_id: Option<Uuid>,
    pub currency: String,
    pub impressions: Option<Decimal>,
    pub clicks: Option<Decimal>,
    pub spend: Option<Decimal>,
    pub conversions: Option<Decimal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalCampaignLandings {
    pub account_id: String,
    pub external_id: String,
    pub placement: Tool,
    pub pages: Vec<EvalLandingPage>,
    pub targets: Vec<EvalLandingTarget>,
    pub results: Vec<EvalLandingResult>,
}

/// A saved Direct import and its exact, confirmed page slice. Its identity is
/// distinct from the current campaign observation and the commercial cohort.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalExactDirectReport {
    pub report_id: Uuid,
    pub campaign_id: Uuid,
    pub campaign_name: String,
    pub external_id: String,
    pub account_id: String,
    pub placement: Tool,
    pub page: EvalLandingPage,
    pub created_at: DateTime<Utc>,
    pub from_api: bool,
    pub historical: bool,
    pub complete_scope: bool,
    pub vat: String,
    pub attribution: String,
    pub time_zone: String,
    pub coverage: String,
    pub result: EvalLandingResult,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct EvalExactDirectReportQuery {
    pub campaign_id: Uuid,
    pub product_id: Option<Uuid>,
    pub placement: Tool,
    pub page_key: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
}

#[utoipa::path(get, path = "/api/projects/{id}/evaluation/direct-report/{report_id}", tag = "evaluation",
    params(("id" = Uuid, Path), ("report_id" = Uuid, Path), EvalExactDirectReportQuery),
    responses((status = 200, body = EvalExactDirectReport), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_exact_direct_report(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, report_id)): Path<(Uuid, Uuid)>,
    Query(query): Query<EvalExactDirectReportQuery>,
) -> ApiResult<Json<EvalExactDirectReport>> {
    require_project(&state, &user, project).await?;
    let placement = placement_key(query.placement)?;
    let disabled = super::marketing::disabled_for_project(&state, &user, project).await?;
    if !guru_domain::evaluation_tools::visible(query.placement, &disabled) {
        return Err(ApiError::NotFound);
    }
    let page = pages(&state, &user, project)
        .await?
        .into_iter()
        .find(|page| page.key == query.page_key && page.product_id == query.product_id)
        .ok_or(ApiError::NotFound)?;
    let mut data = guru_db::evaluation::load_direct_landings(
        &state.pool,
        user.id,
        project,
        &[query.campaign_id],
    )
    .await?;
    let import = data
        .imports
        .iter()
        .find(|row| {
            row.id == report_id
                && row.tool.as_deref() == Some(placement)
                && matches!(row.status.as_str(), "imported" | "updated" | "superseded")
        })
        .ok_or(ApiError::NotFound)?;
    if import.status == "superseded" {
        data.records.extend(
            guru_db::evaluation_plans::import_records(&state.pool, user.id, project, &[report_id])
                .await?,
        );
    }
    let source = Sources::for_report(&data, query.campaign_id, placement, Some(report_id))?;
    let report = source.reports.first().ok_or(ApiError::NotFound)?;
    let history = db::placement_history(&state.pool, project, placement).await?;
    let confirmations = history.get(&query.campaign_id).ok_or(ApiError::NotFound)?;
    let mut result = results_by_report(&source.reports, confirmations)
        .into_iter()
        .find(|row| {
            row.report_id == report_id
                && row.product_id == page.product_id
                && row.page_url == page.url
                && row.product_id.map_or_else(
                    || row.page_key.clone().unwrap_or_default(),
                    |id| format!("product:{id}"),
                ) == page.key
                && row.period_start == query.period_start
                && row.period_end == query.period_end
        })
        .ok_or(ApiError::NotFound)?;
    for (metric, value) in [
        (Metric::Impressions, &mut result.impressions),
        (Metric::Clicks, &mut result.clicks),
        (Metric::Spend, &mut result.spend),
        (Metric::Conversions, &mut result.conversions),
    ] {
        if result.incomplete.contains(&metric) {
            *value = None;
        }
    }
    Ok(Json(EvalExactDirectReport {
        report_id,
        campaign_id: source.campaign.id,
        campaign_name: source.campaign.name.clone(),
        external_id: source.campaign.external_id.clone(),
        account_id: source.campaign.account_id.clone(),
        placement: query.placement,
        page,
        created_at: report.import.created_at,
        from_api: report.import.source == "api",
        historical: report.import.status == "superseded",
        complete_scope: result.complete_scope,
        vat: report.meta.vat.clone(),
        attribution: report.meta.attribution.clone(),
        time_zone: report.meta.time_zone.clone(),
        coverage: report.meta.coverage.clone(),
        result,
    }))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct EvalLandingQuery {
    pub placement: Tool,
    pub from_direct: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EvalLandingInput {
    pub level: EvalLandingLevel,
    pub entity_id: String,
    pub page_key: String,
    /// The reviewer verified that the whole campaign or group leads to this page.
    pub same_destination: Option<bool>,
    /// The actual destination the user verified in Direct if the report supplied no URL.
    pub checked_url: Option<String>,
}

fn placement_key(placement: Tool) -> ApiResult<&'static str> {
    match placement {
        Tool::YandexSearch => Ok("yandex_search"),
        Tool::YandexRsya => Ok("yandex_rsya"),
        _ => Err(ApiError::NotFound),
    }
}

/// Compare complete HTTP URLs. Keep functional query parameters and discard only known tracking parameters.
pub(super) fn destination(value: &str) -> Option<String> {
    let mut url = Url::parse(value.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let params: Vec<_> = url
        .query_pairs()
        .filter(|(k, _)| {
            let k = k.to_ascii_lowercase();
            !k.starts_with("utm_") && k != "yclid"
        })
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    url.set_fragment(None);
    url.set_query(None);
    if !params.is_empty() {
        url.query_pairs_mut().extend_pairs(params);
    }
    Some(url.into())
}

fn row_urls(record: &Record) -> impl Iterator<Item = String> + '_ {
    record.dimensions.iter().filter_map(|(key, value)| {
        let header = key.to_lowercase().replace(['_', '-'], " ");
        matches!(
            header.trim(),
            "landing page"
                | "landing page url"
                | "landing url"
                | "click url"
                | "destination url"
                | "посадочная страница"
                | "посадочная"
                | "ссылка объявления"
                | "ссылка"
                | "href"
                | "url"
        )
        .then(|| destination(value))
        .flatten()
    })
}

#[derive(Default)]
struct Evidence {
    group_id: String,
    urls: BTreeSet<String>,
}

pub(super) struct ReportRows<'a> {
    pub(super) import: &'a ImportRow,
    pub(super) meta: Meta,
    pub(super) records: Vec<Record>,
}

pub(super) struct Sources<'a> {
    campaign: &'a CampaignRow,
    pub(super) reports: Vec<ReportRows<'a>>,
    evidence: BTreeMap<(EvalLandingLevel, String), Evidence>,
}

impl<'a> Sources<'a> {
    fn build(data: &'a EvaluationData, id: Uuid, placement: &str) -> ApiResult<Self> {
        Self::for_report(data, id, placement, None)
    }

    pub(super) fn for_report(
        data: &'a EvaluationData,
        id: Uuid,
        placement: &str,
        report_id: Option<Uuid>,
    ) -> ApiResult<Self> {
        Self::report_versions(data, id, placement, report_id, false)
    }

    /// For an explicitly requested display of report versions; callers must
    /// supply stored superseded rows. Canonical report callers keep their
    /// original active-version policy.
    pub(super) fn all_report_variants(
        data: &'a EvaluationData,
        id: Uuid,
        placement: &str,
    ) -> ApiResult<Self> {
        Self::report_versions(data, id, placement, None, true)
    }

    fn report_versions(
        data: &'a EvaluationData,
        id: Uuid,
        placement: &str,
        report_id: Option<Uuid>,
        include_superseded: bool,
    ) -> ApiResult<Self> {
        let campaign = data
            .campaigns
            .iter()
            .find(|c| c.id == id && c.family == "yandex_direct" && !c.account_id.is_empty())
            .ok_or(ApiError::NotFound)?;
        let mut reports: BTreeMap<Uuid, ReportRows<'_>> = data
            .imports
            .iter()
            .filter(|i| {
                i.tool.as_deref() == Some(placement)
                    && report_id.map_or(include_superseded || i.status != "superseded", |id| {
                        i.id == id
                    })
            })
            .filter(|i| {
                matches!(i.report_type.as_deref(), Some("perf" | "search_placement"))
                    && i.direct
                        .as_ref()
                        .and_then(|d| d.0.get("kind"))
                        .and_then(|k| k.as_str())
                        != Some("summary")
            })
            .filter_map(|i| {
                let meta: Meta =
                    serde_json::from_value(i.meta.0.get("meta").unwrap_or(&i.meta.0).clone())
                        .ok()?;
                (meta.confirmed && meta.account_id == campaign.account_id).then_some((
                    i.id,
                    ReportRows {
                        import: i,
                        meta,
                        records: Vec::new(),
                    },
                ))
            })
            .collect();
        for row in data.records.iter().filter(|r| r.campaign_id == id) {
            if let Some(report) = reports.get_mut(&row.import_id)
                && let Ok(record) = serde_json::from_value(row.record.0.clone())
            {
                report.records.push(record);
            }
        }
        let mut reports: Vec<_> = reports
            .into_values()
            .filter(|r| !r.records.is_empty())
            .collect();
        reports.sort_by_key(|r| std::cmp::Reverse((r.import.created_at, r.import.id)));
        let inventory_placement = campaign.direct_inventory.as_ref().is_some_and(|inventory| {
            inventory
                .0
                .placements
                .iter()
                .any(|candidate| candidate == placement)
        });
        if campaign.inventory_only && !inventory_placement {
            return Err(ApiError::NotFound);
        }
        if campaign.tool != placement
            && !inventory_placement
            && reports.is_empty()
            && !data.snapshots.iter().any(|s| {
                s.campaign_id == id
                    && data
                        .imports
                        .iter()
                        .any(|i| i.id == s.import_id && i.tool.as_deref() == Some(placement))
            })
        {
            return Err(ApiError::NotFound);
        }
        let mut evidence = BTreeMap::<_, Evidence>::new();
        evidence.insert(
            (EvalLandingLevel::Campaign, String::new()),
            Evidence::default(),
        );
        let mut current_urls = BTreeSet::new();
        for report in &reports {
            let mut observed = BTreeMap::<_, Evidence>::new();
            for record in &report.records {
                let urls: Vec<_> = row_urls(record).collect();
                for (level, id) in [
                    (EvalLandingLevel::Campaign, ""),
                    (EvalLandingLevel::Group, record.group_id.as_str()),
                    (EvalLandingLevel::Ad, record.ad_id.as_str()),
                ] {
                    if level != EvalLandingLevel::Campaign && id.is_empty() {
                        continue;
                    }
                    let e = observed.entry((level, id.to_owned())).or_default();
                    if level == EvalLandingLevel::Ad {
                        e.group_id.clone_from(&record.group_id);
                    }
                    e.urls.extend(urls.iter().cloned());
                }
            }
            for (key, e) in observed {
                let existing = evidence.entry(key.clone()).or_default();
                if existing.group_id.is_empty() {
                    existing.group_id = e.group_id;
                }
                if !e.urls.is_empty() && current_urls.insert(key) {
                    existing.urls = e.urls;
                }
            }
        }
        // A report for one group must not hide a second destination recorded on another known ad.
        let known: Vec<_> = evidence
            .iter()
            .filter(|((level, _), _)| *level != EvalLandingLevel::Campaign)
            .map(|(_, e)| (e.group_id.clone(), e.urls.clone()))
            .collect();
        for (group, urls) in known {
            evidence
                .entry((EvalLandingLevel::Campaign, String::new()))
                .or_default()
                .urls
                .extend(urls.iter().cloned());
            if !group.is_empty() {
                evidence
                    .entry((EvalLandingLevel::Group, group))
                    .or_default()
                    .urls
                    .extend(urls);
            }
        }
        Ok(Self {
            campaign,
            reports,
            evidence,
        })
    }
}

/// Only inspect a campaign proven for the project's connected advertiser.
pub(super) async fn direct_inventory(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    campaign: &CampaignRow,
    placement: &str,
) -> ApiResult<Vec<guru_integrations::yandex::direct::AdLink>> {
    let source = crate::routes::yandex::reload_view(state, user, project, Source::Direct).await?;
    let resource = source.resource.filter(|resource| {
        source.state == ConnectionState::Connected
            && (resource.owner.eq_ignore_ascii_case(&campaign.account_id) || resource.id == campaign.account_id)
            && resource.campaigns.contains(&campaign.external_id)
    }).ok_or_else(|| ApiError::validation("account", "Для этого кабинета и кампании нет подтверждённого доступа. Сверьте ссылку в Директе вручную."))?;
    let account = guru_db::oauth_accounts::get(&state.pool, user.id, project, Source::Direct.key())
        .await?
        .ok_or(ApiError::NotFound)?;
    if account.resource_id.as_deref() != Some(&resource.id)
        || account.resource_target.as_deref() != Some(resource.site.as_str())
        || account.resource_client_login.as_deref().unwrap_or_default() != resource.client_login
        || !account.resource_campaigns.contains(&campaign.external_id)
    {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    let ids = [campaign.external_id.clone()];
    let client = (!resource.client_login.is_empty()).then_some(resource.client_login.as_str());
    let yandex = &state.integrations.yandex;
    if campaign.direct_inventory.is_some() {
        let campaigns = crate::routes::yandex::with_token(state, &account, |token| {
            let ids = &ids;
            async move { yandex.direct_campaigns_by_ids(&token, ids, client).await }
        })
        .await?;
        if !campaigns.iter().any(|current| {
            current.id == campaign.external_id
                && current.placements.iter().any(|value| value == placement)
        }) {
            return Err(ApiError::validation(
                "placement",
                "Кампания больше не подтверждена для этой площадки. Обновите кампании в паспорте.",
            ));
        }
    }
    crate::routes::yandex::with_token(state, &account, |token| {
        let ids = &ids;
        async move { yandex.direct_ads(&token, ids, client).await }
    })
    .await
}

async fn read_direct_evidence(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    sources: &mut Sources<'_>,
    placement: &str,
) -> ApiResult<()> {
    let ads = direct_inventory(state, user, project, sources.campaign, placement).await?;
    let mut observed = BTreeMap::<_, Evidence>::new();
    for ad in ads {
        let url = destination(&ad.href);
        for (level, id) in [
            (EvalLandingLevel::Campaign, ""),
            (EvalLandingLevel::Group, ad.group.as_str()),
            (EvalLandingLevel::Ad, ad.id.as_str()),
        ] {
            let item = observed.entry((level, id.to_owned())).or_default();
            item.urls.extend(url.iter().cloned());
            if level == EvalLandingLevel::Ad {
                item.group_id.clone_from(&ad.group);
            }
        }
    }
    for (key, evidence) in observed {
        if !evidence.urls.is_empty() {
            sources.evidence.insert(key, evidence);
        } else {
            sources.evidence.entry(key).or_insert(evidence);
        }
    }
    Ok(())
}

/// Ad and parent group pairs observed in the registry's confirmed placement reports.
pub(super) fn reported_ads(
    data: &EvaluationData,
    campaign: Uuid,
    placement: &str,
) -> Vec<(String, String, BTreeSet<String>)> {
    let Ok(sources) = Sources::build(data, campaign, placement) else {
        return Vec::new();
    };
    sources
        .evidence
        .into_iter()
        .filter_map(|((level, ad), evidence)| {
            (level == EvalLandingLevel::Ad && !evidence.group_id.is_empty()).then_some((
                evidence.group_id,
                ad,
                evidence.urls,
            ))
        })
        .collect()
}

pub(super) async fn pages(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
) -> ApiResult<Vec<EvalLandingPage>> {
    let platform: Platform = guru_db::marketing::get(&state.pool, user.id, project)
        .await?
        .and_then(|row| serde_json::from_value(row.platform).ok())
        .unwrap_or_default();
    // Gate 0 shows the profile's website for the home page.
    let website = guru_db::profiles::get(&state.pool, user.id, project)
        .await?
        .and_then(|profile| profile.website)
        .unwrap_or_default();
    let homepage = destination(&website);
    let site = guru_domain::metrika_company::site(
        platform.fixed.get("home").map_or("", String::as_str),
        &website,
    );
    let origin = destination(site).and_then(|site| Url::parse(&site).ok());
    let mut pages = Vec::new();
    let mut add = |key: String, name: String, url: &str, product_id: Option<Uuid>| {
        let url = url.trim();
        let absolute = destination(url).or_else(|| {
            if !url.starts_with('/') || url.starts_with("//") {
                return None;
            }
            origin
                .as_ref()
                .and_then(|site| site.join(url).ok())
                .and_then(|page| destination(page.as_str()))
        });
        if let Some(url) = absolute {
            pages.push(EvalLandingPage {
                key,
                name,
                url,
                product_id,
            });
        }
    };
    if let Some(homepage) = &homepage {
        add(
            "fixed:home".to_owned(),
            "Главная страница".to_owned(),
            homepage,
            None,
        );
    }
    for (id, url) in platform.fixed {
        if id == "home" && homepage.is_some() {
            continue;
        }
        add(format!("fixed:{id}"), String::new(), &url, None);
    }
    for (id, url) in platform.categories {
        add(format!("category:{id}"), String::new(), &url, None);
    }
    for row in platform.pages {
        add(format!("custom:{}", row.id), row.name, &row.url, None);
    }
    for row in guru_db::catalog::list_products(&state.pool, user.id, project).await? {
        if let Some(url) = platform.products.get(&row.id) {
            add(format!("product:{}", row.id), row.name, url, Some(row.id));
        }
    }
    if let Some(homepage) = homepage {
        pages.retain(|page| {
            page.key == "fixed:home" || page.product_id.is_some() || page.url != homepage
        });
    }
    Ok(pages)
}

const LANDING_METRICS: [Metric; 4] = [
    Metric::Impressions,
    Metric::Clicks,
    Metric::Spend,
    Metric::Conversions,
];

#[derive(Default)]
struct LandingTotals {
    metrics: Metrics,
    incomplete: BTreeSet<Metric>,
}

fn results(reports: &[ReportRows<'_>], links: &[Confirmation]) -> Vec<EvalLandingResult> {
    collect_results(reports, links, true, |_, _, _| true)
}

pub(super) fn results_by_report(
    reports: &[ReportRows<'_>],
    links: &[Confirmation],
) -> Vec<EvalLandingResult> {
    collect_results(reports, links, false, |_, _, _| true)
}

pub(super) fn campaign_has_product_page(
    data: &EvaluationData,
    campaign: Uuid,
    placement: &str,
    links: &[Confirmation],
    product: Uuid,
    baseline: Option<(NaiveDate, NaiveDate)>,
    today: NaiveDate,
) -> bool {
    let Ok(sources) = Sources::build(data, campaign, placement) else {
        return false;
    };
    let active = baseline
        .is_none()
        .then(|| active_confirmations(links, today));
    !collect_results(&sources.reports, links, true, |link, from, to| {
        link.product_id == Some(product)
            && match baseline {
                Some((start, end)) => from <= end && to >= start,
                None => active
                    .as_ref()
                    .is_some_and(|active| active.contains(&link.id)),
            }
    })
    .is_empty()
}

/// A whole-campaign confirmation can attribute campaign-level results only when it covers
/// the complete report period and no current or in-period detail contradicts it.
pub(crate) fn whole_campaign_page(
    links: &[Confirmation],
    from: NaiveDate,
    to: NaiveDate,
) -> Option<&Confirmation> {
    let campaign = links.iter().find(|link| {
        link.entity_kind == "campaign" && link.effective_from.is_none_or(|day| day <= from)
    })?;
    let mut at_start = BTreeSet::new();
    for link in links
        .iter()
        .filter(|link| link.effective_from.is_none_or(|day| day <= to))
    {
        let changes_during = link.effective_from.is_some_and(|day| day > from);
        if (changes_during || at_start.insert((&link.entity_kind, &link.entity_id)))
            && (link.page_url != campaign.page_url || link.product_id != campaign.product_id)
        {
            return None;
        }
    }
    Some(campaign)
}

pub(super) fn active_confirmations(links: &[Confirmation], today: NaiveDate) -> BTreeSet<Uuid> {
    let mut active = BTreeMap::new();
    for link in links
        .iter()
        .filter(|link| link.effective_from.is_none_or(|date| date <= today))
    {
        active
            .entry((link.entity_kind.as_str(), link.entity_id.as_str()))
            .or_insert(link.id);
    }
    active.into_values().collect()
}

pub(super) fn confirmed_impressions(
    data: &EvaluationData,
    campaign: Uuid,
    placement: &str,
    links: &[Confirmation],
    current: impl Fn(&Confirmation) -> bool,
) -> Option<(NaiveDate, NaiveDate)> {
    let sources = Sources::build(data, campaign, placement).ok()?;
    collect_results(&sources.reports, links, true, |link, _, _| current(link))
        .into_iter()
        .filter(|result| {
            result
                .impressions
                .is_some_and(|value| value > Decimal::ZERO)
        })
        .max_by_key(|result| (result.period_end, result.period_start))
        .map(|result| (result.period_start, result.period_end))
}

fn collect_results(
    reports: &[ReportRows<'_>],
    links: &[Confirmation],
    latest_only: bool,
    include: impl Fn(&Confirmation, NaiveDate, NaiveDate) -> bool,
) -> Vec<EvalLandingResult> {
    let mut out = Vec::new();
    let mut periods = BTreeSet::new();
    for report in reports {
        let (Some(start), Some(end)) = (report.meta.period_start, report.meta.period_end) else {
            continue;
        };
        let has_detail = report
            .records
            .iter()
            .any(|r| !r.group_id.is_empty() || !r.ad_id.is_empty());
        if !has_detail || (latest_only && !periods.insert((start, end))) {
            continue;
        }
        let ad_groups: BTreeSet<_> = report
            .records
            .iter()
            .filter(|r| !r.ad_id.is_empty())
            .map(|r| r.group_id.as_str())
            .collect();
        let report_urls: BTreeSet<_> = report.records.iter().flat_map(row_urls).collect();
        let same_interval = |link: &Confirmation, from, to| {
            link.effective_from.is_none_or(|date| date <= from)
                && !links.iter().any(|newer| {
                    newer.entity_kind == link.entity_kind
                        && newer.entity_id == link.entity_id
                        && newer
                            .effective_from
                            .is_some_and(|date| from < date && date <= to)
                })
        };
        let link_for = |kind: &str, id: &str, from: NaiveDate, to: NaiveDate| {
            if id.is_empty() && kind != "campaign" {
                return None;
            }
            links
                .iter()
                .find(|l| {
                    l.entity_kind == kind
                        && l.entity_id == id
                        && l.effective_from.is_none_or(|date| date <= from)
                })
                .filter(|l| same_interval(l, from, to))
        };
        let mut by_page: BTreeMap<(String, Option<Uuid>, Option<String>), LandingTotals> =
            BTreeMap::new();
        let mut campaign_by_interval = BTreeMap::new();
        let mut unassigned = Vec::new();
        for record in &report.records {
            // Campaign totals are never page rows. When both ad detail and group totals exist,
            // prefer the ad detail so each group contributes once.
            if record.ad_id.is_empty()
                && (record.group_id.is_empty()
                    || ad_groups.contains(record.group_id.as_str())
                    || ad_groups.contains(""))
            {
                continue;
            }
            let from = record.date.unwrap_or(start);
            let to = record.date.unwrap_or(end);
            let has_history = |kind: &str, id: &str| {
                !id.is_empty()
                    && links.iter().any(|l| {
                        l.entity_kind == kind
                            && l.entity_id == id
                            && l.effective_from.is_none_or(|date| date <= to)
                    })
            };
            let link = if has_history("ad", &record.ad_id) {
                link_for("ad", &record.ad_id, from, to)
            } else if has_history("group", &record.group_id) {
                link_for("group", &record.group_id, from, to)
            } else {
                // Whole-campaign confirmation covers detail only. A more specific
                // confirmation to another page invalidates the blanket evidence.
                *campaign_by_interval.entry((from, to)).or_insert_with(|| {
                    link_for("campaign", "", from, to).filter(|campaign| {
                        report_urls.iter().all(|url| url == &campaign.page_url)
                            && !links.iter().any(|detail| {
                                detail.entity_kind != "campaign"
                                    && (detail.page_url != campaign.page_url
                                        || detail.product_id != campaign.product_id
                                        || (!latest_only
                                            && campaign.product_id.is_none()
                                            && detail.page_key != campaign.page_key))
                                    && (detail
                                        .effective_from
                                        .is_some_and(|date| from < date && date <= to)
                                        || link_for(
                                            &detail.entity_kind,
                                            &detail.entity_id,
                                            from,
                                            from,
                                        )
                                        .is_some_and(|current| current.id == detail.id))
                            })
                    })
                })
            };
            let urls: BTreeSet<_> = row_urls(record).collect();
            let Some(link) = link.filter(|link| urls.iter().all(|url| url == &link.page_url))
            else {
                unassigned.push(urls);
                continue;
            };
            if !include(link, from, to) {
                continue;
            }
            let totals = by_page
                .entry((
                    link.page_url.clone(),
                    link.product_id,
                    (!latest_only && link.product_id.is_none()).then(|| link.page_key.clone()),
                ))
                .or_default();
            for metric in LANDING_METRICS {
                if let Some(value) = record.metric(metric) {
                    *totals.metrics.entry(metric).or_default() += value;
                } else {
                    totals.incomplete.insert(metric);
                }
            }
        }
        out.extend(
            by_page
                .into_iter()
                .map(
                    |((page_url, product_id, page_key), totals)| EvalLandingResult {
                        complete_scope: unassigned
                            .iter()
                            .all(|urls| !urls.is_empty() && !urls.contains(&page_url)),
                        incomplete: totals.incomplete,
                        report_id: report.import.id,
                        period_start: start,
                        period_end: end,
                        source: report.import.file_name.clone(),
                        page_url,
                        product_id,
                        page_key,
                        currency: report.meta.currency.clone(),
                        impressions: totals.metrics.get(&Metric::Impressions).copied(),
                        clicks: totals.metrics.get(&Metric::Clicks).copied(),
                        spend: totals.metrics.get(&Metric::Spend).copied(),
                        conversions: totals.metrics.get(&Metric::Conversions).copied(),
                    },
                ),
        );
    }
    out
}

fn view(
    s: Sources<'_>,
    placement: Tool,
    pages: Vec<EvalLandingPage>,
    links: Vec<Confirmation>,
) -> EvalCampaignLandings {
    let results = results(&s.reports, &links);
    let targets = s
        .evidence
        .into_iter()
        .map(|((level, id), evidence)| {
            let suggested_page = if evidence.urls.len() == 1 {
                let mut matches = pages.iter().filter(|p| evidence.urls.contains(&p.url));
                matches
                    .next()
                    .filter(|_| matches.next().is_none())
                    .map(|p| p.key.clone())
            } else {
                None
            };
            let confirmed = links
                .iter()
                .find(|l| l.entity_kind == level.key() && l.entity_id == id)
                .map(|l| EvalLandingConfirmation {
                    id: l.id,
                    page_key: l.page_key.clone(),
                    page_url: l.page_url.clone(),
                    product_id: l.product_id,
                    confirmed_at: l.confirmed_at,
                    effective_from: l.effective_from,
                });
            EvalLandingTarget {
                level,
                id,
                group_id: evidence.group_id,
                source_urls: evidence.urls.into_iter().collect(),
                suggested_page,
                confirmed,
            }
        })
        .collect();
    EvalCampaignLandings {
        account_id: s.campaign.account_id.clone(),
        external_id: s.campaign.external_id.clone(),
        placement,
        pages,
        targets,
        results,
    }
}

/// Landing evidence and confirmed page detail for a single registry campaign and placement.
#[utoipa::path(get, path = "/api/projects/{id}/evaluation/registry/{campaign_id}/landings", tag = "evaluation",
    params(("id" = Uuid, Path), ("campaign_id" = Uuid, Path), EvalLandingQuery),
    responses((status = 200, body = EvalCampaignLandings), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_campaign_landings(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, campaign)): Path<(Uuid, Uuid)>,
    Query(query): Query<EvalLandingQuery>,
) -> ApiResult<Json<EvalCampaignLandings>> {
    require_project(&state, &user, project).await?;
    let placement = placement_key(query.placement)?;
    let data = guru_db::evaluation::load(&state.pool, user.id, project).await?;
    let mut sources = Sources::build(&data, campaign, placement)?;
    if query.from_direct.unwrap_or(false) {
        read_direct_evidence(&state, &user, project, &mut sources, placement).await?;
    }
    let pages = pages(&state, &user, project).await?;
    let history = db::history(&state.pool, project, campaign, placement).await?;
    Ok(Json(view(sources, query.placement, pages, history)))
}

/// Confirm the exact project page for the campaign, group, or ad.
#[utoipa::path(put, path = "/api/projects/{id}/evaluation/registry/{campaign_id}/landings", tag = "evaluation",
    params(("id" = Uuid, Path), ("campaign_id" = Uuid, Path), EvalLandingQuery), request_body = EvalLandingInput,
    responses((status = 200, body = EvalCampaignLandings), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn confirm_campaign_landing(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, campaign)): Path<(Uuid, Uuid)>,
    Query(query): Query<EvalLandingQuery>,
    Json(input): Json<EvalLandingInput>,
) -> ApiResult<Json<EvalCampaignLandings>> {
    require_project(&state, &user, project).await?;
    let placement = placement_key(query.placement)?;
    let data = guru_db::evaluation::load(&state.pool, user.id, project).await?;
    let mut sources = Sources::build(&data, campaign, placement)?;
    if query.from_direct.unwrap_or(false) || sources.campaign.inventory_only {
        read_direct_evidence(&state, &user, project, &mut sources, placement).await?;
    }
    let pages = pages(&state, &user, project).await?;
    let page = pages
        .iter()
        .find(|p| p.key == input.page_key)
        .ok_or_else(|| ApiError::validation("page_key", "Выберите страницу проекта из Gate 0."))?;
    let evidence = sources
        .evidence
        .get(&(input.level, input.entity_id.clone()))
        .ok_or(ApiError::NotFound)?;
    let confirmed = match evidence.urls.len() {
        0 if sources.campaign.inventory_only => None,
        0 => input.checked_url.as_deref().and_then(destination),
        1 => evidence.urls.first().cloned(),
        _ => {
            return Err(ApiError::validation(
                "page_key",
                "У объекта несколько адресов. Выберите отдельную группу или объявление.",
            ));
        }
    };
    let confirmed = confirmed.filter(|url| url == &page.url).ok_or_else(|| {
        ApiError::validation(
            "checked_url",
            "Фактическая ссылка в Директе должна совпадать с адресом страницы проекта.",
        )
    })?;
    if input.level != EvalLandingLevel::Ad && input.same_destination != Some(true) {
        return Err(ApiError::validation(
            "same_destination",
            "Подтвердите, что все объявления объекта ведут на эту страницу.",
        ));
    }
    let child_ads: Vec<_> = sources
        .evidence
        .iter()
        .filter(|((level, _), value)| {
            input.level == EvalLandingLevel::Group
                && *level == EvalLandingLevel::Ad
                && value.group_id == input.entity_id
        })
        .map(|((_, id), _)| id.clone())
        .collect();
    if !db::confirm(
        &state.pool,
        project,
        campaign,
        db::Confirm {
            placement,
            entity_kind: input.level.key(),
            entity_id: &input.entity_id,
            page_key: &page.key,
            page_url: &page.url,
            product_id: page.product_id,
            confirmed_url: &confirmed,
            parent_group: &evidence.group_id,
            child_ads: &child_ads,
        },
    )
    .await?
    {
        return Err(ApiError::NotFound);
    }
    let history = db::history(&state.pool, project, campaign, placement).await?;
    Ok(Json(view(sources, query.placement, pages, history)))
}
