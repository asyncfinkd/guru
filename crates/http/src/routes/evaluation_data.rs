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
use std::collections::{BTreeMap, BTreeSet};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use guru_db::evaluation::{EvaluationData, ImportRow};
use guru_domain::evaluation_card::Facts;
use guru_domain::evaluation_import::{
    DirectReport, Metric, Metrics, Record, ReportType, StructureRow,
};
use guru_domain::evaluation_ledger::{Change, Level, SearchKind, SearchProof};
use guru_domain::evaluation_tools::Tool;
use guru_domain::evaluation_view::{
    self as view, AdStatus, Conclusion, Link, Recommendation, SearchDoc, SearchMetric, Snapshot,
    TrendReason, Verdict,
};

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
}

/// «Фактические результаты» line of the active tool (legacy `g5EvalObservations`).
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalObservationView {
    pub campaign: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub currency: String,
    pub conversion_definition: String,
    #[schema(value_type = BTreeMap<String, String>)]
    pub metrics: Metrics,
    pub source: String,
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
}

/// «0. Реестр кампаний» row.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalRegistryRow {
    pub external_id: String,
    pub name: String,
    pub tool: Option<Tool>,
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

/// «6. Журнал изменений» row.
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
    pub campaign: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub spend: Option<Decimal>,
    pub cpa: Option<Decimal>,
    pub recommendation: Recommendation,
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

/// Everything Gate 4 shows from imported data for the company or one product.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvaluationDataView {
    pub history: Vec<EvalHistoryItem>,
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
    pub decisions: Vec<EvalDecisionRow>,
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
}

