//! Gate 4 «Оценка и оптимизация» · imported reports (docs/domain/02-gates-3-5.md «Import pipeline», «Snapshot
//! model»): the import history, the campaign registry, report rows, period snapshots, business links, Direct
//! structures and the change journal. Reads are scoped by membership; writes run after the route checked access
//! (`require_project`). A file upload and a later Direct / Metrika API import write through the same functions.

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_json::value::RawValue;
use sqlx::types::Json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::project_access;

/// An import (or a failed attempt) of the history.
#[derive(Debug, Clone, FromRow)]
pub struct ImportRow {
    pub id: Uuid,
    pub product_id: Option<Uuid>,
    pub kind: String,
    pub source: String,
    pub tool: Option<String>,
    pub report_type: Option<String>,
    pub search_kind: Option<String>,
    pub file_name: String,
    pub status: String,
    pub superseded_by: Option<Uuid>,
    pub import_key: String,
    pub import_axis: String,
    pub entity_ids: Vec<String>,
    pub digest: String,
    pub direct_digest: String,
    pub meta: Json<Value>,
    pub direct: Option<Json<Value>>,
    pub source_columns: Vec<String>,
    pub structure_campaign: Option<String>,
    pub signature: String,
    pub counts: Json<Value>,
    pub error: Option<Json<Value>>,
    pub created_at: DateTime<Utc>,
}

/// The last read of this campaign from the confirmed Direct grant, independent of report statistics.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DirectInventory {
    pub grant_id: Uuid,
    pub resource_id: String,
    pub site: String,
    pub checked_at: DateTime<Utc>,
    pub placements: Vec<String>,
    pub urls: Vec<String>,
    pub groups: u64,
    pub ads: u64,
}

#[derive(Debug, Clone, FromRow)]
pub struct CampaignRow {
    pub id: Uuid,
    pub tool: String,
    pub family: String,
    pub account_id: String,
    pub external_id: String,
    pub name: String,
    pub campaign_type: String,
    pub product_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    /// A current inventory-only row has no historical report attribution.
    pub inventory_only: bool,
    pub direct_inventory: Option<Json<DirectInventory>>,
}

