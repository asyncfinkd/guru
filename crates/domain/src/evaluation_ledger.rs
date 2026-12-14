//! Gate 4 «Оценка и оптимизация» · confirming and committing an evaluation report (docs/domain/02-gates-3-5.md
//! «Import pipeline», «Snapshot model», «Yandex Direct «Search» workspace»): the tool an import starts from, the
//! validation, the import axis and key, duplicates and updates with history, row identity, the campaign registry
//! (refusing to merge ambiguous ids, change attribution or mix tools), one period snapshot per campaign and the
//! business links.
//!
//! The ledger is what the project already holds; [`commit`] returns what to write. File uploads and a later
//! Direct / Metrika API import go through the same functions.

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use chrono_tz::Tz;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::evaluation_import::{
    BASE_METRICS, Detected, DirectKind, MetaScope, Metric, Metrics, ParseIssue, Record, Report,
    ReportType, StructureReport, StructureRow, platform_of,
};
use crate::evaluation_tools::{Tool, def_of};

/// The tool family a campaign belongs to: Поиск and РСЯ are both «Яндекс Директ» (legacy `g5EvalFamily`).
pub fn family(tool: Tool) -> &'static str {
    match tool {
        Tool::YandexSearch | Tool::YandexRsya => "yandex_direct",
        t => def_of(t).id,
    }
}

/// The tool card an import starts from («Импортировать отчёт» of a tool, legacy `g5EvalEntry`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub tool: Tool,
    pub scope: MetaScope,
    /// The selected product for the product scope.
    pub product_id: String,
}

/// A campaign of the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredCampaign {
    pub external_id: String,
    pub account_id: String,
    pub tool: Tool,
    /// Empty for the company («не атрибутировано»).
    pub product_id: String,
}

/// An import that is not superseded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveImport {
    pub id: String,
    pub key: String,
    pub axis: String,
    pub entity_ids: Vec<String>,
    /// [`digest`] of the normalised rows and of the Direct preamble.
    pub digest: String,
    pub direct_digest: String,
    /// A Search workspace import.
    pub search: bool,
}

/// The source settings of a campaign's existing snapshots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignSource {
    pub external_id: String,
    pub account_id: String,
    pub family: String,
    pub currency: String,
    pub time_zone: String,
}

/// What the project already holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ledger {
    pub campaigns: Vec<RegisteredCampaign>,
    pub imports: Vec<ActiveImport>,
    pub sources: Vec<CampaignSource>,
}

impl Ledger {
    fn campaign(&self, external: &str, account: &str, tool: Tool) -> Option<&RegisteredCampaign> {
        self.campaigns.iter().find(|c| {
            c.external_id == external && c.account_id == account && family(c.tool) == family(tool)
        })
    }
}

/// What the preview says about how the tool shaped the report.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = EvalImportEntryNotes)]
pub struct EntryNotes {
    /// «Продукт подставлен по подтверждённой уникальной связи ID кампании и кабинета. …».
    pub context_attribution: bool,
}

/// Complete a report from the tool card it was imported from (legacy `g5EvalEntryPayload`): the tool when the file
/// does not name one; the product when every row's campaign is already registered to it under the same account and
/// tool family (selecting a product alone is never evidence).
pub fn apply_entry(report: &mut Report, entry: &Entry, ledger: &Ledger) -> EntryNotes {
    let mut notes = EntryNotes::default();
    let meta = &mut report.meta;
    if meta.tool.is_none() {
        meta.tool = Some(entry.tool);
    }
    let tool_ok = meta
        .tool
        .is_some_and(|t| matches_tool(Detected::Tool(t), entry.tool));
    if entry.scope == MetaScope::Product
        && meta.product_id.is_empty()
        && !meta.account_id.is_empty()
        && tool_ok
    {
        let tool = meta.tool.unwrap_or(entry.tool);
        let known = !report.records.is_empty()
            && report.records.iter().all(|r| {
                let external = if r.campaign_id.is_empty() {
                    &meta.object_id
                } else {
                    &r.campaign_id
                };
                if external.is_empty()
                    || (!r.product_id.is_empty() && r.product_id != entry.product_id)
                {
                    return false;
                }
                ledger
                    .campaign(external, &meta.account_id, tool)
                    .is_some_and(|c| c.product_id == entry.product_id)
            });
        if known {
            meta.scope = MetaScope::Product;
            meta.product_id = entry.product_id.clone();
            notes.context_attribution = true;
        }
    }
    notes
}

/// The selected tool accepts what a report names (legacy `g5EvalToolMatches`).
pub fn matches_tool(actual: Detected, selected: Tool) -> bool {
    match actual {
        Detected::Tool(t) => t == selected,
        Detected::DirectFamily => false,
    }
}

