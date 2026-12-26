//! Gate 4 «Оценка и оптимизация» · what the imported data shows (docs/domain/02-gates-3-5.md «Active tool», «Nine
//! blocks», «Yandex Direct «Search» workspace»): the import history, per-tool states and «Фактические результаты»,
//! the nine «Аналитические разделы» and the Search panels of the company or of one product. Everything is derived
//! with `guru_domain::evaluation_view`; the web only formats.

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use guru_db::evaluation::{CampaignRow, EvaluationData, EvaluationProgress, ImportRow};
use guru_db::evaluation_plans::IterationRow;
use guru_domain::direct_goal_report::{ATTRIBUTION, DirectGoalResult, cpa as goal_cpa};
use guru_domain::evaluation_card::Facts;
use guru_domain::evaluation_import::{
    DirectReport, Metric, Metrics, Record, ReportType, StructureRow,
};
use guru_domain::evaluation_iteration::{
    Level as IterationLevel, Status as IterationStatus, TargetMetric,
};
use guru_domain::evaluation_ledger::{Change, Level, SearchKind, SearchProof};
use guru_domain::evaluation_plan::{self as plan, PlanCard, PlanReason};
use guru_domain::evaluation_tools::{self, Tool};
use guru_domain::evaluation_view::{
    self as view, AdStatus, Conclusion, Link, Recommendation, SearchDoc, SearchMetric, Snapshot,
    TrendReason, Verdict,
};

use super::evaluation_change_comparison::{self, EvalIteratedComparison};
use crate::AppState;
use crate::error::{ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::evaluation_import::{stored_meta, tool_of};
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new().route("/projects/{id}/evaluation/data", get(get_evaluation_data))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct EvaluationScopeQuery {
    /// The product subsection; absent = the company.
    pub product_id: Option<Uuid>,
}

/// History status of an import.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvalImportStatus {
    /// «Импортирован».
    Imported,
    /// «Обновлён с историей».
    Updated,
    /// «Заменён после подтверждения».
    Superseded,
    /// «Импорт выполнен, изменений нет».
    Unchanged,
    /// «Ошибка импорта».
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvalImportKind {
    Report,
    Structure,
    Failed,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalHistoryItem {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub file_name: String,
    pub kind: EvalImportKind,
    pub report_type: Option<ReportType>,
    pub search_kind: Option<SearchKind>,
    pub tool: Option<Tool>,
    pub status: EvalImportStatus,
    /// Campaign names (else ids) of the import.
    pub campaigns: Vec<String>,
    pub groups: u64,
    pub ads: u64,
    pub phrases: u64,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    /// `EvalImportFailure` of a failed import.
    #[schema(value_type = Option<Object>)]
    pub error: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub direct_goals: Vec<DirectGoalResult>,
}

/// «Фактические результаты» line of the active tool (legacy `g5EvalObservations`) with its plan / fact / deviation
/// card (legacy `g5EvalCard`, 02 «Plan, fact and deviation»).
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalObservationView {
    pub campaign: String,
    /// The registry campaign (for «Подтверждённая связь с кампанией Gate3»).
    pub campaign_id: Uuid,
    /// The cabinet id of the campaign.
    pub external_id: String,
    /// What the tool measures: `paid`, `organic`, `owned`, `earned` or `measurement` («Другой источник»).
    pub kind: String,
    pub product_id: Option<Uuid>,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub requested_period_end: Option<NaiveDate>,
    pub currency: String,
    pub time_zone: String,
    pub conversion_definition: String,
    #[schema(value_type = BTreeMap<String, String>)]
    pub metrics: Metrics,
    pub source: String,
    /// The linked Gate 3 plan id.
    pub plan_key: Option<String>,
    /// Why the plan column is empty (`null`: a comparable plan).
    pub plan_reason: Option<PlanReason>,
    /// «Показатель / единица · План · Факт · Отклонение».
    pub rows: Vec<EvalPlanFactRow>,
    /// «Динамика сопоставимого периода» (`null`: no comparable earlier period).
    pub dynamics: Option<EvalDynamicsView>,
    pub finance: EvalObservationFinance,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_goal: Option<EvalSelectedDirectGoal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_api: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direct_gallery: Option<guru_domain::direct_gallery::DirectGalleryMetrics>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalSelectedDirectGoal {
    pub result: DirectGoalResult,
    pub cpa: Option<Decimal>,
}

/// A row of the plan / fact / deviation table.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalPlanFactRow {
    pub metric: Metric,
    pub plan: Option<Decimal>,
    pub fact: Option<Decimal>,
    pub absolute: Option<Decimal>,
    pub relative: Option<Decimal>,
}

/// A metric change against the comparable earlier period.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalMetricDelta {
    pub metric: Metric,
    pub absolute: Option<Decimal>,
    pub relative: Option<Decimal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalDynamicsView {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub metrics: Vec<EvalMetricDelta>,
}

/// «Финансовая оценка» of one observation.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalObservationFinance {
    pub revenue: Option<Decimal>,
    pub orders: Option<Decimal>,
    pub gross: Option<Decimal>,
    pub profit: Option<Decimal>,
    pub cpa: Option<Decimal>,
    pub cac: Option<Decimal>,
    pub roas: Option<Decimal>,
    pub drr: Option<Decimal>,
    pub romi: Option<Decimal>,
}

/// «Совокупно · <инструмент>»: compatible slices added up once.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalTotalView {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub currency: String,
    pub metrics: Vec<EvalTotalMetric>,
    pub revenue: Option<Decimal>,
    pub profit: Option<Decimal>,
    pub romi: Option<Decimal>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalTotalMetric {
    pub metric: Metric,
    pub value: Option<Decimal>,
}

/// A Gate 3 campaign card listed under «План и прогноз» (legacy `g5EvalActivities`).
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalPlanLine {
    /// `<card>:<product_id>`, shown as «ID …».
    pub key: String,
    pub card: PlanCard,
    pub product_id: Uuid,
    pub tool: Tool,
    pub campaign_name: String,
    /// The Gate 3 «Статус запуска» (`''`, `draft`, `ready`, `launched`, `paused`).
    pub launch_status: String,
    pub budget: String,
}

/// A tool's import state in the scope.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalToolData {
    pub tool: Tool,
    /// «Загружено».
    pub loaded: bool,
    /// «Последняя загрузка: …».
    pub last_import_at: Option<DateTime<Utc>>,
    /// Ids of this tool's history entries, newest first.
    pub imports: Vec<Uuid>,
    pub observations: Vec<EvalObservationView>,
    /// «План, факт и отклонение» · «Совокупно …».
    pub totals: Vec<EvalTotalView>,
}

/// «0. Реестр кампаний» row.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalRegistryRow {
    /// The registry campaign (`null`: a campaign known only from a Direct structure).
    pub id: Option<Uuid>,
    pub external_id: String,
    pub name: String,
    pub tool: Option<Tool>,
    pub direct_placements: Vec<Tool>,
    pub account_id: String,
    pub campaign_type: String,
    pub conversion_definition: String,
    pub status: Option<AdStatus>,
    pub groups: u64,
    pub ads: u64,
    pub phrases: u64,
    pub landings: u64,
    pub regions: Vec<String>,
    pub last_import_at: Option<DateTime<Utc>>,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    pub source: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalSetupRow {
    pub campaign_id: String,
    pub campaign_name: String,
    pub group_id: String,
    pub group_name: String,
    pub ad_id: String,
    pub title: String,
    pub phrase_id: String,
    pub phrase: String,
}

/// «1. Настройка отчётности».
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalSetup {
    pub campaigns: u64,
    pub groups: u64,
    pub ads: u64,
    pub phrases: u64,
    /// The first 500 structure rows.
    pub rows: Vec<EvalSetupRow>,
    pub total_rows: u64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalSnapshotRow {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub campaign: String,
    pub report_type: ReportType,
    /// The canonical snapshot of its campaign and period (others are kept for the history).
    pub canonical: bool,
    pub spend: Option<Decimal>,
    pub impressions: Option<Decimal>,
    pub clicks: Option<Decimal>,
    pub ctr: Option<Decimal>,
    pub leads: Option<Decimal>,
    pub cpa: Option<Decimal>,
    pub source: String,
}

/// «2. Импорт данных и снимки периодов».
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalInput {
    pub loaded: Vec<ReportType>,
    pub structure_loaded: bool,
    pub snapshots: Vec<EvalSnapshotRow>,
}

/// «3. Рекламная оценка» campaign row.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalAdRow {
    pub campaign: String,
    pub spend: Decimal,
    pub impressions: Decimal,
    pub clicks: Decimal,
    pub ctr: Option<Decimal>,
    pub leads: Decimal,
    pub cr: Option<Decimal>,
    pub cpa: Option<Decimal>,
    pub status: AdStatus,
}

/// «Проблемные зоны» row.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalProblemRow {
    pub campaign: String,
    pub report_type: ReportType,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    pub condition: String,
    pub spend: Option<Decimal>,
    pub impressions: Option<Decimal>,
    pub clicks: Option<Decimal>,
    pub ctr: Option<Decimal>,
    pub conversions: Option<Decimal>,
    pub cr: Option<Decimal>,
    pub cpa: Option<Decimal>,
    pub verdict: Verdict,
}

/// «4. Связка с бизнесом» row.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalBridgeRow {
    pub created_at: DateTime<Utc>,
    pub campaign: String,
    pub leads: Option<Decimal>,
    pub orders: Option<Decimal>,
    pub lead_to_order: Option<Decimal>,
    pub spend: Option<Decimal>,
    pub cac: Option<Decimal>,
    pub revenue: Option<Decimal>,
    pub source: String,
}

/// «5. Финансовая оценка».
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalFinanceView {
    pub ready: bool,
    pub spend: Decimal,
    pub leads: Decimal,
    pub orders: Decimal,
    pub revenue: Decimal,
    pub cpa: Option<Decimal>,
    pub cac: Option<Decimal>,
    pub roas: Option<Decimal>,
    pub drr: Option<Decimal>,
    pub roi: Option<Decimal>,
}

/// «6. Журнал изменений» row: a structure event of an import, or a recorded change (`iteration`).
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalJournalRow {
    pub created_at: DateTime<Utc>,
    pub campaign: String,
    pub campaign_type: String,
    pub level: Option<Level>,
    pub change: Option<Change>,
    pub before: String,
    pub after: String,
    pub source: String,
    pub iteration: Option<EvalIterationView>,
}

/// A recorded change as entered.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalIterationView {
    pub id: Uuid,
    pub product_id: Option<Uuid>,
    pub campaign_id: Option<Uuid>,
    pub change_date: NaiveDate,
    pub level: IterationLevel,
    pub reason: String,
    pub hypothesis: String,
    pub target_metric: Option<TargetMetric>,
    pub check_date: Option<NaiveDate>,
    pub status: IterationStatus,
    pub outcome: String,
}

/// «7. Сравнение до / после» row.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalCompareRow {
    pub campaign: String,
    pub before_start: NaiveDate,
    pub before_end: NaiveDate,
    pub after_start: NaiveDate,
    pub after_end: NaiveDate,
    pub before_spend: Option<Decimal>,
    pub before_leads: Option<Decimal>,
    pub before_cpa: Option<Decimal>,
    pub after_spend: Option<Decimal>,
    pub after_leads: Option<Decimal>,
    pub after_cpa: Option<Decimal>,
    pub change: Option<Decimal>,
    pub conclusion: Conclusion,
}

/// «8. Финальное решение» row.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalDecisionRow {
    pub campaign_id: String,
    pub placement: Tool,
    pub report_id: Option<Uuid>,
    pub campaign: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub spend: Option<Decimal>,
    pub cpa: Option<Decimal>,
    pub recommendation: Recommendation,
    pub review: Option<view::DecisionReview>,
}

/// A metric change against the previous comparable report («Динамика»).
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalSearchDelta {
    pub metric: SearchMetric,
    pub before: Option<Decimal>,
    pub after: Option<Decimal>,
    pub absolute: Option<Decimal>,
    pub relative: Option<Decimal>,
}

/// «Уровень анализа»: the whole campaign or one group.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalSearchLevel {
    /// `null` = «Вся кампания · Все группы».
    pub group: Option<String>,
    #[schema(value_type = BTreeMap<String, String>)]
    pub metrics: BTreeMap<SearchMetric, Decimal>,
    /// The row sums of additive metrics and their difference to «Итого».
    #[schema(value_type = BTreeMap<String, String>)]
    pub detail: BTreeMap<Metric, Decimal>,
    #[schema(value_type = BTreeMap<String, String>)]
    pub delta: BTreeMap<Metric, Decimal>,
    pub total_used: bool,
    /// The previous comparable report, else why there is none.
    pub previous: Option<Uuid>,
    pub trend_reason: Option<TrendReason>,
    pub trend: Vec<EvalSearchDelta>,
}

