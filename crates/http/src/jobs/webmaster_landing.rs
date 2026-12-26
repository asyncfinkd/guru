//! Keep daily Webmaster results in the Gate 4 import history.

use std::collections::BTreeMap;

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use guru_db::evaluation::EvaluationData;
use guru_db::oauth_accounts::Account;
use guru_domain::evaluation_import::{
    Evidence, Meta, MetaScope, Metric, Record, Report, ReportType,
};
use guru_domain::evaluation_ledger::Mode;
use guru_domain::evaluation_tools::Tool;
use guru_domain::platform::Platform;
use guru_domain::webmaster_landing::{
    DEVICE, LOCATION, REGION, WebmasterLandingDay, WebmasterLandingImport,
};
use guru_domain::webmaster_product_index::exact_url;
use guru_domain::webmaster_queries::{
    QueryCoverage, WebmasterQueryEvidence, WebmasterQueryPair, WebmasterQueryTarget,
};
use guru_domain::yandex::Source;
use guru_integrations::yandex::webmaster::WebmasterQueryFilter;
use guru_jobs::JobError;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::jobs::direct_import::{db, job_error};
use crate::routes::company_rsya::{CompanyRsyaPage, company_pages};
use crate::routes::evaluation_import::{CommitOptions, STALE_IMPORT, commit_report, ledger_of};
use crate::routes::yandex::with_token;

pub(crate) async fn product_pages(
    state: &AppState,
    user: Uuid,
    project: Uuid,
) -> ApiResult<Vec<(Uuid, CompanyRsyaPage)>> {
    let (products, marketing) = tokio::try_join!(
        guru_db::catalog::list_products(&state.pool, user, project),
        guru_db::marketing::get(&state.pool, user, project),
    )?;
    let platform = marketing
        .and_then(|row| serde_json::from_value::<Platform>(row.platform).ok())
        .unwrap_or_default();
    Ok(products
        .into_iter()
        .filter_map(|product| {
            let url = platform.products.get(&product.id)?.clone();
            Some((
                product.id,
                CompanyRsyaPage {
                    key: format!("product:{}", product.id),
                    name: product.name,
                    url,
                },
            ))
        })
        .collect())
}

pub(crate) fn saved_reports(
    data: &EvaluationData,
    product: Option<Uuid>,
) -> impl Iterator<Item = WebmasterLandingImport> {
    data.imports.iter().filter_map(move |row| {
        if row.source != "api"
            || row.tool.as_deref() != Some("yandex_organic")
            || row.product_id != product
            || !matches!(row.status.as_str(), "imported" | "updated")
        {
            return None;
        }
        let value = row.meta.0.pointer("/evidence/webmaster_landing")?;
        serde_json::from_value(value.clone()).ok()
    })
}

fn report(page: &CompanyRsyaPage, product: Option<Uuid>, fact: WebmasterLandingImport) -> Report {
    let object = format!("webmaster-page:{}", page.key);
    let product_id = product.map(|id| id.to_string()).unwrap_or_default();
    let records = fact
        .days
        .values()
        .enumerate()
        .map(|(index, day)| Record {
            source_row: (index + 1) as u32,
            campaign_id: object.clone(),
            campaign_name: page.name.clone(),
            group_id: String::new(),
            ad_id: String::new(),
            query: String::new(),
            condition_name: String::new(),
            date: Some(day.date),
            product_id: product_id.clone(),
            metrics: BTreeMap::from([
                (Metric::Impressions, Decimal::from(day.impressions)),
                (Metric::Clicks, Decimal::from(day.clicks)),
            ]),
            position: day.position,
            ctr: day.ctr,
            cells: Vec::new(),
            dimensions: BTreeMap::new(),
        })
        .collect();
    let bounds = |last| {
        let dates = fact.days.keys().copied().chain(
            fact.queries
                .pairs
                .iter()
                .flat_map(|pair| pair.days.keys().copied()),
        );
        if last { dates.max() } else { dates.min() }.or(Some(fact.month))
    };
    Report {
        file_name: format!("Яндекс Вебмастер · {}", page.name),
        report_type: ReportType::Perf,
        records,
        meta: Meta {
            tool: Some(Tool::YandexOrganic),
            account_id: fact.host_id.clone(),
            time_zone: "Europe/Moscow".into(),
            period_start: bounds(false),
            period_end: bounds(true),
            scope: if product.is_some() {
                MetaScope::Product
            } else {
                MetaScope::Company
            },
            product_id,
            object_id: object,
            coverage: "webmaster_organic_page".into(),
            confirmed: true,
            ..Default::default()
        },
        evidence: Evidence {
            webmaster_landing: Some(fact),
            ..Default::default()
        },
        errors: Vec::new(),
        source_columns: Vec::new(),
        direct: None,
    }
}