/// A reason an import cannot be confirmed yet (legacy `g5EvalIssues`), in display order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = EvalImportIssue)]
pub enum Issue {
    /// A problem of the file itself.
    File { issue: ParseIssue },
    /// «Структура Директа не соответствует выбранному инструменту. …».
    StructureWrongTool,
    /// «Отчёт не соответствует выбранному инструменту. …».
    ToolMismatch,
    /// «Для подраздела продукта подтвердите принадлежность по product_id …».
    ProductNotConfirmed,
    /// «Платформа отчёта не соответствует выбранному инструменту; …».
    PlatformMismatch,
    /// «Распознанный инструмент источника не соответствует выбранному инструменту. …».
    DetectedToolMismatch,
    /// «Выберите инструмент: платформа не определяется по одному имени файла.».
    ToolRequired,
    /// «Укажите ID кабинета/счётчика/канала источника.».
    AccountRequired,
    /// «Укажите валюту ISO (RUB, USD и т.д.).».
    CurrencyRequired,
    /// «Укажите часовой пояс IANA, например Europe/Moscow.».
    TimeZoneRequired,
    /// «Подтвердите корректный отчётный период.».
    PeriodInvalid,
    /// «ID компании в отчёте не совпадает с текущим проектом.».
    CompanyMismatch,
    /// «Уточните определение конверсии.».
    ConversionDefinitionRequired,
    /// «Логин не совпадает с логином в шапке отчёта.».
    LoginMismatch,
    /// «Период импорта должен совпадать с периодом выгрузки.».
    PeriodMismatch,
    /// «Валюта должна совпадать с валютой выгрузки.».
    CurrencyMismatch,
    /// «Выберите существующий product_id; сходство имени не подтверждает принадлежность.».
    ProductUnknown,
    /// «Строка N: нет ID кампании/публикации. …».
    RowWithoutId { row: u32 },
    /// «Строка N: дата за пределами периода.».
    RowOutsidePeriod { row: u32 },
    /// «Строка N: product_id не соответствует подтверждённой принадлежности.».
    RowProductMismatch { row: u32 },
    /// «Набор ID частично пересекается с прежним отчётом. …».
    PartialOverlap,
    /// «Подтвердите источник, определения показателей и принадлежность перед импортом.».
    NotConfirmed,
}

/// What validation needs besides the report.
#[derive(Debug, Clone, Default)]
pub struct Context<'a> {
    /// The tool card the import starts from; `None` for «Дополнительный импорт и история».
    pub entry: Option<&'a Entry>,
    /// The project's product ids.
    pub products: BTreeSet<String>,
    pub project_id: String,
    pub ledger: Ledger,
    /// A Search workspace template (legacy `searchTemplateV1`).
    pub search: bool,
}

fn is_iana(zone: &str) -> bool {
    !zone.is_empty() && zone.parse::<Tz>().is_ok()
}

fn iso_currency(c: &str) -> bool {
    c.len() == 3 && c.chars().all(|ch| ch.is_ascii_uppercase())
}

