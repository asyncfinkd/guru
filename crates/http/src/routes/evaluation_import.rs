//! Gate 4 «Оценка и оптимизация» · report import (docs/domain/02-gates-3-5.md «Import pipeline»): the client reads
//! the file's sheets (XLSX via `/api/spreadsheet/rows`, CSV / TSV / TXT in the browser) and sends them; the server
//! parses, validates and plans with `guru_domain` and writes through `guru_db::evaluation`. «Импортировать отчёт» of a
//! tool card, «Дополнительный импорт и история» and «Загрузить XLSX» of the Search workspace all use these routes.
//! A later Direct / Metrika API import builds the same `Report` and calls the same commit.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use utoipa::ToSchema;
use uuid::Uuid;

use guru_db::evaluation::{
    EvaluationData, NewCampaign, NewJournalEvent, NewLink, NewReport, NewSnapshot, NewStructure,
    ReportWrite,
};
use guru_domain::evaluation_import::{
    self as import, DirectReport, Evidence, Meta, MetaScope, ParseError, Report, ReportType, Sheet,
    StructureCampaign, StructureCounts, StructureReport, StructureRow, Upload,
};
use guru_domain::evaluation_ledger::{
    self as ledger, ActiveImport, CampaignSource, CommitError, Context, Entry, EntryNotes, Issue,
    Ledger, Mode, Outcome, RegisteredCampaign, SearchCommit, SearchError, SearchKind, SearchProof,
};
use guru_domain::evaluation_tools::Tool;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::demand::MAX_IMPORT_ROWS;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/evaluation/imports/preview",
            post(preview_evaluation_import),
        )
        .route(
            "/projects/{id}/evaluation/imports",
            post(commit_evaluation_import),
        )
        .route(
            "/projects/{id}/evaluation/imports/{import_id}",
            delete(delete_evaluation_import),
        )
}

/// A sheet of the uploaded file.
#[derive(Debug, Deserialize, ToSchema)]
pub struct EvalImportSheetInput {
    pub name: String,
    pub rows: Vec<Vec<String>>,
}

/// The tool card the import starts from; a product id = the product subsection.
#[derive(Debug, Deserialize, ToSchema)]
pub struct EvalImportEntryInput {
    pub tool: Tool,
    pub product_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EvalImportInput {
    pub file_name: String,
    pub sheets: Vec<EvalImportSheetInput>,
    /// `null` for «Дополнительный импорт и история».
    pub entry: Option<EvalImportEntryInput>,
    /// The metadata checked and corrected in the preview; `null` = as detected.
    pub meta: Option<Meta>,
    /// The Search workspace panel («Загрузить XLSX»).
    pub search_kind: Option<SearchKind>,
    /// «Повторный период».
    #[serde(default)]
    pub mode: Mode,
    /// Search: «Подтверждаю, что фильтры и охват совпадают …».
    #[serde(default)]
    pub revision_confirmed: bool,
    /// Search: the template and its «Тип площадки → Поиск» filter confirmed when the file does not prove it.
    #[serde(default)]
    pub placement_confirmed: bool,
}

/// Why a file cannot be imported; one field is set.
#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
pub struct EvalImportFailure {
    pub parse: Option<ParseError>,
    pub search: Option<SearchError>,
    pub commit: Option<CommitError>,
    /// «Подтвердите, что отчёт выгружен по шаблону с фильтром «Тип площадки → Поиск».».
    #[serde(default)]
    pub placement_not_confirmed: bool,
    /// «Структура Директа не соответствует выбранному инструменту. …».
    #[serde(default)]
    pub structure_wrong_tool: bool,
    /// «Не больше N строк.».
    #[serde(default)]
    pub too_many_rows: bool,
}

/// What the preview of a statistics / business report shows («Проверка источника и принадлежности»).
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalImportReportPreview {
    pub file_name: String,
    pub report_type: ReportType,
    pub meta: Meta,
    pub evidence: Evidence,
    pub direct: Option<DirectReport>,
    pub source_columns: Vec<String>,
    pub rows: usize,
    /// «Первые строки исходного отчёта» (up to 5).
    pub first_rows: Vec<Vec<String>>,
    pub entity_ids: Vec<String>,
    pub issues: Vec<Issue>,
    /// «Совпадений с активными версиями: N».
    pub duplicates: usize,
    pub entry_notes: EntryNotes,
    pub search_proof: Option<SearchProof>,
}

/// What the preview of a Direct structure («Тексты») shows.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalImportStructurePreview {
    pub file_name: String,
    pub campaign: StructureCampaign,
    pub counts: StructureCounts,
    /// The same structure is already imported («Импорт выполнен, изменений нет»).
    pub unchanged: bool,
    /// The previous structure of the campaign exists (an update).
    pub update: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalImportPreview {
    pub failure: Option<EvalImportFailure>,
    pub report: Option<EvalImportReportPreview>,
    pub structure: Option<EvalImportStructurePreview>,
}

/// How a structure import ended.
#[derive(Debug, Serialize, ToSchema)]
pub struct EvalImportStructureOutcome {
    pub unchanged: bool,
    /// Journal events other than «Импортирован файл структуры».
    pub changes: usize,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EvalImportResult {
    /// The history entry written (also for a failed import); `null` when nothing was written.
    pub import_id: Option<Uuid>,
    pub outcome: Option<Outcome>,
    pub structure: Option<EvalImportStructureOutcome>,
    /// «Обновлено кампаний: N».
    pub campaigns: usize,
    pub failure: Option<EvalImportFailure>,
}

pub(crate) fn tool_of(value: &str) -> Option<Tool> {
    serde_json::from_value(Value::String(value.to_owned())).ok()
}

pub(crate) fn name_of<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(s)) => s,
        _ => String::new(),
    }
}