/// A saved Search report.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalSearchImport {
    pub id: Uuid,
    pub file_name: String,
    pub created_at: DateTime<Utc>,
    pub campaign_id: String,
    pub campaign_name: String,
    pub account_id: String,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    /// The registry entry identifies one campaign inside a multi-campaign API report.
    pub registry_campaign_id: Option<Uuid>,
    pub from_api: bool,
    pub requested_period_end: Option<NaiveDate>,
    /// «историческая редакция».
    pub superseded: bool,
}

/// The loaded report of a Search panel.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalSearchCurrent {
    pub import: EvalSearchImport,
    pub proof: Option<SearchProof>,
    pub levels: Vec<EvalSearchLevel>,
    pub columns: Vec<String>,
    /// The report rows as in the file.
    pub rows: Vec<Vec<String>>,
    /// The «Итого» row as in the file.
    pub total: Option<Vec<String>>,
    /// Queries panel: rows without a query.
    pub rows_without_query: u64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalSearchPanel {
    pub kind: SearchKind,
    pub imports: Vec<EvalSearchImport>,
    pub current: Option<EvalSearchCurrent>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalMetrikaLanding {
    pub key: String,
    pub name: String,
    pub url: String,
    pub fact: Option<guru_domain::metrika_landing::MetrikaLandingFact>,
    pub issue: Option<guru_domain::metrika_landing::MetrikaLandingAttempt>,
    #[serde(skip)]
    pub(super) fact_history: Vec<guru_domain::metrika_landing::MetrikaLandingFact>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalWebmasterLanding {
    pub key: String,
    pub name: String,
    pub url: String,
    pub host_id: String,
    pub region: &'static str,
    pub device: &'static str,
    pub location: &'static str,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub expected_days: i64,
    pub checked_at: Option<chrono::DateTime<chrono::Utc>>,
    pub days: Vec<guru_domain::webmaster_landing::WebmasterLandingDay>,
    pub totals: Option<guru_domain::webmaster_landing::WebmasterLandingTotals>,
    pub query_period: Option<guru_domain::report_page_facts::ReportFactPeriod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query_checked_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query_coverage: Option<guru_domain::webmaster_queries::QueryCoverage>,
    pub query_exports: Vec<EvalWebmasterQueryExport>,
    pub queries: Vec<guru_domain::webmaster_queries::WebmasterQueryResult>,
    #[serde(skip)]
    pub(super) history: Vec<WebmasterPrevious>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalWebmasterQueryExport {
    pub region: String,
    pub queries: Vec<guru_domain::webmaster_queries::WebmasterQueryResult>,
}

#[derive(Debug)]
pub(super) struct WebmasterPrevious {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub checked_at: DateTime<Utc>,
    pub totals: guru_domain::webmaster_landing::WebmasterLandingTotals,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalWebmasterIndexPage {
    pub name: String,
    pub url: String,
    pub evidence: guru_domain::webmaster_product_index::ProductIndexEvidence,
    pub verified: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalWebmasterAttempt {
    pub page_key: String,
    pub checked_at: DateTime<Utc>,
    pub issue: Option<String>,
}

#[derive(Debug, Default, Serialize, ToSchema)]
pub struct EvalWebmasterMonitoring {
    pub index: Vec<EvalWebmasterIndexPage>,
    pub attempts: Vec<EvalWebmasterAttempt>,
}

/// Everything Gate 4 shows from imported data for the company or one product.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvaluationDataView {
    pub history: Vec<EvalHistoryItem>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub metrika_landings: Vec<EvalMetrikaLanding>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub webmaster_landings: Vec<EvalWebmasterLanding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webmaster_monitoring: Option<EvalWebmasterMonitoring>,
    pub tools: Vec<EvalToolData>,
    pub registry: Vec<EvalRegistryRow>,
    pub setup: EvalSetup,
    pub input: EvalInput,
    pub ad_rows: Vec<EvalAdRow>,
    /// The first 200 «Проблемные зоны».
    pub problems: Vec<EvalProblemRow>,
    pub bridge: Vec<EvalBridgeRow>,
    pub finance: EvalFinanceView,
    pub journal: Vec<EvalJournalRow>,
    pub compare: Vec<EvalCompareRow>,
    pub iteration_comparisons: Vec<EvalIteratedComparison>,
    pub decisions: Vec<EvalDecisionRow>,
    /// «План и прогноз»: the Gate 3 campaign cards of the scope (company: every product).
    pub plans: Vec<EvalPlanLine>,
    pub search: Vec<EvalSearchPanel>,
}

fn status_of(s: &str) -> EvalImportStatus {
    match s {
        "updated" => EvalImportStatus::Updated,
        "superseded" => EvalImportStatus::Superseded,
        "unchanged" => EvalImportStatus::Unchanged,
        "failed" => EvalImportStatus::Failed,
        _ => EvalImportStatus::Imported,
    }
}

fn parse<T: serde::de::DeserializeOwned>(value: &str) -> Option<T> {
    serde_json::from_value(serde_json::Value::String(value.to_owned())).ok()
}

fn count(v: &serde_json::Value, key: &str) -> u64 {
    v.get(key).and_then(|v| v.as_u64()).unwrap_or(0)
}

/// The scope's slice of the project's evaluation data, with the domain values.
pub(crate) struct Scoped<'a> {
    pub data: &'a EvaluationData,
    pub imports: Vec<&'a ImportRow>,
    /// campaign uuid → name.
    pub names: BTreeMap<Uuid, String>,
    pub snapshots: Vec<Snapshot>,
    pub links: Vec<(Link, DateTime<Utc>)>,
    /// (import, campaign, record).
    pub records: Vec<(Uuid, Uuid, Record)>,
    pub structure: Vec<(String, String, StructureRow)>,
    /// The recorded changes of the scope (company: all; a product: its own).
    pub iterations: Vec<&'a IterationRow>,
    /// `None` = the company.
    pub product: Option<Uuid>,
    attributed: BTreeSet<(Uuid, Uuid)>,
}

fn report_visible(row: &ImportRow, disabled: &BTreeSet<String>) -> bool {
    row.tool
        .as_deref()
        .and_then(tool_of)
        .is_none_or(|tool| evaluation_tools::visible(tool, disabled))
}

fn campaign_ids(data: &EvaluationData, product: Option<Uuid>) -> BTreeSet<Uuid> {
    data.campaigns
        .iter()
        .filter(|campaign| product.is_none() || campaign.product_id == product)
        .map(|campaign| campaign.id)
        .collect()
}

fn journal_in_scope(
    import: Option<Uuid>,
    external: &str,
    imports: &BTreeSet<Uuid>,
    externals: &BTreeSet<&str>,
) -> bool {
    import.is_none_or(|id| imports.contains(&id)) || externals.contains(external)
}

/// The six counted blocks use only presence checks for detailed report, setup and journal rows.
pub(super) fn progress_facts(
    progress: &EvaluationProgress,
    product: Option<Uuid>,
    disabled: &BTreeSet<String>,
) -> Facts {
    let scoped = Scoped::active(&progress.header, product, disabled);
    let campaigns = campaign_ids(&progress.header, product);
    let by_id: BTreeMap<_, _> = progress.header.imports.iter().map(|i| (i.id, i)).collect();
    let reports = progress.report_scopes.iter().any(|(import, campaign)| {
        campaigns.contains(campaign)
            && by_id.get(import).is_none_or(|row| {
                report_visible(row, disabled) && Scoped::report_in_scope(row, product)
            })
    });
    let structure_imports: BTreeSet<_> = scoped
        .imports
        .iter()
        .filter(|row| row.kind == "structure")
        .map(|row| row.id)
        .collect();
    let externals: BTreeSet<_> = progress
        .structure_scopes
        .iter()
        .filter(|(import, _)| structure_imports.contains(import))
        .map(|(_, external)| external.as_str())
        .collect();
    let imports = scoped.imports.iter().map(|row| row.id).collect();
    let iterations = progress.iteration_scopes.iter().any(|(id, level, status)| {
        (product.is_none() || product == *id) && iteration_state(level, status).is_some()
    });
    let journal = iterations
        || progress
            .journal_scopes
            .iter()
            .any(|(import, external)| journal_in_scope(*import, external, &imports, &externals));
    scoped.counted_facts(
        usize::from(!externals.is_empty()),
        usize::from(reports),
        usize::from(journal),
    )
}

fn iteration_state(level: &str, status: &str) -> Option<(IterationLevel, IterationStatus)> {
    Some((parse(level)?, parse(status)?))
}

impl<'a> Scoped<'a> {
    #[cfg(test)]
    pub fn new(data: &'a EvaluationData, product: Option<Uuid>) -> Self {
        Self::active(data, product, &BTreeSet::new())
    }

    pub fn active(
        data: &'a EvaluationData,
        product: Option<Uuid>,
        disabled: &BTreeSet<String>,
    ) -> Self {
        Self::with_attribution(data, product, disabled, BTreeSet::new())
    }

    pub(crate) fn with_attribution(
        data: &'a EvaluationData,
        product: Option<Uuid>,
        disabled: &BTreeSet<String>,
        attributed: BTreeSet<(Uuid, Uuid)>,
    ) -> Self {
        let report_visible = |row: &ImportRow| report_visible(row, disabled);
        let in_scope = |p: Option<Uuid>| product.is_none() || p == product;
        let campaigns = campaign_ids(data, product);
        let includes = |import: Uuid, campaign: Uuid| {
            campaigns.contains(&campaign) || attributed.contains(&(import, campaign))
        };
        let attributed_imports: BTreeSet<_> =
            attributed.iter().map(|(import, _)| *import).collect();
        let names = data
            .campaigns
            .iter()
            .map(|c| {
                (
                    c.id,
                    if c.name.is_empty() {
                        c.external_id.clone()
                    } else {
                        c.name.clone()
                    },
                )
            })
            .collect();
        let imports: Vec<&ImportRow> = data
            .imports
            .iter()
            .filter(|i| report_visible(i))
            .filter(|i| {
                in_scope(i.product_id)
                    || (product.is_some() && i.search_kind.is_some())
                    || attributed_imports.contains(&i.id)
            })
            .collect();
        let by_id: BTreeMap<Uuid, &ImportRow> = data.imports.iter().map(|i| (i.id, i)).collect();
        let snapshots = data
            .snapshots
            .iter()
            .filter(|s| includes(s.import_id, s.campaign_id))
            .filter_map(|s| {
                let i = by_id.get(&s.import_id)?;
                if !report_visible(i) || !Self::report_in_scope(i, product) {
                    return None;
                }
                let (meta, evidence) = stored_meta(&i.meta.0);
                Some(Snapshot {
                    id: s.id.to_string(),
                    campaign_id: s.campaign_id.to_string(),
                    period_start: s.period_start,
                    period_end: s.period_end,
                    requested_period_end: evidence.direct_requested_end,
                    report_type: parse(&s.report_type)?,
                    metrics: serde_json::from_value(s.metrics.0.clone()).ok()?,
                    created_at: s.created_at,
                    tool: meta.tool?,
                    currency: meta.currency,
                    time_zone: meta.time_zone,
                    conversion_definition: meta.conversion_definition,
                    conversion_kind: meta.conversion_kind,
                    company_analysis: evidence.company_analysis,
                    source: i.file_name.clone(),
                })
            })
            .collect();
        let links = data
            .links
            .iter()
            .filter(|l| campaigns.contains(&l.campaign_id))
            .filter_map(|l| {
                let i = by_id.get(&l.import_id)?;
                if !report_visible(i) || !Self::report_in_scope(i, product) {
                    return None;
                }
                let (meta, _) = stored_meta(&i.meta.0);
                Some((
                    Link {
                        campaign_id: l.campaign_id.to_string(),
                        period_start: l.period_start,
                        period_end: l.period_end,
                        orders: l.orders,
                        revenue: l.revenue,
                        margin: l.margin,
                        leads: l.leads,
                        sales_definition: meta.sales_definition,
                        created_at: l.created_at,
                        tool: meta.tool?,
                        currency: meta.currency,
                        time_zone: meta.time_zone,
                        source: i.file_name.clone(),
                    },
                    l.created_at,
                ))
            })
            .collect();
        let records = data
            .records
            .iter()
            .filter(|r| includes(r.import_id, r.campaign_id))
            .filter(|r| {
                by_id
                    .get(&r.import_id)
                    .is_none_or(|i| report_visible(i) && Self::report_in_scope(i, product))
            })
            .filter_map(|r| Some((r.import_id, r.campaign_id, r.parse()?)))
            .collect();
        let structure_imports: BTreeSet<Uuid> = imports
            .iter()
            .filter(|i| i.kind == "structure")
            .map(|i| i.id)
            .collect();
        let structure = data
            .structure_rows
            .iter()
            .filter(|r| structure_imports.contains(&r.import_id))
            .filter_map(|r| {
                Some((
                    r.campaign_external.clone(),
                    r.campaign_name.clone(),
                    serde_json::from_value(r.row.0.clone()).ok()?,
                ))
            })
            .collect();
        let iterations = data
            .iterations
            .iter()
            .filter(|i| product.is_none() || i.product_id == product)
            .collect();
        Scoped {
            data,
            imports,
            names,
            snapshots,
            links,
            records,
            structure,
            iterations,
            product,
            attributed,
        }
    }

    fn report_in_scope(import: &ImportRow, product: Option<Uuid>) -> bool {
        // A reattributed Direct account may share a campaign with a product.
        // Historical reports keep the scope recorded when they were imported.
        product.is_none()
            || import.meta.0["evidence"]["direct_original_account"].is_null()
            || import.product_id == product
    }

    /// Adds rows of further imports (older Search revisions) for the campaigns of the scope.
    pub fn add_records(&mut self, rows: Vec<guru_db::evaluation::RecordRow>) {
        let product = self.product;
        let out_of_scope: BTreeSet<_> = self
            .data
            .imports
            .iter()
            .filter(|import| !Self::report_in_scope(import, product))
            .map(|import| import.id)
            .collect();
        let in_scope: BTreeSet<Uuid> = self
            .data
            .campaigns
            .iter()
            .filter(|c| product.is_none() || c.product_id == product)
            .map(|c| c.id)
            .collect();
        for r in rows {
            if (!in_scope.contains(&r.campaign_id)
                && !self.attributed.contains(&(r.import_id, r.campaign_id)))
                || out_of_scope.contains(&r.import_id)
            {
                continue;
            }
            if let Some(record) = r.parse() {
                self.records.push((r.import_id, r.campaign_id, record));
            }
        }
    }

    fn name(&self, campaign: &str) -> String {
        campaign
            .parse::<Uuid>()
            .ok()
            .and_then(|id| self.names.get(&id).cloned())
            .unwrap_or_else(|| campaign.to_owned())
    }

    fn campaign_snapshots(&self) -> BTreeMap<String, Vec<&Snapshot>> {
        let mut out: BTreeMap<String, Vec<&Snapshot>> = BTreeMap::new();
        for s in &self.snapshots {
            out.entry(s.campaign_id.clone()).or_default().push(s);
        }
        out
    }

    fn canonical(&self) -> Vec<Snapshot> {
        let all: Vec<&Snapshot> = self.snapshots.iter().collect();
        view::canonical(&all)
    }

    /// The card facts of the scope (02 «Navigator block statuses»).
    pub fn facts(&self) -> Facts {
        let per = self.campaign_snapshots();
        Facts {
            campaigns: self.registry().len(),
            comparable_campaign: per.values().any(|s| view::compare(s).is_some()),
            ..self.counted_facts(
                self.structure.len(),
                self.records.len(),
                self.journal().len(),
            )
        }
    }

    fn counted_facts(&self, setup_records: usize, report_rows: usize, iterations: usize) -> Facts {
        let canonical = self.canonical();
        let fin = self.finance();
        Facts {
            setup_records,
            report_rows,
            campaign_snapshots: self
                .snapshots
                .iter()
                .filter(|s| !s.company_analysis)
                .count(),
            business_link: !self.links.is_empty(),
            leads_known: canonical.iter().any(|s| view::leads(s).is_some()),
            spend_known: fin.spend > Decimal::ZERO,
            financial_complete: fin.ready,
            iterations,
            ..Facts::default()
        }
    }

    /// Tools with an import (report or structure) in the scope: «Загружено».
    pub fn loaded_tools(&self) -> BTreeSet<Tool> {
        self.imports
            .iter()
            .filter(|i| i.kind != "failed" && matches!(i.status.as_str(), "imported" | "updated"))
            .filter_map(|i| i.tool.as_deref().and_then(tool_of))
            .collect()
    }

    fn finance(&self) -> view::Finance {
        let all: Vec<_> = self.snapshots.iter().collect();
        let canonical = view::canonical_totals(&all);
        let spend = canonical
            .iter()
            .filter_map(|s| s.metric(Metric::Spend))
            .sum::<Decimal>();
        let leads = canonical.iter().filter_map(view::leads).sum::<Decimal>();
        let latest = self.links.iter().max_by_key(|(_, at)| *at).map(|(l, _)| l);
        view::finance(spend, leads, latest)
    }

    fn journal(&self) -> Vec<EvalJournalRow> {
        let mut rows = self.recorded();
        let externals: BTreeSet<&str> = self.structure.iter().map(|(e, _, _)| e.as_str()).collect();
        let files: BTreeMap<Uuid, &str> = self
            .data
            .imports
            .iter()
            .map(|i| (i.id, i.file_name.as_str()))
            .collect();
        let scoped_imports: BTreeSet<Uuid> = self.imports.iter().map(|i| i.id).collect();
        let events = self
            .data
            .journal
            .iter()
            .filter(|j| {
                journal_in_scope(
                    j.import_id,
                    &j.campaign_external,
                    &scoped_imports,
                    &externals,
                )
            })
            .map(|j| EvalJournalRow {
                created_at: j.created_at,
                campaign: if j.campaign_name.is_empty() {
                    j.campaign_external.clone()
                } else {
                    format!("{} · {}", j.campaign_name, j.campaign_external)
                },
                campaign_type: j.campaign_type.clone(),
                level: parse(&j.level),
                change: parse(&j.change_type),
                before: j.before.clone(),
                after: j.after.clone(),
                source: j
                    .import_id
                    .and_then(|i| files.get(&i).map(|f| (*f).to_owned()))
                    .unwrap_or_default(),
                iteration: None,
            });
        rows.extend(events);
        rows.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        rows
    }

    /// The recorded changes as journal rows.
    fn recorded(&self) -> Vec<EvalJournalRow> {
        let campaigns: BTreeMap<Uuid, &guru_db::evaluation::CampaignRow> =
            self.data.campaigns.iter().map(|c| (c.id, c)).collect();
        self.iterations
            .iter()
            .filter_map(|i| {
                let (level, status) = iteration_state(&i.level, &i.status)?;
                let campaign = i.campaign_id.and_then(|c| campaigns.get(&c));
                Some(EvalJournalRow {
                    created_at: i.created_at,
                    campaign: match campaign {
                        Some(c) if !c.name.is_empty() => format!("{} · {}", c.name, c.external_id),
                        Some(c) => c.external_id.clone(),
                        None => i.campaign_name.clone(),
                    },
                    campaign_type: campaign
                        .map(|c| c.campaign_type.clone())
                        .unwrap_or_default(),
                    level: None,
                    change: None,
                    before: i.before.clone(),
                    after: i.after.clone(),
                    source: String::new(),
                    iteration: Some(EvalIterationView {
                        id: i.id,
                        product_id: i.product_id,
                        campaign_id: i.campaign_id,
                        change_date: i.change_date,
                        level,
                        reason: i.reason.clone(),
                        hypothesis: i.hypothesis.clone(),
                        target_metric: i.target_metric.as_deref().and_then(parse),
                        check_date: i.check_date,
                        status,
                        outcome: i.outcome.clone(),
                    }),
                })
            })
            .collect()
    }

    pub(super) fn registry(&self) -> Vec<EvalRegistryRow> {
        self.registry_for_view(None)
    }

    fn registry_for_view(
        &self,
        inventory_scope: Option<(Option<&str>, &BTreeSet<String>)>,
    ) -> Vec<EvalRegistryRow> {
        let mut rows = Vec::new();
        let per = self.campaign_snapshots();
        let by_import: BTreeMap<Uuid, &ImportRow> =
            self.data.imports.iter().map(|i| (i.id, i)).collect();
        let structure_of = |external: &str| {
            let rs: Vec<&StructureRow> = self
                .structure
                .iter()
                .filter(|(e, _, _)| e == external)
                .map(|(_, _, r)| r)
                .collect();
            let distinct = |f: fn(&StructureRow) -> &str| {
                rs.iter()
                    .map(|r| f(r))
                    .filter(|v| !v.is_empty())
                    .collect::<BTreeSet<_>>()
            };
            (
                distinct(|r| &r.group_id).len() as u64,
                distinct(|r| &r.ad_id).len() as u64,
                distinct(|r| &r.phrase_id).len() as u64,
                distinct(|r| &r.landing).len() as u64,
                distinct(|r| &r.region)
                    .into_iter()
                    .map(str::to_owned)
                    .collect::<Vec<_>>(),
            )
        };
        let current_inventory = |c: &'a CampaignRow| {
            let (product_url, disabled) = inventory_scope?;
            c.direct_inventory
                .as_ref()
                .map(|value| &value.0)
                .filter(|inventory| {
                    (self.product.is_none()
                        || product_url.is_some_and(|url| {
                            inventory.urls.iter().any(|candidate| candidate == url)
                        }))
                        && inventory
                            .placements
                            .iter()
                            .filter_map(|placement| tool_of(placement))
                            .any(|tool| evaluation_tools::visible(tool, disabled))
                })
        };
        let mut seen = BTreeSet::new();
        for c in self.data.campaigns.iter().filter(|c| {
            current_inventory(c).is_some()
                || self
                    .snapshots
                    .iter()
                    .any(|s| s.campaign_id == c.id.to_string())
                || self.records.iter().any(|(_, id, _)| *id == c.id)
                || self
                    .links
                    .iter()
                    .any(|(l, _)| l.campaign_id == c.id.to_string())
        }) {
            let snaps = per.get(&c.id.to_string()).cloned().unwrap_or_default();
            let latest = snaps.iter().max_by_key(|s| s.created_at);
            let canonical = view::canonical_totals(&snaps);
            let spend = canonical
                .iter()
                .filter_map(|s| s.metric(Metric::Spend))
                .sum::<Decimal>();
            let conv = canonical.iter().filter_map(view::leads).sum::<Decimal>();
            let (groups, ads, phrases, landings, regions) = structure_of(&c.external_id);
            let last_import = self
                .records
                .iter()
                .filter(|(_, id, _)| *id == c.id)
                .filter_map(|(i, _, _)| by_import.get(i))
                .max_by_key(|i| i.created_at);
            let inventory = current_inventory(c);
            let direct_placements: Vec<Tool> = (!c.inventory_only)
                .then(|| tool_of(&c.tool))
                .flatten()
                .into_iter()
                .chain(snaps.iter().map(|s| s.tool))
                .chain(inventory.into_iter().flat_map(|inventory| {
                    inventory
                        .placements
                        .iter()
                        .filter_map(|placement| tool_of(placement))
                        .filter(|tool| {
                            inventory_scope.is_some_and(|(_, disabled)| {
                                evaluation_tools::visible(*tool, disabled)
                            })
                        })
                }))
                .filter(|tool| matches!(tool, Tool::YandexSearch | Tool::YandexRsya))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            seen.insert(c.external_id.clone());
            rows.push(EvalRegistryRow {
                id: Some(c.id),
                external_id: c.external_id.clone(),
                name: c.name.clone(),
                tool: if c.inventory_only {
                    direct_placements.first().copied()
                } else {
                    tool_of(&c.tool)
                },
                direct_placements,
                account_id: c.account_id.clone(),
                campaign_type: c.campaign_type.clone(),
                conversion_definition: latest
                    .map(|s| s.conversion_definition.clone())
                    .unwrap_or_default(),
                status: (!snaps.is_empty()).then(|| view::ad_status(spend, conv)),
                groups: groups.max(inventory.map_or(0, |inventory| inventory.groups)),
                ads: ads.max(inventory.map_or(0, |inventory| inventory.ads)),
                phrases,
                landings: landings
                    .max(inventory.map_or(0, |inventory| inventory.urls.len() as u64)),
                regions,
                last_import_at: last_import
                    .map(|i| i.created_at)
                    .or(latest.map(|s| s.created_at)),
                period_start: snaps.iter().map(|s| s.period_start).min(),
                period_end: snaps.iter().map(|s| s.period_end).max(),
                source: last_import
                    .map(|i| i.file_name.clone())
                    .or(latest.map(|s| s.source.clone()))
                    .or(inventory.map(|_| "API Директа · структура кампании".to_owned()))
                    .unwrap_or_default(),
            });
        }
        // Campaigns known only from a Direct structure.
        for i in self.imports.iter().filter(|i| i.kind == "structure") {
            let Some(external) = &i.structure_campaign else {
                continue;
            };
            if !seen.insert(external.clone()) {
                continue;
            }
            let structure = i.meta.0.get("structure");
            let text = |k: &str| {
                structure
                    .and_then(|s| s.get(k))
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_owned()
            };
            let (groups, ads, phrases, landings, regions) = structure_of(external);
            rows.push(EvalRegistryRow {
                id: None,
                external_id: external.clone(),
                name: text("name"),
                tool: i.tool.as_deref().and_then(tool_of),
                direct_placements: Vec::new(),
                account_id: String::new(),
                campaign_type: text("campaign_type"),
                conversion_definition: String::new(),
                status: None,
                groups,
                ads,
                phrases,
                landings,
                regions,
                last_import_at: Some(i.created_at),
                period_start: None,
                period_end: None,
                source: i.file_name.clone(),
            });
        }
        rows
    }
}

fn history_item(
    i: &ImportRow,
    names: &BTreeMap<String, String>,
    product: Option<Uuid>,
) -> EvalHistoryItem {
    let (meta, evidence) = stored_meta(&i.meta.0);
    let scope = product.map(|id| id.to_string());
    let counts = &i.counts.0;
    EvalHistoryItem {
        id: i.id,
        created_at: i.created_at,
        file_name: i.file_name.clone(),
        kind: match i.kind.as_str() {
            "structure" => EvalImportKind::Structure,
            "failed" => EvalImportKind::Failed,
            _ => EvalImportKind::Report,
        },
        report_type: i.report_type.as_deref().and_then(parse),
        search_kind: i.search_kind.as_deref().and_then(parse),
        tool: i.tool.as_deref().and_then(tool_of),
        status: status_of(&i.status),
        campaigns: i
            .entity_ids
            .iter()
            .map(|e| names.get(e).cloned().unwrap_or_else(|| e.clone()))
            .collect(),
        groups: count(counts, "groups"),
        ads: count(counts, "ads"),
        phrases: count(counts, "phrases"),
        period_start: meta.period_start,
        period_end: meta.period_end,
        error: i.error.as_ref().map(|e| e.0.clone()),
        direct_goals: evidence
            .direct_goals
            .into_iter()
            .filter(|goal| i.source == "api" && goal.selection.product_id == scope)
            .collect(),
    }
}

fn search_panels(s: &Scoped) -> Vec<EvalSearchPanel> {
    [SearchKind::Queries, SearchKind::Search]
        .into_iter()
        .map(|kind| search_panel(s, kind, None))
        .collect()
}

pub(super) fn search_import_kind(i: &ImportRow) -> Option<SearchKind> {
    if i.kind != "report" || i.status == "unchanged" {
        return None;
    }
    if let Some(kind) = i.search_kind.as_deref().and_then(parse) {
        return Some(kind);
    }
    if i.source == "api" && i.tool.as_deref() == Some("yandex_search") {
        return match i.report_type.as_deref() {
            Some("perf") => Some(SearchKind::Search),
            Some("query") => Some(SearchKind::Queries),
            _ => None,
        };
    }
    None
}

struct SearchEntry<'a> {
    import: &'a ImportRow,
    external: String,
    campaign: Option<Uuid>,
}

impl SearchEntry<'_> {
    fn key(&self) -> String {
        match self.campaign {
            Some(campaign) => format!("{}:{campaign}", self.import.id),
            None => self.import.id.to_string(),
        }
    }
}