/// Every reason the report cannot be imported yet; empty when it can.
pub fn issues(report: &Report, ctx: &Context) -> Vec<Issue> {
    let m = &report.meta;
    let mut out: Vec<Issue> = report
        .errors
        .iter()
        .cloned()
        .map(|issue| Issue::File { issue })
        .collect();
    if let Some(e) = ctx.entry {
        let detected_wrong = report
            .evidence
            .detected_tool
            .is_some_and(|d| !matches_tool(d, e.tool));
        let tool_wrong = !m.tool.is_some_and(|t| t == e.tool);
        if detected_wrong || tool_wrong {
            out.push(Issue::ToolMismatch);
        }
        if e.scope == MetaScope::Product
            && (m.scope != MetaScope::Product || m.product_id != e.product_id)
        {
            out.push(Issue::ProductNotConfirmed);
        }
    }
    if let Some(tool) = m.tool {
        if report
            .evidence
            .detected_platform
            .is_some_and(|p| p != platform_of(tool))
        {
            out.push(Issue::PlatformMismatch);
        } else if let Some(d) = report.evidence.detected_tool
            && d != Detected::Tool(tool)
            && !(d == Detected::DirectFamily && family(tool) == "yandex_direct")
        {
            out.push(Issue::DetectedToolMismatch);
        }
    } else {
        out.push(Issue::ToolRequired);
    }
    if m.account_id.is_empty() {
        out.push(Issue::AccountRequired);
    }
    let money = report.records.iter().any(|r| {
        r.metrics.contains_key(&Metric::Spend) || r.metrics.contains_key(&Metric::ActualRevenue)
    });
    if (money || !m.currency.is_empty()) && !iso_currency(&m.currency) {
        out.push(Issue::CurrencyRequired);
    }
    if (!m.time_zone.is_empty() || !ctx.search) && !is_iana(&m.time_zone) {
        out.push(Issue::TimeZoneRequired);
    }
    let period = match (m.period_start, m.period_end) {
        (Some(s), Some(e)) if s <= e => Some((s, e)),
        _ => None,
    };
    if period.is_none() {
        out.push(Issue::PeriodInvalid);
    }
    if !report.evidence.company_id.is_empty() && report.evidence.company_id != ctx.project_id {
        out.push(Issue::CompanyMismatch);
    }
    if report.direct.is_none()
        && report
            .records
            .iter()
            .any(|r| r.metrics.contains_key(&Metric::Conversions))
        && m.conversion_definition.trim().is_empty()
    {
        out.push(Issue::ConversionDefinitionRequired);
    }
    if let Some(d) = &report.direct {
        if !d.login.is_empty() && m.account_id != d.login {
            out.push(Issue::LoginMismatch);
        }
        if d.from.is_some() && (m.period_start != d.from || m.period_end != d.to) {
            out.push(Issue::PeriodMismatch);
        }
        if !d.currency.is_empty() && m.currency != d.currency {
            out.push(Issue::CurrencyMismatch);
        }
    }
    if m.scope == MetaScope::Product && !ctx.products.contains(&m.product_id) {
        out.push(Issue::ProductUnknown);
    }
    for r in &report.records {
        if r.campaign_id.is_empty() && m.object_id.trim().is_empty() {
            out.push(Issue::RowWithoutId { row: r.source_row });
        }
        if let (Some(d), Some((s, e))) = (r.date, period)
            && (d < s || d > e)
        {
            out.push(Issue::RowOutsidePeriod { row: r.source_row });
        }
        if !r.product_id.is_empty()
            && (!ctx.products.contains(&r.product_id)
                || (m.scope == MetaScope::Product && r.product_id != m.product_id))
        {
            out.push(Issue::RowProductMismatch { row: r.source_row });
        }
    }
    let ids = report.entity_ids();
    let axis = axis(report, ctx.search);
    if ctx.ledger.imports.iter().any(|doc| {
        doc.axis == axis
            && doc.entity_ids.iter().any(|id| ids.contains(id))
            && doc.entity_ids != ids
    }) {
        out.push(Issue::PartialOverlap);
    }
    if !m.confirmed {
        out.push(Issue::NotConfirmed);
    }
    let mut seen = Vec::new();
    out.retain(|i| {
        if seen.contains(i) {
            false
        } else {
            seen.push(i.clone());
            true
        }
    });
    out
}

/// The import axis (legacy `g5EvalImportAxis`): tool, account, type, period, currency, time zone, conversion
/// definition and kind; for Direct also attribution, VAT, coverage, report kind and its dimensions.
pub fn axis(report: &Report, search: bool) -> String {
    if let Some(page) = &report.evidence.webmaster_landing {
        return json!([
            "webmaster-organic-page",
            page.owner,
            page.host_id,
            page.page_key,
            page.url,
            page.device,
            page.region,
            page.location,
            page.month,
        ])
        .to_string();
    }
    if !report.evidence.webmaster_query_file.is_empty() {
        let meta = &report.meta;
        let regions: BTreeSet<_> = report
            .evidence
            .webmaster_query_file
            .iter()
            .map(|row| (&row.host, &row.region))
            .collect();
        return json!([
            "webmaster-query-export",
            meta.account_id,
            meta.product_id,
            meta.time_zone,
            meta.period_start,
            meta.period_end,
            regions,
        ])
        .to_string();
    }
    let m = &report.meta;
    let date = |d: Option<NaiveDate>| d.map(|d| d.to_string()).unwrap_or_default();
    let mut axis = vec![
        json!(m.tool.map(|t| def_of(t).id).unwrap_or_default()),
        json!(m.account_id),
        json!(report.report_type),
        json!(date(m.period_start)),
        json!(date(m.period_end)),
        json!(m.currency),
        json!(m.time_zone),
        json!(m.conversion_definition),
        json!(m.conversion_kind),
    ];
    if report.direct.is_some() || !m.attribution.is_empty() || !m.vat.is_empty() {
        let (kind, dims) = match &report.direct {
            Some(d) => {
                let mut dims: Vec<String> = d
                    .dimensions
                    .iter()
                    .map(|h| crate::evaluation_import::header_key(h))
                    .collect();
                dims.sort();
                (json!(d.kind), json!(dims))
            }
            None => (json!(""), json!([])),
        };
        axis.extend([
            json!(m.attribution),
            json!(m.vat),
            json!(m.coverage),
            kind,
            dims,
        ]);
    }
    if report.evidence.company_analysis {
        axis.push(json!("direct-company"));
    }
    if let Some(end) = report.evidence.direct_requested_end {
        axis.push(json!(["direct-partial-period", end]));
    }
    if let Some(page) = &report.evidence.metrika_landing {
        axis.push(json!([
            "metrika-entry-page",
            page.page_key,
            page.url,
            page.goal_id
        ]));
    }
    if search && m.coverage.is_empty() {
        axis.push(json!("search-template-without-export-filters"));
    }
    serde_json::Value::Array(axis).to_string()
}