struct ReadContext<'a> {
    state: &'a AppState,
    user: Uuid,
    project: Uuid,
    account: &'a Account,
    host: &'a str,
    site: &'a str,
}

async fn save(
    ctx: &ReadContext<'_>,
    page: &CompanyRsyaPage,
    product: Option<Uuid>,
    monthly: WebmasterLandingImport,
) -> Result<(), JobError> {
    let options = CommitOptions {
        source: "api",
        entry: None,
        entry_product: product,
        entry_tool: Some("yandex_organic".into()),
        search_kind: None,
        mode: Mode::Update,
        revision_confirmed: false,
        placement_confirmed: false,
    };
    for _ in 0..3 {
        let known = guru_db::evaluation::load(&ctx.state.pool, ctx.user, ctx.project)
            .await
            .map_err(db)?;
        let mut fact = monthly.clone();
        let previous = saved_reports(&known, product).find(|previous| {
            previous.page_key == fact.page_key
                && previous.url == fact.url
                && previous.owner == fact.owner
                && previous.host_id == fact.host_id
                && previous.device == fact.device
                && previous.region == fact.region
                && previous.location == fact.location
                && previous.month == fact.month
        });
        if let Some(previous) = previous {
            if previous.checked_at > fact.checked_at {
                return Ok(());
            }
            let mut days = previous.days;
            days.append(&mut fact.days);
            fact.days = days;
            let mut queries = previous.queries;
            queries.merge(fact.queries);
            fact.queries = queries;
        }
        let report = report(page, product, fact);
        match commit_report(
            ctx.state,
            ctx.user,
            ctx.project,
            ledger_of(&known),
            &report,
            None,
            &options,
        )
        .await
        {
            Ok(result) if result.failure.is_none() => return Ok(()),
            Ok(_) => return Err(JobError::fatal("invalid_webmaster_page_import")),
            Err(ApiError::Busy(STALE_IMPORT)) => {}
            Err(error) => return Err(job_error(error)),
        }
    }
    Err(JobError::retry("concurrent_evaluation_import"))
}

fn by_month(
    days: &[WebmasterLandingDay],
) -> BTreeMap<NaiveDate, BTreeMap<NaiveDate, WebmasterLandingDay>> {
    let mut months = BTreeMap::<_, BTreeMap<_, _>>::new();
    for day in days {
        if let Some(month) = day.date.with_day(1) {
            months
                .entry(month)
                .or_default()
                .insert(day.date, day.clone());
        }
    }
    months
}

async fn read(
    ctx: &ReadContext<'_>,
    url: &str,
    today: NaiveDate,
) -> ApiResult<(DateTime<Utc>, Vec<WebmasterLandingDay>)> {
    let yandex = &ctx.state.integrations.yandex;
    let account = active_account(ctx).await?;
    let days = with_token(ctx.state, &account, |token| async move {
        yandex
            .webmaster_page_days(
                &token,
                &ctx.account.account_id,
                ctx.host,
                ctx.site,
                url,
                today,
            )
            .await
    })
    .await?;
    Ok((Utc::now(), days))
}

async fn active_account(ctx: &ReadContext<'_>) -> ApiResult<Account> {
    guru_db::oauth_accounts::get(
        &ctx.state.pool,
        ctx.user,
        ctx.project,
        Source::Webmaster.key(),
    )
    .await?
    .filter(|active| {
        active.id == ctx.account.id
            && active.resource_id.as_deref() == Some(ctx.host)
            && active.resource_target.as_deref() == Some(ctx.site)
    })
    .ok_or(ApiError::NotFound)
}