/// A Search panel with a selected report revision and campaign, or its newest active report.
pub(crate) fn search_panel(
    s: &Scoped,
    kind: SearchKind,
    open: Option<(Uuid, Option<Uuid>)>,
) -> EvalSearchPanel {
    let imports: Vec<&ImportRow> = s
        .data
        .imports
        .iter()
        .filter(|i| search_import_kind(i) == Some(kind))
        .collect();
    let mut entries = Vec::new();
    for import in imports {
        if import.source == "api" {
            let (meta, _) = stored_meta(&import.meta.0);
            for campaign in s.data.campaigns.iter().filter(|c| {
                c.family == "yandex_direct"
                    && c.account_id == meta.account_id
                    && import.entity_ids.contains(&c.external_id)
                    && s.product.is_none_or(|product| {
                        c.product_id == Some(product) || s.attributed.contains(&(import.id, c.id))
                    })
            }) {
                entries.push(SearchEntry {
                    import,
                    external: campaign.external_id.clone(),
                    campaign: Some(campaign.id),
                });
            }
        } else {
            entries.push(SearchEntry {
                import,
                external: import.entity_ids.first().cloned().unwrap_or_default(),
                campaign: None,
            });
        }
    }
    let item = |entry: &SearchEntry<'_>| {
        let i = entry.import;
        let (meta, evidence) = stored_meta(&i.meta.0);
        let campaign_name = s
            .data
            .campaigns
            .iter()
            .find(|c| {
                c.external_id == entry.external
                    && c.account_id == meta.account_id
                    && entry.campaign.is_none_or(|id| id == c.id)
            })
            .map(|c| c.name.clone())
            .unwrap_or_default();
        EvalSearchImport {
            id: i.id,
            file_name: i.file_name.clone(),
            created_at: i.created_at,
            campaign_name,
            campaign_id: entry.external.clone(),
            account_id: meta.account_id,
            period_start: meta.period_start,
            period_end: meta.period_end,
            registry_campaign_id: entry.campaign,
            from_api: i.source == "api",
            requested_period_end: evidence.direct_requested_end,
            superseded: i.status == "superseded",
        }
    };
    let records_of = |entry: &SearchEntry<'_>| -> Vec<&Record> {
        s.records
            .iter()
            .filter(|(i, c, _)| *i == entry.import.id && entry.campaign.is_none_or(|id| *c == id))
            .map(|(_, _, r)| r)
            .collect()
    };
    let direct_of = |i: &ImportRow| {
        i.direct
            .as_ref()
            .and_then(|d| serde_json::from_value::<DirectReport>(d.0.clone()).ok())
    };
    let total_of = |entry: &SearchEntry<'_>| {
        if entry.campaign.is_some() && entry.import.entity_ids.len() > 1 {
            return None;
        }
        direct_of(entry.import).and_then(|d| d.totals.into_iter().next())
    };
    let docs: Vec<SearchDoc> = entries
        .iter()
        .filter_map(|entry| {
            let i = entry.import;
            let (meta, evidence) = stored_meta(&i.meta.0);
            let proof = i
                .meta
                .0
                .get("search_proof")
                .and_then(|p| serde_json::from_value::<SearchProof>(p.clone()).ok());
            Some(SearchDoc {
                id: entry.key(),
                campaign_id: entry.external.clone(),
                period_start: meta.period_start?,
                period_end: meta.period_end?,
                comparison_key: format!("{}|{}", meta.account_id, i.import_axis),
                comparable: evidence.direct_requested_end.is_none()
                    && (proof == Some(SearchProof::Xlsx) || (i.source == "api" && meta.confirmed)),
                dimensions: direct_of(i).map(|d| d.dimensions).unwrap_or_default(),
                groups: records_of(entry)
                    .iter()
                    .map(|r| r.group_id.clone())
                    .filter(|g| !g.is_empty())
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect(),
                superseded: i.status == "superseded",
            })
        })
        .collect();
    let current = entries
        .iter()
        .find(|entry| {
            open.map_or(entry.import.status != "superseded", |(id, campaign)| {
                entry.import.id == id && campaign.is_none_or(|c| entry.campaign == Some(c))
            })
        })
        .map(|entry| {
            let i = entry.import;
            let rows = records_of(entry);
            let total = total_of(entry);
            let doc = docs.iter().find(|d| d.id == entry.key());
            let mut groups: Vec<Option<String>> = vec![None];
            groups.extend(
                rows.iter()
                    .map(|r| r.group_id.clone())
                    .filter(|g| !g.is_empty())
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .map(Some),
            );
            let levels = groups
                .into_iter()
                .map(|group| {
                    let level: Vec<&Record> = rows
                        .iter()
                        .copied()
                        .filter(|r| group.as_ref().is_none_or(|g| &r.group_id == g))
                        .collect();
                    let facts = view::search_facts(
                        &level,
                        if group.is_none() {
                            total.as_ref()
                        } else {
                            None
                        },
                    );
                    let prev = doc.map(|d| view::previous(d, &docs, group.as_deref()));
                    let (previous, trend_reason, trend) = match prev {
                        Some(Ok(p)) => {
                            let previous = entries.iter().find(|entry| entry.key() == p.id);
                            let id = previous.map(|entry| entry.import.id);
                            let prev_rows: Vec<&Record> = previous
                                .into_iter()
                                .flat_map(&records_of)
                                .filter(|r| group.as_ref().is_none_or(|g| &r.group_id == g))
                                .collect();
                            let prev_total = if group.is_none() {
                                previous.and_then(total_of)
                            } else {
                                None
                            };
                            let before = view::search_facts(&prev_rows, prev_total.as_ref());
                            let trend = view::SEARCH_METRICS
                                .iter()
                                .map(|&m| {
                                    let (b, a) = (
                                        before.metrics.get(&m).copied(),
                                        facts.metrics.get(&m).copied(),
                                    );
                                    let d = view::delta(m, b, a);
                                    EvalSearchDelta {
                                        metric: m,
                                        before: b,
                                        after: a,
                                        absolute: d.absolute,
                                        relative: d.relative,
                                    }
                                })
                                .collect();
                            (id, None, trend)
                        }
                        Some(Err(reason)) => (None, Some(reason), Vec::new()),
                        None => (None, Some(TrendReason::NotConfirmed), Vec::new()),
                    };
                    EvalSearchLevel {
                        group,
                        metrics: facts.metrics,
                        detail: facts.detail,
                        delta: facts.delta,
                        total_used: facts.total_used,
                        previous,
                        trend_reason,
                        trend,
                    }
                })
                .collect();
            EvalSearchCurrent {
                import: item(entry),
                proof: i
                    .meta
                    .0
                    .get("search_proof")
                    .and_then(|p| serde_json::from_value(p.clone()).ok()),
                levels,
                columns: i.source_columns.clone(),
                rows_without_query: if kind == SearchKind::Queries {
                    rows.iter().filter(|r| r.query.is_empty()).count() as u64
                } else {
                    0
                },
                rows: rows.iter().map(|r| r.cells.clone()).collect(),
                total: total.map(|t| t.cells),
            }
        });
    EvalSearchPanel {
        kind,
        imports: entries.iter().map(item).collect(),
        current,
    }
}