/// The import key: the axis and the sorted entity ids.
pub fn key(report: &Report, search: bool) -> String {
    json!([axis(report, search), report.entity_ids()]).to_string()
}

/// FNV-1a 64 of a value's JSON, as hex: equal rows give equal digests.
pub fn digest<T: Serialize>(value: &T) -> String {
    let text = serde_json::to_string(value).unwrap_or_default();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.as_bytes() {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Active imports with the same key (legacy `g5EvalDuplicates`).
pub fn duplicates<'a>(report: &Report, ledger: &'a Ledger, search: bool) -> Vec<&'a ActiveImport> {
    let key = key(report, search);
    ledger.imports.iter().filter(|d| d.key == key).collect()
}

/// «Повторный период»: keep the existing data or replace it, keeping history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalImportMode)]
pub enum Mode {
    #[default]
    Skip,
    Update,
}

/// Why a confirmed report is refused at commit.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema, thiserror::Error,
)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = EvalImportCommitError)]
pub enum CommitError {
    /// The validation issues.
    #[error("the report has issues")]
    Issues { issues: Vec<Issue> },
    /// «Изменение атрибуции существующей кампании требует отдельного подтверждённого сопоставления.».
    #[error("attribution change")]
    AttributionChange,
    /// «Одна кампания имеет разные инструменты. Проверьте ID или инструмент отчёта.».
    #[error("mixed tools")]
    MixedTools,
    /// «Валюта или часовой пояс кампании отличаются от прежнего источника. …».
    #[error("currency or time zone differs")]
    CurrencyOrTimeZone,
    /// «Несколько различных строк одного среза: добавьте недостающие измерения отчёта.».
    #[error("duplicate row identity")]
    DuplicateRow,
    /// «Для замены укажите охват и настройки отбора. …».
    #[error("coverage required")]
    CoverageRequired,
    /// Search workspace, product scope: «Нет подтверждённой связи с продуктом …».
    #[error("no product link")]
    NoProductLink,
}

/// How the import ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = EvalImportOutcome)]
pub enum Outcome {
    /// «Импортирован. Обновлено кампаний: N.».
    Imported,
    /// Replaced these active imports («Заменён после подтверждения»); the new one is «Обновлён с историей».
    Updated { superseded: Vec<String> },
    /// The same rows are already imported: nothing written.
    Unchanged,
    /// Already imported and the mode keeps the existing data: nothing written.
    Skipped,
}

/// A campaign the import uses; `existing == false` → add it to the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedCampaign {
    pub external_id: String,
    pub account_id: String,
    pub tool: Tool,
    pub name: String,
    pub campaign_type: String,
    pub product_id: String,
    pub existing: bool,
}

/// One period snapshot of a campaign: the sums of the import's rows (02 «Snapshot model»).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedSnapshot {
    pub external_id: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub report_type: ReportType,
    /// A sum is missing when any row's value is unknown.
    pub metrics: Metrics,
}

/// Orders and revenue tied to a campaign and period.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedLink {
    pub external_id: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub orders: Option<Decimal>,
    pub revenue: Option<Decimal>,
    /// Only when every row with a margin has the same one.
    pub margin: Option<Decimal>,
    pub leads: Option<Decimal>,
}

/// What to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub outcome: Outcome,
    pub key: String,
    pub axis: String,
    pub entity_ids: Vec<String>,
    pub digest: String,
    pub direct_digest: String,
    pub campaigns: Vec<PlannedCampaign>,
    /// The rows in normalised order, one per identity, with their campaign.
    pub rows: Vec<Record>,
    pub snapshots: Vec<PlannedSnapshot>,
    pub links: Vec<PlannedLink>,
}

/// Search workspace commit options (legacy `g5SearchCommitBatch`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchCommit {
    /// «Подтверждаю, что фильтры и охват совпадают с текущей выгрузкой за тот же период. …».
    pub revision_confirmed: bool,
}

fn row_identity(report: &Report, r: &Record, search: bool) -> String {
    if search {
        return r.source_row.to_string();
    }
    json!([
        report.external_id(r),
        r.date.map(|d| d.to_string()),
        r.group_id,
        r.ad_id,
        r.query,
        r.condition_name,
        r.dimensions
    ])
    .to_string()
}

fn base_metrics(r: &Record) -> Vec<Option<Decimal>> {
    BASE_METRICS.iter().map(|m| r.metric(*m)).collect()
}

/// Sum of a metric over rows; unknown when any row's value is unknown (02 «Snapshot model»).
pub fn sum(rows: &[&Record], m: Metric) -> Option<Decimal> {
    rows.iter()
        .map(|r| r.metric(m))
        .try_fold(Decimal::ZERO, |acc, v| v.map(|v| acc + v))
}

