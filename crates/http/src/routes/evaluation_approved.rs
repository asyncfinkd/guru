//! Gate 4 comparison against immutable Gate 3 versions for a confirmed Direct landing.

use std::collections::{BTreeMap, BTreeSet};

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use guru_db::evaluation::{CampaignRow, EvaluationData};
use guru_db::evaluation_landings::{self, Confirmation};
use guru_db::evaluation_plans::{self as db, ApprovedLink, ApprovedLinkInput};
use guru_db::product_paid_plan::{self, ComparisonVersion, Placement};
use guru_domain::evaluation_import::{Meta, Metric, Metrics};
use guru_domain::evaluation_plan::{ApprovedPlan, deviation};
use guru_domain::evaluation_tools::Tool;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::company_paid_plan::CompanyPlanSnapshot;
use crate::routes::evaluation_landings::{
    self as landings, EvalLandingResult, ReportRows, Sources,
};
use crate::routes::product_rsya_plan::RsyaPlanSnapshot;
use crate::routes::product_search_plan::SearchPlanSnapshot;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/evaluation/approved-comparisons",
        get(get_approved_comparisons),
    )
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct EvalApprovedQuery {
    pub placement: Tool,
    pub product_id: Option<Uuid>,
    pub company_only: Option<bool>,
    pub version_id: Option<Uuid>,
    pub report_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct EvalApprovedChoice {
    pub id: Uuid,
    pub approved_at: DateTime<Utc>,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvalApprovedReason {
    NoLink,
    NoEligiblePlan,
    NoFact,
    PlanComparisonMissing,
    Coverage,
    TimeZone,
    Currency,
    Vat,
    Attribution,
    ConversionDefinition,
    Goal,
    MissingMetric,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalApprovedMetric {
    pub metric: Metric,
    pub plan: Option<Decimal>,
    pub fact: Option<Decimal>,
    pub absolute: Option<Decimal>,
    pub relative: Option<Decimal>,
    pub reason: Option<EvalApprovedReason>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalApprovedComparison {
    pub campaign_id: Uuid,
    pub campaign_name: String,
    pub account_id: String,
    pub external_id: String,
    pub product_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_key: Option<String>,
    pub landing_url: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub currency: String,
    pub plan_currency: Option<String>,
    pub source: Option<String>,
    pub report_id: Option<Uuid>,
    pub linked_version_id: Option<Uuid>,
    pub versions: Vec<EvalApprovedChoice>,
    pub metrics: Vec<EvalApprovedMetric>,
}

pub(super) struct Version {
    pub(super) id: Uuid,
    pub(super) product_id: Option<Uuid>,
    pub(super) page_key: Option<String>,
    pub(super) approved_at: DateTime<Utc>,
    pub(super) landing: String,
    pub(super) plan: ApprovedPlan,
    pub(super) coverage: String,
    pub(super) vat: String,
    pub(super) attribution: String,
    pub(super) strategy: Option<guru_domain::rsya_build::Strategy>,
    pub(super) strategy_text: Option<String>,
    pub(super) order_economics: Option<super::unit_economics::OrderEconomicSource>,
}

fn placement(tool: Tool) -> ApiResult<(&'static str, Placement)> {
    match tool {
        Tool::YandexSearch => Ok(("yandex_search", Placement::Search)),
        Tool::YandexRsya => Ok(("yandex_rsya", Placement::Rsya)),
        _ => Err(ApiError::NotFound),
    }
}

fn forecast(values: [(Metric, Option<f64>); 4]) -> Metrics {
    values
        .into_iter()
        .filter_map(|(metric, value)| {
            value
                .and_then(|number| number.to_string().parse::<Decimal>().ok())
                .map(|number| (metric, number))
        })
        .collect()
}

pub(super) fn decode(row: ComparisonVersion, tool: Tool) -> Option<Version> {
    if row.product_id.is_none() {
        let snapshot: CompanyPlanSnapshot = serde_json::from_value(row.snapshot.0).ok()?;
        let vat = snapshot.vat_label().to_owned();
        let comparison = snapshot.comparison.as_ref();
        let source = snapshot.source;
        let mut metrics = forecast([
            (Metric::Clicks, snapshot.clicks.map(f64::from)),
            (Metric::Conversions, snapshot.conversions),
            (Metric::Spend, None),
            (Metric::Impressions, None),
        ]);
        if let Some(budget) = snapshot.budget {
            metrics.insert(Metric::Spend, budget.parse().ok()?);
        }
        return Some(Version {
            id: row.id,
            product_id: None,
            page_key: Some(source.page.key),
            approved_at: row.approved_at,
            landing: landings::destination(&source.page.url)?,
            plan: ApprovedPlan {
                tool: Some(source.placement),
                period_start: source.period.start,
                period_end: source.period.end,
                currency: snapshot.currency.unwrap_or_else(|| "RUB".into()),
                time_zone: comparison
                    .map_or_else(|| "Europe/Moscow".into(), |basis| basis.time_zone.clone()),
                conversion_definition: String::new(),
                metrics,
            },
            coverage: comparison.map_or_else(String::new, |basis| basis.coverage.clone()),
            vat,
            attribution: String::new(),
            strategy: None,
            strategy_text: source.strategy,
            order_economics: None,
        });
    }
    let (landing, plan, coverage, vat, attribution, strategy, order_economics) = match tool {
        Tool::YandexSearch => {
            let snapshot: SearchPlanSnapshot = serde_json::from_value(row.snapshot.0).ok()?;
            let f = snapshot.forecast;
            let c = snapshot.context;
            let metrics = forecast([
                (Metric::Impressions, f.impressions),
                (Metric::Clicks, f.clicks),
                (Metric::Spend, f.spend),
                (Metric::Conversions, f.conversions),
            ]);
            (
                snapshot.landing_url,
                ApprovedPlan {
                    tool: Some(snapshot.placement),
                    period_start: f.period_start,
                    period_end: f.period_end,
                    currency: c.currency,
                    time_zone: c.time_zone,
                    conversion_definition: c.conversion_definition,
                    metrics,
                },
                c.coverage,
                c.vat_mode,
                c.attribution_model,
                None,
                snapshot.order_economics,
            )
        }
        Tool::YandexRsya => {
            let snapshot: RsyaPlanSnapshot = serde_json::from_value(row.snapshot.0).ok()?;
            let mut metrics = forecast([
                (Metric::Impressions, None),
                (Metric::Clicks, snapshot.clicks),
                (Metric::Spend, None),
                (Metric::Conversions, snapshot.conversions),
            ]);
            metrics.insert(Metric::Spend, snapshot.budget.parse().ok()?);
            let (time_zone, coverage, vat_mode) = snapshot
                .source
                .comparison
                .map(|context| (context.time_zone, context.coverage, context.vat_mode))
                .unwrap_or_default();
            (
                snapshot.source.landing_url,
                ApprovedPlan {
                    tool: Some(snapshot.source.placement),
                    period_start: snapshot.period.start,
                    period_end: snapshot.period.end,
                    currency: snapshot.currency,
                    time_zone,
                    conversion_definition: String::new(),
                    metrics,
                },
                coverage,
                vat_mode,
                String::new(),
                Some(snapshot.source.campaign.strategy),
                snapshot.source.order_economics,
            )
        }
        _ => return None,
    };
    Some(Version {
        id: row.id,
        product_id: row.product_id,
        page_key: None,
        approved_at: row.approved_at,
        landing: landings::destination(&landing)?,
        plan,
        coverage,
        vat,
        attribution,
        strategy,
        strategy_text: None,
        order_economics,
    })
}

impl Version {
    fn matches_landing(&self, landing: &Confirmation) -> bool {
        self.product_id == landing.product_id
            && self.landing == landing.page_url
            && self
                .page_key
                .as_ref()
                .is_none_or(|key| *key == landing.page_key)
    }

    fn choice(&self) -> EvalApprovedChoice {
        EvalApprovedChoice {
            id: self.id,
            approved_at: self.approved_at,
            period_start: self.plan.period_start,
            period_end: self.plan.period_end,
        }
    }

    fn eligible_at_start(&self) -> bool {
        let zone = if self.plan.time_zone.is_empty() {
            chrono_tz::Europe::Moscow
        } else if let Ok(zone) = self.plan.time_zone.parse::<chrono_tz::Tz>() {
            zone
        } else {
            return false;
        };
        self.plan
            .period_start
            .and_hms_opt(0, 0, 0)
            .and_then(|date| zone.from_local_datetime(&date).earliest())
            .is_some_and(|start| self.approved_at <= start)
    }
}

async fn versions(
    state: &AppState,
    project: Uuid,
    product: Option<Uuid>,
    tool: Tool,
) -> ApiResult<Vec<Version>> {
    let (_, placement) = placement(tool)?;
    Ok(
        product_paid_plan::comparison_versions(&state.pool, project, placement, product)
            .await?
            .into_iter()
            .filter_map(|row| decode(row, tool))
            .collect(),
    )
}

fn slot(landing: &Confirmation, start: NaiveDate, end: NaiveDate) -> String {
    match landing.product_id {
        Some(product) => format!("{product}/{start}/{end}"),
        None => format!(
            "company/{start}/{end}/{}/{}",
            landing.page_key, landing.page_url
        ),
    }
}

fn active_landings(links: &[Confirmation], start: NaiveDate, end: NaiveDate) -> Vec<&Confirmation> {
    let mut keys = BTreeSet::new();
    links
        .iter()
        .filter(|link| link.effective_from.is_none_or(|date| date <= end))
        .filter(|link| keys.insert((link.entity_kind.as_str(), link.entity_id.as_str())))
        .filter(|link| link.effective_from.is_none_or(|date| date <= start))
        .collect()
}

pub(super) async fn change_link(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    campaign: Uuid,
    tool: Tool,
    version_id: Uuid,
    remove: bool,
) -> ApiResult<()> {
    let (key, _) = placement(tool)?;
    let data = guru_db::evaluation::load(&state.pool, user.id, project).await?;
    let sources = Sources::for_report(&data, campaign, key, None)?;
    if remove {
        db::remove_approved_link(&state.pool, project, campaign, key, version_id).await?;
        return Ok(());
    }
    let version = versions(state, project, None, tool).await?.into_iter()
        .find(|version| version.id == version_id && version.eligible_at_start())
        .ok_or_else(|| ApiError::validation("approved_version_id", "Версия плана должна быть утверждена до начала периода и соответствовать месту показа."))?;
    if version.product_id.is_none()
        && !sources.reports.iter().any(|report| {
            report.meta.period_start == Some(version.plan.period_start)
                && report.meta.period_end == Some(version.plan.period_end)
        })
    {
        return Err(ApiError::validation(
            "approved_version_id",
            "Для этого периода нет подтверждённого отчёта кампании.",
        ));
    }
    let links = evaluation_landings::history(&state.pool, project, campaign, key).await?;
    let landing = active_landings(&links, version.plan.period_start, version.plan.period_end)
        .into_iter()
        .find(|link| version.matches_landing(link))
        .ok_or_else(|| {
            ApiError::validation(
                "approved_version_id",
                "Версия плана не соответствует подтверждённой странице кампании на этот период.",
            )
        })?;
    let period_slot = slot(landing, version.plan.period_start, version.plan.period_end);
    match db::set_approved_link(
        &state.pool,
        ApprovedLinkInput {
            project_id: project,
            campaign_id: campaign,
            placement: key,
            period_slot: &period_slot,
            version_id: version.id,
            landing_id: landing.id,
        },
    )
    .await
    {
        Ok(true) => Ok(()),
        Ok(false) => Err(ApiError::NotFound),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            Err(ApiError::Conflict(serde_json::Value::Null))
        }
        Err(error) => Err(error.into()),
    }
}

fn same(a: &str, b: &str) -> bool {
    !a.trim().is_empty() && a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn metric_reason(
    metric: Metric,
    version: &Version,
    report: &ReportRows<'_>,
    landing: &EvalLandingResult,
) -> Option<EvalApprovedReason> {
    use EvalApprovedReason::*;
    let company = version.product_id.is_none();
    if !company && version.plan.tool == Some(Tool::YandexRsya) && version.coverage.is_empty() {
        return Some(PlanComparisonMissing);
    }
    let Meta {
        currency,
        time_zone,
        coverage,
        vat,
        attribution,
        ..
    } = &report.meta;
    let partial = report
        .import
        .meta
        .0
        .get("evidence")
        .and_then(|e| e.get("direct_requested_end"))
        .is_some_and(|v| !v.is_null());
    if !landing.complete_scope || (!company && !same(&version.coverage, coverage)) || partial {
        return Some(Coverage);
    }
    if !same(&version.plan.time_zone, time_zone) {
        return Some(TimeZone);
    }
    if metric == Metric::Spend {
        if !same(&version.plan.currency, currency) {
            return Some(Currency);
        }
        if !same(&version.vat, vat) {
            return Some(Vat);
        }
    }
    if metric == Metric::Conversions {
        if company {
            return Some(Goal);
        }
        if !same(
            &version.plan.conversion_definition,
            &report.meta.conversion_definition,
        ) {
            return Some(ConversionDefinition);
        }
        if !same(&version.attribution, attribution) {
            return Some(Attribution);
        }
        // Current imports may contain all goals. They do not prove the configured Metrika
        // counter and goal ID, so a conversion definition alone cannot authorize comparison.
        return Some(Goal);
    }
    landing
        .incomplete
        .contains(&metric)
        .then_some(MissingMetric)
}

fn metrics(
    version: Option<&Version>,
    fact: Option<(&ReportRows<'_>, &EvalLandingResult)>,
    has_eligible_plan: bool,
) -> Vec<EvalApprovedMetric> {
    [
        (Metric::Impressions, fact.and_then(|(_, r)| r.impressions)),
        (Metric::Clicks, fact.and_then(|(_, r)| r.clicks)),
        (Metric::Spend, fact.and_then(|(_, r)| r.spend)),
        (Metric::Conversions, fact.and_then(|(_, r)| r.conversions)),
    ]
    .into_iter()
    .map(|(metric, fact_value)| {
        let planned = version.and_then(|v| v.plan.metrics.get(&metric).copied());
        let reason = match (version, fact) {
            (None, _) if !has_eligible_plan => Some(EvalApprovedReason::NoEligiblePlan),
            (None, _) => Some(EvalApprovedReason::NoLink),
            (_, None) => Some(EvalApprovedReason::NoFact),
            (Some(version), Some((report, landing)))
                if planned.is_some() && fact_value.is_some() =>
            {
                metric_reason(metric, version, report, landing)
            }
            _ => Some(EvalApprovedReason::MissingMetric),
        };
        let delta = if reason.is_none() {
            deviation(planned, fact_value)
        } else {
            Default::default()
        };
        EvalApprovedMetric {
            metric,
            plan: planned,
            fact: fact_value,
            absolute: delta.absolute,
            relative: delta.relative,
            reason,
        }
    })
    .collect()
}

struct ComparisonInput<'a> {
    campaign: &'a CampaignRow,
    versions: &'a [Version],
    saved: &'a [ApprovedLink],
    query: &'a EvalApprovedQuery,
}

impl ComparisonInput<'_> {
    fn rows(
        &self,
        sources: &[ReportRows<'_>],
        landings: &[Confirmation],
        saved_forecasts: Option<&[super::forecast_campaign_lock::CampaignForecastLock]>,
    ) -> Vec<EvalApprovedComparison> {
        let factual = landings::results_by_report(sources, landings);
        // Keep explicit report windows, including windows with only campaign totals.
        let mut windows = BTreeMap::new();
        for report in sources {
            if let Some(window) = report.meta.period_start.zip(report.meta.period_end) {
                windows.entry(window).or_insert(Some(report));
            }
        }
        if let Some(id) = self.query.version_id {
            windows.retain(|(start, end), _| {
                self.versions.iter().any(|v| {
                    v.id == id && v.plan.period_start == *start && v.plan.period_end == *end
                })
            });
            if let Some(v) = self.versions.iter().find(|v| v.id == id) {
                windows
                    .entry((v.plan.period_start, v.plan.period_end))
                    .or_insert(None);
            }
        }
        if let Some(forecasts) = saved_forecasts {
            for forecast in forecasts.iter().filter(|row| {
                row.snapshot.campaign_id == self.campaign.id
                    && row.snapshot.scope.tool == self.query.placement
            }) {
                let period = forecast.snapshot.period;
                windows.entry((period.start, period.end)).or_insert(None);
            }
            for link in self
                .saved
                .iter()
                .filter(|link| link.campaign_id == self.campaign.id)
            {
                if let Some(version) = self
                    .versions
                    .iter()
                    .find(|row| row.id == link.approved_version_id)
                {
                    windows
                        .entry((version.plan.period_start, version.plan.period_end))
                        .or_insert(None);
                }
            }
        }
        let mut rows = Vec::new();
        for ((start, end), report) in windows {
            let mut pages = BTreeSet::new();
            for landing in active_landings(landings, start, end) {
                let product_id = landing.product_id;
                let page_key = product_id.is_none().then_some(landing.page_key.as_str());
                if !pages.insert((product_id, page_key, landing.page_url.as_str()))
                    || self
                        .query
                        .product_id
                        .is_some_and(|id| Some(id) != product_id)
                    || self.query.company_only.unwrap_or(false) && product_id.is_some()
                {
                    continue;
                }
                let period_slot = slot(landing, start, end);
                let linked = self.saved.iter().find(|link| {
                    link.campaign_id == self.campaign.id && link.period_slot == period_slot
                });
                let choices: Vec<_> = self
                    .versions
                    .iter()
                    .filter(|v| {
                        v.matches_landing(landing)
                            && v.plan.period_start == start
                            && v.plan.period_end == end
                            && v.eligible_at_start()
                            && !self.saved.iter().any(|link| {
                                link.approved_version_id == v.id
                                    && link.campaign_id != self.campaign.id
                            })
                    })
                    .collect();
                if self
                    .query
                    .version_id
                    .is_some_and(|id| !choices.iter().any(|v| v.id == id))
                {
                    continue;
                }
                let version = linked.and_then(|l| {
                    choices
                        .iter()
                        .copied()
                        .find(|v| v.id == l.approved_version_id)
                });
                let fact = factual
                    .iter()
                    .filter(|row| {
                        row.period_start == start
                            && row.period_end == end
                            && row.product_id == product_id
                            && row.page_key.as_deref() == page_key
                            && row.page_url == landing.page_url
                    })
                    .filter_map(|row| {
                        sources
                            .iter()
                            .find(|r| r.import.id == row.report_id)
                            .map(|r| (r, row))
                    })
                    .max_by_key(|(report, row)| {
                        let comparable = version.map_or(0, |v| {
                            v.plan
                                .metrics
                                .keys()
                                .filter(|&&m| metric_reason(m, v, report, row).is_none())
                                .count()
                        });
                        (comparable, report.import.created_at, report.import.id)
                    });
                let metrics = metrics(version, fact, !choices.is_empty());
                rows.push(EvalApprovedComparison {
                    campaign_id: self.campaign.id,
                    campaign_name: self.campaign.name.clone(),
                    account_id: self.campaign.account_id.clone(),
                    external_id: self.campaign.external_id.clone(),
                    product_id,
                    page_key: page_key.map(str::to_owned),
                    landing_url: landing.page_url.clone(),
                    period_start: start,
                    period_end: end,
                    currency: fact
                        .map(|(r, _)| r)
                        .or(report)
                        .map(|r| r.meta.currency.clone())
                        .or_else(|| version.map(|v| v.plan.currency.clone()))
                        .unwrap_or_default(),
                    plan_currency: version.map(|v| v.plan.currency.clone()),
                    source: fact.map(|(r, _)| r.import.file_name.clone()),
                    report_id: fact.map(|(r, _)| r.import.id),
                    linked_version_id: version.map(|v| v.id),
                    versions: choices.into_iter().map(Version::choice).collect(),
                    metrics,
                });
            }
        }
        rows
    }
}

/// Read the same confirmed plan and comparison from Gate 3 (version) and Gate 4 (report or scope).
#[utoipa::path(get, path = "/api/projects/{id}/evaluation/approved-comparisons", tag = "evaluation",
    params(("id" = Uuid, Path), EvalApprovedQuery),
    responses((status = 200, body = [EvalApprovedComparison]), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_approved_comparisons(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Query(query): Query<EvalApprovedQuery>,
) -> ApiResult<Json<Vec<EvalApprovedComparison>>> {
    require_project(&state, &user, project).await?;
    let (placement, _) = placement(query.placement)?;
    let mut data: EvaluationData = guru_db::evaluation::load(&state.pool, user.id, project).await?;
    if let Some(id) = query.report_id {
        let report = data
            .imports
            .iter()
            .find(|r| r.id == id && r.tool.as_deref() == Some(placement))
            .ok_or(ApiError::NotFound)?;
        if report.status == "superseded" {
            data.records
                .extend(db::import_records(&state.pool, user.id, project, &[id]).await?);
        }
    }
    Ok(Json(
        comparison_rows(&state, project, &query, &data, None).await?,
    ))
}

pub(super) async fn comparison_rows(
    state: &AppState,
    project: Uuid,
    query: &EvalApprovedQuery,
    data: &EvaluationData,
    forecasts: Option<&[super::forecast_campaign_lock::CampaignForecastLock]>,
) -> ApiResult<Vec<EvalApprovedComparison>> {
    let (placement, _) = placement(query.placement)?;
    let versions = versions(state, project, query.product_id, query.placement).await?;
    let saved = db::approved_links(&state.pool, project, placement).await?;
    let mut out = Vec::new();
    for campaign in data
        .campaigns
        .iter()
        .filter(|c| c.family == "yandex_direct")
    {
        let sources = match Sources::for_report(data, campaign.id, placement, query.report_id) {
            Ok(sources) => sources.reports,
            Err(_) if forecasts.is_some() => Vec::new(),
            Err(_) => continue,
        };
        if query.report_id.is_some() && sources.is_empty() {
            continue;
        }
        let links =
            evaluation_landings::history(&state.pool, project, campaign.id, placement).await?;
        let input = ComparisonInput {
            campaign,
            versions: &versions,
            saved: &saved,
            query,
        };
        out.extend(input.rows(&sources, &links, forecasts));
    }
    Ok(out)
}