/// Build the whole view of a scope.
fn data_view(
    data: &EvaluationData,
    product: Option<Uuid>,
    product_url: Option<&str>,
    disabled: &BTreeSet<String>,
    attributed: BTreeSet<(Uuid, Uuid)>,
) -> EvaluationDataView {
    let s = Scoped::with_attribution(data, product, disabled, attributed);
    let names: BTreeMap<String, String> = data
        .campaigns
        .iter()
        .filter(|c| !c.name.is_empty())
        .map(|c| (c.external_id.clone(), c.name.clone()))
        .collect();
    let scoped_imports: BTreeSet<_> = s.imports.iter().map(|item| item.id).collect();
    let history: Vec<EvalHistoryItem> = data
        .imports
        .iter()
        .filter(|i| {
            i.tool
                .as_deref()
                .and_then(tool_of)
                .is_none_or(|tool| evaluation_tools::visible(tool, disabled))
        })
        .filter_map(|i| {
            let mut item = history_item(i, &names, product);
            if product.is_some() && s.attributed.iter().any(|(import, _)| *import == i.id) {
                item.campaigns = data
                    .campaigns
                    .iter()
                    .filter(|campaign| {
                        i.entity_ids.contains(&campaign.external_id)
                            && (campaign.product_id == product
                                || s.attributed.contains(&(i.id, campaign.id)))
                    })
                    .map(|campaign| s.name(&campaign.id.to_string()))
                    .collect();
                let rows = s
                    .records
                    .iter()
                    .filter(|(import, _, _)| *import == i.id)
                    .map(|(_, _, row)| row);
                let distinct = |field: fn(&Record) -> &str| {
                    rows.clone()
                        .map(field)
                        .filter(|v| !v.is_empty())
                        .collect::<BTreeSet<_>>()
                        .len() as u64
                };
                item.groups = distinct(|row| &row.group_id);
                item.ads = distinct(|row| &row.ad_id);
                item.phrases = distinct(|row| {
                    if row.query.is_empty() {
                        &row.condition_name
                    } else {
                        &row.query
                    }
                });
            }
            (scoped_imports.contains(&i.id) || !item.direct_goals.is_empty()).then_some(item)
        })
        .collect();
    let per = s.campaign_snapshots();
    let all: Vec<&Snapshot> = s.snapshots.iter().collect();
    let links: Vec<&Link> = s.links.iter().map(|(l, _)| l).collect();

    let tools = evaluation_tools::TOOLS
        .iter()
        .filter(|d| evaluation_tools::visible(d.tool, disabled))
        .map(|d| {
            let mine: Vec<&&ImportRow> = s
                .imports
                .iter()
                .filter(|i| {
                    i.kind != "failed"
                        && matches!(i.status.as_str(), "imported" | "updated")
                        && i.tool.as_deref().and_then(tool_of) == Some(d.tool)
                })
                .collect();
            let found: Vec<view::Observation> = per
                .keys()
                .flat_map(|campaign| view::observations(campaign, &all, &links, d.tool))
                .collect();
            let observations = found
                .iter()
                .map(|o| observation_view(data, &s, o, &found, &links))
                .collect();
            let with_finance: Vec<(&view::Observation, plan::ObservationFinance)> = found
                .iter()
                .map(|o| {
                    (
                        o,
                        plan::observation_finance(o, plan::observation_link(o, &links)),
                    )
                })
                .collect();
            let totals = plan::totals(&with_finance)
                .into_iter()
                .map(|t| EvalTotalView {
                    period_start: t.period_start,
                    period_end: t.period_end,
                    currency: t.currency,
                    metrics: t
                        .metrics
                        .into_iter()
                        .map(|(metric, value)| EvalTotalMetric { metric, value })
                        .collect(),
                    revenue: t.revenue,
                    profit: t.profit,
                    romi: t.romi,
                })
                .collect();
            EvalToolData {
                tool: d.tool,
                loaded: !mine.is_empty(),
                last_import_at: mine.iter().map(|i| i.created_at).max(),
                imports: s
                    .imports
                    .iter()
                    .filter(|i| i.tool.as_deref().and_then(tool_of) == Some(d.tool))
                    .map(|i| i.id)
                    .collect(),
                observations,
                totals,
            }
        })
        .collect();

    let distinct = |f: fn(&StructureRow) -> &str| {
        s.structure
            .iter()
            .map(|(_, _, r)| f(r))
            .filter(|v| !v.is_empty())
            .collect::<BTreeSet<_>>()
            .len() as u64
    };
    let setup = EvalSetup {
        campaigns: s
            .structure
            .iter()
            .map(|(e, _, _)| e.as_str())
            .collect::<BTreeSet<_>>()
            .len() as u64,
        groups: distinct(|r| &r.group_id),
        ads: distinct(|r| &r.ad_id),
        phrases: distinct(|r| &r.phrase_id),
        total_rows: s.structure.len() as u64,
        rows: s
            .structure
            .iter()
            .take(500)
            .map(|(e, n, r)| EvalSetupRow {
                campaign_id: e.clone(),
                campaign_name: n.clone(),
                group_id: r.group_id.clone(),
                group_name: r.group_name.clone(),
                ad_id: r.ad_id.clone(),
                title: r.title.clone(),
                phrase_id: r.phrase_id.clone(),
                phrase: r.phrase.clone(),
            })
            .collect(),
    };

    let canonical_ids: BTreeSet<String> = view::canonical(&all).into_iter().map(|c| c.id).collect();
    let mut snapshots: Vec<&Snapshot> =
        s.snapshots.iter().filter(|x| !x.company_analysis).collect();
    snapshots.sort_by_key(|x| std::cmp::Reverse((x.period_end, x.created_at)));
    let input = EvalInput {
        loaded: s
            .imports
            .iter()
            .filter(|i| i.kind == "report" && i.search_kind.is_none())
            .filter_map(|i| i.report_type.as_deref().and_then(parse))
            .collect::<BTreeSet<ReportType>>()
            .into_iter()
            .collect(),
        structure_loaded: s.imports.iter().any(|i| i.kind == "structure"),
        snapshots: snapshots
            .iter()
            .map(|x| EvalSnapshotRow {
                period_start: x.period_start,
                period_end: x.period_end,
                campaign: s.name(&x.campaign_id),
                report_type: x.report_type,
                canonical: canonical_ids.contains(&x.id),
                spend: x.metric(Metric::Spend),
                impressions: x.metric(Metric::Impressions),
                clicks: x.metric(Metric::Clicks),
                ctr: view::ratio(x.metric(Metric::Clicks), x.metric(Metric::Impressions))
                    .map(|v| v * Decimal::ONE_HUNDRED),
                leads: view::leads(x),
                cpa: view::cpa(x),
                source: x.source.clone(),
            })
            .collect(),
    };

    // «3. Рекламная оценка»: per campaign its canonical snapshots, else its Search analyses.
    let ad_rows = per
        .iter()
        .map(|(campaign, snaps)| {
            let regular: Vec<&Snapshot> = snaps
                .iter()
                .copied()
                .filter(|x| !x.company_analysis)
                .collect();
            let chosen = if regular.is_empty() {
                let search: Vec<&Snapshot> = snaps.to_vec();
                search
                    .iter()
                    .max_by_key(|x| x.created_at)
                    .map(|x| vec![(*x).clone()])
                    .unwrap_or_default()
            } else {
                view::canonical_totals(&regular)
            };
            let sum = |m: Metric| chosen.iter().filter_map(|x| x.metric(m)).sum::<Decimal>();
            let (spend, impressions, clicks, leads) = (
                sum(Metric::Spend),
                sum(Metric::Impressions),
                sum(Metric::Clicks),
                sum(Metric::Conversions),
            );
            EvalAdRow {
                campaign: s.name(campaign),
                spend,
                impressions,
                clicks,
                ctr: view::ratio(Some(clicks), Some(impressions)).map(|v| v * Decimal::ONE_HUNDRED),
                leads,
                cr: view::ratio(Some(leads), Some(clicks)).map(|v| v * Decimal::ONE_HUNDRED),
                cpa: view::ratio(Some(spend), Some(leads)),
                status: view::ad_status(spend, leads),
            }
        })
        .collect();

    let by_import: BTreeMap<Uuid, &ImportRow> = data.imports.iter().map(|i| (i.id, i)).collect();
    let problems = s
        .records
        .iter()
        .filter_map(|(import, campaign, r)| {
            let i = by_import.get(import)?;
            let rt: ReportType = i.report_type.as_deref().and_then(parse)?;
            if !matches!(
                rt,
                ReportType::Query | ReportType::Placement | ReportType::SearchPlacement
            ) {
                return None;
            }
            let verdict = view::verdict(r);
            if verdict == Verdict::Keep {
                return None;
            }
            let (meta, _) = stored_meta(&i.meta.0);
            let (clicks, impressions, spend, conv) = (
                r.metric(Metric::Clicks),
                r.metric(Metric::Impressions),
                r.metric(Metric::Spend),
                r.metric(Metric::Conversions),
            );
            Some(EvalProblemRow {
                campaign: s.name(&campaign.to_string()),
                report_type: rt,
                period_start: r.date.or(meta.period_start),
                period_end: r.date.or(meta.period_end),
                condition: if r.query.is_empty() {
                    r.condition_name.clone()
                } else {
                    r.query.clone()
                },
                spend,
                impressions,
                clicks,
                ctr: r
                    .ctr
                    .or(view::ratio(clicks, impressions).map(|v| v * Decimal::ONE_HUNDRED)),
                conversions: conv,
                cr: view::ratio(conv, clicks).map(|v| v * Decimal::ONE_HUNDRED),
                cpa: view::ratio(spend, conv),
                verdict,
            })
        })
        .take(200)
        .collect();

    let canonical = view::canonical_totals(&all);
    let bridge = s
        .links
        .iter()
        .map(|(l, at)| {
            let spend = canonical
                .iter()
                .filter(|c| c.campaign_id == l.campaign_id && c.period_end == l.period_end)
                .filter_map(|c| c.metric(Metric::Spend))
                .reduce(|a, b| a + b);
            let f = view::finance(
                spend.unwrap_or_default(),
                l.leads.unwrap_or_default(),
                Some(l),
            );
            EvalBridgeRow {
                created_at: *at,
                campaign: s.name(&l.campaign_id),
                leads: l.leads,
                orders: l.orders,
                lead_to_order: view::ratio(l.orders, l.leads),
                spend,
                cac: spend.and(f.cac),
                revenue: l.revenue,
                source: l.source.clone(),
            }
        })
        .collect();

    let f = s.finance();
    let finance = EvalFinanceView {
        ready: f.ready,
        spend: f.spend,
        leads: f.leads,
        orders: f.orders,
        revenue: f.revenue,
        cpa: f.cpa,
        cac: f.cac,
        roas: f.roas,
        drr: f.drr,
        roi: f.roi,
    };

    let compare = per
        .iter()
        .filter_map(|(campaign, snaps)| {
            let c = view::compare(snaps)?;
            Some(EvalCompareRow {
                campaign: s.name(campaign),
                before_start: c.before.period_start,
                before_end: c.before.period_end,
                after_start: c.after.period_start,
                after_end: c.after.period_end,
                before_spend: c.before.metric(Metric::Spend),
                before_leads: view::leads(&c.before),
                before_cpa: c.before_cpa,
                after_spend: c.after.metric(Metric::Spend),
                after_leads: view::leads(&c.after),
                after_cpa: c.after_cpa,
                change: c.change,
                conclusion: c.conclusion,
            })
        })
        .collect();

    let mut decision_scopes = BTreeMap::<(&str, Tool), Vec<&Snapshot>>::new();
    for snapshot in &s.snapshots {
        decision_scopes
            .entry((&snapshot.campaign_id, snapshot.tool))
            .or_default()
            .push(snapshot);
    }
    let decisions = decision_scopes
        .into_iter()
        .filter_map(|((campaign, placement), snaps)| {
            let own_links: Vec<&Link> = links
                .iter()
                .copied()
                .filter(|l| l.campaign_id == campaign && l.tool == placement)
                .collect();
            let queries: Vec<&Record> = s
                .records
                .iter()
                .filter(|(i, c, _)| {
                    c.to_string() == campaign
                        && by_import.get(i).is_some_and(|import| {
                            import.report_type.as_deref() == Some("query")
                                && import.tool.as_deref().and_then(tool_of) == Some(placement)
                                && import.search_kind.is_none()
                        })
                })
                .map(|(_, _, r)| r)
                .collect();
            let d = view::decide(&snaps, &own_links, &queries)?;
            Some(EvalDecisionRow {
                campaign_id: campaign.to_owned(),
                placement,
                report_id: data
                    .snapshots
                    .iter()
                    .find(|row| row.id.to_string() == d.latest.id)
                    .map(|row| row.import_id),
                campaign: s.name(campaign),
                period_start: d.latest.period_start,
                period_end: d.latest.period_end,
                spend: d.spend,
                cpa: d.cpa,
                recommendation: d.recommendation,
                review: d.review,
            })
        })
        .collect();

    EvaluationDataView {
        metrika_landings: Vec::new(),
        webmaster_landings: Vec::new(),
        webmaster_monitoring: None,
        history,
        tools,
        registry: s.registry_for_view(Some((product_url, disabled))),
        setup,
        input,
        ad_rows,
        problems,
        bridge,
        finance,
        journal: s.journal(),
        compare,
        iteration_comparisons: Vec::new(),
        decisions,
        plans: plan_lines(data, product),
        search: search_panels(&s),
    }
}