/// `meta` of an import row: the confirmed metadata and the evidence.
pub(crate) fn stored_meta(value: &Value) -> (Meta, Evidence) {
    let meta = value
        .get("meta")
        .and_then(|m| serde_json::from_value(m.clone()).ok())
        .unwrap_or_default();
    let evidence = value
        .get("evidence")
        .and_then(|m| serde_json::from_value(m.clone()).ok())
        .unwrap_or_default();
    (meta, evidence)
}

/// What the project already holds, for validation and commit.
pub(crate) fn ledger_of(data: &EvaluationData) -> Ledger {
    let campaigns = data
        .campaigns
        .iter()
        .filter(|campaign| !campaign.inventory_only)
        .filter_map(|c| {
            Some(RegisteredCampaign {
                external_id: c.external_id.clone(),
                account_id: c.account_id.clone(),
                tool: tool_of(&c.tool)?,
                product_id: c.product_id.map(|p| p.to_string()).unwrap_or_default(),
            })
        })
        .collect();
    let active: Vec<_> = data
        .imports
        .iter()
        .filter(|i| i.kind == "report" && matches!(i.status.as_str(), "imported" | "updated"))
        .collect();
    let imports = active
        .iter()
        .map(|i| ActiveImport {
            id: i.id.to_string(),
            key: i.import_key.clone(),
            axis: i.import_axis.clone(),
            entity_ids: i.entity_ids.clone(),
            digest: i.digest.clone(),
            direct_digest: i.direct_digest.clone(),
            search: i.search_kind.is_some(),
        })
        .collect();
    let mut sources = Vec::new();
    for i in &active {
        let (meta, _) = stored_meta(&i.meta.0);
        let Some(tool) = meta.tool else { continue };
        for external in &i.entity_ids {
            sources.push(CampaignSource {
                external_id: external.clone(),
                account_id: meta.account_id.clone(),
                family: ledger::family(tool).to_owned(),
                currency: meta.currency.clone(),
                time_zone: meta.time_zone.clone(),
            });
        }
    }
    Ledger {
        campaigns,
        imports,
        sources,
    }
}