#[derive(Default)]
struct QueryRefresh {
    known: BTreeMap<String, (Vec<WebmasterQueryPair>, QueryCoverage)>,
    pages: usize,
    rate_limited: bool,
}

impl QueryRefresh {
    async fn read(
        &mut self,
        ctx: &ReadContext<'_>,
        filter: WebmasterQueryFilter<'_>,
        today: NaiveDate,
    ) -> (Vec<WebmasterQueryPair>, QueryCoverage) {
        use QueryCoverage as Coverage;

        if self.rate_limited {
            return (Vec::new(), Coverage::RateLimited);
        }
        let Ok(account) = active_account(ctx).await else {
            return (Vec::new(), Coverage::Unavailable);
        };
        let response = with_token(ctx.state, &account, |token| async move {
            ctx.state
                .integrations
                .yandex
                .webmaster_query_pairs(
                    &token,
                    &ctx.account.account_id,
                    ctx.host,
                    ctx.site,
                    filter,
                    today,
                )
                .await
        })
        .await;
        match response {
            Ok(value) => value,
            Err(ApiError::Yandex {
                status: axum::http::StatusCode::TOO_MANY_REQUESTS,
                ..
            }) => {
                self.rate_limited = true;
                (Vec::new(), Coverage::RateLimited)
            }
            Err(_) => (Vec::new(), Coverage::Unavailable),
        }
    }

    async fn page(
        &mut self,
        ctx: &ReadContext<'_>,
        url: &str,
        targets: &[WebmasterQueryTarget],
        today: NaiveDate,
    ) -> WebmasterQueryEvidence {
        // Keep a Passport refresh bounded even for a very large semantics import.
        // Exceeding the provider request budget leaves the untouched scope partial.
        const MAX_PAGES: usize = 32;
        const MAX_LOOKUPS: usize = 128;
        let (discovered, discovery) = if self.pages < MAX_PAGES {
            self.pages += 1;
            self.read(ctx, WebmasterQueryFilter::Page(url), today).await
        } else {
            (Vec::new(), QueryCoverage::Partial)
        };
        let mut evidence = WebmasterQueryEvidence {
            discovery: Some(discovery),
            pairs: discovered,
            ..Default::default()
        };
        for target in targets {
            if !self.known.contains_key(&target.key) && self.known.len() < MAX_LOOKUPS {
                let read = self
                    .read(ctx, WebmasterQueryFilter::Query(&target.phrase), today)
                    .await;
                self.known.insert(target.key.clone(), read);
            }
            if let Some((pairs, coverage)) = self.known.get(&target.key) {
                evidence.merge(WebmasterQueryEvidence {
                    pairs: pairs.clone(),
                    lookups: BTreeMap::from([(target.key.clone(), *coverage)]),
                    discovery: None,
                });
            } else {
                evidence
                    .lookups
                    .insert(target.key.clone(), QueryCoverage::Partial);
            }
        }
        evidence
    }
}

