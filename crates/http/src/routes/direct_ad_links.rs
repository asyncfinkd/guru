//! Link a prepared announcement to an ad confirmed for this launch context.

use std::collections::{BTreeMap, BTreeSet};

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::direct_ad_links::{self as db, Scope};
use guru_db::evaluation_landings::{self, Confirmation};
use guru_domain::direct_ad_comparison::{self as comparison, Compared, Values};
use guru_domain::direct_search_group::{DirectSearchAd, DirectSearchGroupSnapshot};
use guru_domain::platform::Platform;
use guru_domain::yandex::{ConnectionState, Source};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::company_launch::{self, CompanyLaunchPlacement};
use crate::routes::evaluation_landings::{
    EvalLandingPage, active_confirmations, destination, direct_inventory, pages, reported_ads,
};
use crate::routes::product_strategy::require_product;
use crate::routes::starting_point::require_project;
use crate::routes::{forecasting, yandex};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/implementation/direct-ad-links/{placement}/{group}",
        get(get_links).put(save_link),
    )
}

#[derive(Deserialize, IntoParams)]
pub struct DirectAdLinkQuery {
    pub product_id: Option<Uuid>,
    pub from_direct: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct DirectAdSelection {
    pub registry_id: Uuid,
    pub group_id: String,
    pub ad_id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DirectAdLinkInput {
    pub local_ad: String,
    pub selection: DirectAdSelection,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectAdCandidate {
    #[serde(flatten)]
    pub selection: DirectAdSelection,
    pub campaign_id: String,
    pub campaign_name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DirectLocalAd {
    pub id: String,
    pub number: usize,
    pub title: String,
    pub linked: Option<DirectAdSelection>,
    pub outdated: bool,
    pub comparison: Option<DirectAdComparison>,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DirectAdComparisonState {
    Current,
    RefreshRequired,
    Unavailable,
    AdMissing,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DirectAdComparison {
    pub ad_id: String,
    pub observed_at: Option<DateTime<Utc>>,
    pub local_revision: String,
    pub state: DirectAdComparisonState,
    pub fields: Vec<Compared>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DirectAdLinkReason {
    PageMissing,
    AdMissing,
    AccountUnavailable,
    NoConfirmation,
    NoAdEvidence,
    InventoryUnavailable,
    PlacementUnavailable,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectAdLinkView {
    pub ads: Vec<DirectLocalAd>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub search_groups: Vec<DirectSearchGroupView>,
    pub candidates: Vec<DirectAdCandidate>,
    pub reason: Option<DirectAdLinkReason>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DirectSearchGroupView {
    pub campaign_id: String,
    pub group_id: String,
    pub checked_at: Option<DateTime<Utc>>,
    pub refresh_failed: bool,
    pub gallery_target: Option<guru_domain::direct_gallery::DirectGalleryTarget>,
    pub facts: Option<DirectSearchGroupSnapshot>,
}

struct Context {
    scope: Scope,
    page: Option<EvalLandingPage>,
    ads: Vec<PreparedAd>,
}

struct PreparedAd {
    local: DirectLocalAd,
    values: Values,
    revision: String,
}

fn filled(value: String) -> Option<String> {
    (!value.trim().is_empty()).then_some(value)
}

fn revision(ad: impl Serialize, href: &Option<String>) -> String {
    let saved = serde_json::to_vec(&(ad, href)).expect("ad values serialize");
    let digest = format!("{:x}", Sha256::digest(saved));
    digest[..12].to_owned()
}

fn local_ad(
    id: String,
    index: usize,
    title: String,
    values: Values,
    revision: String,
) -> PreparedAd {
    PreparedAd {
        local: DirectLocalAd {
            id,
            number: index + 1,
            title,
            linked: None,
            outdated: false,
            comparison: None,
        },
        values,
        revision,
    }
}

/// Use the same Gate 0 landing and saved URL template as the launch preview.
async fn product_final_url(
    state: &AppState,
    user: &CurrentUser,
    scope: Scope,
    product: Uuid,
) -> ApiResult<Option<String>> {
    use guru_domain::{rsya_build, search_build};
    let pool = &state.pool;
    let project = scope.project;
    let Some(landing) = guru_db::marketing::get(pool, user.id, project)
        .await?
        .and_then(|row| serde_json::from_value::<Platform>(row.platform).ok())
        .and_then(|mut platform| platform.products.remove(&product))
        .map(|url| search_build::landing_url(&url))
        .and_then(filled)
    else {
        return Ok(None);
    };
    let template = if scope.placement == "yandex_search" {
        guru_db::product_search::build(pool, user.id, project, product)
            .await?
            .map(|row| row.utm_template)
            .unwrap_or_default()
    } else {
        guru_db::product_rsya::rsya_build(pool, user.id, project, product)
            .await?
            .and_then(|row| filled(row.utm_template))
            .unwrap_or_else(|| rsya_build::UTM_TEMPLATE.to_owned())
    };
    Ok(Some(
        filled(search_build::final_url(&landing, &template)).unwrap_or(landing),
    ))
}

fn comparison_view(
    ad: &PreparedAd,
    link: &db::Link,
    responsive: Option<&DirectSearchAd>,
) -> DirectAdComparison {
    use DirectAdComparisonState::*;
    let observed = &link.observation;
    let state = match (observed.observed_at, observed.observed_issue.as_deref()) {
        (None, _) => RefreshRequired,
        (Some(_), Some("ad_missing")) => AdMissing,
        (Some(_), Some(_)) => Unavailable,
        (Some(_), None) => Current,
    };
    let direct = if matches!(state, Current) {
        Values {
            title: observed.observed_title.clone(),
            text: observed.observed_text.clone(),
            href: observed.observed_href.clone(),
            // Ads.get does not expose the selected action button in its documented fields.
            button: None,
        }
    } else {
        Values::default()
    };
    let mut fields = comparison::fields(&ad.values, &direct, ad.values.button.is_some());
    if matches!(state, Current)
        && let Some(responsive) = responsive.filter(|ad| ad.responsive)
    {
        if let Some(titles) = &responsive.titles {
            fields[0] = comparison::compare_variants(
                comparison::Field::Title,
                ad.values.title.clone(),
                titles,
            );
        }
        if let Some(texts) = &responsive.texts {
            fields[1] = comparison::compare_variants(
                comparison::Field::Text,
                ad.values.text.clone(),
                texts,
            );
        }
    }
    DirectAdComparison {
        ad_id: link.external_ad.clone(),
        observed_at: observed.observed_at,
        local_revision: ad.revision.clone(),
        state,
        fields,
    }
}

async fn context(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    placement: CompanyLaunchPlacement,
    group: Uuid,
) -> ApiResult<Context> {
    let placement_key = match placement {
        CompanyLaunchPlacement::Search => "yandex_search",
        CompanyLaunchPlacement::Rsya => "yandex_rsya",
    };
    let scope = Scope {
        project,
        product,
        placement: placement_key,
        group,
    };
    let (page, ads) = if let Some(product) = product {
        require_product(state, user, project, product).await?;
        let key = format!("product:{product}");
        let page = pages(state, user, project)
            .await?
            .into_iter()
            .find(|p| p.key == key);
        let href = product_final_url(state, user, scope, product).await?;
        let ads = match placement {
            CompanyLaunchPlacement::Search => {
                let rows =
                    guru_db::product_search::groups(&state.pool, user.id, project, product).await?;
                let row = rows
                    .into_iter()
                    .find(|row| row.id == group)
                    .ok_or(ApiError::NotFound)?;
                let ads: Vec<guru_domain::search_build::Ad> =
                    serde_json::from_value(row.ads.0).unwrap_or_default();
                // Search slots are append-only within a group. Copying a group creates a new group ID.
                ads.into_iter()
                    .enumerate()
                    .filter(|(_, ad)| ad.counted())
                    .map(|(index, ad)| {
                        let revision = revision(&ad, &href);
                        let values = Values {
                            title: filled(ad.title.clone()),
                            text: filled(ad.text),
                            href: href.clone(),
                            button: None,
                        };
                        local_ad((index + 1).to_string(), index, ad.title, values, revision)
                    })
                    .collect()
            }
            CompanyLaunchPlacement::Rsya => {
                let rows =
                    guru_db::product_rsya::rsya_groups(&state.pool, user.id, project, product)
                        .await?;
                let row = rows
                    .into_iter()
                    .find(|row| row.id == group)
                    .ok_or(ApiError::NotFound)?;
                let ads: Vec<guru_domain::rsya_build::Ad> =
                    serde_json::from_value(row.ads.0).unwrap_or_default();
                ads.into_iter()
                    .enumerate()
                    .filter_map(|(index, ad)| {
                        use guru_domain::rsya_build::Cta;
                        let label = ad
                            .headings
                            .iter()
                            .chain(&ad.texts)
                            .find(|value| !value.trim().is_empty())?
                            .clone();
                        let button = match ad.cta {
                            Cta::None => "none",
                            Cta::Auto => "auto",
                            Cta::LearnMore => "learn_more",
                            Cta::GoToSite => "go_to_site",
                            Cta::Order => "order",
                        };
                        let revision = revision(&ad, &href);
                        let values = Values {
                            title: comparison::single(ad.headings),
                            text: comparison::single(ad.texts),
                            href: href.clone(),
                            button: Some(button.to_owned()),
                        };
                        Some(local_ad(ad.id, index, label, values, revision))
                    })
                    .collect()
            }
        };
        (page, ads)
    } else {
        require_project(state, user, project).await?;
        let launch = company_launch::load_launch(state, user, project, placement, group).await?;
        let page = launch.page.and_then(|page| {
            Some(EvalLandingPage {
                url: destination(&page.url)?,
                key: page.key,
                name: page.name,
                product_id: None,
            })
        });
        let revision = launch.version.to_string();
        let settings = launch.settings;
        let values = Values {
            title: filled(settings.headline.clone()),
            text: filled(settings.ad_text),
            href: launch.final_url,
            button: None,
        };
        let ads = (values.title.is_some() || values.text.is_some())
            .then(|| local_ad("1".to_owned(), 0, settings.headline, values, revision))
            .into_iter()
            .collect();
        (page, ads)
    };
    Ok(Context { scope, page, ads })
}

fn belongs(link: &Confirmation, page: &EvalLandingPage) -> bool {
    link.page_key == page.key && link.page_url == page.url && link.product_id == page.product_id
}

fn confirmed(links: &[&Confirmation], page: &EvalLandingPage, group: &str, ad: &str) -> bool {
    [("ad", ad), ("group", group), ("campaign", "")]
        .into_iter()
        .find_map(|(kind, id)| {
            links
                .iter()
                .find(|link| link.entity_kind == kind && link.entity_id == id)
        })
        .is_some_and(|link| belongs(link, page))
}

struct Lookup {
    view: DirectAdLinkView,
    account: String,
}

#[derive(Clone, Copy)]
enum Inventory {
    Reports,
    Campaign(Uuid),
    All,
}

fn selection(link: &db::Link) -> DirectAdSelection {
    DirectAdSelection {
        registry_id: link.campaign_id,
        group_id: link.external_group.clone(),
        ad_id: link.external_ad.clone(),
    }
}

/// The same account and group must remain bound when refreshing a saved group.
async fn refresh_search_groups(
    state: &AppState,
    user: &CurrentUser,
    scope: Scope,
    campaign: &guru_db::evaluation::CampaignRow,
    links: &[&mut db::Link],
    attempt_at: DateTime<Utc>,
) -> ApiResult<()> {
    let mut seen = BTreeSet::new();
    let linked: Vec<_> = links
        .iter()
        .filter(|link| seen.insert(link.external_group.clone()))
        .collect();
    if linked.is_empty() {
        return Ok(());
    }
    let account = yandex::account(state, user, scope.project, Source::Direct).await?;
    let api = &state.integrations.yandex;
    for link in linked {
        let eligible = account.resource_id.as_deref() == Some(link.account_id.as_str())
            && account.resource_campaigns.contains(&campaign.external_id);
        let facts = if eligible {
            yandex::with_token(state, &account, |token| {
                let login = account.resource_client_login.as_deref();
                async move {
                    api.direct_search_group(
                        &token,
                        &campaign.external_id,
                        &link.external_group,
                        login,
                    )
                    .await
                }
            })
            .await
            .ok()
        } else {
            None
        };
        let snapshot = facts
            .map(serde_json::to_value)
            .transpose()
            .map_err(|error| ApiError::Internal(error.to_string()))?;
        db::observe_search_group(&state.pool, scope, link, attempt_at, snapshot.as_ref()).await?;
    }
    Ok(())
}

async fn lookup(
    state: &AppState,
    user: &CurrentUser,
    context: &Context,
    inventory: Inventory,
) -> ApiResult<Lookup> {
    let scope = context.scope;
    let mut result = Lookup {
        account: String::new(),
        view: DirectAdLinkView {
            ads: Vec::new(),
            search_groups: Vec::new(),
            candidates: Vec::new(),
            reason: None,
        },
    };
    result.view.ads = context.ads.iter().map(|ad| ad.local.clone()).collect();
    let Some(page) = context.page.as_ref() else {
        result.view.reason = Some(DirectAdLinkReason::PageMissing);
        return Ok(result);
    };
    if context.ads.is_empty() && scope.placement != "yandex_search" {
        result.view.reason = Some(DirectAdLinkReason::AdMissing);
        return Ok(result);
    }
    let source = yandex::reload_view(state, user, scope.project, Source::Direct).await?;
    let Some(resource) = source
        .resource
        .filter(|_| source.state == ConnectionState::Connected)
    else {
        result.view.reason = Some(DirectAdLinkReason::AccountUnavailable);
        return Ok(result);
    };
    result.account.clone_from(&resource.id);
    let (data, history, mut saved) = tokio::try_join!(
        guru_db::evaluation::load(&state.pool, user.id, scope.project),
        evaluation_landings::placement_history(&state.pool, scope.project, scope.placement),
        db::list(&state.pool, scope),
    )?;
    if context.ads.is_empty() && saved.is_empty() {
        result.view.reason = Some(DirectAdLinkReason::AdMissing);
        return Ok(result);
    }
    let mut has_confirmation = false;
    let mut observed_link = false;
    let mut eligible = Vec::new();
    let attempt_at = Utc::now();
    let mut inventory_failure = None;
    let today = forecasting::today();
    let mut group_campaigns = BTreeMap::new();
    for campaign in data.campaigns.iter().filter(|campaign| {
        campaign.family == "yandex_direct"
            && (resource.owner.eq_ignore_ascii_case(&campaign.account_id)
                || resource.id == campaign.account_id)
            && resource.campaigns.contains(&campaign.external_id)
            && campaign.direct_inventory.as_ref().is_none_or(|inventory| {
                inventory
                    .0
                    .placements
                    .iter()
                    .any(|placement| placement == scope.placement)
            })
            && (!campaign.inventory_only || campaign.direct_inventory.is_some())
    }) {
        let Some(history) = history.get(&campaign.id) else {
            continue;
        };
        let active = active_confirmations(history, today);
        let links: Vec<_> = history
            .iter()
            .filter(|link| active.contains(&link.id))
            .collect();
        if !links.iter().any(|link| belongs(link, page)) {
            continue;
        }
        has_confirmation = true;
        let mut observed = reported_ads(&data, campaign.id, scope.placement);
        let mut live = false;
        let refresh = matches!(inventory, Inventory::All)
            || matches!(inventory, Inventory::Campaign(id) if id == campaign.id);
        let mut links_for_page: Vec<_> = saved
            .iter_mut()
            .filter(|linked| {
                linked.campaign_id == campaign.id
                    && linked.account_id == resource.id
                    && linked.page_key == page.key
                    && linked.page_url == page.url
                    && confirmed(&links, page, &linked.external_group, &linked.external_ad)
            })
            .collect();
        eligible.extend(
            links_for_page
                .iter()
                .map(|link| (link.local_ad.clone(), selection(link))),
        );
        if scope.placement == "yandex_search" {
            for link in &links_for_page {
                group_campaigns.insert(
                    (campaign.id, link.external_group.clone()),
                    campaign.external_id.clone(),
                );
            }
            if matches!(inventory, Inventory::All) {
                refresh_search_groups(state, user, scope, campaign, &links_for_page, attempt_at)
                    .await?;
            }
        }
        if refresh {
            let response =
                direct_inventory(state, user, scope.project, campaign, scope.placement).await;
            match &response {
                Ok(ads) => {
                    observed = ads
                        .iter()
                        .map(|ad| {
                            (
                                ad.group.clone(),
                                ad.id.clone(),
                                destination(&ad.href).into_iter().collect(),
                            )
                        })
                        .collect();
                    live = true;
                }
                Err(error) => {
                    tracing::debug!(?error, "Direct ad inventory unavailable");
                    inventory_failure = Some(match error {
                        ApiError::Validation {
                            field: "placement", ..
                        } => DirectAdLinkReason::PlacementUnavailable,
                        ApiError::Validation {
                            field: "account", ..
                        } => DirectAdLinkReason::AccountUnavailable,
                        ApiError::Yandex { code, .. }
                            if guru_domain::yandex::DENIALS.contains(code) =>
                        {
                            DirectAdLinkReason::AccountUnavailable
                        }
                        _ => DirectAdLinkReason::InventoryUnavailable,
                    });
                    if campaign.inventory_only
                        || matches!(
                            error,
                            ApiError::Validation {
                                field: "placement",
                                ..
                            }
                        )
                    {
                        observed.clear();
                        live = true;
                    }
                }
            }
            for link in &mut links_for_page {
                let snapshot = match &response {
                    Ok(ads) => match ads
                        .iter()
                        .find(|ad| ad.id == link.external_ad && ad.group == link.external_group)
                    {
                        Some(ad) => db::Observation {
                            observed_title: ad.title.clone(),
                            observed_text: ad.text.clone(),
                            observed_href: filled(ad.href.clone()),
                            ..Default::default()
                        },
                        None => db::Observation {
                            observed_issue: Some("ad_missing".to_owned()),
                            ..Default::default()
                        },
                    },
                    Err(_) => db::Observation {
                        observed_issue: Some("unavailable".to_owned()),
                        ..Default::default()
                    },
                };
                link.observation = db::Observation {
                    observed_at: Some(attempt_at),
                    ..snapshot
                };
                db::observe(&state.pool, scope, link).await?;
                observed_link = true;
            }
        }
        let candidate = |group_id, ad_id| DirectAdCandidate {
            selection: DirectAdSelection {
                registry_id: campaign.id,
                group_id,
                ad_id,
            },
            campaign_id: campaign.external_id.clone(),
            campaign_name: campaign.name.clone(),
        };
        for (group, ad, urls) in &observed {
            if urls
                .iter()
                .all(|url| comparison::same_landing(url, &page.url))
                && confirmed(&links, page, group, ad)
            {
                result
                    .view
                    .candidates
                    .push(candidate(group.clone(), ad.clone()));
            }
        }
        // A saved choice was already verified by Direct or a confirmed report. Preserve it
        // while the same registry proof is current, unless newer evidence contradicts it.
        for linked in links_for_page {
            let selection = candidate(linked.external_group.clone(), linked.external_ad.clone());
            if result
                .view
                .candidates
                .iter()
                .any(|row| row.selection == selection.selection)
            {
                continue;
            }
            if !live && !observed.iter().any(|(_, id, _)| id == &linked.external_ad) {
                result.view.candidates.push(selection);
            }
        }
    }
    if !group_campaigns.is_empty() {
        let gallery_target =
            super::direct_campaign_status::gallery_target(state, user, scope.project, page).await?;
        let mut observations: BTreeMap<_, _> = db::search_groups(&state.pool, scope)
            .await?
            .into_iter()
            .filter(|row| {
                row.account_id == resource.id
                    && row.page_key == page.key
                    && row.page_url == page.url
            })
            .map(|row| ((row.campaign_id, row.external_group.clone()), row))
            .collect();
        result.view.search_groups = group_campaigns
            .iter()
            .map(|(key, campaign)| {
                let observation = observations.remove(key);
                let checked_at = observation.as_ref().and_then(|row| row.observed_at);
                let refresh_failed = observation
                    .as_ref()
                    .is_some_and(|row| row.observed_at != Some(row.attempted_at));
                let mut facts = observation
                    .and_then(|row| row.snapshot)
                    .and_then(|snapshot| {
                        serde_json::from_value::<DirectSearchGroupSnapshot>(snapshot.0).ok()
                    });
                if let Some(ads) = facts.as_mut().and_then(|facts| facts.ads.as_mut()) {
                    for ad in ads {
                        let linked = eligible.iter().any(|(_, selection)| {
                            selection.registry_id == key.0
                                && selection.group_id == key.1
                                && selection.ad_id == ad.id
                        });
                        let Some(target) = gallery_target.filter(|_| linked) else {
                            ad.gallery = None;
                            continue;
                        };
                        if let Some(gallery) = ad.gallery.as_mut() {
                            gallery.filter_configured = gallery.filter_for(target);
                            gallery.href_matches = gallery
                                .href
                                .as_deref()
                                .and_then(destination)
                                .filter(|url| !url.to_ascii_lowercase().contains("%7b"))
                                .map(|actual| comparison::same_landing(&actual, &page.url));
                        }
                    }
                }
                DirectSearchGroupView {
                    campaign_id: campaign.clone(),
                    group_id: key.1.clone(),
                    checked_at,
                    refresh_failed,
                    gallery_target,
                    facts,
                }
            })
            .collect();
    }
    if observed_link {
        saved = db::list(&state.pool, scope).await?;
    }
    for (ad, draft) in result.view.ads.iter_mut().zip(&context.ads) {
        if let Some(saved) = saved.iter().find(|row| row.local_ad == ad.id) {
            let selection = selection(saved);
            let current = eligible
                .iter()
                .any(|(local, selected)| local == &ad.id && selected == &selection);
            if current {
                let responsive = group_campaigns
                    .get(&(saved.campaign_id, saved.external_group.clone()))
                    .and_then(|campaign| {
                        result.view.search_groups.iter().find(|group| {
                            &group.campaign_id == campaign
                                && group.group_id == saved.external_group
                                && group.checked_at == saved.observation.observed_at
                                && !group.refresh_failed
                        })
                    })
                    .and_then(|group| group.facts.as_ref()?.ads.as_ref())
                    .and_then(|ads| ads.iter().find(|ad| ad.id == saved.external_ad));
                ad.comparison = Some(comparison_view(draft, saved, responsive));
            }
            ad.linked = (saved.account_id == resource.id
                && saved.page_key == page.key
                && saved.page_url == page.url
                && result
                    .view
                    .candidates
                    .iter()
                    .any(|row| row.selection == selection))
            .then_some(selection);
            ad.outdated = ad.linked.is_none();
        }
    }
    result.view.reason = if inventory_failure.is_some() {
        inventory_failure
    } else if result.view.candidates.is_empty() {
        Some(if has_confirmation {
            DirectAdLinkReason::NoAdEvidence
        } else {
            DirectAdLinkReason::NoConfirmation
        })
    } else {
        None
    };
    Ok(result)
}

#[utoipa::path(get, path = "/api/projects/{id}/implementation/direct-ad-links/{placement}/{group}", tag = "implementation",
    params(("id" = Uuid, Path), ("placement" = CompanyLaunchPlacement, Path), ("group" = Uuid, Path), DirectAdLinkQuery),
    responses((status = 200, body = DirectAdLinkView), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_links(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, placement, group)): Path<(Uuid, CompanyLaunchPlacement, Uuid)>,
    Query(query): Query<DirectAdLinkQuery>,
) -> ApiResult<Json<DirectAdLinkView>> {
    let context = context(&state, &user, project, query.product_id, placement, group).await?;
    let inventory = if query.from_direct.unwrap_or(false) {
        Inventory::All
    } else {
        Inventory::Reports
    };
    Ok(Json(lookup(&state, &user, &context, inventory).await?.view))
}

#[utoipa::path(put, path = "/api/projects/{id}/implementation/direct-ad-links/{placement}/{group}", tag = "implementation",
    params(("id" = Uuid, Path), ("placement" = CompanyLaunchPlacement, Path), ("group" = Uuid, Path), DirectAdLinkQuery),
    request_body = DirectAdLinkInput,
    responses((status = 200, body = DirectAdLinkView), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn save_link(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, placement, group)): Path<(Uuid, CompanyLaunchPlacement, Uuid)>,
    Query(query): Query<DirectAdLinkQuery>,
    Json(input): Json<DirectAdLinkInput>,
) -> ApiResult<Json<DirectAdLinkView>> {
    let context = context(&state, &user, project, query.product_id, placement, group).await?;
    let page = context
        .page
        .as_ref()
        .ok_or_else(|| ApiError::validation("page", "Выберите страницу запуска."))?;
    if !context.ads.iter().any(|ad| ad.local.id == input.local_ad) {
        return Err(ApiError::validation(
            "local_ad",
            "Выберите сохранённое объявление GURU.",
        ));
    }
    let includes = |result: &Lookup| {
        result
            .view
            .candidates
            .iter()
            .any(|candidate| candidate.selection == input.selection)
    };
    let mut result = lookup(&state, &user, &context, Inventory::Reports).await?;
    if !includes(&result) {
        result = lookup(
            &state,
            &user,
            &context,
            Inventory::Campaign(input.selection.registry_id),
        )
        .await?;
    }
    if !includes(&result) {
        return Err(ApiError::validation(
            "selection",
            "Группа и объявление не подтверждены для этой страницы в реестре.",
        ));
    }
    if !db::save(
        &state.pool,
        context.scope,
        &db::Link {
            local_ad: input.local_ad.clone(),
            page_key: page.key.clone(),
            page_url: page.url.clone(),
            account_id: result.account,
            campaign_id: input.selection.registry_id,
            external_group: input.selection.group_id.clone(),
            external_ad: input.selection.ad_id.clone(),
            observation: db::Observation::default(),
        },
    )
    .await?
    {
        return Err(ApiError::validation(
            "selection",
            "Эта группа Директа уже связана с другой группой РСЯ в GURU.",
        ));
    }
    if let Some(ad) = result
        .view
        .ads
        .iter_mut()
        .find(|ad| ad.id == input.local_ad)
    {
        if ad.linked.as_ref() != Some(&input.selection) {
            ad.comparison = None;
        }
        ad.linked = Some(input.selection);
        ad.outdated = false;
    }
    Ok(Json(result.view))
}
