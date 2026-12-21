//! Immutable company approvals from an existing Gate 3 launch draft.

use std::collections::BTreeSet;

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_db::product_paid_plan::{
    self as plans, CompanyApproval, CompanyApprovalResult, CompanySharedBudget, Placement,
};
use guru_domain::evaluation_tools::Tool;
use guru_domain::metrika_company::PrimaryGoal;
use guru_domain::money::valid_money;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::company_launch::{self, CompanyLaunchPlacement};
use crate::routes::company_rsya::CompanyRsyaPage;
use crate::routes::product_rsya_plan::{RsyaPlanComparison as PlanReportBasis, RsyaPlanDates};
use crate::routes::product_search_plan::revision;
use crate::routes::starting_point::require_project;
use guru_domain::evaluation_api::{DIRECT_REPORT_VAT, DIRECT_TIME_ZONE, DirectApiSlice};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/implementation/company-launch/{placement}/{group}/plan",
        get(get_company_plan).post(approve_company_plan),
    )
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CompanyPlanSource {
    pub group_id: Uuid,
    pub placement: Tool,
    pub page: CompanyRsyaPage,
    pub period: RsyaPlanDates,
    pub goal: PrimaryGoal,
    pub launch_version: i64,
    /// The exact strategy saved in the launch draft. Old approvals may have no strategy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompanyPlanVatMode {
    WithoutVat,
    WithVat,
}

impl CompanyPlanVatMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::WithoutVat => DIRECT_REPORT_VAT,
            Self::WithVat => "с НДС",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CompanyPlanSnapshot {
    #[serde(flatten)]
    pub source: CompanyPlanSource,
    /// The budget explicitly approved for this placement, in rubles.
    pub budget: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vat_mode: Option<CompanyPlanVatMode>,
    pub clicks: Option<u32>,
    pub conversions: Option<f64>,
    /// The separate campaign-level budget version, if the user linked one.
    pub shared_budget_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comparison: Option<PlanReportBasis>,
}