fn entry_of(input: &EvalImportInput) -> Option<Entry> {
    input.entry.as_ref().map(|e| Entry {
        tool: e.tool,
        scope: if e.product_id.is_some() {
            MetaScope::Product
        } else {
            MetaScope::Company
        },
        product_id: e.product_id.map(|p| p.to_string()).unwrap_or_default(),
    })
}

enum Prepared {
    Report {
        report: Box<Report>,
        notes: EntryNotes,
        proof: Option<SearchProof>,
    },
    Structure(Box<StructureReport>),
    Failed(EvalImportFailure),
}

/// Parse the file and complete it from the entry and the preview's corrections.
fn prepare(input: &EvalImportInput, entry: Option<&Entry>, ledger: &Ledger) -> Prepared {
    let failed = |f: EvalImportFailure| Prepared::Failed(f);
    if input.sheets.iter().map(|s| s.rows.len()).sum::<usize>() > MAX_IMPORT_ROWS {
        return failed(EvalImportFailure {
            too_many_rows: true,
            ..Default::default()
        });
    }
    let sheets: Vec<Sheet> = input
        .sheets
        .iter()
        .map(|s| Sheet {
            name: s.name.clone(),
            rows: s.rows.clone(),
        })
        .collect();
    if let Some(kind) = input.search_kind {
        let search = |e: SearchError| {
            failed(EvalImportFailure {
                search: Some(e),
                ..Default::default()
            })
        };
        if !input.file_name.to_lowercase().ends_with(".xlsx") {
            return search(SearchError::NotXlsx);
        }
        let mut report = match import::parse(&input.file_name, &sheets) {
            Ok(r) => r,
            Err(_) => return search(SearchError::NoDirectHeader),
        };
        return match ledger::search_prepare(&mut report, kind) {
            Ok(proof) => Prepared::Report {
                report: Box::new(report),
                notes: EntryNotes::default(),
                proof: Some(proof),
            },
            Err(e) => search(e),
        };
    }
    match import::read(&input.file_name, &sheets) {
        Err(e) => failed(EvalImportFailure {
            parse: Some(e),
            ..Default::default()
        }),
        Ok(Upload::Structure(s)) => {
            if entry.is_some_and(|e| ledger::family(e.tool) != "yandex_direct") {
                return failed(EvalImportFailure {
                    structure_wrong_tool: true,
                    ..Default::default()
                });
            }
            Prepared::Structure(s)
        }
        Ok(Upload::Report(mut report)) => {
            if let Some(meta) = &input.meta {
                report.meta = meta.clone();
            }
            let notes = match entry {
                Some(e) => ledger::apply_entry(&mut report, e, ledger),
                None => EntryNotes::default(),
            };
            if report.meta.tool == Some(Tool::YandexOrganic)
                && report.direct.is_none()
                && guru_domain::webmaster_queries::file_columns(&report.source_columns)
            {
                let pairs = guru_domain::webmaster_queries::file_pairs(&report.records);
                if pairs.len() != report.records.len() || pairs.is_empty() {
                    return failed(EvalImportFailure {
                        parse: Some(import::ParseError::WebmasterQueryFileIncomplete),
                        ..Default::default()
                    });
                }
                if report.meta.time_zone.is_empty() {
                    report.meta.time_zone = "Europe/Moscow".into();
                }
                report.evidence.webmaster_query_file = pairs;
            }
            Prepared::Report {
                report,
                notes,
                proof: None,
            }
        }
    }
}

async fn products(state: &AppState, user_id: Uuid, project: Uuid) -> ApiResult<BTreeSet<String>> {
    Ok(
        guru_db::catalog::list_products(&state.pool, user_id, project)
            .await?
            .into_iter()
            .map(|p| p.id.to_string())
            .collect(),
    )
}

fn structure_rows(rows: &[Value]) -> Vec<StructureRow> {
    rows.iter()
        .filter_map(|r| serde_json::from_value(r.clone()).ok())
        .collect()
}