/// The serde name of a tool (`yandex_rsya`), the key of a plan link.
pub(crate) fn tool_name(tool: Tool) -> String {
    match serde_json::to_value(tool) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

/// The Gate 3 campaign cards that are plan lines (any of name, budget, objective, launch status or notes filled) of
/// the scope: a product's own, or every product's for the company (legacy `g5EvalActivities`).
pub(crate) fn plan_lines(data: &EvaluationData, product: Option<Uuid>) -> Vec<EvalPlanLine> {
    data.plan_cards
        .iter()
        .filter(|c| product.is_none_or(|p| p == c.product_id))
        .filter_map(|c| {
            let card = PlanCard::from_slug(&c.card)?;
            let fields = plan::CardFields {
                campaign_name: c.campaign_name.clone(),
                objective: c.objective.clone(),
                launch_status: c.launch_status.clone(),
                budget: c.budget.clone(),
                notes: c.notes.clone(),
            };
            plan::is_plan_line(&fields).then(|| EvalPlanLine {
                key: card.key(&c.product_id.to_string()),
                card,
                product_id: c.product_id,
                tool: card.tool(),
                campaign_name: c.campaign_name.clone(),
                launch_status: c.launch_status.clone(),
                budget: c.budget.clone(),
            })
        })
        .collect()
}

/// An observation with its plan check, plan / fact / deviation rows, comparable earlier period and finance.
fn saved_direct_gallery(
    import: &ImportRow,
    observation: &view::Observation,
    campaign: Option<&CampaignRow>,
) -> Option<guru_domain::direct_gallery::DirectGalleryMetrics> {
    use guru_domain::direct_gallery::DirectGalleryFact;
    if observation.tool != Tool::YandexSearch {
        return None;
    }
    let campaign = campaign?;
    let rows = import.meta.0.pointer("/evidence/direct_gallery")?;
    let gallery = serde_json::from_value::<Vec<DirectGalleryFact>>(rows.clone())
        .ok()?
        .into_iter()
        .find(|row| row.campaign_id == campaign.external_id)?
        .metrics;
    let subset = [
        (Metric::Impressions, Decimal::from(gallery.impressions)),
        (Metric::Clicks, Decimal::from(gallery.clicks)),
        (Metric::Spend, gallery.spend),
    ];
    subset
        .into_iter()
        .all(|(metric, value)| {
            observation
                .metrics
                .get(&metric)
                .is_some_and(|total| *total >= value)
        })
        .then_some(gallery)
}

fn observation_view(
    data: &EvaluationData,
    s: &Scoped,
    o: &view::Observation,
    all: &[view::Observation],
    links: &[&Link],
) -> EvalObservationView {
    let campaign_id: Uuid = o.campaign_id.parse().unwrap_or_default();
    let campaign = data.campaigns.iter().find(|c| c.id == campaign_id);
    let tool = tool_name(o.tool);
    let link = data
        .plan_links
        .iter()
        .find(|l| l.campaign_id == campaign_id && l.tool == tool)
        .map(|l| l.plan_key.as_str());
    let card_exists = link.is_some_and(|k| plan_lines(data, None).iter().any(|p| p.key == k));
    // Gate 4 does not yet select a Gate 3 approved plan version for a linked campaign and period.
    let check = plan::plan_check(link, card_exists, None, o);
    let rows = plan::plan_fact_rows(o, None, &check)
        .into_iter()
        .map(|r| EvalPlanFactRow {
            metric: r.metric,
            plan: r.plan,
            fact: r.fact,
            absolute: r.deviation.absolute,
            relative: r.deviation.relative,
        })
        .collect();
    let refs: Vec<&view::Observation> = all.iter().collect();
    let dynamics = plan::dynamics(o, &refs).map(|d| EvalDynamicsView {
        period_start: d.period_start,
        period_end: d.period_end,
        metrics: d
            .metrics
            .into_iter()
            .filter(|(_, x)| x.absolute.is_some())
            .map(|(metric, x)| EvalMetricDelta {
                metric,
                absolute: x.absolute,
                relative: x.relative,
            })
            .collect(),
    });
    let f = plan::observation_finance(o, plan::observation_link(o, links));
    let api_report = direct_performance_import(data, o);
    EvalObservationView {
        campaign: s.name(&o.campaign_id),
        campaign_id,
        external_id: campaign.map(|c| c.external_id.clone()).unwrap_or_default(),
        kind: match guru_domain::evaluation_tools::def_of(o.tool).kind {
            guru_domain::evaluation_tools::Kind::Paid => "paid",
            guru_domain::evaluation_tools::Kind::Organic => "organic",
            guru_domain::evaluation_tools::Kind::Owned => "owned",
            guru_domain::evaluation_tools::Kind::Earned => "earned",
            guru_domain::evaluation_tools::Kind::Measurement => "measurement",
        }
        .to_owned(),
        product_id: s.product.or_else(|| campaign.and_then(|c| c.product_id)),
        period_start: o.period_start,
        period_end: o.period_end,
        requested_period_end: o.requested_period_end,
        currency: o.currency.clone(),
        time_zone: o.time_zone.clone(),
        conversion_definition: o.conversion_definition.clone(),
        selected_goal: api_report.and_then(|import| saved_direct_goal(import, o, campaign)),
        direct_api: api_report.map(|_| true),
        direct_gallery: api_report.and_then(|import| saved_direct_gallery(import, o, campaign)),
        metrics: o.metrics.clone(),
        source: o.source.clone(),
        plan_key: check.key,
        plan_reason: check.reason,
        rows,
        dynamics,
        finance: EvalObservationFinance {
            revenue: f.revenue,
            orders: f.orders,
            gross: f.gross,
            profit: f.profit,
            cpa: f.cpa,
            cac: f.cac,
            roas: f.roas,
            drr: f.drr,
            romi: f.romi,
        },
    }
}

fn direct_performance_import<'a>(
    data: &'a EvaluationData,
    observation: &view::Observation,
) -> Option<&'a ImportRow> {
    if !evaluation_tools::direct(observation.tool) {
        return None;
    }
    let snapshot_id: Uuid = observation.snapshot_id.as_deref()?.parse().ok()?;
    let snapshot = data.snapshots.iter().find(|row| row.id == snapshot_id)?;
    data.imports.iter().find(|row| {
        row.id == snapshot.import_id
            && row.source == "api"
            && row.report_type.as_deref() == Some("perf")
            && matches!(row.status.as_str(), "imported" | "updated")
    })
}