impl CompanyPlanSnapshot {
    /// Historical approvals explicitly confirmed VAT through the comparison basis.
    pub fn vat_label(&self) -> &str {
        self.vat_mode
            .map(CompanyPlanVatMode::label)
            .or_else(|| {
                self.comparison
                    .as_ref()
                    .map(|basis| basis.vat_mode.as_str())
            })
            .unwrap_or_default()
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CompanySharedBudgetSnapshot {
    pub placement: String,
    pub campaign_key: Uuid,
    pub name: String,
    pub period: RsyaPlanDates,
    pub budget: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyPlanVersion {
    pub id: Uuid,
    pub approved_at: DateTime<Utc>,
    pub snapshot: CompanyPlanSnapshot,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanySharedBudgetVersion {
    pub id: Uuid,
    pub approved_at: DateTime<Utc>,
    pub snapshot: CompanySharedBudgetSnapshot,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompanyPlanMissing {
    Page,
    Period,
    Goal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyPlanView {
    pub source: Option<CompanyPlanSource>,
    pub missing: Vec<CompanyPlanMissing>,
    pub revision: String,
    pub draft_budget: String,
    pub versions: Vec<CompanyPlanVersion>,
    pub campaign_budgets: Vec<CompanySharedBudgetVersion>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CompanySharedBudgetInput {
    Existing {
        version_id: Uuid,
    },
    Approve {
        campaign_key: Uuid,
        name: String,
        budget: String,
    },
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CompanyPlanApproval {
    pub revision: String,
    pub expected_latest: Option<Uuid>,
    pub budget: Option<String>,
    pub clicks: Option<u32>,
    pub conversions: Option<f64>,
    pub shared_budget: Option<CompanySharedBudgetInput>,
    #[serde(default)]
    pub comparison_confirmed: bool,
    pub vat_mode: Option<CompanyPlanVatMode>,
}

fn placement_of(placement: CompanyLaunchPlacement) -> (Placement, Tool) {
    match placement {
        CompanyLaunchPlacement::Search => (Placement::Search, Tool::YandexSearch),
        CompanyLaunchPlacement::Rsya => (Placement::Rsya, Tool::YandexRsya),
    }
}

fn decoded<T: for<'de> Deserialize<'de>>(value: Value) -> ApiResult<T> {
    serde_json::from_value(value).map_err(|error| ApiError::Internal(error.to_string()))
}

async fn load(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    placement: CompanyLaunchPlacement,
    group: Uuid,
) -> ApiResult<CompanyPlanView> {
    let (placement_key, tool) = placement_of(placement);
    let group_key = group.to_string();
    let (launch, versions, budgets) = tokio::try_join!(
        company_launch::load_launch(state, user, project, placement, group),
        async {
            Ok::<_, ApiError>(
                plans::company_versions(
                    &state.pool,
                    project,
                    placement_key.key(),
                    Some(&group_key),
                )
                .await?,
            )
        },
        async { Ok(plans::company_versions(&state.pool, project, "campaign", None).await?) },
    )?;
    let period = launch
        .settings
        .period_start
        .zip(launch.settings.period_end)
        .filter(|(start, end)| start <= end)
        .map(|(start, end)| RsyaPlanDates { start, end });
    let mut missing = Vec::new();
    if launch.page.is_none() {
        missing.push(CompanyPlanMissing::Page);
    }
    if period.is_none() {
        missing.push(CompanyPlanMissing::Period);
    }
    if launch.goal.is_none() {
        missing.push(CompanyPlanMissing::Goal);
    }
    let source = launch
        .page
        .zip(period)
        .zip(launch.goal)
        .map(|((page, period), goal)| CompanyPlanSource {
            group_id: group,
            placement: tool,
            page,
            period,
            goal,
            launch_version: launch.version,
            strategy: (!launch.settings.strategy.trim().is_empty())
                .then(|| launch.settings.strategy.clone()),
        });
    let versions = versions
        .into_iter()
        .map(|row| {
            Ok(CompanyPlanVersion {
                id: row.id,
                approved_at: row.approved_at,
                snapshot: decoded(row.snapshot.0)?,
            })
        })
        .collect::<ApiResult<Vec<_>>>()?;
    let linked: BTreeSet<_> = versions
        .iter()
        .filter_map(|row| row.snapshot.shared_budget_id)
        .collect();
    let mut seen = BTreeSet::new();
    let mut campaign_budgets = Vec::new();
    for row in budgets {
        let snapshot: CompanySharedBudgetSnapshot = decoded(row.snapshot.0)?;
        let current_period = source.as_ref().is_some_and(|source| {
            source.period.start == snapshot.period.start && source.period.end == snapshot.period.end
        });
        if (current_period && seen.insert(snapshot.campaign_key)) || linked.contains(&row.id) {
            campaign_budgets.push(CompanySharedBudgetVersion {
                id: row.id,
                approved_at: row.approved_at,
                snapshot,
            });
        }
    }
    Ok(CompanyPlanView {
        revision: revision(&source),
        source,
        missing,
        draft_budget: launch.settings.budget,
        versions,
        campaign_budgets,
    })
}

fn amount(value: &str) -> ApiResult<String> {
    value
        .trim()
        .replace([' ', '\u{00a0}', '\u{202f}'], "")
        .replace(',', ".")
        .parse::<Decimal>()
        .ok()
        .filter(|value| valid_money(*value))
        .map(|value| value.normalize().to_string())
        .ok_or_else(|| ApiError::validation("budget", "Укажите допустимую сумму в рублях."))
}

#[utoipa::path(get, path = "/api/projects/{id}/implementation/company-launch/{placement}/{group}/plan", tag = "implementation",
    params(("id" = Uuid, Path), ("placement" = CompanyLaunchPlacement, Path), ("group" = Uuid, Path)),
    responses((status = 200, body = CompanyPlanView), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_plan(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, placement, group)): Path<(Uuid, CompanyLaunchPlacement, Uuid)>,
) -> ApiResult<Json<CompanyPlanView>> {
    require_project(&state, &user, project).await?;
    Ok(Json(load(&state, &user, project, placement, group).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/implementation/company-launch/{placement}/{group}/plan", tag = "implementation",
    params(("id" = Uuid, Path), ("placement" = CompanyLaunchPlacement, Path), ("group" = Uuid, Path)),
    request_body = CompanyPlanApproval, responses((status = 200, body = CompanyPlanView), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn approve_company_plan(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, placement, group)): Path<(Uuid, CompanyLaunchPlacement, Uuid)>,
    Json(input): Json<CompanyPlanApproval>,
) -> ApiResult<Json<CompanyPlanView>> {
    require_project(&state, &user, project).await?;
    let current = load(&state, &user, project, placement, group).await?;
    if input.revision != current.revision {
        return Err(ApiError::Conflict(Value::Null));
    }
    let source = current.source.ok_or_else(|| {
        ApiError::validation(
            "revision",
            "Сохраните страницу, период и подтверждённую цель компании.",
        )
    })?;
    if input
        .conversions
        .is_some_and(|value| !value.is_finite() || value < 0.0)
    {
        return Err(ApiError::validation(
            "conversions",
            "Укажите неотрицательное количество конверсий.",
        ));
    }
    let shared_draft = match &input.shared_budget {
        Some(CompanySharedBudgetInput::Approve {
            campaign_key,
            name,
            budget,
        }) => {
            let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
            if name.is_empty() || name.chars().count() > 200 {
                return Err(ApiError::validation(
                    "name",
                    "Укажите название для общего бюджета кампании.",
                ));
            }
            let key = campaign_key.to_string();
            let snapshot = CompanySharedBudgetSnapshot {
                placement: "campaign".to_owned(),
                campaign_key: *campaign_key,
                name,
                period: source.period.clone(),
                budget: amount(budget)?,
            };
            Some((
                key,
                serde_json::to_value(snapshot)
                    .map_err(|error| ApiError::Internal(error.to_string()))?,
            ))
        }
        _ => None,
    };
    let shared = match &input.shared_budget {
        Some(CompanySharedBudgetInput::Existing { version_id }) => {
            Some(CompanySharedBudget::Existing(*version_id))
        }
        _ => shared_draft
            .as_ref()
            .map(|(key, snapshot)| CompanySharedBudget::Approve { key, snapshot }),
    };
    let launch_version = source.launch_version;
    // Older clients had a single checkbox explicitly confirming a budget without VAT.
    let vat_mode = input.vat_mode.or(input
        .comparison_confirmed
        .then_some(CompanyPlanVatMode::WithoutVat));
    let comparison = vat_mode
        .filter(|_| input.comparison_confirmed)
        .map(|mode| PlanReportBasis {
            coverage: match placement {
                CompanyLaunchPlacement::Search => DirectApiSlice::SearchPerf,
                CompanyLaunchPlacement::Rsya => DirectApiSlice::RsyaPerf,
            }
            .coverage()
            .to_owned(),
            time_zone: DIRECT_TIME_ZONE.to_owned(),
            vat_mode: mode.label().to_owned(),
        });
    let snapshot = serde_json::to_value(CompanyPlanSnapshot {
        source,
        budget: input.budget.as_deref().map(amount).transpose()?,
        currency: Some("RUB".to_owned()),
        vat_mode,
        clicks: input.clicks,
        conversions: input.conversions,
        shared_budget_id: None,
        comparison,
    })
    .map_err(|error| ApiError::Internal(error.to_string()))?;
    match plans::approve_company(
        &state.pool,
        CompanyApproval {
            project,
            group,
            placement: placement_of(placement).0,
            launch_version,
            expected_latest: input.expected_latest,
            snapshot,
            shared,
        },
    )
    .await?
    {
        CompanyApprovalResult::Saved => {
            Ok(Json(load(&state, &user, project, placement, group).await?))
        }
        CompanyApprovalResult::Conflict => Err(ApiError::Conflict(Value::Null)),
        CompanyApprovalResult::SharedBudgetUnavailable => Err(ApiError::validation(
            "shared_budget",
            "Выберите утверждённый бюджет кампании за тот же период.",
        )),
    }
}