fn query_months(
    mut query: WebmasterQueryEvidence,
    anchor: NaiveDate,
) -> BTreeMap<NaiveDate, WebmasterQueryEvidence> {
    let discovery = query.discovery;
    let lookups = std::mem::take(&mut query.lookups);
    let mut months = BTreeMap::<_, WebmasterQueryEvidence>::new();
    if let Some(month) = anchor.with_day(1) {
        months.insert(
            month,
            WebmasterQueryEvidence {
                lookups: lookups.clone(),
                discovery,
                ..Default::default()
            },
        );
    }
    for pair in query.pairs {
        let days: Vec<_> = pair.days.values().cloned().collect();
        for (month, days) in by_month(&days) {
            months
                .entry(month)
                .or_insert_with(|| WebmasterQueryEvidence {
                    lookups: lookups.clone(),
                    discovery,
                    ..Default::default()
                })
                .pairs
                .push(WebmasterQueryPair {
                    key: pair.key.clone(),
                    phrase: pair.phrase.clone(),
                    url: pair.url.clone(),
                    days,
                });
        }
    }
    months
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct PageAttempt {
    url: String,
    pub(crate) checked_at: DateTime<Utc>,
    pub(crate) issue: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct PageImport {
    account: Uuid,
    owner: String,
    host: String,
    site: String,
    pages: BTreeMap<String, PageAttempt>,
}

impl PageImport {
    pub(crate) fn matches(&self, account: &Account) -> bool {
        self.account == account.id
            && self.owner == account.account_id
            && account.resource_id.as_deref() == Some(&self.host)
            && account.resource_target.as_deref() == Some(&self.site)
    }

    pub(crate) fn attempt(&self, scope: &str, raw_url: &str) -> Option<&PageAttempt> {
        let url = exact_url(&self.site, raw_url)?;
        self.pages.get(scope).filter(|attempt| attempt.url == url)
    }
}

fn issue(error: JobError) -> String {
    match error {
        JobError::Retry { code, .. } | JobError::Fatal { code } => code,
    }
}

pub(super) async fn import(
    state: &AppState,
    user: Uuid,
    project: Uuid,
    account: &Account,
    host: &str,
    site: &str,
    today: NaiveDate,
) -> Result<(usize, PageImport, Option<String>), JobError> {
    let ctx = ReadContext {
        state,
        user,
        project,
        account,
        host,
        site,
    };
    let (company, products, targets) = tokio::try_join!(
        company_pages(state, user, project),
        product_pages(state, user, project),
        crate::routes::site_audit::semantics::webmaster_targets(state, user, project),
    )
    .map_err(job_error)?;
    let mut pages = BTreeMap::<_, Vec<_>>::new();
    for (product, page) in company
        .into_iter()
        .map(|page| (None, page))
        .chain(products.into_iter().map(|(id, page)| (Some(id), page)))
    {
        if let Some(url) = exact_url(site, &page.url) {
            pages.entry(url).or_default().push((product, page));
        }
    }
    let mut report = PageImport {
        account: account.id,
        owner: account.account_id.clone(),
        host: host.into(),
        site: site.into(),
        pages: BTreeMap::new(),
    };
    let mut imported = 0;
    let mut first_error = None;
    let mut refresh = QueryRefresh::default();
    for (url, pages) in pages {
        let (checked_at, days) = match read(&ctx, &url, today).await {
            Ok(answer) => answer,
            Err(ApiError::Yandex {
                code: "no_statistics",
                ..
            }) => (Utc::now(), Vec::new()),
            Err(error) => {
                let code = issue(job_error(error));
                let at = Utc::now();
                for (_, page) in pages {
                    report.pages.insert(
                        page.key,
                        PageAttempt {
                            url: url.clone(),
                            checked_at: at,
                            issue: Some(code.clone()),
                        },
                    );
                }
                let rate_limited = code == "rate_limit";
                first_error.get_or_insert(code);
                if rate_limited {
                    break;
                }
                continue;
            }
        };
        let months = by_month(&days);
        for (product, page) in pages {
            let query = refresh
                .page(
                    &ctx,
                    &url,
                    targets
                        .get(&page.key)
                        .map(Vec::as_slice)
                        .unwrap_or_default(),
                    today,
                )
                .await;
            let evidence = if query.is_empty() {
                BTreeMap::new()
            } else {
                query_months(query, today.pred_opt().unwrap_or(today))
            };
            let writable: std::collections::BTreeSet<_> =
                months.keys().chain(evidence.keys()).copied().collect();
            let mut save_error = None;
            for month in &writable {
                if let Err(error) = save(
                    &ctx,
                    &page,
                    product,
                    WebmasterLandingImport {
                        page_key: page.key.clone(),
                        url: url.clone(),
                        owner: account.account_id.clone(),
                        host_id: host.into(),
                        device: DEVICE.into(),
                        region: REGION.into(),
                        location: LOCATION.into(),
                        month: *month,
                        checked_at,
                        days: months.get(month).cloned().unwrap_or_default(),
                        queries: evidence.get(month).cloned().unwrap_or_default(),
                    },
                )
                .await
                {
                    save_error = Some(issue(error));
                    break;
                }
            }
            if let Some(code) = &save_error {
                first_error.get_or_insert_with(|| code.clone());
            } else {
                imported += usize::from(!writable.is_empty());
            }
            report.pages.insert(
                page.key,
                PageAttempt {
                    url: url.clone(),
                    checked_at,
                    issue: save_error.or_else(|| days.is_empty().then(|| "no_statistics".into())),
                },
            );
        }
    }
    Ok((imported, report, first_error))
}