/// Recognise a file and show what an import would do; writes nothing.
#[utoipa::path(post, path = "/api/projects/{id}/evaluation/imports/preview", tag = "evaluation",
    params(("id" = Uuid, Path)), request_body = EvalImportInput,
    responses((status = 200, body = EvalImportPreview), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn preview_evaluation_import(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<EvalImportInput>,
) -> ApiResult<Json<EvalImportPreview>> {
    require_project(&state, &user, id).await?;
    let data = guru_db::evaluation::load(&state.pool, user.id, id).await?;
    let ledger = ledger_of(&data);
    let entry = entry_of(&input);
    let preview = match prepare(&input, entry.as_ref(), &ledger) {
        Prepared::Failed(f) => EvalImportPreview {
            failure: Some(f),
            report: None,
            structure: None,
        },
        Prepared::Structure(s) => {
            let previous =
                guru_db::evaluation::latest_structure(&state.pool, id, &s.campaign.id).await?;
            EvalImportPreview {
                failure: None,
                report: None,
                structure: Some(EvalImportStructurePreview {
                    unchanged: previous.as_ref().is_some_and(|p| p.1 == s.signature),
                    update: previous.is_some(),
                    file_name: s.file_name,
                    campaign: s.campaign,
                    counts: s.counts,
                }),
            }
        }
        Prepared::Report {
            report,
            notes,
            proof,
        } => {
            let search = input.search_kind.is_some();
            let ctx = Context {
                entry: entry.as_ref(),
                products: products(&state, user.id, id).await?,
                project_id: id.to_string(),
                ledger: ledger.clone(),
                search,
            };
            EvalImportPreview {
                failure: None,
                structure: None,
                report: Some(EvalImportReportPreview {
                    issues: ledger::issues(&report, &ctx),
                    duplicates: ledger::duplicates(&report, &ledger, search).len(),
                    entity_ids: report.entity_ids(),
                    rows: report.records.len(),
                    first_rows: report
                        .records
                        .iter()
                        .take(5)
                        .map(|r| r.cells.clone())
                        .collect(),
                    file_name: report.file_name,
                    report_type: report.report_type,
                    meta: report.meta,
                    evidence: report.evidence,
                    direct: report.direct,
                    source_columns: report.source_columns,
                    entry_notes: notes,
                    search_proof: proof,
                }),
            }
        }
    };
    Ok(Json(preview))
}

fn product_uuid(meta: &Meta) -> Option<Uuid> {
    (meta.scope == MetaScope::Product)
        .then(|| meta.product_id.parse().ok())
        .flatten()
}

/// Import a confirmed file. A refused import is kept in the history as «Ошибка импорта».
#[utoipa::path(post, path = "/api/projects/{id}/evaluation/imports", tag = "evaluation",
    params(("id" = Uuid, Path)), request_body = EvalImportInput,
    responses((status = 200, body = EvalImportResult), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn commit_evaluation_import(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<EvalImportInput>,
) -> ApiResult<Json<EvalImportResult>> {
    require_project(&state, &user, id).await?;
    if input.file_name.trim().is_empty() || input.file_name.chars().count() > 255 {
        return Err(ApiError::validation("file_name", "Укажите имя файла."));
    }
    let data = guru_db::evaluation::load(&state.pool, user.id, id).await?;
    let ledger = ledger_of(&data);
    let entry = entry_of(&input);
    let entry_product = input.entry.as_ref().and_then(|e| e.product_id);
    let entry_tool = input.entry.as_ref().map(|e| name_of(&e.tool));
    let fail = |failure: EvalImportFailure, tool: Option<String>| {
        let state = state.clone();
        let file_name = input.file_name.clone();
        async move {
            let error = serde_json::to_value(&failure).unwrap_or(Value::Null);
            let import_id = guru_db::evaluation::insert_failed(
                &state.pool,
                id,
                user.id,
                entry_product,
                tool.as_deref(),
                &file_name,
                &error,
            )
            .await?;
            Ok::<_, ApiError>(Json(EvalImportResult {
                import_id: Some(import_id),
                outcome: None,
                structure: None,
                campaigns: 0,
                failure: Some(failure),
            }))
        }
    };
    let search_tool = input.search_kind.map(|_| name_of(&Tool::YandexSearch));
    match prepare(&input, entry.as_ref(), &ledger) {
        Prepared::Failed(f) => fail(f, entry_tool.or(search_tool)).await,
        Prepared::Structure(s) => {
            let tool = entry.as_ref().map(|e| e.tool).unwrap_or(Tool::YandexSearch);
            let previous =
                guru_db::evaluation::latest_structure(&state.pool, id, &s.campaign.id).await?;
            let unchanged = previous.as_ref().is_some_and(|p| p.1 == s.signature);
            let previous_rows = previous.as_ref().map(|p| structure_rows(&p.2));
            let events = ledger::structure_changes(
                previous_rows.as_deref(),
                previous.as_ref().map(|p| p.1.as_str()),
                &s,
            );
            let changes = events.len().saturating_sub(1);
            let new = NewStructure {
                product_id: entry_product,
                tool: name_of(&tool),
                file_name: s.file_name.clone(),
                status: if unchanged {
                    "unchanged"
                } else if previous.is_some() {
                    "updated"
                } else {
                    "imported"
                }
                .into(),
                campaign_external: s.campaign.id.clone(),
                campaign_name: s.campaign.name.clone(),
                campaign_type: s.campaign.campaign_type.clone(),
                signature: s.signature.clone(),
                counts: serde_json::to_value(s.counts).unwrap_or(Value::Null),
                meta: json!({ "structure": s.campaign }),
                superseded: if unchanged {
                    None
                } else {
                    previous.as_ref().map(|p| p.0)
                },
                rows: if unchanged {
                    Vec::new()
                } else {
                    s.records
                        .iter()
                        .filter_map(|r| serde_json::to_value(r).ok())
                        .collect()
                },
                journal: events
                    .iter()
                    .map(|e| NewJournalEvent {
                        level: name_of(&e.level),
                        change_type: name_of(&e.change),
                        before: e.before.clone(),
                        after: e.after.clone(),
                    })
                    .collect(),
            };
            let import_id =
                guru_db::evaluation::insert_structure(&state.pool, id, user.id, &new).await?;
            Ok(Json(EvalImportResult {
                import_id: Some(import_id),
                outcome: None,
                structure: Some(EvalImportStructureOutcome { unchanged, changes }),
                campaigns: 1,
                failure: None,
            }))
        }
        Prepared::Report { report, proof, .. } => {
            let options = CommitOptions {
                source: "file",
                entry: entry.as_ref(),
                entry_product,
                entry_tool,
                search_kind: input.search_kind,
                mode: input.mode,
                revision_confirmed: input.revision_confirmed,
                placement_confirmed: input.placement_confirmed,
            };
            commit_report(&state, user.id, id, ledger, &report, proof, &options)
                .await
                .map(Json)
        }
    }
}

/// How a parsed report is committed: from the import dialog (`source = 'file'`) or by the Direct API import job
/// (`source = 'api'`, docs/integrations/yandex.md «Direct report import»).
pub(crate) struct CommitOptions<'a> {
    pub source: &'static str,
    /// The tool card the import starts from.
    pub entry: Option<&'a Entry>,
    pub entry_product: Option<Uuid>,
    pub entry_tool: Option<String>,
    pub search_kind: Option<SearchKind>,
    pub mode: Mode,
    pub revision_confirmed: bool,
    pub placement_confirmed: bool,
}

/// «Ошибка импорта»: keeps the refused import in the history with its reason.
async fn record_failure(
    state: &AppState,
    project: Uuid,
    user_id: Uuid,
    options: &CommitOptions<'_>,
    file_name: &str,
    failure: EvalImportFailure,
    tool: Option<String>,
) -> ApiResult<EvalImportResult> {
    let error = serde_json::to_value(&failure).unwrap_or(Value::Null);
    let import_id = guru_db::evaluation::insert_failed_from(
        &state.pool,
        project,
        user_id,
        options.entry_product,
        tool.as_deref(),
        file_name,
        &error,
        options.source,
    )
    .await?;
    Ok(EvalImportResult {
        import_id: Some(import_id),
        outcome: None,
        structure: None,
        campaigns: 0,
        failure: Some(failure),
    })
}

/// Another import of the project committed while this one was planned.
pub(crate) const STALE_IMPORT: &str =
    "Пока шёл импорт, данные оценки изменились. Повторите импорт.";

/// Validates, plans (`evaluation_ledger::commit`) and writes a parsed statistics / business report: the one commit
/// path of file uploads and API imports. A refused report is kept as «Ошибка импорта».
pub(crate) async fn commit_report(
    state: &AppState,
    user_id: Uuid,
    id: Uuid,
    ledger: Ledger,
    report: &Report,
    proof: Option<SearchProof>,
    options: &CommitOptions<'_>,
) -> ApiResult<EvalImportResult> {
    let entry = options.entry;
    let entry_tool = options.entry_tool.clone();
    let fail = |failure: EvalImportFailure, tool: Option<String>| {
        record_failure(
            state,
            id,
            user_id,
            options,
            &report.file_name,
            failure,
            tool,
        )
    };
    let tool_name = report.meta.tool.map(|t| name_of(&t)).or(entry_tool);
    if proof == Some(SearchProof::Confirmation) && !options.placement_confirmed {
        return fail(
            EvalImportFailure {
                placement_not_confirmed: true,
                ..Default::default()
            },
            tool_name,
        )
        .await;
    }
    let search = options.search_kind.is_some();
    let planned_from: Vec<Uuid> = ledger
        .imports
        .iter()
        .filter_map(|i| i.id.parse().ok())
        .collect();
    let ctx = Context {
        entry,
        products: products(state, user_id, id).await?,
        project_id: id.to_string(),
        ledger,
        search,
    };
    let commit = search.then_some(SearchCommit {
        revision_confirmed: options.revision_confirmed,
    });
    let plan = match ledger::commit(report, &ctx, options.mode, commit) {
        Ok(plan) => plan,
        Err(e) => {
            return fail(
                EvalImportFailure {
                    commit: Some(e),
                    ..Default::default()
                },
                tool_name,
            )
            .await;
        }
    };
    if plan.outcome == Outcome::Skipped {
        return Ok(EvalImportResult {
            import_id: None,
            outcome: Some(plan.outcome),
            structure: None,
            campaigns: 0,
            failure: None,
        });
    }
    let landing = report
        .evidence
        .metrika_landing
        .as_ref()
        .map(|page| ("metrika_landing", page.checked_at))
        .or_else(|| {
            report
                .evidence
                .webmaster_landing
                .as_ref()
                .map(|page| ("webmaster_landing", page.checked_at))
        });
    if let Some((evidence, checked_at)) = landing
        && plan.outcome == Outcome::Unchanged
    {
        let updated = guru_db::evaluation::refresh_landing_import(
            &state.pool,
            id,
            &plan.key,
            &plan.digest,
            checked_at,
            evidence,
        )
        .await?;
        if !updated {
            return Err(ApiError::Busy(STALE_IMPORT));
        }
        return Ok(EvalImportResult {
            import_id: None,
            outcome: Some(Outcome::Unchanged),
            structure: None,
            campaigns: 0,
            failure: None,
        });
    }
    let m = &report.meta;
    let query_file = &report.evidence.webmaster_query_file;
    let evidence_only = landing.is_some() || !query_file.is_empty();
    let tool = m.tool.unwrap_or(Tool::YandexSearch);
    let (status, superseded) = match &plan.outcome {
        Outcome::Updated { superseded } => (
            "updated",
            superseded.iter().filter_map(|s| s.parse().ok()).collect(),
        ),
        Outcome::Unchanged => ("unchanged", Vec::new()),
        _ => ("imported", Vec::new()),
    };
    let distinct = |f: fn(&import::Record) -> &str| {
        plan.rows
            .iter()
            .map(f)
            .filter(|v| !v.is_empty())
            .collect::<BTreeSet<_>>()
            .len()
    };
    let counts = json!({
        "rows": plan.rows.len() + query_file.len(),
        "campaigns": if evidence_only { 0 } else { plan.campaigns.len() },
        "groups": distinct(|r| r.group_id.as_str()),
        "ads": distinct(|r| r.ad_id.as_str()),
        "phrases": distinct(|r| if r.query.is_empty() { r.condition_name.as_str() } else { r.query.as_str() }),
    });
    let new = NewReport {
        product_id: product_uuid(m),
        source: options.source.into(),
        tool: name_of(&tool),
        family: ledger::family(tool).into(),
        account_id: m.account_id.clone(),
        report_type: name_of(&report.report_type),
        search_kind: options.search_kind.map(|k| name_of(&k)),
        file_name: report.file_name.clone(),
        status: status.into(),
        import_key: plan.key.clone(),
        import_axis: plan.axis.clone(),
        entity_ids: plan.entity_ids.clone(),
        digest: plan.digest.clone(),
        direct_digest: plan.direct_digest.clone(),
        meta: json!({ "meta": report.meta, "evidence": report.evidence, "search_proof": proof }),
        direct: report
            .direct
            .as_ref()
            .and_then(|d| serde_json::to_value(d).ok()),
        source_columns: report.source_columns.clone(),
        counts,
        superseded,
        planned_from,
        campaigns: if evidence_only {
            Vec::new()
        } else {
            plan.campaigns
                .iter()
                .filter(|c| !c.existing)
                .map(|c| NewCampaign {
                    tool: name_of(&c.tool),
                    family: ledger::family(c.tool).into(),
                    account_id: c.account_id.clone(),
                    external_id: c.external_id.clone(),
                    name: c.name.clone(),
                    campaign_type: c.campaign_type.clone(),
                    product_id: c.product_id.parse().ok(),
                })
                .collect()
        },
        records: if evidence_only {
            Vec::new()
        } else {
            plan.rows
                .iter()
                .map(|r| {
                    (
                        report.external_id(r).to_owned(),
                        serde_json::to_value(r).unwrap_or(Value::Null),
                    )
                })
                .collect()
        },
        snapshots: if evidence_only {
            Vec::new()
        } else {
            plan.snapshots
                .iter()
                .map(|s| NewSnapshot {
                    external_id: s.external_id.clone(),
                    period_start: s.period_start,
                    period_end: s.period_end,
                    report_type: name_of(&s.report_type),
                    metrics: serde_json::to_value(&s.metrics).unwrap_or(Value::Null),
                })
                .collect()
        },
        links: if evidence_only {
            Vec::new()
        } else {
            plan.links
                .iter()
                .map(|l| NewLink {
                    external_id: l.external_id.clone(),
                    period_start: l.period_start,
                    period_end: l.period_end,
                    orders: l.orders,
                    revenue: l.revenue,
                    margin: l.margin,
                    leads: l.leads,
                })
                .collect()
        },
    };
    let import_id = match guru_db::evaluation::insert_report(&state.pool, id, user_id, &new).await?
    {
        ReportWrite::Inserted(import_id) => import_id,
        ReportWrite::Stale => return Err(ApiError::Busy(STALE_IMPORT)),
    };
    Ok(EvalImportResult {
        import_id: Some(import_id),
        campaigns: if landing.is_some() || plan.outcome == Outcome::Unchanged {
            0
        } else {
            plan.campaigns.len()
        },
        outcome: Some(plan.outcome),
        structure: None,
        failure: None,
    })
}

/// «Удалить»: the import and the data created from it.
#[utoipa::path(delete, path = "/api/projects/{id}/evaluation/imports/{import_id}", tag = "evaluation",
    params(("id" = Uuid, Path), ("import_id" = Uuid, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn delete_evaluation_import(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, import_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    require_project(&state, &user, id).await?;
    if guru_db::evaluation::delete_import(&state.pool, id, import_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}