#[derive(Debug, Clone, FromRow)]
pub struct SnapshotRow {
    pub id: Uuid,
    pub import_id: Uuid,
    pub campaign_id: Uuid,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub report_type: String,
    pub metrics: Json<Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct LinkRow {
    pub id: Uuid,
    pub import_id: Uuid,
    pub campaign_id: Uuid,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub orders: Option<Decimal>,
    pub revenue: Option<Decimal>,
    pub margin: Option<Decimal>,
    pub leads: Option<Decimal>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct RecordRow {
    pub import_id: Uuid,
    pub campaign_id: Uuid,
    /// The stored JSON text. A project can have tens of thousands of rows and a parsed `Value` takes several times
    /// more memory, so each reader parses only the rows it uses.
    pub record: Json<Box<RawValue>>,
}

impl RecordRow {
    /// The row as `T`; `None` when the stored JSON has another shape.
    pub fn parse<T: DeserializeOwned>(&self) -> Option<T> {
        serde_json::from_str(self.record.0.get()).ok()
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct StructureRowRow {
    pub import_id: Uuid,
    pub campaign_external: String,
    pub campaign_name: String,
    pub row: Json<Value>,
}

#[derive(Debug, Clone, FromRow)]
pub struct JournalRow {
    pub id: Uuid,
    pub import_id: Option<Uuid>,
    pub campaign_external: String,
    pub campaign_name: String,
    pub campaign_type: String,
    pub level: String,
    pub change_type: String,
    pub before: String,
    pub after: String,
    pub created_at: DateTime<Utc>,
}

/// Everything the evaluation views read. Rows, snapshots, links and structure rows come from imports that are not
/// superseded.
#[derive(Debug, Clone, Default)]
pub struct EvaluationData {
    pub imports: Vec<ImportRow>,
    pub campaigns: Vec<CampaignRow>,
    pub snapshots: Vec<SnapshotRow>,
    pub links: Vec<LinkRow>,
    pub records: Vec<RecordRow>,
    pub structure_rows: Vec<StructureRowRow>,
    pub journal: Vec<JournalRow>,
    /// The recorded changes of «6. Журнал изменений» (`crate::evaluation_plans`).
    pub iterations: Vec<crate::evaluation_plans::IterationRow>,
    /// The confirmed plan links of registry campaigns.
    pub plan_links: Vec<crate::evaluation_plans::PlanLinkRow>,
    /// The Gate 3 campaign cards that can be plans.
    pub plan_cards: Vec<crate::evaluation_plans::PlanCardRow>,
}

const IMPORT_COLUMNS: &str = "i.id, i.product_id, i.kind, i.source, i.tool, i.report_type, i.search_kind, i.file_name,
    i.status, i.superseded_by, i.import_key, i.import_axis, i.entity_ids, i.digest, i.direct_digest, i.meta, i.direct,
    i.source_columns, i.structure_campaign, i.signature, i.counts, i.error, i.created_at";

/// The project's imports, newest first.
pub async fn imports(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Vec<ImportRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {IMPORT_COLUMNS} from evaluation_imports i
          where i.project_id = $1 and {} order by i.created_at desc, i.id desc",
        project_access("i.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// Direct performance reports that overlap the requested week, with rows only for the product's campaigns or
/// campaigns that have a confirmed landing for this product. Landing history is resolved by the caller.
pub async fn direct_product_reports(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    product_id: Uuid,
    week: (NaiveDate, NaiveDate),
) -> Result<EvaluationData, sqlx::Error> {
    let imports: Vec<ImportRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {IMPORT_COLUMNS} from evaluation_imports i
          where i.project_id = $1 and {} and i.source = 'api' and i.kind = 'report'
            and i.status <> 'superseded' and i.report_type = 'perf'
            and i.tool in ('yandex_search', 'yandex_rsya')
            and i.meta->'meta'->>'period_start' <= $3::text
            and i.meta->'meta'->>'period_end' >= $4::text
          order by i.created_at desc, i.id desc",
        project_access("i.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .bind(week.1.to_string())
    .bind(week.0.to_string())
    .fetch_all(pool)
    .await?;
    if imports.is_empty() {
        return Ok(EvaluationData::default());
    }

    let import_ids: Vec<_> = imports.iter().map(|row| row.id).collect();
    let records: Vec<RecordRow> = sqlx::query_as(
        "select r.import_id, r.campaign_id, r.record
           from evaluation_rows r join evaluation_campaigns c on c.id = r.campaign_id
          where r.project_id = $1 and c.project_id = $1 and r.import_id = any($3)
            and c.family = 'yandex_direct'
            and (c.product_id = $2 or exists (
                select from evaluation_campaign_landings l
                 where l.campaign_id = c.id and l.product_id = $2
            ))
          order by r.id",
    )
    .bind(project_id)
    .bind(product_id)
    .bind(&import_ids)
    .fetch_all(pool)
    .await?;
    let campaign_ids: std::collections::BTreeSet<_> =
        records.iter().map(|row| row.campaign_id).collect();
    let campaign_ids: Vec<_> = campaign_ids.into_iter().collect();
    let campaigns = sqlx::query_as(
        "select id, tool, family, account_id, external_id, name, campaign_type, product_id, created_at,
                inventory_only, null::jsonb as direct_inventory
           from evaluation_campaigns where project_id = $1 and id = any($2)",
    )
    .bind(project_id)
    .bind(&campaign_ids)
    .fetch_all(pool)
    .await?;
    Ok(EvaluationData {
        imports,
        records,
        campaigns,
        ..EvaluationData::default()
    })
}

/// The evaluation facts needed for Sidebar and Navigator progress. Detailed records share the
/// same typed import writers as the evaluation page. Only their distinct scope keys are read here.
pub struct EvaluationProgress {
    pub header: EvaluationData,
    /// (import, campaign)
    pub report_scopes: Vec<(Uuid, Uuid)>,
    /// (import, external campaign)
    pub structure_scopes: Vec<(Uuid, String)>,
    /// (optional import, external campaign)
    pub journal_scopes: Vec<(Option<Uuid>, String)>,
    /// (optional product, level, status)
    pub iteration_scopes: Vec<(Option<Uuid>, String, String)>,
}

async fn load_header(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<EvaluationData, sqlx::Error> {
    let access = project_access("$1", "$2");
    let imports = imports(pool, user_id, project_id).await?;
    let campaigns = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select c.id, c.tool, c.family, c.account_id, c.external_id, c.name, c.campaign_type, c.product_id, c.created_at,
                c.inventory_only, case when exists (
                    select 1 from oauth_accounts a where a.project_id = c.project_id and a.source = 'direct'
                        and a.status = 'authorized' and a.access = 'available'
                        and a.id::text = c.direct_inventory->>'grant_id'
                        and a.resource_id = c.direct_inventory->>'resource_id'
                        and a.resource_target = c.direct_inventory->>'site'
                        and c.external_id = any(a.resource_campaigns)
                ) then c.direct_inventory end as direct_inventory
           from evaluation_campaigns c where c.project_id = $1 and {access} order by c.created_at, c.id"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let active = "join evaluation_imports i on i.id = t.import_id and i.status <> 'superseded'";
    let snapshots = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select t.id, t.import_id, t.campaign_id, t.period_start, t.period_end, t.report_type, t.metrics, t.created_at
           from evaluation_snapshots t {active} where t.project_id = $1 and {access} order by t.created_at, t.id"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let links = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select t.id, t.import_id, t.campaign_id, t.period_start, t.period_end, t.orders, t.revenue, t.margin, t.leads,
                t.created_at
           from evaluation_links t {active} where t.project_id = $1 and {access} order by t.created_at, t.id"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(EvaluationData {
        imports,
        campaigns,
        snapshots,
        links,
        ..EvaluationData::default()
    })
}

pub async fn load_progress(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<EvaluationProgress, sqlx::Error> {
    let access = project_access("$1", "$2");
    let header = load_header(pool, user_id, project_id).await?;
    let report_scopes = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select distinct r.import_id, r.campaign_id from evaluation_rows r
           join evaluation_imports i on i.id = r.import_id and i.status <> 'superseded'
          where r.project_id = $1 and {access}"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let structure_scopes = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select distinct r.import_id, r.campaign_external from evaluation_structure_rows r
           join evaluation_imports i on i.id = r.import_id and i.status <> 'superseded'
          where r.project_id = $1 and {access}"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let journal_scopes = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select distinct import_id, campaign_external from evaluation_journal
          where project_id = $1 and {access}"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let iteration_scopes = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select distinct product_id, level, status from evaluation_iterations
          where project_id = $1 and {access}"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(EvaluationProgress {
        header,
        report_scopes,
        structure_scopes,
        journal_scopes,
        iteration_scopes,
    })
}

/// Everything the views read.
pub async fn load(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<EvaluationData, sqlx::Error> {
    let header = load_header(pool, user_id, project_id).await?;
    let access = project_access("$1", "$2");
    let active = "join evaluation_imports i on i.id = t.import_id and i.status <> 'superseded'";
    let records = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select t.import_id, t.campaign_id, t.record
           from evaluation_rows t {active} where t.project_id = $1 and {access} order by t.id"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let structure_rows = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select t.import_id, t.campaign_external, t.campaign_name, t.row
           from evaluation_structure_rows t {active} where t.project_id = $1 and {access} order by t.id"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let journal = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select id, import_id, campaign_external, campaign_name, campaign_type, level, change_type, before, after,
                created_at
           from evaluation_journal where project_id = $1 and {access} order by created_at desc, id desc"
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(EvaluationData {
        records,
        structure_rows,
        journal,
        iterations: crate::evaluation_plans::iterations(pool, user_id, project_id).await?,
        plan_links: crate::evaluation_plans::plan_links(pool, user_id, project_id).await?,
        plan_cards: crate::evaluation_plans::plan_cards(pool, user_id, project_id).await?,
        ..header
    })
}

/// The confirmed Direct landing reports needed by Passport. Query reports and other product rows are not loaded.
pub async fn load_direct_landings(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    campaigns: &[Uuid],
) -> Result<EvaluationData, sqlx::Error> {
    let header = load_header(pool, user_id, project_id).await?;
    let records=sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select r.import_id,r.campaign_id,r.record from evaluation_rows r join evaluation_imports i on i.id=r.import_id
            where r.project_id=$1 and r.campaign_id=any($2) and i.status in ('imported','updated')
            and i.tool in ('yandex_search','yandex_rsya') and i.report_type in ('perf','search_placement') and {} order by r.id",
            project_access("r.project_id","$3")
    ))).bind(project_id).bind(campaigns).bind(user_id).fetch_all(pool).await?;
    Ok(EvaluationData { records, ..header })
}

/// A campaign an import adds to the registry (an existing one is kept as is).
#[derive(Debug, Clone)]
pub struct NewCampaign {
    pub tool: String,
    pub family: String,
    pub account_id: String,
    pub external_id: String,
    pub name: String,
    pub campaign_type: String,
    pub product_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct NewSnapshot {
    pub external_id: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub report_type: String,
    pub metrics: Value,
}

#[derive(Debug, Clone)]
pub struct NewLink {
    pub external_id: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub orders: Option<Decimal>,
    pub revenue: Option<Decimal>,
    pub margin: Option<Decimal>,
    pub leads: Option<Decimal>,
}

/// A confirmed statistics / business report and what it writes.
#[derive(Debug, Clone)]
pub struct NewReport {
    pub product_id: Option<Uuid>,
    pub source: String,
    pub tool: String,
    pub family: String,
    pub account_id: String,
    pub report_type: String,
    pub search_kind: Option<String>,
    pub file_name: String,
    /// `imported` or `updated`.
    pub status: String,
    pub import_key: String,
    pub import_axis: String,
    pub entity_ids: Vec<String>,
    pub digest: String,
    pub direct_digest: String,
    pub meta: Value,
    pub direct: Option<Value>,
    pub source_columns: Vec<String>,
    pub counts: Value,
    /// Active imports this one replaces («Заменён после подтверждения»).
    pub superseded: Vec<Uuid>,
    /// The active report imports (`imported` / `updated`) the plan was computed from. The write is refused as
    /// [`ReportWrite::Stale`] when another import changed that set in the meantime.
    pub planned_from: Vec<Uuid>,
    pub campaigns: Vec<NewCampaign>,
    /// (campaign external id, `EvalImportRecord`).
    pub records: Vec<(String, Value)>,
    pub snapshots: Vec<NewSnapshot>,
    pub links: Vec<NewLink>,
}

/// Outcome of [`insert_report`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportWrite {
    Inserted(Uuid),
    /// Another import committed after the plan was made; nothing was written. Reload and plan again.
    Stale,
}

/// Writes a report in one transaction. Imports of one project are serialised on the project row, and the plan is
/// only written when the active imports it was computed from are still the active ones (no double counting when a
/// file upload and the Direct import job commit the same period at once).
pub async fn insert_report(
    pool: &PgPool,
    project_id: Uuid,
    user_id: Uuid,
    r: &NewReport,
) -> Result<ReportWrite, sqlx::Error> {
    let id = crate::new_id();
    let mut tx = pool.begin().await?;
    sqlx::query("select id from projects where id = $1 for update")
        .bind(project_id)
        .fetch_optional(&mut *tx)
        .await?;
    let active: Vec<Uuid> = sqlx::query_scalar(
        "select id from evaluation_imports
          where project_id = $1 and kind = 'report' and status in ('imported', 'updated')
          order by id",
    )
    .bind(project_id)
    .fetch_all(&mut *tx)
    .await?;
    let mut planned = r.planned_from.clone();
    planned.sort();
    planned.dedup();
    if active != planned {
        return Ok(ReportWrite::Stale);
    }
    sqlx::query(
        "insert into evaluation_imports (id, project_id, product_id, kind, source, tool, report_type, search_kind,
             file_name, status, import_key, import_axis, entity_ids, digest, direct_digest, meta, direct,
             source_columns, counts, created_by)
         values ($1, $2, $3, 'report', $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19)",
    )
    .bind(id)
    .bind(project_id)
    .bind(r.product_id)
    .bind(&r.source)
    .bind(&r.tool)
    .bind(&r.report_type)
    .bind(&r.search_kind)
    .bind(&r.file_name)
    .bind(&r.status)
    .bind(&r.import_key)
    .bind(&r.import_axis)
    .bind(&r.entity_ids)
    .bind(&r.digest)
    .bind(&r.direct_digest)
    .bind(Json(&r.meta))
    .bind(r.direct.as_ref().map(Json))
    .bind(&r.source_columns)
    .bind(Json(&r.counts))
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "update evaluation_imports set status = 'superseded', superseded_by = $1
          where project_id = $2 and id = any($3) and status in ('imported', 'updated')",
    )
    .bind(id)
    .bind(project_id)
    .bind(&r.superseded)
    .execute(&mut *tx)
    .await?;
    for c in &r.campaigns {
        sqlx::query(
            "insert into evaluation_campaigns (id, project_id, tool, family, account_id, external_id, name,
                 campaign_type, product_id)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
             on conflict (project_id, family, account_id, external_id) do update
             set tool = excluded.tool, name = excluded.name, campaign_type = excluded.campaign_type,
                 product_id = excluded.product_id, inventory_only = false
             where evaluation_campaigns.inventory_only",
        )
        .bind(crate::new_id())
        .bind(project_id)
        .bind(&c.tool)
        .bind(&c.family)
        .bind(&c.account_id)
        .bind(&c.external_id)
        .bind(&c.name)
        .bind(&c.campaign_type)
        .bind(c.product_id)
        .execute(&mut *tx)
        .await?;
    }
    let ids: Vec<(Uuid, String)> = sqlx::query_as(
        "select id, external_id from evaluation_campaigns
          where project_id = $1 and family = $2 and account_id = $3",
    )
    .bind(project_id)
    .bind(&r.family)
    .bind(&r.account_id)
    .fetch_all(&mut *tx)
    .await?;
    let campaign = |external: &str| {
        ids.iter()
            .find(|(_, e)| e == external)
            .map(|(id, _)| *id)
            .ok_or_else(|| sqlx::Error::RowNotFound)
    };
    let mut campaign_ids = Vec::with_capacity(r.records.len());
    let mut records = Vec::with_capacity(r.records.len());
    for (external, record) in &r.records {
        campaign_ids.push(campaign(external)?);
        records.push(Json(record));
    }
    sqlx::query(
        "insert into evaluation_rows (import_id, project_id, campaign_id, record)
         select $1, $2, c, r from unnest($3::uuid[], $4::jsonb[]) as t(c, r)",
    )
    .bind(id)
    .bind(project_id)
    .bind(&campaign_ids)
    .bind(&records)
    .execute(&mut *tx)
    .await?;
    for s in &r.snapshots {
        sqlx::query(
            "insert into evaluation_snapshots (id, import_id, project_id, campaign_id, period_start, period_end,
                 report_type, metrics)
             values ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(crate::new_id())
        .bind(id)
        .bind(project_id)
        .bind(campaign(&s.external_id)?)
        .bind(s.period_start)
        .bind(s.period_end)
        .bind(&s.report_type)
        .bind(Json(&s.metrics))
        .execute(&mut *tx)
        .await?;
    }
    for l in &r.links {
        sqlx::query(
            "insert into evaluation_links (id, import_id, project_id, campaign_id, period_start, period_end, orders,
                 revenue, margin, leads)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(crate::new_id())
        .bind(id)
        .bind(project_id)
        .bind(campaign(&l.external_id)?)
        .bind(l.period_start)
        .bind(l.period_end)
        .bind(l.orders)
        .bind(l.revenue)
        .bind(l.margin)
        .bind(l.leads)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(ReportWrite::Inserted(id))
}

/// The latest active structure of a Direct campaign: (import id, signature, rows).
pub async fn latest_structure(
    pool: &PgPool,
    project_id: Uuid,
    campaign_external: &str,
) -> Result<Option<(Uuid, String, Vec<Value>)>, sqlx::Error> {
    let found: Option<(Uuid, String)> = sqlx::query_as(
        "select id, signature from evaluation_imports
          where project_id = $1 and kind = 'structure' and structure_campaign = $2 and status <> 'superseded'
            and exists (select 1 from evaluation_structure_rows s where s.import_id = evaluation_imports.id)
          order by created_at desc, id desc limit 1",
    )
    .bind(project_id)
    .bind(campaign_external)
    .fetch_optional(pool)
    .await?;
    let Some((id, signature)) = found else {
        return Ok(None);
    };
    let rows: Vec<(Json<Value>,)> = sqlx::query_as(
        "select row from evaluation_structure_rows where import_id = $1 order by id",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(Some((
        id,
        signature,
        rows.into_iter().map(|(r,)| r.0).collect(),
    )))
}

#[derive(Debug, Clone)]
pub struct NewJournalEvent {
    pub level: String,
    pub change_type: String,
    pub before: String,
    pub after: String,
}

/// A Direct campaign structure («Тексты»).
#[derive(Debug, Clone)]
pub struct NewStructure {
    pub product_id: Option<Uuid>,
    pub tool: String,
    pub file_name: String,
    /// `imported`, `updated` or `unchanged` (rows are stored only when the structure changed).
    pub status: String,
    pub campaign_external: String,
    pub campaign_name: String,
    pub campaign_type: String,
    pub signature: String,
    pub counts: Value,
    pub meta: Value,
    /// The previous structure import this one replaces.
    pub superseded: Option<Uuid>,
    pub rows: Vec<Value>,
    pub journal: Vec<NewJournalEvent>,
}

pub async fn insert_structure(
    pool: &PgPool,
    project_id: Uuid,
    user_id: Uuid,
    s: &NewStructure,
) -> Result<Uuid, sqlx::Error> {
    let id = crate::new_id();
    let mut tx = pool.begin().await?;
    sqlx::query(
        "insert into evaluation_imports (id, project_id, product_id, kind, tool, file_name, status,
             structure_campaign, signature, counts, meta, entity_ids, created_by)
         values ($1, $2, $3, 'structure', $4, $5, $6, $7, $8, $9, $10, array[$7], $11)",
    )
    .bind(id)
    .bind(project_id)
    .bind(s.product_id)
    .bind(&s.tool)
    .bind(&s.file_name)
    .bind(&s.status)
    .bind(&s.campaign_external)
    .bind(&s.signature)
    .bind(Json(&s.counts))
    .bind(Json(&s.meta))
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "update evaluation_imports set status = 'superseded', superseded_by = $1 where project_id = $2 and id = $3",
    )
    .bind(id)
    .bind(project_id)
    .bind(s.superseded)
    .execute(&mut *tx)
    .await?;
    let rows: Vec<Json<&Value>> = s.rows.iter().map(Json).collect();
    sqlx::query(
        "insert into evaluation_structure_rows (import_id, project_id, campaign_external, campaign_name, row)
         select $1, $2, $3, $4, r from unnest($5::jsonb[]) as t(r)",
    )
    .bind(id)
    .bind(project_id)
    .bind(&s.campaign_external)
    .bind(&s.campaign_name)
    .bind(&rows)
    .execute(&mut *tx)
    .await?;
    for e in &s.journal {
        sqlx::query(
            "insert into evaluation_journal (id, project_id, import_id, campaign_external, campaign_name,
                 campaign_type, level, change_type, before, after)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(crate::new_id())
        .bind(project_id)
        .bind(id)
        .bind(&s.campaign_external)
        .bind(&s.campaign_name)
        .bind(&s.campaign_type)
        .bind(&e.level)
        .bind(&e.change_type)
        .bind(&e.before)
        .bind(&e.after)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(id)
}

/// «Ошибка импорта»: a refused import stays in the history with its reason.
pub async fn insert_failed(
    pool: &PgPool,
    project_id: Uuid,
    user_id: Uuid,
    product_id: Option<Uuid>,
    tool: Option<&str>,
    file_name: &str,
    error: &Value,
) -> Result<Uuid, sqlx::Error> {
    insert_failed_from(
        pool, project_id, user_id, product_id, tool, file_name, error, "file",
    )
    .await
}

/// [`insert_failed`] for a given source: `file` (an upload) or `api` (the Direct API import job).
#[allow(clippy::too_many_arguments)]
pub async fn insert_failed_from(
    pool: &PgPool,
    project_id: Uuid,
    user_id: Uuid,
    product_id: Option<Uuid>,
    tool: Option<&str>,
    file_name: &str,
    error: &Value,
    source: &str,
) -> Result<Uuid, sqlx::Error> {
    let id = crate::new_id();
    sqlx::query(
        "insert into evaluation_imports (id, project_id, product_id, kind, source, tool, file_name, status, error,
                                         created_by)
         values ($1, $2, $3, 'failed', $8, $4, $5, 'failed', $6, $7)",
    )
    .bind(id)
    .bind(project_id)
    .bind(product_id)
    .bind(tool)
    .bind(file_name)
    .bind(Json(error))
    .bind(user_id)
    .bind(source)
    .execute(pool)
    .await?;
    Ok(id)
}