fn saved_direct_goal(
    import: &ImportRow,
    observation: &view::Observation,
    campaign: Option<&CampaignRow>,
) -> Option<EvalSelectedDirectGoal> {
    let campaign = campaign?;
    let (_, evidence) = stored_meta(&import.meta.0);
    let result = evidence
        .direct_goals
        .into_iter()
        .find(|goal| goal.selection.campaign == campaign.external_id)?;
    Some(EvalSelectedDirectGoal {
        cpa: goal_cpa(
            observation.metrics.get(&Metric::Spend).copied(),
            result.conversions,
        ),
        result,
    })
}

async fn validate_direct_goals(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &EvaluationData,
    tools: &mut [EvalToolData],
) -> ApiResult<()> {
    use crate::jobs::direct_goal_report::{Selections, selections};
    use guru_domain::yandex::{ConnectionState, Source};

    if !tools.iter().any(|tool| {
        tool.observations
            .iter()
            .any(|obs| obs.direct_api == Some(true))
    }) {
        return Ok(());
    }
    let direct = super::yandex::reload_view(state, user, project, Source::Direct).await?;
    let account = if direct.state == ConnectionState::Connected {
        guru_db::oauth_accounts::get(&state.pool, user.id, project, Source::Direct.key()).await?
    } else {
        None
    };
    let confirmed = if let Some(account) = account {
        selections(state, user, project, &account, &data.campaigns).await?
    } else {
        Selections::new()
    };
    let scope = product.map(|id| id.to_string());
    for state in tools
        .iter_mut()
        .filter(|state| evaluation_tools::direct(state.tool))
    {
        for observation in state
            .observations
            .iter_mut()
            .filter(|obs| obs.direct_api == Some(true))
        {
            let key = (observation.external_id.clone(), state.tool);
            let selection = confirmed.get(&key).filter(|selection| {
                selection.product_id == scope
                    && observation.product_id == product
                    && selection.registry_campaign == observation.campaign_id.to_string()
            });
            let saved = observation.selected_goal.take();
            observation.selected_goal = selection.map(|selection| {
                saved
                    .filter(|saved| {
                        saved.result.selection == *selection
                            && saved.result.attribution == ATTRIBUTION
                    })
                    .unwrap_or_else(|| EvalSelectedDirectGoal {
                        result: DirectGoalResult {
                            selection: selection.clone(),
                            attribution: ATTRIBUTION.into(),
                            conversions: None,
                        },
                        cpa: None,
                    })
            });
        }
    }
    Ok(())
}

/// A product's loaded badge requires an active import of that product. API landing imports
/// must refer to its current exact URL and counter; manual product reports keep their own history.
pub(super) fn product_metrika_loaded(
    data: &EvaluationData,
    product: Uuid,
    landings: &[EvalMetrikaLanding],
) -> bool {
    landings.iter().any(|landing| landing.fact.is_some())
        || data.imports.iter().any(|row| {
            row.product_id == Some(product)
                && row.tool.as_deref() == Some("yandex_metrika")
                && matches!(row.status.as_str(), "imported" | "updated")
                && row.source != "api"
                && row.meta.0.pointer("/evidence/metrika_landing").is_none()
        })
}

pub(super) async fn metrika_landings(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &EvaluationData,
    include_history: bool,
) -> ApiResult<Vec<EvalMetrikaLanding>> {
    use guru_domain::metrika_landing::{MetrikaLandingAttempt, MetrikaLandingFact, page_identity};
    let fields = super::traffic_readiness::metrika_fields(&state.pool, user, project).await?;
    let source =
        super::yandex::reload_view(state, user, project, guru_domain::yandex::Source::Metrika)
            .await?;
    let Some(resource) = source.resource else {
        return Ok(Vec::new());
    };
    let counter = resource.id;
    let (pages, goal) = if let Some(product_id) = product {
        use guru_domain::platform::Platform;
        let platform = guru_db::marketing::get(&state.pool, user.id, project)
            .await?
            .and_then(|row| serde_json::from_value::<Platform>(row.platform).ok())
            .unwrap_or_default();
        let Some(raw) = platform.products.get(&product_id) else {
            return Ok(Vec::new());
        };
        let Some(product) = guru_db::catalog::list_products(&state.pool, user.id, project)
            .await?
            .into_iter()
            .find(|row| row.id == product_id)
        else {
            return Ok(Vec::new());
        };
        let goal = crate::jobs::metrika_landing::product_goal(
            state, user, project, product_id, raw, &counter, &fields,
        )
        .await?;
        (
            vec![super::company_rsya::CompanyRsyaPage {
                key: format!("product:{product_id}"),
                name: product.name,
                url: raw.clone(),
            }],
            goal,
        )
    } else {
        let pages = super::company_rsya::company_pages(state, user.id, project).await?;
        (
            pages,
            guru_domain::metrika_company::confirmed_goal(&fields, Some(&counter))
                .map(str::to_owned),
        )
    };
    Ok(pages
        .into_iter()
        .filter_map(|page| {
            let url = page_identity(&page.url)?;
            let imports = data.imports.iter().filter(|row| {
                row.source == "api"
                    && row.tool.as_deref() == Some("yandex_metrika")
                    && row.product_id == product
            });
            let mut fact_history: Vec<_> = imports
                .clone()
                .filter(|row| matches!(row.status.as_str(), "imported" | "updated"))
                .filter_map(|row| row.meta.0.pointer("/evidence/metrika_landing").cloned())
                .filter_map(|value| serde_json::from_value::<MetrikaLandingFact>(value).ok())
                .filter(|fact| {
                    fact.page_key == page.key && fact.url == url && fact.counter_id == counter
                })
                .collect();
            for fact in &mut fact_history {
                if fact.goal_id != goal {
                    fact.goal_id = None;
                    fact.target_visits = None;
                }
            }
            // A successful refresh can be for an earlier evaluation week.
            let fact = fact_history
                .iter()
                .max_by_key(|fact| (fact.checked_at, fact.end))
                .cloned();
            let issue = imports
                .filter_map(|row| row.error.as_ref()?.0.get("metrika_landing").cloned())
                .filter_map(|value| serde_json::from_value::<MetrikaLandingAttempt>(value).ok())
                .filter(|issue| {
                    issue.page_key == page.key
                        && issue.url == url
                        && issue.counter_id == counter
                        && fact
                            .as_ref()
                            .is_none_or(|fact| issue.checked_at > fact.checked_at)
                })
                .max_by_key(|issue| issue.checked_at);
            Some(EvalMetrikaLanding {
                key: page.key,
                name: page.name,
                url,
                fact,
                issue,
                fact_history: if include_history {
                    fact_history
                } else {
                    Vec::new()
                },
            })
        })
        .collect())
}

fn webmaster_query_exports(
    data: &EvaluationData,
    product: Option<Uuid>,
    host: &str,
    site: &str,
) -> BTreeMap<String, guru_domain::webmaster_queries::WebmasterQueryEvidence> {
    use guru_domain::webmaster_product_index::exact_url;
    use guru_domain::webmaster_queries::{
        WebmasterQueryEvidence, WebmasterQueryFileRow, WebmasterQueryPair, query_key,
    };

    let mut imports: Vec<_> = data
        .imports
        .iter()
        .filter(|row| {
            row.source == "file"
                && row.tool.as_deref() == Some("yandex_organic")
                && row.product_id == product
                && matches!(row.status.as_str(), "imported" | "updated")
                && row.superseded_by.is_none()
                && row
                    .meta
                    .0
                    .pointer("/meta/account_id")
                    .and_then(Value::as_str)
                    == Some(host)
                && row
                    .meta
                    .0
                    .pointer("/meta/time_zone")
                    .and_then(Value::as_str)
                    == Some("Europe/Moscow")
        })
        .collect();
    imports.sort_by_key(|row| (row.created_at, row.id));
    let mut regions = BTreeMap::<String, BTreeMap<(String, String), WebmasterQueryPair>>::new();
    for row in imports {
        let Some(file) = row.meta.0.pointer("/evidence/webmaster_query_file") else {
            continue;
        };
        let Ok(rows) = serde_json::from_value::<Vec<WebmasterQueryFileRow>>(file.clone()) else {
            continue;
        };
        for row in rows {
            let origin = if row.host.contains("://") {
                row.host.clone()
            } else {
                let scheme = site.split_once("://").map_or("https", |(scheme, _)| scheme);
                format!("{scheme}://{}", row.host)
            };
            if row.host != host && exact_url(site, &origin).is_none() {
                continue;
            }
            let Some(url) = exact_url(site, &row.url) else {
                continue;
            };
            let key = query_key(&row.phrase);
            let pair = regions
                .entry(row.region)
                .or_default()
                .entry((key.clone(), url.clone()))
                .or_insert(WebmasterQueryPair {
                    key,
                    phrase: row.phrase,
                    url,
                    days: BTreeMap::new(),
                });
            pair.days.insert(row.day.date, row.day);
        }
    }
    regions
        .into_iter()
        .map(|(region, pairs)| {
            (
                region,
                WebmasterQueryEvidence {
                    pairs: pairs.into_values().collect(),
                    ..Default::default()
                },
            )
        })
        .collect()
}

