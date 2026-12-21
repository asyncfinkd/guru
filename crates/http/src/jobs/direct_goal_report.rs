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
use guru_integrations::yandex::direct::ReportRequest;
use guru_jobs::{Job, JobError};
use uuid::Uuid;

use super::direct_auxiliary::{
    self as auxiliary, AuxiliaryKind, AuxiliaryReport, AuxiliaryState, Read,
};
use crate::AppState;
use crate::error::ApiResult;
use crate::extract::CurrentUser;
use crate::jobs::direct_import::db;
use crate::routes::evaluation_import::name_of;
use crate::routes::traffic_readiness::metrika_fields;
use crate::routes::yandex::reload_view;

pub(crate) type Selections = BTreeMap<(String, Tool), DirectGoalSelection>;

pub(crate) async fn selections(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    account: &Account,
    campaigns: &[CampaignRow],
) -> ApiResult<Selections> {
    let today = control_day(Utc::now());
    selections_for_window(state, user, project, account, campaigns, (today, today)).await
}

pub(crate) async fn selections_for_window(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    account: &Account,
    campaigns: &[CampaignRow],
    (from, to): (NaiveDate, NaiveDate),
) -> ApiResult<Selections> {
    use crate::routes::evaluation_landings::whole_campaign_page;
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
    let mut scopes = BTreeMap::new();
    let mut products = BTreeSet::new();
    for tool in [Tool::YandexSearch, Tool::YandexRsya] {
        let history =
            guru_db::evaluation_landings::placement_history(&state.pool, project, &name_of(&tool))
                .await?;
        for campaign in &campaigns {
            let links = history
                .get(&campaign.id)
                .map(Vec::as_slice)
                .unwrap_or_default();
            let whole = whole_campaign_page(links, from, to);
            if whole.is_none()
                && links.iter().any(|link| {
                    link.entity_kind == "campaign"
                        && link.effective_from.is_none_or(|day| day <= to)
                })
            {
                continue;
            }
            let product = whole
                .map(|link| link.product_id)
                .unwrap_or(campaign.product_id);
            let mut entities = BTreeSet::new();
            if links
                .iter()
                .filter(|link| link.effective_from.is_none_or(|date| date <= to))
                .filter(|link| {
                    link.effective_from.is_some_and(|date| date > from)
                        || entities.insert((&link.entity_kind, &link.entity_id))
                })
                .any(|link| {
                    link.product_id != product
                        || whole.is_some_and(|page| page.page_url != link.page_url)
                })
            {
                continue;
            }
            if let Some(id) = product {
                products.insert(id);
            }
            scopes.insert(
                (campaign.external_id.clone(), tool),
                (campaign, product, whole.map(|link| link.page_url.clone())),
            );
        }
    }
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
            product_goals.insert(id, (goal, page.url));
        }
    }
    let mut selections = Selections::new();
    for ((external, tool), (campaign, product, page_url)) in scopes {
        let Some(goal_id) = (match product {
            Some(id) => product_goals
                .get(&id)
                .filter(|(_, url)| page_url.as_ref().is_none_or(|page| page == url))
                .map(|(goal, _)| goal.as_str()),
            None => company_goal,
        }) else {
            continue;
        };
        selections.insert(
            (external, tool),
            DirectGoalSelection {
                campaign: campaign.external_id.clone(),
                registry_campaign: campaign.id.to_string(),
                product_id: product.map(|id| id.to_string()),
                counter_id: counter.id.clone(),
                goal_id: goal_id.into(),
            },
        );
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
    pub diagnostics: Vec<AuxiliaryReport>,
}

pub(super) async fn read(
    state: &AppState,
    account: &Account,
    selected: &Selections,
    (from, to): (NaiveDate, NaiveDate),
    job: &Job,
    progress: &mut BTreeMap<String, String>,
) -> Result<GoalReports, JobError> {
    let project = job
        .project_id
        .ok_or_else(|| JobError::fatal("authorization_required"))?;
    let user = job
        .requested_by
        .ok_or_else(|| JobError::fatal("authorization_required"))?;
    let mut response = GoalReports {
        results: BTreeMap::new(),
        pending: 0,
        diagnostics: Vec::new(),
    };
    let mut campaigns_by_goal = BTreeMap::<_, BTreeSet<_>>::new();
    for selection in selected.values() {
        campaigns_by_goal
            .entry(selection.goal_id.as_str())
            .or_default()
            .insert(selection.campaign.as_str());
    }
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
                    job.id,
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
        let report = auxiliary::read(state, job, &current, &request, Some(goal), progress).await?;
        response.pending = response.pending.max(report.delay());
        let parsed = match &report {
            Read::Ready(text) => Some(goal_report::parse(text, goal, &campaigns)),
            _ => None,
        };
        let column = format!("Conversions_{goal}_{ATTRIBUTION}");
        for (key, selection) in selected.iter().filter(|(_, s)| s.goal_id == goal) {
            let (mut status, mut reason, http_status) = report.status();
            let mut conversions = None;
            if let Some(parsed) = &parsed {
                let missing_column = matches!(&report, Read::Ready(text) if !text.lines().next().unwrap_or_default().split('\t').any(|h| h == column));
                let problem = match parsed {
                    Err(_) => Some("invalid_goal_report"),
                    Ok(_) if missing_column => Some("missing_goal_column"),
                    Ok(rows) => match rows.get(key) {
                        Some(Some(value)) => {
                            conversions = Some(*value);
                            None
                        }
                        Some(None) => Some("missing_goal_value"),
                        None => Some("missing_goal_row"),
                    },
                };
                if let Some(problem) = problem {
                    status = AuxiliaryState::Incomplete;
                    reason = Some(problem.to_owned());
                }
            }
            response.diagnostics.push(AuxiliaryReport {
                kind: AuxiliaryKind::Goal,
                campaign_id: key.0.clone(),
                placement: key.1,
                goal_id: Some(selection.goal_id.clone()),
                from,
                to,
                status,
                reason,
                http_status,
                retained: false,
            });
            response.results.insert(
                key.clone(),
                DirectGoalResult {
                    selection: selection.clone(),
                    attribution: ATTRIBUTION.into(),
                    conversions,
                },
            );
        }
    }
    Ok(response)
}