/// Plan the import of a confirmed report (legacy `g5EvalImport`).
pub fn commit(
    report: &Report,
    ctx: &Context,
    mode: Mode,
    search: Option<SearchCommit>,
) -> Result<Plan, CommitError> {
    let issues = issues(report, ctx);
    if !issues.is_empty() {
        return Err(CommitError::Issues { issues });
    }
    let m = &report.meta;
    let tool = m.tool.ok_or(CommitError::Issues {
        issues: vec![Issue::ToolRequired],
    })?;
    let (Some(start), Some(end)) = (m.period_start, m.period_end) else {
        return Err(CommitError::Issues {
            issues: vec![Issue::PeriodInvalid],
        });
    };
    let is_search = search.is_some();
    let key = key(report, is_search);
    let duplicates = duplicates(report, &ctx.ledger, is_search);

    // Rows: one per identity; two different rows with one identity is an error.
    let mut identities: BTreeMap<String, Record> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for r in &report.records {
        let id = row_identity(report, r, is_search);
        if let Some(previous) = identities.get(&id)
            && base_metrics(previous) != base_metrics(r)
        {
            return Err(CommitError::DuplicateRow);
        }
        if !identities.contains_key(&id) {
            order.push(id.clone());
        }
        identities.insert(id, r.clone());
    }
    let mut rows: Vec<Record> = order
        .into_iter()
        .filter_map(|id| identities.remove(&id))
        .collect();
    if is_search {
        rows.sort_by_key(|r| r.source_row);
    } else {
        rows.sort_by_cached_key(|r| serde_json::to_string(r).unwrap_or_default());
    }
    let queries = report
        .evidence
        .webmaster_landing
        .as_ref()
        .map(|page| &page.queries);
    let row_digest = if let Some(queries) = queries.filter(|queries| !queries.is_empty()) {
        digest(&(&rows, queries))
    } else if !report.evidence.direct_gallery.is_empty() {
        digest(&(
            &rows,
            &report.evidence.direct_goals,
            &report.evidence.direct_gallery,
        ))
    } else if report.evidence.direct_goals.is_empty() {
        digest(&rows)
    } else {
        digest(&(&rows, &report.evidence.direct_goals))
    };
    let direct_digest = digest(&report.direct);
    let done = |outcome| Plan {
        outcome,
        key: key.clone(),
        axis: axis(report, is_search),
        entity_ids: report.entity_ids(),
        digest: row_digest.clone(),
        direct_digest: direct_digest.clone(),
        campaigns: Vec::new(),
        rows: Vec::new(),
        snapshots: Vec::new(),
        links: Vec::new(),
    };
    if duplicates
        .iter()
        .any(|d| d.digest == row_digest && d.direct_digest == direct_digest)
    {
        return Ok(done(Outcome::Unchanged));
    }
    let mode = if is_search { Mode::Update } else { mode };
    if !duplicates.is_empty() && mode != Mode::Update {
        return Ok(done(Outcome::Skipped));
    }
    let revision = search.is_some_and(|s| s.revision_confirmed);
    if !duplicates.is_empty()
        && report.direct.is_some()
        && m.coverage.is_empty()
        && !(revision && duplicates.iter().all(|d| d.search))
    {
        return Err(CommitError::CoverageRequired);
    }

    if !report.evidence.webmaster_query_file.is_empty() {
        return Ok(done(if duplicates.is_empty() {
            Outcome::Imported
        } else {
            Outcome::Updated {
                superseded: duplicates.iter().map(|row| row.id.clone()).collect(),
            }
        }));
    }

    let company_analysis = report.evidence.company_analysis;
    let mut campaigns: Vec<PlannedCampaign> = Vec::new();
    let mut grouped: BTreeMap<String, Vec<&Record>> = BTreeMap::new();
    for r in &rows {
        let external = report.external_id(r).to_owned();
        let product = if !r.product_id.is_empty() {
            r.product_id.clone()
        } else if m.scope == MetaScope::Product {
            m.product_id.clone()
        } else {
            String::new()
        };
        if !campaigns.iter().any(|c| c.external_id == external) {
            match ctx.ledger.campaign(&external, &m.account_id, tool) {
                Some(c) => {
                    if !company_analysis && c.product_id != product {
                        return Err(CommitError::AttributionChange);
                    }
                    if family(c.tool) != family(tool) {
                        return Err(CommitError::MixedTools);
                    }
                    campaigns.push(PlannedCampaign {
                        external_id: external.clone(),
                        account_id: m.account_id.clone(),
                        tool: c.tool,
                        name: String::new(),
                        campaign_type: String::new(),
                        product_id: c.product_id.clone(),
                        existing: true,
                    });
                }
                None => campaigns.push(PlannedCampaign {
                    external_id: external.clone(),
                    account_id: m.account_id.clone(),
                    tool,
                    name: if r.campaign_name.is_empty() {
                        external.clone()
                    } else {
                        r.campaign_name.clone()
                    },
                    campaign_type: m.campaign_type.clone(),
                    product_id: if company_analysis {
                        String::new()
                    } else {
                        product.clone()
                    },
                    existing: false,
                }),
            }
            let fam = family(tool);
            if ctx.ledger.sources.iter().any(|s| {
                // A legacy Search export can omit its time zone. Leave that
                // report on its separate axis without blocking a dated Direct import.
                let legacy_direct_zone = fam == "yandex_direct" && s.time_zone.is_empty();
                s.external_id == external
                    && s.account_id == m.account_id
                    && s.family == fam
                    && (s.currency != m.currency
                        || (s.time_zone != m.time_zone
                            && !legacy_direct_zone
                            && (!is_search
                                || (!s.time_zone.is_empty() && !m.time_zone.is_empty()))))
            }) {
                return Err(CommitError::CurrencyOrTimeZone);
            }
        }
        grouped.entry(external).or_default().push(r);
    }

    let mut snapshots = Vec::new();
    let mut links = Vec::new();
    for (external, rs) in &grouped {
        let mut totals = Metrics::new();
        for &metric in &BASE_METRICS {
            if let Some(v) = sum(rs, metric) {
                totals.insert(metric, v);
            }
        }
        // Reach is not additive: kept only for a single-row file.
        totals.remove(&Metric::Reach);
        if rs.len() == 1
            && let Some(v) = rs[0].metric(Metric::Reach)
        {
            totals.insert(Metric::Reach, v);
        }
        let business = report.report_type == ReportType::Business
            || rs.iter().any(|r| {
                r.metrics.contains_key(&Metric::ActualRevenue)
                    || r.metrics.contains_key(&Metric::Orders)
            });
        if !company_analysis && business {
            let margins: BTreeSet<Decimal> = rs
                .iter()
                .filter_map(|r| r.metric(Metric::Margin))
                .map(|v| v.normalize())
                .collect();
            links.push(PlannedLink {
                external_id: external.clone(),
                period_start: start,
                period_end: end,
                orders: totals.get(&Metric::Orders).copied(),
                revenue: totals.get(&Metric::ActualRevenue).copied(),
                margin: (margins.len() == 1).then(|| *margins.iter().next().expect("one")),
                leads: totals.get(&Metric::Conversions).copied(),
            });
        }
        if report.report_type != ReportType::Business {
            snapshots.push(PlannedSnapshot {
                external_id: external.clone(),
                period_start: start,
                period_end: end,
                report_type: report.report_type,
                metrics: totals,
            });
        }
    }
    let outcome = if duplicates.is_empty() {
        Outcome::Imported
    } else {
        Outcome::Updated {
            superseded: duplicates.iter().map(|d| d.id.clone()).collect(),
        }
    };
    Ok(Plan {
        rows,
        campaigns,
        snapshots,
        links,
        ..done(outcome)
    })
}