pub(super) async fn webmaster_landings(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &EvaluationData,
    include_history: bool,
    exact_period: Option<guru_domain::report_page_facts::ReportFactPeriod>,
) -> ApiResult<Vec<EvalWebmasterLanding>> {
    use crate::error::ApiError;
    use crate::jobs::webmaster_landing::{product_pages, saved_reports};
    use guru_domain::passport_metrics::{self as passport, control_day};
    use guru_domain::report_page_facts::ReportFactPeriod;
    use guru_domain::webmaster_landing::{DEVICE, LOCATION, REGION, totals};
    use guru_domain::webmaster_product_index::exact_url;
    use guru_domain::webmaster_queries::{WebmasterQueryEvidence, compare};
    use guru_domain::yandex::{Source, target};

    let (site, account, settings) = tokio::try_join!(
        super::traffic_readiness::company_site(&state.pool, user, project),
        async {
            Ok::<_, ApiError>(
                guru_db::oauth_accounts::get(
                    &state.pool,
                    user.id,
                    project,
                    Source::Webmaster.key(),
                )
                .await?,
            )
        },
        async {
            Ok::<_, ApiError>(guru_db::passport_periods::list(&state.pool, user.id, project).await?)
        },
    )?;
    let (Some(site), Some(account)) = (target(&site), account) else {
        return Ok(Vec::new());
    };
    let Some(host) = account
        .resource_id
        .filter(|_| account.resource_target.as_deref() == Some(site.as_str()))
    else {
        return Ok(Vec::new());
    };
    let pages = if let Some(id) = product {
        product_pages(state, user.id, project)
            .await?
            .into_iter()
            .filter_map(|(product, page)| (product == id).then_some(page))
            .collect()
    } else {
        super::company_rsya::company_pages(state, user.id, project).await?
    };
    let today = control_day(chrono::Utc::now());
    let scope = product.map(|id| format!("product:{id}"));
    let period = |name| {
        let saved = settings.iter().find(|row| row.scope == name)?;
        let timing = passport::plan(&super::passport_metrics::settings(saved), today);
        let after = timing.after.filter(|_| timing.planned)?;
        Some((passport::date(&after.start)?, passport::date(&after.end)?))
    };
    let selected = scope
        .as_deref()
        .and_then(period)
        .or_else(|| period("company"));
    let (start, end) = exact_period
        .map(|range| (range.start, range.end))
        .or(selected)
        .unwrap_or_else(|| (today - chrono::Days::new(14), today - chrono::Days::new(1)));
    let yesterday = today - chrono::Days::new(1);
    let query_period = (!include_history && exact_period.is_none())
        .then(|| {
            let (start, end) = selected.unwrap_or((today - chrono::Days::new(7), yesterday));
            ReportFactPeriod {
                start,
                end: end.min(yesterday),
            }
        })
        .filter(|range| range.start <= range.end);
    let targets = if query_period.is_some() {
        super::site_audit::semantics::webmaster_targets(state, user.id, project).await?
    } else {
        BTreeMap::new()
    };
    let exports = query_period.map(|_| webmaster_query_exports(data, product, &host, &site));
    let reports: Vec<_> = saved_reports(data, product)
        .filter(|report| {
            report.owner == account.account_id
                && report.host_id == host
                && report.region == REGION
                && report.device == DEVICE
                && report.location == LOCATION
        })
        .collect();
    Ok(pages
        .into_iter()
        .filter_map(|page| {
            let url = exact_url(&site, &page.url)?;
            let mut saved_days = BTreeMap::new();
            for report in reports
                .iter()
                .filter(|report| report.page_key == page.key && report.url == url)
            {
                for (&date, day) in report.days.range(..=end) {
                    if include_history || date >= start {
                        saved_days.entry(date).or_insert((day, report.checked_at));
                    }
                }
            }
            let window = |from, to| {
                let rows = saved_days.range(from..=to).map(|(_, row)| row);
                let checked_at = rows.clone().map(|(_, at)| *at).max();
                let days: Vec<_> = rows.map(|(day, _)| (*day).clone()).collect();
                (days, checked_at)
            };
            let (days, checked_at) = window(start, end);
            let duration = (end - start).num_days();
            let complete_before = |before| {
                saved_days.range(..before).rev().find_map(|(&end, _)| {
                    let start = end.checked_sub_signed(chrono::Duration::days(duration))?;
                    let (days, checked_at) = window(start, end);
                    (days.len() as i64 == duration + 1).then_some(())?;
                    Some(WebmasterPrevious {
                        start,
                        end,
                        checked_at: checked_at?,
                        totals: totals(&days)?,
                    })
                })
            };
            let mut history: Vec<_> = complete_before(start).into_iter().collect();
            if days.len() as i64 != duration + 1
                && let Some(previous) = history.first().and_then(|last| complete_before(last.start))
            {
                history.push(previous);
            }
            let mut query_checked_at = None;
            let mut query_coverage = None;
            let queries = query_period.map_or_else(Vec::new, |range| {
                let mut matching: Vec<_> = reports
                    .iter()
                    .filter(|report| report.page_key == page.key && report.url == url)
                    .collect();
                matching.sort_by_key(|report| report.checked_at);
                let mut evidence = WebmasterQueryEvidence::default();
                for report in matching {
                    if product.is_none()
                        && !report.queries.is_empty()
                        && control_day(report.checked_at) >= range.start
                    {
                        query_checked_at = Some(report.checked_at);
                        query_coverage = report.queries.discovery.or(query_coverage);
                    }
                    evidence.merge(report.queries.clone());
                }
                compare(
                    &url,
                    targets.get(&page.key).cloned().unwrap_or_default(),
                    evidence,
                    range,
                )
            });
            let query_exports =
                query_period
                    .zip(exports.as_ref())
                    .map_or_else(Vec::new, |(range, regions)| {
                        let targets = targets.get(&page.key).map_or(&[][..], Vec::as_slice);
                        regions
                            .iter()
                            .filter_map(|(region, evidence)| {
                                let matched = targets
                                    .iter()
                                    .filter(|target| {
                                        evidence.pairs.iter().any(|pair| pair.key == target.key)
                                    })
                                    .cloned()
                                    .collect();
                                let queries = compare(&url, matched, evidence.clone(), range);
                                (!queries.is_empty()).then(|| EvalWebmasterQueryExport {
                                    region: region.clone(),
                                    queries,
                                })
                            })
                            .collect()
                    });
            Some(EvalWebmasterLanding {
                key: page.key,
                name: page.name,
                url,
                host_id: host.clone(),
                region: REGION,
                device: DEVICE,
                location: LOCATION,
                start,
                end,
                expected_days: (end - start).num_days() + 1,
                checked_at,
                totals: totals(&days),
                days,
                history,
                query_period,
                query_checked_at,
                query_coverage,
                queries,
                query_exports,
            })
        })
        .collect())
}

/// Keep the company readout on the bound host and exact current company URLs.
async fn webmaster_monitoring(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    pages: &[EvalWebmasterLanding],
) -> ApiResult<EvalWebmasterMonitoring> {
    use crate::jobs::{passport_fetch, webmaster_landing::PageImport};
    use guru_domain::webmaster_product_index::{IndexSource, Snapshot};
    use guru_domain::yandex::Source;

    if pages.is_empty() {
        return Ok(EvalWebmasterMonitoring::default());
    }

    let pool = &state.pool;
    let (account, snapshot, latest) = tokio::try_join!(
        guru_db::oauth_accounts::get(pool, user.id, project, Source::Webmaster.key()),
        guru_db::webmaster_checks::product_index(pool, user.id, project),
        guru_db::jobs::latest(pool, user.id, project, passport_fetch::WEBMASTER),
    )?;
    let Some(account) = account else {
        return Ok(EvalWebmasterMonitoring::default());
    };
    let snapshot = snapshot
        .and_then(|row| serde_json::from_value::<Snapshot>(row.result.0).ok())
        .filter(|snapshot| {
            account.resource_id.as_deref() == Some(snapshot.host_id.as_str())
                && account.resource_target.as_deref() == Some(snapshot.site.as_str())
        });
    let diagnostics = latest
        .filter(|job| job.status == "done")
        .and_then(|job| job.result)
        .and_then(|result| {
            serde_json::from_value::<PageImport>(result.0["page_import_diagnostics"].clone()).ok()
        })
        .filter(|diagnostics| diagnostics.matches(&account));

    let index = snapshot.map_or_else(Vec::new, |snapshot| {
        let mut urls = BTreeSet::new();
        pages
            .iter()
            .filter_map(|page| {
                if page.key.starts_with("product:")
                    || page.host_id != snapshot.host_id
                    || !urls.insert(page.url.as_str())
                {
                    return None;
                }
                let evidence = snapshot.confirmed.get(&page.url)?;
                if matches!(evidence.source, IndexSource::Manual) {
                    return None;
                }
                Some(EvalWebmasterIndexPage {
                    name: page.name.clone(),
                    url: page.url.clone(),
                    evidence: evidence.clone(),
                    verified: snapshot.verified.contains(&page.url),
                })
            })
            .collect()
    });
    let attempts = diagnostics.map_or_else(Vec::new, |diagnostics| {
        pages
            .iter()
            .filter_map(|page| {
                let attempt = diagnostics.attempt(&page.key, &page.url)?;
                Some(EvalWebmasterAttempt {
                    page_key: page.key.clone(),
                    checked_at: attempt.checked_at,
                    issue: attempt.issue.clone(),
                })
            })
            .collect()
    });
    Ok(EvalWebmasterMonitoring { index, attempts })
}

/// API reports of a company-registered campaign can belong to a confirmed product landing.
/// Keep the persisted registry, other campaigns in the same report and old periods intact.
pub(crate) async fn product_report_attribution(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Option<Uuid>,
    data: &EvaluationData,
) -> ApiResult<BTreeSet<(Uuid, Uuid)>> {
    use super::evaluation_landings::{pages, whole_campaign_page};
    use guru_domain::yandex::{ConnectionState, Source};
    let mut attributed = BTreeSet::new();
    let Some(product) = product else {
        return Ok(attributed);
    };
    let pages = pages(state, user, project).await?;
    let Some(page) = pages.iter().find(|page| page.product_id == Some(product)) else {
        return Ok(attributed);
    };
    if pages
        .iter()
        .filter(|candidate| candidate.url == page.url)
        .count()
        != 1
    {
        return Ok(attributed);
    }
    let direct = super::yandex::reload_view(state, user, project, Source::Direct).await?;
    let Some(resource) = direct
        .resource
        .filter(|_| direct.state == ConnectionState::Connected)
    else {
        return Ok(attributed);
    };
    for placement in ["yandex_search", "yandex_rsya"] {
        let history =
            guru_db::evaluation_landings::placement_history(&state.pool, project, placement)
                .await?;
        for campaign in data.campaigns.iter().filter(|c| {
            c.family == "yandex_direct"
                && c.product_id.is_none_or(|id| id == product)
                && !c.inventory_only
                && (resource.owner.eq_ignore_ascii_case(&c.account_id)
                    || resource.id == c.account_id)
                && resource.campaigns.contains(&c.external_id)
        }) {
            let Some(links) = history.get(&campaign.id) else {
                continue;
            };
            for import in data.imports.iter().filter(|i| {
                i.source == "api"
                    && i.tool.as_deref() == Some(placement)
                    && matches!(
                        i.report_type.as_deref(),
                        Some("perf" | "query" | "search_placement")
                    )
                    && i.entity_ids.contains(&campaign.external_id)
                    && i.meta.0["evidence"]["direct_original_account"].is_null()
            }) {
                let (meta, _) = stored_meta(&import.meta.0);
                let (Some(from), Some(to)) = (meta.period_start, meta.period_end) else {
                    continue;
                };
                if meta.confirmed
                    && meta.account_id == campaign.account_id
                    && whole_campaign_page(links, from, to).is_some_and(|link| {
                        link.product_id == Some(product) && link.page_url == page.url
                    })
                {
                    attributed.insert((import.id, campaign.id));
                }
            }
        }
    }
    Ok(attributed)
}