/// The newest API import of the project (any outcome but a failure): when the passport Direct card was last
/// updated and the last day of its data («Последнее обновление: <время> · данные по <дата>»).
pub async fn last_api_import(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<Option<(DateTime<Utc>, Option<String>)>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select i.created_at, i.meta->'meta'->>'period_end'
           from evaluation_imports i
          where i.project_id = $1 and i.source = 'api' and i.kind = 'report'
            and i.tool in ('yandex_search', 'yandex_rsya') and {}
          order by i.created_at desc, i.id desc limit 1",
        project_access("i.project_id", "$2")
    )))
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

/// Keep the latest failed refresh for an exact recording scope in the existing import history.
pub async fn record_metrika_landing_failure(
    pool: &PgPool,
    project: Uuid,
    user: Uuid,
    product: Option<Uuid>,
    name: &str,
    failure: &Value,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("select id from projects where id = $1 for update")
        .bind(project)
        .fetch_optional(&mut *tx)
        .await?;
    let latest: Option<Uuid> = sqlx::query_scalar(
        "select id from evaluation_imports
          where project_id = $1 and product_id is not distinct from $2
            and source = 'api' and kind = 'failed' and tool = 'yandex_metrika'
            and ((error->'metrika_landing') - 'checked_at' - 'issue') = ($3::jsonb - 'checked_at' - 'issue')
          order by created_at desc, id desc limit 1",
    )
    .bind(project)
    .bind(product)
    .bind(Json(failure))
    .fetch_optional(&mut *tx)
    .await?;
    let error = Json(serde_json::json!({ "metrika_landing": failure }));
    if let Some(id) = latest {
        sqlx::query(
            "update evaluation_imports set error = $2, created_at = now() where id = $1
              and (error #>> '{metrika_landing,checked_at}')::timestamptz
                <= ($2 #>> '{metrika_landing,checked_at}')::timestamptz",
        )
        .bind(id)
        .bind(error)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query(
            "insert into evaluation_imports (id, project_id, product_id, kind, source, tool,
                                             file_name, status, error, created_by)
             values ($1,$2,$3,'failed','api','yandex_metrika',$4,'failed',$5,$6)",
        )
        .bind(crate::new_id())
        .bind(project)
        .bind(product)
        .bind(name)
        .bind(error)
        .bind(user)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// A repeat reading with identical metrics reports a fresh verification time without another import.
pub async fn refresh_landing_import(
    pool: &PgPool,
    project: Uuid,
    import_key: &str,
    digest: &str,
    checked_at: DateTime<Utc>,
    evidence: &str,
) -> Result<bool, sqlx::Error> {
    let checked_at_path = ["evidence", evidence, "checked_at"];
    let updated = sqlx::query(
        "update evaluation_imports
            set meta = jsonb_set(meta, $5, to_jsonb(greatest((meta #>> $5)::timestamptz, $3::timestamptz)))
          where project_id = $1 and import_key = $2 and source = 'api' and kind = 'report'
            and status in ('imported','updated') and digest = $4",
    )
    .bind(project)
    .bind(import_key)
    .bind(checked_at)
    .bind(digest)
    .bind(checked_at_path)
    .execute(pool)
    .await?;
    Ok(updated.rows_affected() != 0)
}

pub async fn direct_import_receipt(
    pool: &PgPool,
    project: Uuid,
    account: &str,
    window: (NaiveDate, NaiveDate),
    login: &str,
) -> Result<Option<Json<Value>>, sqlx::Error> {
    sqlx::query_scalar(
        "select r.result from direct_import_receipts r
          where r.project_id = $1 and r.account_id = $2 and r.date_from = $3 and r.date_to = $4
            and not exists (
                select 1 from unnest(r.import_ids) as u(id)
                where not exists (
                    select 1 from evaluation_imports i
                    where i.id = u.id and i.project_id = r.project_id and i.source = 'api'
                      and i.kind = 'report' and i.status in ('imported', 'updated')
                      and i.meta->'meta'->>'account_id' = $5
                )
            )",
    )
    .bind(project)
    .bind(account)
    .bind(window.0)
    .bind(window.1)
    .bind(login)
    .fetch_optional(pool)
    .await
}

/// Detect a possible legacy split without treating an external campaign ID as proof of ownership.
pub async fn has_direct_account_overlap(
    pool: &PgPool,
    project: Uuid,
    representative: &str,
    advertiser: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "select exists (
            select 1 from evaluation_campaigns old
            join evaluation_campaigns current on current.project_id = old.project_id
              and current.family = old.family and current.external_id = old.external_id
            where old.project_id = $1 and old.family = 'yandex_direct'
              and old.account_id = $2 and current.account_id = $3 and $2 <> $3
        )",
    )
    .bind(project)
    .bind(representative)
    .bind(advertiser)
    .fetch_one(pool)
    .await
}

pub async fn save_direct_import_receipt(
    pool: &PgPool,
    project: Uuid,
    account: &str,
    window: (NaiveDate, NaiveDate),
    ids: &[Uuid],
    result: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into direct_import_receipts (project_id, account_id, date_from, date_to, import_ids, result)
         values ($1, $2, $3, $4, $5, $6)
         on conflict (project_id, account_id, date_from, date_to) do update
         set import_ids = excluded.import_ids, result = excluded.result",
    )
    .bind(project)
    .bind(account)
    .bind(window.0)
    .bind(window.1)
    .bind(ids)
    .bind(Json(result))
    .execute(pool)
    .await?;
    Ok(())
}

/// «Удалить»: the import and the rows, snapshots and links created from it. Imports it replaced become active
/// again; campaigns left without data leave the registry. False when there is no such import.
pub async fn delete_import(
    pool: &PgPool,
    project_id: Uuid,
    import_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "update evaluation_imports
            set status = 'imported', superseded_by = null
          where project_id = $1 and superseded_by = $2",
    )
    .bind(project_id)
    .bind(import_id)
    .execute(&mut *tx)
    .await?;
    let deleted = sqlx::query("delete from evaluation_imports where project_id = $1 and id = $2")
        .bind(project_id)
        .bind(import_id)
        .execute(&mut *tx)
        .await?
        .rows_affected()
        > 0;
    sqlx::query(
        "delete from evaluation_campaigns c where c.project_id = $1 and c.direct_inventory is null
            and not exists (select 1 from evaluation_rows r where r.campaign_id = c.id)
            and not exists (select 1 from evaluation_snapshots s where s.campaign_id = c.id)
            and not exists (select 1 from evaluation_links l where l.campaign_id = c.id)
            and not exists (select 1 from evaluation_campaign_landings l where l.campaign_id = c.id)",
    )
    .bind(project_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(deleted)
}
