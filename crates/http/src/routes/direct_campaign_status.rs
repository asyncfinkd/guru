//! Gate 3 reads the last campaign status obtained during the Passport's Direct check.

use std::collections::BTreeMap;

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::evaluation_landings::{self as landings, Confirmation};
use guru_db::product_paid_plan::{self as plans, ComparisonVersion, Placement};
use guru_domain::direct_gallery::DirectGalleryTarget;
use guru_domain::direct_strategy::{
    DirectApprovedLimit, DirectBudgetComparison, DirectStrategySettings, compare_limit,
};
use guru_domain::evaluation_api::DirectApiSlice;
use guru_domain::evaluation_import::Metric;
use guru_domain::evaluation_tools::Tool;
use guru_domain::rsya_build::Strategy;
use guru_domain::yandex::{ConnectionState, Source};
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::company_launch::{self, CompanyLaunchPlacement};
use crate::routes::evaluation_data::Scoped;
use crate::routes::evaluation_landings::{
    EvalLandingPage, active_confirmations, confirmed_impressions, destination, pages,
};
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::require_project;
use crate::routes::yandex::{self, DirectCampaignSnapshot};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/products/{product_id}/implementation/direct-status/{placement}",
            get(product_direct_status),
        )
        .route(
            "/projects/{id}/implementation/company-launch/{placement}/{group}/direct-status",
            get(company_direct_status),
        )
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DirectLaunchStatus {
    PageMissing,
    NoCampaign,
    AccountUnavailable,
    Available,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DirectCampaignState {
    On,
    Suspended,
    Off,
    Ended,
    Archived,
    Converted,
    Unknown,
}

impl DirectCampaignState {
    fn from_direct(value: &str) -> Self {
        match value {
            "ON" => Self::On,
            "SUSPENDED" => Self::Suspended,
            "OFF" => Self::Off,
            "ENDED" => Self::Ended,
            "ARCHIVED" => Self::Archived,
            "CONVERTED" => Self::Converted,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectImpressionPeriod {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectLaunchCampaign {
    pub id: String,
    pub name: String,
    pub state: DirectCampaignState,
    pub checked_at: Option<DateTime<Utc>>,
    pub stale: bool,
    pub impressions: Option<DirectImpressionPeriod>,
    pub strategy: Option<DirectStrategySettings>,
    pub search_placements: Option<guru_domain::direct_gallery::DirectSearchPlacements>,
    pub campaign_type: Option<String>,
    pub strategy_currency: Option<String>,
    pub budget_comparison: DirectBudgetComparison,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectApprovedBudgetView {
    pub version: Uuid,
    pub approved_at: DateTime<Utc>,
    pub amount: Option<Decimal>,
    pub currency: String,
    pub vat_mode: Option<String>,
    pub period: DirectImpressionPeriod,
    pub strategy: Option<Strategy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy_text: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectLaunchView {
    pub status: DirectLaunchStatus,
    pub campaigns: Vec<DirectLaunchCampaign>,
    pub approved: Option<DirectApprovedBudgetView>,
    pub gallery_target: Option<DirectGalleryTarget>,
}

fn empty(
    status: DirectLaunchStatus,
    approved: Option<DirectApprovedBudgetView>,
    gallery_target: Option<DirectGalleryTarget>,
) -> DirectLaunchView {
    DirectLaunchView {
        status,
        campaigns: Vec::new(),
        approved,
        gallery_target,
    }
}

async fn approved_version(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    page: &EvalLandingPage,
    placement: Placement,
    company_group: Option<Uuid>,
) -> ApiResult<Option<super::evaluation_approved::Version>> {
    let row = if let Some(product) = page.product_id {
        plans::version(&state.pool, user.id, project, product, placement, None).await?
    } else if let Some(group) = company_group {
        plans::company_versions(
            &state.pool,
            project,
            placement.key(),
            Some(&group.to_string()),
        )
        .await?
        .into_iter()
        .next()
    } else {
        None
    };
    let tool = match placement {
        Placement::Search => Tool::YandexSearch,
        Placement::Rsya => Tool::YandexRsya,
    };
    Ok(row
        .and_then(|row| {
            super::evaluation_approved::decode(
                ComparisonVersion {
                    id: row.id,
                    product_id: page.product_id,
                    approved_at: row.approved_at,
                    snapshot: row.snapshot,
                },
                tool,
            )
        })
        .filter(|version| {
            version.landing == page.url
                && version.page_key.as_ref().is_none_or(|key| key == &page.key)
                && version.plan.tool == Some(tool)
        }))
}

/// Catalog identity comes from the site structure and goods identity from the saved product type.
pub(super) async fn gallery_target(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    page: &EvalLandingPage,
) -> ApiResult<Option<DirectGalleryTarget>> {
    use guru_domain::catalog::Continuum;
    if let Some(id) = page.product_id {
        let product = guru_db::catalog::list_products(&state.pool, user.id, project)
            .await?
            .into_iter()
            .find(|row| row.id == id);
        return Ok(product
            .and_then(|row| row.continuum.as_deref().and_then(Continuum::from_key))
            .filter(|kind| guru_domain::site_product_page::has_product_card(Some(*kind)))
            .map(|_| DirectGalleryTarget::Product));
    }
    Ok(
        (page.key == "fixed:catalog" || page.key.starts_with("category:"))
            .then_some(DirectGalleryTarget::Catalog),
    )
}

async fn view(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    placement: CompanyLaunchPlacement,
    page: Option<EvalLandingPage>,
    company_group: Option<Uuid>,
) -> ApiResult<DirectLaunchView> {
    let Some(page) = page else {
        return Ok(empty(DirectLaunchStatus::PageMissing, None, None));
    };
    let (plan_placement, tool, coverage) = match placement {
        CompanyLaunchPlacement::Search => (
            Placement::Search,
            Tool::YandexSearch,
            DirectApiSlice::SearchPerf.coverage(),
        ),
        CompanyLaunchPlacement::Rsya => (
            Placement::Rsya,
            Tool::YandexRsya,
            DirectApiSlice::RsyaPerf.coverage(),
        ),
    };
    let placement = plan_placement.key();
    let (data, history, disabled, version) = tokio::try_join!(
        async {
            Ok::<_, crate::error::ApiError>(
                guru_db::evaluation::load(&state.pool, user.id, project).await?,
            )
        },
        async { Ok(landings::placement_history(&state.pool, project, placement).await?) },
        super::marketing::disabled_for_project(state, user, project),
        approved_version(state, user, project, &page, plan_placement, company_group),
    )?;
    let gallery_target = if tool == Tool::YandexSearch {
        gallery_target(state, user, project, &page).await?
    } else {
        None
    };
    let approved = version.as_ref().map(|version| DirectApprovedBudgetView {
        version: version.id,
        approved_at: version.approved_at,
        amount: version.plan.metrics.get(&Metric::Spend).copied(),
        currency: version.plan.currency.clone(),
        vat_mode: (!version.vat.trim().is_empty()).then(|| version.vat.clone()),
        period: DirectImpressionPeriod {
            from: version.plan.period_start,
            to: version.plan.period_end,
        },
        strategy: version.strategy,
        strategy_text: version.strategy_text.clone(),
    });
    if !guru_domain::evaluation_tools::visible(tool, &disabled) {
        return Ok(empty(
            DirectLaunchStatus::NoCampaign,
            approved,
            gallery_target,
        ));
    }
    let registry = Scoped::active(&data, None, &disabled).registry();
    let today = crate::routes::forecasting::today();
    let belongs = |link: &Confirmation| {
        link.page_key == page.key && link.page_url == page.url && link.product_id == page.product_id
    };
    let candidates: Vec<_> = data
        .campaigns
        .iter()
        .filter(|campaign| campaign.family == "yandex_direct" && !campaign.account_id.is_empty())
        .filter_map(|campaign| {
            let links = history
                .get(&campaign.id)
                .map(Vec::as_slice)
                .unwrap_or_default();
            let active = active_confirmations(links, today);
            let confirmed = |link: &Confirmation| active.contains(&link.id) && belongs(link);
            let direct = page.product_id.is_some()
                && campaign.product_id == page.product_id
                && (campaign.tool == placement
                    || registry.iter().any(|row| {
                        row.id == Some(campaign.id) && row.direct_placements.contains(&tool)
                    }));
            let complete_scope = (direct
                || links
                    .iter()
                    .any(|link| link.entity_kind == "campaign" && confirmed(link)))
                && links
                    .iter()
                    .filter(|link| active.contains(&link.id))
                    .all(&belongs);
            (direct || links.iter().any(confirmed)).then_some((
                campaign,
                links,
                active,
                complete_scope,
            ))
        })
        .collect();
    if candidates.is_empty() {
        return Ok(empty(
            DirectLaunchStatus::NoCampaign,
            approved,
            gallery_target,
        ));
    }

    let source = yandex::reload_view(state, user, project, Source::Direct).await?;
    let account =
        guru_db::oauth_accounts::get(&state.pool, user.id, project, Source::Direct.key()).await?;
    let (Some(resource), Some(account)) = (source.resource, account) else {
        return Ok(empty(
            DirectLaunchStatus::AccountUnavailable,
            approved,
            gallery_target,
        ));
    };
    if account.resource_id.as_deref() != Some(resource.id.as_str())
        || account.resource_target.as_deref() != Some(resource.site.as_str())
        || account.resource_client_login.as_deref().unwrap_or_default() != resource.client_login
        || account.resource_campaigns != resource.campaigns
    {
        return Ok(empty(
            DirectLaunchStatus::AccountUnavailable,
            approved,
            gallery_target,
        ));
    }
    let snapshot: Option<DirectCampaignSnapshot> = account
        .direct_campaign_status
        .and_then(|saved| serde_json::from_value(saved.0).ok());
    let stale = source.state != ConnectionState::Connected || account.last_error.is_some();
    let mut campaigns = Vec::<DirectLaunchCampaign>::new();
    let mut budget_scopes = BTreeMap::new();
    for (campaign, links, active, complete_scope) in candidates {
        if !(resource.owner.eq_ignore_ascii_case(&campaign.account_id)
            || resource.id == campaign.account_id)
            || !resource.campaigns.contains(&campaign.external_id)
        {
            continue;
        }
        let impressions = confirmed_impressions(&data, campaign.id, placement, links, |link| {
            active.contains(&link.id) && belongs(link)
        })
        .map(|(from, to)| DirectImpressionPeriod { from, to });
        if let Some(existing) = campaigns
            .iter_mut()
            .find(|row| row.id == campaign.external_id)
        {
            budget_scopes.insert(campaign.external_id.clone(), false);
            if impressions.as_ref().map(|period| period.to)
                > existing.impressions.as_ref().map(|period| period.to)
            {
                existing.impressions = impressions;
            }
            continue;
        }
        let settings = snapshot.as_ref().and_then(|snap| {
            snap.campaigns
                .iter()
                .find(|row| row.id == campaign.external_id)
        });
        let strategy = settings.and_then(|row| match tool {
            Tool::YandexSearch => row.strategies.search.clone(),
            _ => row.strategies.network.clone(),
        });
        let currency = snapshot.as_ref().and_then(|snap| snap.currency.clone());
        budget_scopes.insert(campaign.external_id.clone(), complete_scope);
        let last = snapshot.as_ref().and_then(|snapshot| {
            snapshot
                .campaigns
                .iter()
                .find(|row| row.id == campaign.external_id)
                .map(|row| (row, snapshot.checked_at))
        });
        campaigns.push(DirectLaunchCampaign {
            id: campaign.external_id.clone(),
            name: last
                .map(|(row, _)| row.name.clone())
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| campaign.name.clone()),
            state: last.map_or(DirectCampaignState::Unknown, |(row, _)| {
                DirectCampaignState::from_direct(&row.state)
            }),
            checked_at: last.map(|(_, at)| at),
            stale: last.is_some() && stale,
            impressions,
            strategy,
            search_placements: settings
                .filter(|_| tool == Tool::YandexSearch)
                .and_then(|row| row.search_placements.clone()),
            campaign_type: settings
                .filter(|row| !row.kind.is_empty())
                .map(|row| row.kind.clone()),
            strategy_currency: currency,
            budget_comparison: compare_limit(None, None, None, false),
        });
    }
    if campaigns.is_empty() {
        return Ok(empty(
            DirectLaunchStatus::AccountUnavailable,
            approved,
            gallery_target,
        ));
    }
    let single = campaigns.len() == 1;
    for campaign in &mut campaigns {
        let approved_limit = approved.as_ref().map(|approved| DirectApprovedLimit {
            amount: approved.amount,
            start: approved.period.from,
            end: approved.period.to,
            currency: &approved.currency,
            vat_mode: approved.vat_mode.as_deref().unwrap_or_default(),
            scope_confirmed: single
                && budget_scopes.get(&campaign.id) == Some(&true)
                && version.as_ref().is_some_and(|version| {
                    version.product_id.is_none()
                        || version.coverage.trim().eq_ignore_ascii_case(coverage)
                }),
        });
        campaign.budget_comparison = compare_limit(
            approved_limit,
            campaign
                .strategy
                .as_ref()
                .and_then(|strategy| strategy.limit.as_ref()),
            campaign.strategy_currency.as_deref(),
            campaign.stale
                || approved.as_ref().is_some_and(|approved| {
                    campaign
                        .checked_at
                        .is_some_and(|at| at < approved.approved_at)
                }),
        );
    }
    Ok(DirectLaunchView {
        status: DirectLaunchStatus::Available,
        campaigns,
        approved,
        gallery_target,
    })
}

/// Last Direct campaign state for the selected product and placement.
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/implementation/direct-status/{placement}", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("placement" = CompanyLaunchPlacement, Path)),
    responses((status = 200, body = DirectLaunchView), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn product_direct_status(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, product, placement)): Path<(Uuid, Uuid, CompanyLaunchPlacement)>,
) -> ApiResult<Json<DirectLaunchView>> {
    require_product(&state, &user, project, product).await?;
    let key = format!("product:{product}");
    let page = pages(&state, &user, project)
        .await?
        .into_iter()
        .find(|page| page.key == key);
    Ok(Json(
        view(&state, &user, project, placement, page, None).await?,
    ))
}

/// Last Direct campaign state for the selected company's launch page and placement.
#[utoipa::path(get, path = "/api/projects/{id}/implementation/company-launch/{placement}/{group}/direct-status", tag = "implementation",
    params(("id" = Uuid, Path), ("placement" = CompanyLaunchPlacement, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = DirectLaunchView), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn company_direct_status(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, placement, group)): Path<(Uuid, CompanyLaunchPlacement, Uuid)>,
) -> ApiResult<Json<DirectLaunchView>> {
    require_project(&state, &user, project).await?;
    let page = company_launch::launch_page(&state, &user, project, placement, group)
        .await?
        .and_then(|page| {
            Some(EvalLandingPage {
                key: page.key,
                name: page.name,
                url: destination(&page.url)?,
                product_id: None,
            })
        });
    Ok(Json(
        view(&state, &user, project, placement, page, Some(group)).await?,
    ))
}
