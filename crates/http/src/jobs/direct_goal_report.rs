//! Scope proof and optional report columns of the Direct API import.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{NaiveDate, Utc};
use guru_db::evaluation::CampaignRow;
use guru_db::oauth_accounts::Account;
use guru_domain::direct_goal_report::{
    self as goal_report, ATTRIBUTION, DirectGoalResult, DirectGoalSelection,
};
use guru_domain::evaluation_ledger;
use guru_domain::evaluation_tools::Tool;
use guru_domain::metrika_company::confirmed_goal;
use guru_domain::passport_metrics::control_day;
use guru_domain::yandex::{ConnectionState, Source};
use guru_integrations::yandex::direct::{ReportOutcome, ReportRequest};
use guru_jobs::JobError;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::extract::CurrentUser;
use crate::jobs::direct_import::{db, job_error};
use crate::routes::evaluation_import::name_of;
use crate::routes::traffic_readiness::metrika_fields;
use crate::routes::yandex::{reload_view, with_token};

pub(crate) type Selections = BTreeMap<(String, Tool), DirectGoalSelection>;

pub(crate) async fn selections(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    account: &Account,
    campaigns: &[CampaignRow],
) -> ApiResult<Selections> {
    let source = reload_view(state, user, project, Source::Metrika).await?;
    let Some(counter) = source
        .resource
        .filter(|_| source.state == ConnectionState::Connected)
    else {
        return Ok(Selections::new());
    };
    let fields = metrika_fields(&state.pool, user, project).await?;
    let company_goal = confirmed_goal(&fields, Some(&counter.id));
    let login = account
        .resource_client_login
        .as_deref()
        .or(account.resource_owner.as_deref())
        .unwrap_or(&account.login);
    let campaigns: Vec<_> = campaigns
        .iter()
        .filter(|campaign| {
            campaign.family == "yandex_direct"
                && account.resource_campaigns.contains(&campaign.external_id)
                && (campaign.account_id.eq_ignore_ascii_case(login)
                    || account.resource_id.as_deref() == Some(campaign.account_id.as_str()))
        })
        .collect();
    if campaigns.is_empty() {
        return Ok(Selections::new());
    }
    let products: BTreeSet<_> = campaigns.iter().filter_map(|row| row.product_id).collect();
    let mut product_goals = BTreeMap::new();
    for (id, page) in super::webmaster_landing::product_pages(state, user.id, project).await? {
        if products.contains(&id)
            && let Some(goal) = super::metrika_landing::product_goal(
                state,
                user,
                project,
                id,
                &page.url,
                &counter.id,
                &fields,
            )
            .await?
        {
            product_goals.insert(id, goal);
        }
    }

    let today = control_day(Utc::now());
    let mut selections = Selections::new();
    for tool in [Tool::YandexSearch, Tool::YandexRsya] {
        let history =
            guru_db::evaluation_landings::placement_history(&state.pool, project, &name_of(&tool))
                .await?;
        for campaign in &campaigns {
            let Some(goal_id) = (match campaign.product_id {
                Some(id) => product_goals.get(&id).map(String::as_str),
                None => company_goal,
            }) else {
                continue;
            };
            let mut entities = BTreeSet::new();
            if history.get(&campaign.id).is_some_and(|items| {
                items
                    .iter()
                    .filter(|item| item.effective_from.is_none_or(|date| date <= today))
                    .filter(|item| entities.insert((&item.entity_kind, &item.entity_id)))
                    .any(|item| item.product_id != campaign.product_id)
            }) {
                // A separated group/page cannot stand for this entire campaign and placement.
                continue;
            }
            selections.insert(
                (campaign.external_id.clone(), tool),
                DirectGoalSelection {
                    campaign: campaign.external_id.clone(),
                    registry_campaign: campaign.id.to_string(),
                    product_id: campaign.product_id.map(|id| id.to_string()),
                    counter_id: counter.id.clone(),
                    goal_id: goal_id.into(),
                },
            );
        }
    }
    Ok(selections)
}

pub(crate) fn basis(selections: &Selections) -> Option<String> {
    (!selections.is_empty())
        .then(|| evaluation_ledger::digest(&selections.iter().collect::<Vec<_>>()))
}

pub(super) struct GoalReports {
    pub results: BTreeMap<(String, Tool), DirectGoalResult>,
    pub pending: u64,
    pub unavailable: bool,
}

pub(super) async fn read(
    state: &AppState,
    account: &Account,
    project: Uuid,
    user: Uuid,
    selected: &Selections,
    (from, to): (NaiveDate, NaiveDate),
    job_id: Uuid,
) -> Result<GoalReports, JobError> {
    let mut response = GoalReports {
        results: BTreeMap::new(),
        pending: 0,
        unavailable: false,
    };
    let mut campaigns_by_goal = BTreeMap::<_, BTreeSet<_>>::new();
    for selection in selected.values() {
        campaigns_by_goal
            .entry(selection.goal_id.as_str())
            .or_default()
            .insert(selection.campaign.as_str());
    }
    let yandex = &state.integrations.yandex;
    for (goal, campaigns) in campaigns_by_goal {
        let request = ReportRequest {
            name: format!(
                "GURU_GOAL_{}",
                evaluation_ledger::digest(&(
                    &account.resource_id,
                    from,
                    to,
                    goal,
                    ATTRIBUTION,
                    &campaigns,
                    job_id,
                ))
            ),
            report_type: "CAMPAIGN_PERFORMANCE_REPORT".into(),
            fields: ["CampaignId", "AdNetworkType", "Conversions"]
                .map(String::from)
                .to_vec(),
            date_from: from.to_string(),
            date_to: to.to_string(),
            client_login: account.resource_client_login.clone(),
            campaigns: campaigns.iter().map(|value| (*value).to_owned()).collect(),
        };
        let current =
            guru_db::oauth_accounts::get(&state.pool, user, project, Source::Direct.key())
                .await
                .map_err(db)?
                .filter(|current| {
                    current.id == account.id
                        && current.resource_id == account.resource_id
                        && current.resource_target == account.resource_target
                        && current.resource_client_login == account.resource_client_login
                        && campaigns.iter().all(|id| {
                            current
                                .resource_campaigns
                                .iter()
                                .any(|campaign| campaign == id)
                        })
                })
                .ok_or_else(|| JobError::fatal("binding_mismatch"))?;
        let report = with_token(state, &current, |token| {
            let request = &request;
            async move {
                yandex
                    .direct_report_with_goal(&token, request, Some(goal))
                    .await
            }
        })
        .await;
        let rows = match report {
            Ok(ReportOutcome::Ready(text)) => match goal_report::parse(&text, goal, &campaigns) {
                Ok(rows) => rows,
                Err(_) => {
                    response.unavailable = true;
                    continue;
                }
            },
            Ok(ReportOutcome::Pending { retry_after }) => {
                response.pending = response.pending.max(retry_after);
                continue;
            }
            Err(ApiError::Yandex {
                code: "authorization_revoked",
                ..
            }) => {
                return Err(JobError::fatal("authorization_revoked"));
            }
            Err(ApiError::Yandex { .. }) => {
                response.unavailable = true;
                continue;
            }
            Err(error) => return Err(job_error(error)),
        };
        for (key, selection) in selected.iter().filter(|(_, s)| s.goal_id == goal) {
            response.results.insert(
                key.clone(),
                DirectGoalResult {
                    selection: selection.clone(),
                    attribution: ATTRIBUTION.into(),
                    conversions: rows.get(key).copied().flatten(),
                },
            );
        }
    }
    Ok(response)
}