impl<'a> Scoped<'a> {
    pub fn new(data: &'a EvaluationData, product: Option<Uuid>) -> Self {
        let in_scope = |p: Option<Uuid>| product.is_none() || p == product;
        let campaigns: BTreeSet<Uuid> = data
            .campaigns
            .iter()
            .filter(|c| in_scope(c.product_id))
            .map(|c| c.id)
            .collect();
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
            .filter(|i| in_scope(i.product_id) || (product.is_some() && i.search_kind.is_some()))
            .collect();
        let by_id: BTreeMap<Uuid, &ImportRow> = data.imports.iter().map(|i| (i.id, i)).collect();
        let snapshots = data
            .snapshots
            .iter()
            .filter(|s| campaigns.contains(&s.campaign_id))
            .filter_map(|s| {
                let i = by_id.get(&s.import_id)?;
                let (meta, evidence) = stored_meta(&i.meta.0);
                Some(Snapshot {
                    id: s.id.to_string(),
                    campaign_id: s.campaign_id.to_string(),
                    period_start: s.period_start,
                    period_end: s.period_end,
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
            .filter(|r| campaigns.contains(&r.campaign_id))
            .filter_map(|r| {
                Some((
                    r.import_id,
                    r.campaign_id,
                    serde_json::from_value(r.record.0.clone()).ok()?,
                ))
            })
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
        Scoped {
            data,
            imports,
            names,
            snapshots,
            links,
            records,
            structure,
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
        let canonical = self.canonical();
        let fin = self.finance();
        let per = self.campaign_snapshots();
        Facts {
            campaigns: self.registry().len(),
            setup_records: self.structure.len(),
            report_rows: self.records.len(),
            campaign_snapshots: self
                .snapshots
                .iter()
                .filter(|s| !s.company_analysis)
                .count(),
            business_link: !self.links.is_empty(),
            leads_known: canonical.iter().any(|s| view::leads(s).is_some()),
            spend_known: fin.spend > Decimal::ZERO,
            financial_complete: fin.ready,
            iterations: self.journal().len(),
            comparable_campaign: per.values().any(|s| view::compare(s).is_some()),
            decided_campaign: per.values().any(|s| view::decide(s, &[], &[]).is_some()),
        }
    }

    /// Tools with an import (report or structure) in the scope: «Загружено».
    pub fn loaded_tools(&self) -> BTreeSet<Tool> {
        self.imports
            .iter()
            .filter(|i| i.kind != "failed")
            .filter_map(|i| i.tool.as_deref().and_then(tool_of))
            .collect()
    }

    fn finance(&self) -> view::Finance {
        let canonical = self.canonical();
        let spend = canonical
            .iter()
            .filter_map(|s| s.metric(Metric::Spend))
            .sum::<Decimal>();
        let leads = canonical.iter().filter_map(view::leads).sum::<Decimal>();
        let latest = self.links.iter().max_by_key(|(_, at)| *at).map(|(l, _)| l);
        view::finance(spend, leads, latest)
    }

    fn journal(&self) -> Vec<EvalJournalRow> {
        let externals: BTreeSet<&str> = self.structure.iter().map(|(e, _, _)| e.as_str()).collect();
        let files: BTreeMap<Uuid, &str> = self
            .data
            .imports
            .iter()
            .map(|i| (i.id, i.file_name.as_str()))
            .collect();
        let scoped_imports: BTreeSet<Uuid> = self.imports.iter().map(|i| i.id).collect();
        self.data
            .journal
            .iter()
            .filter(|j| {
                j.import_id.is_none_or(|i| scoped_imports.contains(&i))
                    || externals.contains(j.campaign_external.as_str())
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
            })
            .collect()
    }

    fn registry(&self) -> Vec<EvalRegistryRow> {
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
        let mut seen = BTreeSet::new();
        for c in self.data.campaigns.iter().filter(|c| {
            self.snapshots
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
            let canonical = view::canonical(&snaps);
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
            seen.insert(c.external_id.clone());
            rows.push(EvalRegistryRow {
                external_id: c.external_id.clone(),
                name: c.name.clone(),
                tool: tool_of(&c.tool),
                account_id: c.account_id.clone(),
                campaign_type: c.campaign_type.clone(),
                conversion_definition: latest
                    .map(|s| s.conversion_definition.clone())
                    .unwrap_or_default(),
                status: (!snaps.is_empty()).then(|| view::ad_status(spend, conv)),
                groups,
                ads,
                phrases,
                landings,
                regions,
                last_import_at: last_import
                    .map(|i| i.created_at)
                    .or(latest.map(|s| s.created_at)),
                period_start: snaps.iter().map(|s| s.period_start).min(),
                period_end: snaps.iter().map(|s| s.period_end).max(),
                source: last_import
                    .map(|i| i.file_name.clone())
                    .or(latest.map(|s| s.source.clone()))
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
                external_id: external.clone(),
                name: text("name"),
                tool: i.tool.as_deref().and_then(tool_of),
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

fn history_item(i: &ImportRow, names: &BTreeMap<String, String>) -> EvalHistoryItem {
    let (meta, _) = stored_meta(&i.meta.0);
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
    }
}

fn search_panels(s: &Scoped) -> Vec<EvalSearchPanel> {
    let names: BTreeMap<&str, &str> = s
        .data
        .campaigns
        .iter()
        .map(|c| (c.external_id.as_str(), c.name.as_str()))
        .collect();
    [SearchKind::Queries, SearchKind::Search]
        .into_iter()
        .map(|kind| {
            let imports: Vec<&ImportRow> = s
                .data
                .imports
                .iter()
                .filter(|i| {
                    i.kind == "report"
                        && i.status != "unchanged"
                        && i.search_kind.as_deref().and_then(parse::<SearchKind>) == Some(kind)
                })
                .collect();
            let item = |i: &ImportRow| {
                let (meta, _) = stored_meta(&i.meta.0);
                let campaign_id = i.entity_ids.first().cloned().unwrap_or_default();
                EvalSearchImport {
                    id: i.id,
                    file_name: i.file_name.clone(),
                    created_at: i.created_at,
                    campaign_name: names
                        .get(campaign_id.as_str())
                        .map(|n| (*n).to_owned())
                        .unwrap_or_default(),
                    campaign_id,
                    account_id: meta.account_id,
                    period_start: meta.period_start,
                    period_end: meta.period_end,
                    superseded: i.status == "superseded",
                }
            };
            let records_of = |id: Uuid| -> Vec<&Record> {
                s.records
                    .iter()
                    .filter(|(i, _, _)| *i == id)
                    .map(|(_, _, r)| r)
                    .collect()
            };
            let direct_of = |i: &ImportRow| {
                i.direct
                    .as_ref()
                    .and_then(|d| serde_json::from_value::<DirectReport>(d.0.clone()).ok())
            };
            let docs: Vec<SearchDoc> = imports
                .iter()
                .filter_map(|i| {
                    let (meta, _) = stored_meta(&i.meta.0);
                    let proof = i
                        .meta
                        .0
                        .get("search_proof")
                        .and_then(|p| serde_json::from_value::<SearchProof>(p.clone()).ok());
                    Some(SearchDoc {
                        id: i.id.to_string(),
                        campaign_id: i.entity_ids.first()?.clone(),
                        period_start: meta.period_start?,
                        period_end: meta.period_end?,
                        comparison_key: format!("{}|{}", meta.account_id, i.import_axis),
                        comparable: proof == Some(SearchProof::Xlsx),
                        dimensions: direct_of(i).map(|d| d.dimensions).unwrap_or_default(),
                        groups: records_of(i.id)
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
            let current = imports.iter().find(|i| i.status != "superseded").map(|i| {
                let rows = records_of(i.id);
                let direct = direct_of(i);
                let total = direct.as_ref().and_then(|d| d.totals.first().cloned());
                let doc = docs.iter().find(|d| d.id == i.id.to_string());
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
                                let id: Uuid = p.id.parse().unwrap_or_default();
                                let prev_rows: Vec<&Record> = records_of(id)
                                    .into_iter()
                                    .filter(|r| group.as_ref().is_none_or(|g| &r.group_id == g))
                                    .collect();
                                let prev_total = if group.is_none() {
                                    imports
                                        .iter()
                                        .find(|x| x.id == id)
                                        .and_then(|x| direct_of(x))
                                        .and_then(|d| d.totals.first().cloned())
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
                                (Some(id), None, trend)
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
                    import: item(i),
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
                imports: imports.iter().map(|i| item(i)).collect(),
                current,
            }
        })
        .collect()
}

/// Build the whole view of a scope.
pub(crate) fn data_view(data: &EvaluationData, product: Option<Uuid>) -> EvaluationDataView {
    let s = Scoped::new(data, product);
    let names: BTreeMap<String, String> = data
        .campaigns
        .iter()
        .filter(|c| !c.name.is_empty())
        .map(|c| (c.external_id.clone(), c.name.clone()))
        .collect();
    let history: Vec<EvalHistoryItem> = s.imports.iter().map(|i| history_item(i, &names)).collect();
    let per = s.campaign_snapshots();
    let all: Vec<&Snapshot> = s.snapshots.iter().collect();
    let links: Vec<&Link> = s.links.iter().map(|(l, _)| l).collect();

    let tools = guru_domain::evaluation_tools::TOOLS
        .iter()
        .map(|d| {
            let mine: Vec<&&ImportRow> = s
                .imports
                .iter()
                .filter(|i| {
                    i.kind != "failed" && i.tool.as_deref().and_then(tool_of) == Some(d.tool)
                })
                .collect();
            let observations = per
                .keys()
                .flat_map(|campaign| {
                    view::observations(campaign, &all, &links, d.tool)
                        .into_iter()
                        .map(|o| EvalObservationView {
                            campaign: s.name(&o.campaign_id),
                            period_start: o.period_start,
                            period_end: o.period_end,
                            currency: o.currency,
                            conversion_definition: o.conversion_definition,
                            metrics: o.metrics,
                            source: o.source,
                        })
                        .collect::<Vec<_>>()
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
                view::canonical(&regular)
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

    let canonical = view::canonical(&all);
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

    let decisions = per
        .iter()
        .filter_map(|(campaign, snaps)| {
            let own_links: Vec<&Link> = links
                .iter()
                .copied()
                .filter(|l| &l.campaign_id == campaign)
                .collect();
            let queries: Vec<&Record> = s
                .records
                .iter()
                .filter(|(i, c, _)| {
                    &c.to_string() == campaign
                        && by_import.get(i).and_then(|x| x.report_type.as_deref()) == Some("query")
                        && by_import.get(i).is_some_and(|x| x.search_kind.is_none())
                })
                .map(|(_, _, r)| r)
                .collect();
            let d = view::decide(snaps, &own_links, &queries)?;
            Some(EvalDecisionRow {
                campaign: s.name(campaign),
                period_start: d.latest.period_start,
                period_end: d.latest.period_end,
                spend: d.spend,
                cpa: d.cpa,
                recommendation: d.recommendation,
            })
        })
        .collect();

    EvaluationDataView {
        history,
        tools,
        registry: s.registry(),
        setup,
        input,
        ad_rows,
        problems,
        bridge,
        finance,
        journal: s.journal(),
        compare,
        decisions,
        search: search_panels(&s),
    }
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
    let data = guru_db::evaluation::load(&state.pool, user.id, id).await?;
    Ok(Json(data_view(&data, q.product_id)))
}