// ---------- Search workspace (legacy `g5SearchPrepare`) ----------

/// The two Search panels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalImportSearchKind)]
pub enum SearchKind {
    /// «Поисковые запросы».
    Queries,
    /// «Эффективность».
    Search,
}

impl SearchKind {
    pub fn direct_kind(self) -> DirectKind {
        match self {
            Self::Queries => DirectKind::Queries,
            Self::Search => DirectKind::Search,
        }
    }
}

/// How the file proves it is Search only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalImportSearchProof)]
pub enum SearchProof {
    /// Every row or the export filter says «Поиск».
    Xlsx,
    /// Nothing says otherwise: the user confirms the template and its «Тип площадки → Поиск» filter.
    Confirmation,
}

/// Why a file is not a Search template export.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema, thiserror::Error,
)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = EvalImportSearchError)]
pub enum SearchError {
    /// «Поддерживается формат XLSX.».
    #[error("not xlsx")]
    NotXlsx,
    /// «Не распознана шапка XLSX из Яндекс Директа.».
    #[error("no direct header")]
    NoDirectHeader,
    /// «Файл содержит неподтверждённое или отличное от Поиска место показа. …».
    #[error("not search")]
    NotSearch,
    /// «Загрузите один из двух XLSX-шаблонов Поиска.».
    #[error("not a template")]
    NotTemplate,
    /// «Загрузите файл в инструмент «<панель>».».
    #[error("wrong panel")]
    WrongPanel { panel: SearchKind },
    /// The file's own problems.
    #[error("file issues")]
    File { issues: Vec<ParseIssue> },
    /// «В XLSX не найден логин или ID кабинета.».
    #[error("no account")]
    NoAccount,
    /// «В XLSX должен быть один подтверждённый ID кампании.».
    #[error("not one campaign")]
    NotOneCampaign,
    /// «Не найден корректный отчётный период в XLSX.».
    #[error("no period")]
    NoPeriod,
    /// «В XLSX есть ID кампании, группы или объявления в нецелочисленном формате.».
    #[error("non-integer id")]
    NonIntegerId,
    /// «В XLSX несколько строк «Итого». …».
    #[error("several totals")]
    SeveralTotals,
}

fn is_digits(v: &str) -> bool {
    !v.is_empty() && v.chars().all(|c| c.is_ascii_digit())
}