/// Gate 4 imported data of the company or of one product.
#[utoipa::path(get, path = "/api/projects/{id}/evaluation/data", tag = "evaluation",
    params(("id" = Uuid, Path), EvaluationScopeQuery),
    responses((status = 200, body = EvaluationDataView), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_evaluation_data(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<EvaluationScopeQuery>,
) -> ApiResult<Json<EvaluationDataView>> {
    require_project(&state, &user, id).await?;
    let mut data = guru_db::evaluation::load(&state.pool, user.id, id).await?;
    let mut product_url = None;
    if data
        .campaigns
        .iter()
        .any(|campaign| campaign.direct_inventory.is_some())
    {
        let direct =
            super::yandex::reload_view(&state, &user, id, guru_domain::yandex::Source::Direct)
                .await?;
        if direct.state != guru_domain::yandex::ConnectionState::Connected {
            for campaign in &mut data.campaigns {
                campaign.direct_inventory = None;
            }
        } else if let Some(product_id) = q.product_id {
            let pages = super::evaluation_landings::pages(&state, &user, id).await?;
            product_url = pages
                .into_iter()
                .find(|page| page.product_id == Some(product_id))
                .map(|page| page.url);
        }
    }
    let disabled = super::marketing::disabled_for_project(&state, &user, id).await?;
    let attributed = product_report_attribution(&state, &user, id, q.product_id, &data).await?;
    let mut view = data_view(
        &data,
        q.product_id,
        product_url.as_deref(),
        &disabled,
        attributed,
    );
    if evaluation_tools::visible(Tool::YandexRsya, &disabled) {
        view.iteration_comparisons =
            evaluation_change_comparison::load(&state, &user, id, q.product_id, &data).await?;
    }
    if evaluation_tools::visible(Tool::YandexMetrika, &disabled) {
        view.metrika_landings =
            metrika_landings(&state, &user, id, q.product_id, &data, false).await?;
        if let Some(product) = q.product_id
            && !product_metrika_loaded(&data, product, &view.metrika_landings)
            && let Some(tool) = view
                .tools
                .iter_mut()
                .find(|tool| tool.tool == Tool::YandexMetrika)
        {
            tool.loaded = false;
            tool.last_import_at = None;
        }
    }
    if evaluation_tools::visible(Tool::YandexOrganic, &disabled) {
        view.webmaster_landings =
            webmaster_landings(&state, &user, id, q.product_id, &data, false, None).await?;
        if q.product_id.is_none() {
            view.webmaster_monitoring =
                Some(webmaster_monitoring(&state, &user, id, &view.webmaster_landings).await?);
        }
    }
    validate_direct_goals(&state, &user, id, q.product_id, &data, &mut view.tools).await?;
    if view
        .decisions
        .iter()
        .any(|row| row.placement == Tool::YandexRsya && row.recommendation == Recommendation::Scale)
    {
        let periods =
            super::evaluation_business::periods_for_scope(&state, &user, id, q.product_id).await?;
        for row in &mut view.decisions {
            if row.placement != Tool::YandexRsya || row.recommendation != Recommendation::Scale {
                continue;
            }
            let matching: Vec<_> = periods
                .iter()
                .filter(|period| {
                    period.accepts_new
                        && period.context.target.campaign_id.to_string() == row.campaign_id
                        && period.context.target.placement == row.placement
                        && Some(period.context.target.report_id) == row.report_id
                        && period.context.period_start == row.period_start
                        && period.context.period_end == row.period_end
                })
                .collect();
            // Scaling requires comparable confirmed business economics and a known remaining approved budget.
            if matching.len() != 1
                || matching[0].economics.as_ref().is_none_or(|economics| {
                    economics.over_limit
                        || economics.cpa_difference.is_none()
                        || economics.cpl_difference.is_none()
                        || economics
                            .remaining_approved_budget
                            .is_none_or(|remaining| remaining <= Decimal::ZERO)
                        || economics
                            .learning
                            .as_ref()
                            .is_some_and(|learning| learning.goal_tracking_check)
                })
            {
                row.recommendation = Recommendation::Check;
                row.review = Some(view::DecisionReview::BusinessEvidence);
            }
        }
    }
    Ok(Json(view))
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_db::evaluation::{CampaignRow, RecordRow};
    use sqlx::types::Json as DbJson;

    #[sqlx::test(migrator = "guru_db::MIGRATOR")]
    async fn progress_matches_full_evaluation_statuses(pool: sqlx::PgPool) {
        use guru_domain::evaluation_card::{BLOCKS, Block, counted, status};
        use guru_domain::gate0::BlockStatus;
        use serde_json::json;

        let user = guru_db::users::create_with_personal_org(
            &pool,
            "progress@example.com",
            "Progress",
            "unused",
        )
        .await
        .unwrap();
        let org: Uuid =
            sqlx::query_scalar("select organization_id from memberships where user_id = $1")
                .bind(user.id)
                .fetch_one(&pool)
                .await
                .unwrap();
        let project = guru_db::projects::create(&pool, org, user.id, "Progress")
            .await
            .unwrap()
            .id;
        let products = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
        for (index, product) in products.into_iter().enumerate() {
            sqlx::query("insert into products (id, project_id, name) values ($1, $2, $3)")
                .bind(product)
                .bind(project)
                .bind(format!("Product {index}"))
                .execute(&pool)
                .await
                .unwrap();
        }

        let [first, second, empty] = products;
        let campaign = Uuid::new_v4();
        let other_campaign = Uuid::new_v4();
        let report = Uuid::new_v4();
        let old_report = Uuid::new_v4();
        let moved_report = Uuid::new_v4();
        let setup = Uuid::new_v4();
        let old_setup = Uuid::new_v4();
        sqlx::query(
            "insert into evaluation_campaigns (id, project_id, tool, family, account_id, external_id, name, product_id)
             values ($1, $3, 'yandex_rsya', 'yandex_direct', 'ads', '321', 'Campaign', $4),
                    ($2, $3, 'yandex_rsya', 'yandex_direct', 'ads', '654', 'Other campaign', $5)",
        )
        .bind(campaign).bind(other_campaign).bind(project).bind(first).bind(empty)
        .execute(&pool).await.unwrap();
        let meta = guru_domain::evaluation_import::Meta {
            tool: Some(Tool::YandexRsya),
            currency: "RUB".into(),
            ..Default::default()
        };
        sqlx::query(
            "insert into evaluation_imports (id, project_id, product_id, kind, tool, search_kind, file_name, status, meta)
             values ($1, $6, $7, 'report', 'yandex_rsya', null, 'active.csv', 'imported', $9),
                    ($2, $6, $8, 'report', 'yandex_rsya', null, 'old.csv', 'superseded', $9),
                    ($3, $6, $7, 'report', 'yandex_rsya', null, 'moved.csv', 'imported', $10),
                    ($4, $6, null, 'structure', 'yandex_search', 'search', 'setup.xlsx', 'imported', '{}'),
                    ($5, $6, $8, 'structure', 'yandex_rsya', null, 'old.xlsx', 'superseded', '{}')",
        )
        .bind(report).bind(old_report).bind(moved_report).bind(setup).bind(old_setup)
        .bind(project).bind(first).bind(empty)
        .bind(json!({ "meta": meta, "evidence": guru_domain::evaluation_import::Evidence::default() }))
        .bind(json!({ "meta": meta, "evidence": { "direct_original_account": "original" } }))
        .execute(&pool).await.unwrap();
        let record = json!({
            "source_row": 1, "campaign_id": "321", "campaign_name": "Campaign", "group_id": "",
            "ad_id": "", "query": "", "condition_name": "", "product_id": "", "metrics": {},
            "cells": ["synthetic data ".repeat(64)], "dimensions": {}
        });
        let report_rows = 10_000_i32;
        sqlx::query(
            "insert into evaluation_rows (project_id, import_id, campaign_id, record)
             select $1::uuid, $2::uuid, $3::uuid, $4::jsonb from generate_series(1, $5)
             union all select $1, $6::uuid, $8::uuid, $4
             union all select $1, $7::uuid, $8, $4",
        )
        .bind(project)
        .bind(report)
        .bind(campaign)
        .bind(record)
        .bind(report_rows)
        .bind(old_report)
        .bind(moved_report)
        .bind(other_campaign)
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "insert into evaluation_structure_rows (import_id, project_id, campaign_external, campaign_name, row)
             values ($1, $3, '321', 'Campaign', $4), ($2, $3, '654', 'Other campaign', $4)",
        )
        .bind(setup).bind(old_setup).bind(project)
        .bind(json!({
            "group_id": "1", "group_name": "", "ad_id": "", "ad_type": "", "title": "", "title2": "",
            "text": "", "phrase_id": "", "phrase": "", "landing": "", "region": "", "ad_status": "",
            "phrase_status": "", "group_negatives": ""
        }))
        .execute(&pool).await.unwrap();
        sqlx::query(
            "insert into evaluation_journal (id, project_id, import_id, campaign_external, campaign_name, level, change_type)
             values ($1, $2, $3, '321', 'Campaign', 'campaign', 'updated')",
        )
        .bind(Uuid::new_v4()).bind(project).bind(old_setup).execute(&pool).await.unwrap();
        sqlx::query(
            "insert into evaluation_iterations (id, project_id, product_id, change_date, level, after, status)
             values ($1, $2, $3, current_date, 'campaign', 'Changed', 'planned')",
        )
        .bind(Uuid::new_v4()).bind(project).bind(second).execute(&pool).await.unwrap();
        sqlx::query(
            "insert into evaluation_snapshots (id, import_id, project_id, campaign_id, period_start, period_end, report_type, metrics)
             values ($1, $2, $3, $4, current_date, current_date, 'perf', $5)",
        )
        .bind(Uuid::new_v4()).bind(report).bind(project).bind(campaign).bind(json!({"spend": "1"}))
        .execute(&pool).await.unwrap();

        sqlx::query(
            "insert into evaluation_links (id, import_id, project_id, campaign_id, period_start, period_end, orders, revenue)
             values ($1, $2, $3, $4, current_date, current_date, 1, 25)",
        )
        .bind(Uuid::new_v4())
        .bind(report)
        .bind(project)
        .bind(campaign)
        .execute(&pool)
        .await
        .unwrap();

        let start = std::time::Instant::now();
        let full = guru_db::evaluation::load(&pool, user.id, project)
            .await
            .unwrap();
        let full_elapsed = start.elapsed();
        let start = std::time::Instant::now();
        let progress = guru_db::evaluation::load_progress(&pool, user.id, project)
            .await
            .unwrap();
        eprintln!(
            "Synthetic PostgreSQL load: {} report rows in {full_elapsed:?}, {} report keys in {:?}",
            full.records.len(),
            progress.report_scopes.len(),
            start.elapsed()
        );
        assert_eq!(full.records.len(), report_rows as usize + 1);
        assert_eq!(progress.report_scopes.len(), 2);
        assert_eq!(progress.structure_scopes, [(setup, "321".into())]);
        assert!(progress.header.records.is_empty());
        assert!(progress.header.structure_rows.is_empty());
        assert!(progress.header.journal.is_empty());
        assert!(progress.header.iterations.is_empty());

        for disabled in [
            BTreeSet::new(),
            BTreeSet::from(["yandex_rsya".into(), "yandex_search".into()]),
        ] {
            for product in [None, Some(first), Some(second), Some(empty)] {
                let expected = Scoped::active(&full, product, &disabled).facts();
                let actual = progress_facts(&progress, product, &disabled);
                for block in BLOCKS.into_iter().filter(|block| counted(*block)) {
                    assert_eq!(
                        status(block, &actual),
                        status(block, &expected),
                        "{block:?}, {product:?}, {disabled:?}"
                    );
                }
            }
        }

        let enabled = BTreeSet::new();
        let first = progress_facts(&progress, Some(first), &enabled);
        let empty = progress_facts(&progress, Some(empty), &enabled);
        assert_eq!(status(Block::Input, &first), BlockStatus::Ready);
        assert_eq!(status(Block::Bridge, &first), BlockStatus::Ready);
        assert_eq!(status(Block::Finance, &first), BlockStatus::Ready);
        assert_eq!(status(Block::Input, &empty), BlockStatus::NotStarted);
        assert_eq!(status(Block::Setup, &empty), BlockStatus::Ready);
        assert_eq!(status(Block::Journal, &empty), BlockStatus::Ready);
        let disabled = BTreeSet::from(["yandex_search".into()]);
        let second = progress_facts(&progress, Some(second), &disabled);
        assert_eq!(status(Block::Setup, &second), BlockStatus::NotStarted);
        assert_eq!(status(Block::Journal, &second), BlockStatus::Ready);
    }

    #[test]
    fn forecast_registry_counts_campaigns_once_for_the_selected_scope() {
        let product = Uuid::new_v4();
        let other_product = Uuid::new_v4();
        let campaign = CampaignRow {
            id: Uuid::new_v4(),
            tool: "yandex_rsya".into(),
            family: "yandex_direct".into(),
            account_id: "direct".into(),
            external_id: "321".into(),
            name: "Campaign".into(),
            campaign_type: "EPK".into(),
            product_id: Some(product),
            created_at: Utc::now(),
            inventory_only: false,
            direct_inventory: None,
        };
        let report_row = || RecordRow {
            import_id: Uuid::new_v4(),
            campaign_id: campaign.id,
            record: DbJson(
                serde_json::value::to_raw_value(&serde_json::json!({
                    "source_row": 1,
                    "campaign_id": "321",
                    "campaign_name": "Campaign",
                    "group_id": "",
                    "ad_id": "",
                    "query": "",
                    "condition_name": "",
                    "product_id": "",
                    "metrics": {},
                    "cells": [],
                    "dimensions": {}
                }))
                .unwrap(),
            ),
        };
        let data = EvaluationData {
            records: vec![report_row(), report_row()],
            campaigns: vec![campaign],
            ..Default::default()
        };
        assert_eq!(Scoped::new(&data, None).registry().len(), 1);
        assert_eq!(Scoped::new(&data, Some(product)).registry().len(), 1);
        assert!(
            Scoped::new(&data, Some(other_product))
                .registry()
                .is_empty()
        );
    }
}
