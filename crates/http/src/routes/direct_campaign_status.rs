//! Gate 3 reads the last campaign status obtained during the Passport's Direct check.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::evaluation_landings::{self as landings, Confirmation};
use guru_domain::evaluation_tools::Tool;
use guru_domain::yandex::{ConnectionState, Source};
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
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectLaunchView {
    pub status: DirectLaunchStatus,
    pub campaigns: Vec<DirectLaunchCampaign>,
}

fn empty(status: DirectLaunchStatus) -> DirectLaunchView {
    DirectLaunchView {
        status,
        campaigns: Vec::new(),
    }
}

async fn view(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    placement: CompanyLaunchPlacement,
    page: Option<EvalLandingPage>,
) -> ApiResult<DirectLaunchView> {
    let Some(page) = page else {
        return Ok(empty(DirectLaunchStatus::PageMissing));
    };
    let (placement, tool) = match placement {
        CompanyLaunchPlacement::Search => ("yandex_search", Tool::YandexSearch),
        CompanyLaunchPlacement::Rsya => ("yandex_rsya", Tool::YandexRsya),
    };
    let (data, history, disabled) = tokio::try_join!(
        async {
            Ok::<_, crate::error::ApiError>(
                guru_db::evaluation::load(&state.pool, user.id, project).await?,
            )
        },
        async { Ok(landings::placement_history(&state.pool, project, placement).await?) },
        super::marketing::disabled_for_project(state, user, project),
    )?;
    if !guru_domain::evaluation_tools::visible(tool, &disabled) {
        return Ok(empty(DirectLaunchStatus::NoCampaign));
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
            (direct || links.iter().any(confirmed)).then_some((campaign, links, active))
        })
        .collect();
    if candidates.is_empty() {
        return Ok(empty(DirectLaunchStatus::NoCampaign));
    }

    let source = yandex::reload_view(state, user, project, Source::Direct).await?;
    let account =
        guru_db::oauth_accounts::get(&state.pool, user.id, project, Source::Direct.key()).await?;
    let (Some(resource), Some(account)) = (source.resource, account) else {
        return Ok(empty(DirectLaunchStatus::AccountUnavailable));
    };
    if account.resource_id.as_deref() != Some(resource.id.as_str())
        || account.resource_target.as_deref() != Some(resource.site.as_str())
        || account.resource_client_login.as_deref().unwrap_or_default() != resource.client_login
        || account.resource_campaigns != resource.campaigns
    {
        return Ok(empty(DirectLaunchStatus::AccountUnavailable));
    }
    let snapshot: Option<DirectCampaignSnapshot> = account
        .direct_campaign_status
        .and_then(|saved| serde_json::from_value(saved.0).ok());
    let stale = source.state != ConnectionState::Connected || account.last_error.is_some();
    let mut campaigns = Vec::<DirectLaunchCampaign>::new();
    for (campaign, links, active) in candidates {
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
            if impressions.as_ref().map(|period| period.to)
                > existing.impressions.as_ref().map(|period| period.to)
            {
                existing.impressions = impressions;
            }
            continue;
        }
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
        });
    }
    if campaigns.is_empty() {
        return Ok(empty(DirectLaunchStatus::AccountUnavailable));
    }
    Ok(DirectLaunchView {
        status: DirectLaunchStatus::Available,
        campaigns,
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
    Ok(Json(view(&state, &user, project, placement, page).await?))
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
    Ok(Json(view(&state, &user, project, placement, page).await?))
}