fn search_proof(report: &Report) -> Option<SearchProof> {
    use regex::Regex;
    let selection = Regex::new(r"(?i)^(?:только )?поиск(?:овые площадки)?$").expect("static");
    let non_search = Regex::new(
        r"(?i)(?:рся|rsya|рекламн\S* сет[ьи]|все площадки|смешан|не поиск|карты|поиск\s*и\s*[а-я])",
    )
    .expect("static");
    let placement =
        Regex::new(r"(?i)^(?:тип площадки|тип места показа|место показа|placement type|network)$")
            .expect("static");
    let filter_line = Regex::new(r"(?i)тип площадки|место показа|площадки\s*:").expect("static");
    let filter_value = Regex::new(r"(?i)(?:тип площадки|место показа|площадки)\s*[:=]\s*([^;,]+)")
        .expect("static");
    let direct = report.direct.as_ref()?;
    let column = report
        .source_columns
        .iter()
        .position(|h| placement.is_match(h.trim()));
    let values: Vec<String> = column
        .map(|i| {
            report
                .records
                .iter()
                .filter_map(|r| r.cells.get(i))
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let relevant: Vec<String> = direct_settings(direct)
        .into_iter()
        .filter(|v| filter_line.is_match(v))
        .collect();
    let filters: Vec<String> = relevant
        .iter()
        .map(|l| {
            filter_value
                .captures(l)
                .map(|c| c[1].trim().to_owned())
                .unwrap_or_default()
        })
        .collect();
    let rejected = matches!(direct.kind, DirectKind::Rsya | DirectKind::Sites)
        || report.evidence.detected_tool == Some(Detected::Tool(Tool::YandexRsya))
        || values
            .iter()
            .chain(&relevant)
            .chain([&direct.coverage, &direct.title])
            .any(|v| non_search.is_match(v))
        || values.iter().any(|v| !selection.is_match(v))
        || filters
            .iter()
            .any(|v| !v.is_empty() && !selection.is_match(v));
    if rejected {
        return None;
    }
    let complete = !report.records.is_empty()
        && column.is_some_and(|i| {
            report
                .records
                .iter()
                .all(|r| r.cells.get(i).is_some_and(|v| selection.is_match(v.trim())))
        });
    Some(
        if complete || filters.iter().any(|v| selection.is_match(v)) {
            SearchProof::Xlsx
        } else {
            SearchProof::Confirmation
        },
    )
}

/// The preamble lines of a Direct report: its settings and filters.
fn direct_settings(d: &crate::evaluation_import::DirectReport) -> Vec<String> {
    d.preamble.clone()
}

/// The product a Search row belongs to (legacy `g5SearchOwnership`, simplified): its own `product_id`, else the
/// product its campaign is registered to under the same account.
pub fn search_owner(row: &Record, account: &str, ledger: &Ledger) -> String {
    if !row.product_id.is_empty() {
        return row.product_id.clone();
    }
    ledger
        .campaign(&row.campaign_id, account, Tool::YandexSearch)
        .map(|c| c.product_id.clone())
        .unwrap_or_default()
}

/// Check a Search template export for a panel and mark it as the company-level Search analysis of one campaign.
pub fn search_prepare(report: &mut Report, kind: SearchKind) -> Result<SearchProof, SearchError> {
    if report.direct.is_none() {
        return Err(SearchError::NoDirectHeader);
    }
    let proof = search_proof(report).ok_or(SearchError::NotSearch)?;
    let actual = match report.report_type {
        ReportType::Query => SearchKind::Queries,
        ReportType::Perf => SearchKind::Search,
        _ => return Err(SearchError::NotTemplate),
    };
    if actual != kind {
        return Err(SearchError::WrongPanel { panel: actual });
    }
    if !report.errors.is_empty() {
        return Err(SearchError::File {
            issues: report.errors.clone(),
        });
    }
    if report.meta.account_id.is_empty() {
        return Err(SearchError::NoAccount);
    }
    let ids = report.entity_ids();
    if ids.len() != 1 || !is_digits(&ids[0]) {
        return Err(SearchError::NotOneCampaign);
    }
    let direct = report.direct.as_ref().expect("checked");
    let named = |re: &str| {
        let re = regex::Regex::new(re).expect("static");
        report.source_columns.iter().any(|h| re.is_match(h.trim()))
    };
    let named_period =
        named(r"(?i)^(?:период с|periodstart|period start|дата начала|начало периода)$")
            && named(r"(?i)^(?:период по|periodend|period end|дата окончания|конец периода)$");
    let has_period = (direct.from.is_some() && direct.to.is_some())
        || named_period
        || report.records.iter().all(|r| r.date.is_some());
    match (report.meta.period_start, report.meta.period_end) {
        (Some(s), Some(e)) if has_period && s <= e => {}
        _ => return Err(SearchError::NoPeriod),
    }
    if report.records.iter().any(|r| {
        [&r.campaign_id, &r.group_id, &r.ad_id]
            .iter()
            .any(|id| !id.is_empty() && !is_digits(id))
    }) {
        return Err(SearchError::NonIntegerId);
    }
    if direct.totals.len() > 1 {
        return Err(SearchError::SeveralTotals);
    }
    if let Some(d) = &mut report.direct {
        d.kind = kind.direct_kind();
    }
    report.meta.tool = Some(Tool::YandexSearch);
    report.evidence.detected_tool = Some(Detected::Tool(Tool::YandexSearch));
    report.meta.scope = MetaScope::Company;
    report.meta.product_id.clear();
    report.evidence.company_analysis = true;
    report.meta.confirmed = true;
    Ok(proof)
}

// ---------- Direct structure changes («6. Журнал изменений», legacy `g5YandexDiff`) ----------

/// «Уровень» of a journal event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalJournalLevel)]
pub enum Level {
    Campaign,
    Group,
    Ad,
    Keyword,
}

/// «Событие» of a journal event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvalJournalChange)]
pub enum Change {
    /// «Добавлена кампания»; `after` = «groups:ads:phrases».
    CampaignAdded,
    GroupAdded,
    GroupRemoved,
    AdAdded,
    AdRemoved,
    PhraseAdded,
    PhraseRemoved,
    TitleChanged,
    TextChanged,
    LandingChanged,
    RegionChanged,
    PhraseStatusChanged,
    NegativesChanged,
    /// «Импортирован файл структуры»; `after` = the file name.
    StructureImported,
}

/// A journal event of a structure import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEvent {
    pub level: Level,
    pub change: Change,
    pub before: String,
    pub after: String,
}

type RowKey = fn(&StructureRow) -> &str;

fn by_key(rows: &[StructureRow], key: RowKey) -> BTreeMap<String, StructureRow> {
    rows.iter()
        .filter(|r| !key(r).is_empty())
        .map(|r| (key(r).to_owned(), r.clone()))
        .collect()
}

/// What changed against the previous structure of the campaign, then «Импортирован файл структуры». An unchanged
/// signature registers only the import event.
pub fn structure_changes(
    previous: Option<&[StructureRow]>,
    previous_signature: Option<&str>,
    current: &StructureReport,
) -> Vec<JournalEvent> {
    let ev = |level, change, before: &str, after: &str| JournalEvent {
        level,
        change,
        before: before.to_owned(),
        after: after.to_owned(),
    };
    let mut out = Vec::new();
    let unchanged = previous_signature == Some(current.signature.as_str());
    match previous {
        None => out.push(ev(
            Level::Campaign,
            Change::CampaignAdded,
            "",
            &format!(
                "{}:{}:{}",
                current.counts.groups, current.counts.ads, current.counts.phrases
            ),
        )),
        Some(_) if unchanged => {}
        Some(old) => {
            let ids: [(RowKey, Level, Change, Change); 3] = [
                (
                    |r| &r.group_id,
                    Level::Group,
                    Change::GroupAdded,
                    Change::GroupRemoved,
                ),
                (|r| &r.ad_id, Level::Ad, Change::AdAdded, Change::AdRemoved),
                (
                    |r| &r.phrase_id,
                    Level::Keyword,
                    Change::PhraseAdded,
                    Change::PhraseRemoved,
                ),
            ];
            for (key, level, added, removed) in ids {
                let (o, n) = (by_key(old, key), by_key(&current.records, key));
                for id in n.keys().filter(|id| !o.contains_key(*id)) {
                    out.push(ev(level, added, "", id));
                }
                for id in o.keys().filter(|id| !n.contains_key(*id)) {
                    out.push(ev(level, removed, id, ""));
                }
            }
            let fields: [(RowKey, Level, Change); 7] = [
                (|r| &r.title, Level::Ad, Change::TitleChanged),
                (|r| &r.text, Level::Ad, Change::TextChanged),
                (|r| &r.landing, Level::Ad, Change::LandingChanged),
                (|r| &r.region, Level::Ad, Change::RegionChanged),
                (
                    |r| &r.phrase_status,
                    Level::Keyword,
                    Change::PhraseStatusChanged,
                ),
                (
                    |r| &r.group_negatives,
                    Level::Keyword,
                    Change::NegativesChanged,
                ),
                (|r| &r.region, Level::Keyword, Change::RegionChanged),
            ];
            for (field, level, change) in fields {
                let key: RowKey = if level == Level::Ad {
                    |r| &r.ad_id
                } else {
                    |r| &r.phrase_id
                };
                let (o, n) = (by_key(old, key), by_key(&current.records, key));
                for (id, row) in &n {
                    if let Some(prev) = o.get(id)
                        && field(prev) != field(row)
                    {
                        out.push(ev(level, change, field(prev), field(row)));
                    }
                }
            }
        }
    }
    out.push(ev(
        Level::Campaign,
        Change::StructureImported,
        "",
        &current.file_name,
    ));
    out
}

#[cfg(test)]
mod tests;
