//! Import entry-page measurements alongside the Passport refresh.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use guru_db::oauth_accounts::Account;
use guru_domain::evaluation_import::{
    Evidence, Meta, MetaScope, Metric, Record, Report, ReportType,
};
use guru_domain::evaluation_ledger::Mode;
use guru_domain::evaluation_tools::Tool;
use guru_domain::metrika_company::{Fields, goal_id_valid};
use guru_domain::metrika_landing::{
    MetrikaLandingAttempt, MetrikaLandingFact, MetrikaLandingIssue, page_identity,
};
use guru_domain::passport_assessment::metrika_through;
use guru_domain::passport_metrics::Range;
use guru_domain::{platform::Platform, product_traffic, product_yandex};
use guru_integrations::yandex::metrika::{LandingRow, LandingTotals, MetrikaStatQuery};
use guru_integrations::yandex::{YandexError, YandexResult};
use guru_jobs::JobError;
use rust_decimal::Decimal;
use serde_json::json;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::extract::CurrentUser;
use crate::jobs::direct_import::{db, job_error};
use crate::routes::company_rsya::company_pages;
use crate::routes::evaluation_import::{CommitOptions, STALE_IMPORT, commit_report, ledger_of};
use crate::routes::yandex::with_token;

pub(super) struct Page {
    pub key: String,
    pub name: String,
    pub url: String,
    pub product: Option<Uuid>,
    pub goal: Option<String>,
}

pub(crate) async fn product_goal(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    product: Uuid,
    url: &str,
    counter: &str,
    fields: &Fields,
) -> ApiResult<Option<String>> {
    let pool = &state.pool;
    let Some(values) = guru_db::product_yandex::values(pool, user.id, project, product).await?
    else {
        return Ok(None);
    };
    let (Some(goal), Some(name), Some(action)) =
        (values.goal_id, values.goal_name, values.main_action)
    else {
        return Ok(None);
    };
    if values.goal_counter.as_deref() != Some(counter)
        || fields.counter_id.as_deref() != Some(counter)
        || !goal_id_valid(&goal)
    {
        return Ok(None);
    }
    let states = guru_db::product_services::states(pool, user.id, project, product).await?;
    let route = states
        .iter()
        .find(|row| row.service_id == product_traffic::LANDING_ID)
        .and_then(|row| row.route.as_deref())
        .and_then(product_traffic::Route::from_key)
        .unwrap_or_default();
    if route != product_traffic::Route::Website {
        return Ok(None);
    }
    let product_id = product.to_string();
    let source = product_yandex::Source {
        product_id: &product_id,
        route,
        url: url.trim(),
        counter_id: counter,
        counter_check: fields.counter_check.map_or("", |state| state.key()),
        main_action: &action,
        goal_id: &goal,
        goal_name: &name,
        goal_counter: counter,
        ..Default::default()
    };
    let fingerprint = product_yandex::fingerprint(product_yandex::METRIKA_ID, "goal", &source);
    let reviews = guru_db::product_yandex::reviews(pool, user.id, project, product).await?;
    Ok(reviews
        .iter()
        .any(|review| {
            review.service_id == product_yandex::METRIKA_ID
                && review.step_id == "goal"
                && review.result == "passed"
                && review.fingerprint == fingerprint
        })
        .then_some(goal))
}

async fn pages(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    host: &str,
    counter: &str,
    fields: &Fields,
) -> ApiResult<Vec<Page>> {
    let (company, products, marketing) = tokio::try_join!(
        company_pages(state, user.id, project),
        async {
            Ok::<_, ApiError>(guru_db::catalog::list_products(&state.pool, user.id, project).await?)
        },
        async { Ok::<_, ApiError>(guru_db::marketing::get(&state.pool, user.id, project).await?) },
    )?;
    let on_counter_host = |url: &str| {
        let identity = page_identity(url)?;
        (url::Url::parse(&identity).ok()?.host_str() == Some(host)).then_some(identity)
    };
    let company_goal = guru_domain::metrika_company::confirmed_goal(fields, Some(counter));
    let mut pages: Vec<_> = company
        .into_iter()
        .filter_map(|page| {
            Some(Page {
                key: page.key,
                name: page.name,
                url: on_counter_host(&page.url)?,
                product: None,
                goal: company_goal.map(str::to_owned),
            })
        })
        .collect();
    let platform = marketing
        .and_then(|row| serde_json::from_value::<Platform>(row.platform).ok())
        .unwrap_or_default();
    for product in products {
        let Some(raw) = platform.products.get(&product.id) else {
            continue;
        };
        let Some(url) = on_counter_host(raw) else {
            continue;
        };
        let goal = product_goal(state, user, project, product.id, raw, counter, fields).await?;
        pages.push(Page {
            key: format!("product:{}", product.id),
            name: product.name,
            url,
            product: Some(product.id),
            goal,
        });
    }
    Ok(pages)
}

fn scope_rows(rows: &[LandingRow]) -> BTreeMap<String, Vec<&LandingRow>> {
    let mut by_url: BTreeMap<String, Vec<&LandingRow>> = BTreeMap::new();
    for row in rows {
        if let Some(identity) = page_identity(&row.url) {
            by_url.entry(identity).or_default().push(row);
        }
    }
    by_url
}

fn read_issue(error: &ApiError) -> MetrikaLandingIssue {
    if matches!(error, ApiError::Yandex { code, .. } if *code == "inventory_partial") {
        MetrikaLandingIssue::Incomplete
    } else {
        MetrikaLandingIssue::Unavailable
    }
}

async fn failed(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    page: &Page,
    attempt: MetrikaLandingAttempt,
) -> Result<(), JobError> {
    guru_db::evaluation::record_metrika_landing_failure(
        &state.pool,
        project,
        user.id,
        page.product,
        &page.name,
        &json!(attempt),
    )
    .await
    .map_err(db)?;
    Ok(())
}

pub(super) fn report(page: &Page, zone: &str, fact: MetrikaLandingFact) -> Report {
    let object = format!("entry:{}", page.key);
    let mut dimensions = BTreeMap::new();
    dimensions.insert("entry_url".into(), fact.url.clone());
    dimensions.insert("visitors".into(), fact.visitors.to_string());
    if let Some(visits) = fact.target_visits {
        dimensions.insert("target_visits".into(), visits.to_string());
    }
    Report {
        file_name: format!("Яндекс Метрика · {}", page.name),
        report_type: ReportType::Perf,
        records: vec![Record {
            source_row: 1,
            campaign_id: object.clone(),
            campaign_name: page.name.clone(),
            group_id: String::new(),
            ad_id: String::new(),
            query: String::new(),
            condition_name: String::new(),
            date: None,
            product_id: page.product.map(|id| id.to_string()).unwrap_or_default(),
            metrics: BTreeMap::from([(Metric::Visits, Decimal::from(fact.visits))]),
            position: None,
            ctr: None,
            cells: Vec::new(),
            dimensions,
        }],
        meta: Meta {
            tool: Some(Tool::YandexMetrika),
            account_id: fact.counter_id.clone(),
            time_zone: zone.to_owned(),
            period_start: Some(fact.start),
            period_end: Some(fact.end),
            scope: if page.product.is_some() {
                MetaScope::Product
            } else {
                MetaScope::Company
            },
            product_id: page.product.map(|id| id.to_string()).unwrap_or_default(),
            object_id: object,
            attribution: "lastsign".into(),
            coverage: "entry_page".into(),
            confirmed: true,
            ..Default::default()
        },
        evidence: Evidence {
            metrika_landing: Some(fact),
            ..Default::default()
        },
        errors: Vec::new(),
        source_columns: Vec::new(),
        direct: None,
    }
}

pub(super) async fn save(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    page: &Page,
    report: &Report,
) -> Result<(), JobError> {
    let options = CommitOptions {
        source: "api",
        entry: None,
        entry_product: page.product,
        entry_tool: Some("yandex_metrika".into()),
        search_kind: None,
        mode: Mode::Update,
        revision_confirmed: false,
        placement_confirmed: false,
    };
    for _ in 0..3 {
        let known = guru_db::evaluation::load(&state.pool, user.id, project)
            .await
            .map_err(db)?;
        match commit_report(
            state,
            user.id,
            project,
            ledger_of(&known),
            report,
            None,
            &options,
        )
        .await
        {
            Ok(result) if result.failure.is_none() => return Ok(()),
            Ok(_) => return Err(JobError::fatal("invalid_metrika_page_import")),
            Err(ApiError::Busy(STALE_IMPORT)) => {}
            Err(error) => return Err(job_error(error)),
        }
    }
    Err(JobError::retry("concurrent_evaluation_import"))
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn import(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    account: &Account,
    query: MetrikaStatQuery<'_>,
    range: &Range,
    end: NaiveDate,
    now: DateTime<Utc>,
    zone: chrono_tz::Tz,
    fields: &Fields,
    existing_goals: Option<&BTreeSet<String>>,
) -> Result<(), JobError> {
    let start = NaiveDate::parse_from_str(&range.start, "%Y-%m-%d")
        .map_err(|_| JobError::fatal("invalid_evaluation_period"))?;
    let pages = pages(state, user, project, query.host, query.counter, fields)
        .await
        .map_err(job_error)?;
    if pages.is_empty() {
        return Ok(());
    }
    let read = |lag: Option<i64>| {
        lag.and_then(|lag| metrika_through(lag, now, zone))
            .filter(|&day| day >= end)
    };
    let yandex = &state.integrations.yandex;
    let grouped = with_token(state, account, |token| async move {
        yandex.metrika_landing_rows(&token, &query).await
    })
    .await;
    let attempt = |page: &Page, issue| MetrikaLandingAttempt {
        page_key: page.key.clone(),
        url: page.url.clone(),
        counter_id: query.counter.into(),
        start,
        end,
        checked_at: now,
        issue,
    };
    let (grouped, through) = match grouped {
        Ok(report) if read(report.data_lag).is_some() => {
            let through = read(report.data_lag).unwrap_or(end);
            (report, through)
        }
        other => {
            let issue = match other {
                Err(error) => read_issue(&error),
                Ok(_) => MetrikaLandingIssue::Incomplete,
            };
            for page in &pages {
                failed(state, user, project, page, attempt(page, issue)).await?;
            }
            return Ok(());
        }
    };
    let by_url = scope_rows(&grouped.rows);
    let observed_goals = if existing_goals.is_none() && pages.iter().any(|page| page.goal.is_some())
    {
        with_token(state, account, |token| async move {
            yandex.metrika_goals(&token, query.counter).await
        })
        .await
        .ok()
        .map(|goals| {
            goals
                .into_iter()
                .map(|goal| goal.id)
                .collect::<BTreeSet<_>>()
        })
    } else {
        None
    };
    let active = existing_goals.or(observed_goals.as_ref());
    let zone = zone.name();
    for page in &pages {
        let goal = page
            .goal
            .as_deref()
            .filter(|goal| active.is_some_and(|ids| ids.contains(*goal)));
        let rows = by_url.get(&page.url).map(Vec::as_slice).unwrap_or_default();
        let data: YandexResult<LandingTotals> = match rows {
            [] if grouped.contains_sensitive_data => Err(YandexError::InventoryPartial),
            [] => Ok(LandingTotals {
                visits: 0,
                visitors: 0,
                target_visits: goal.map(|_| 0),
                data_lag: grouped.data_lag,
            }),
            [row] if goal.is_none() => Ok(LandingTotals {
                visits: row.visits,
                visitors: row.visitors,
                target_visits: None,
                data_lag: grouped.data_lag,
            }),
            rows => {
                let urls: Vec<_> = rows.iter().map(|row| row.url.as_str()).collect();
                let query = MetrikaStatQuery { goal, ..query };
                let expected = rows
                    .iter()
                    .try_fold(0_u64, |sum, row| sum.checked_add(row.visits));
                let response = with_token(state, account, |token| {
                    let urls = &urls;
                    async move { yandex.metrika_landing_totals(&token, &query, urls).await }
                })
                .await;
                match response {
                    Ok(totals)
                        if expected == Some(totals.visits) && read(totals.data_lag).is_some() =>
                    {
                        Ok(totals)
                    }
                    Ok(_) => Err(YandexError::InventoryPartial),
                    Err(error) => {
                        failed(
                            state,
                            user,
                            project,
                            page,
                            attempt(page, read_issue(&error)),
                        )
                        .await?;
                        continue;
                    }
                }
            }
        };
        let Ok(total) = data else {
            failed(
                state,
                user,
                project,
                page,
                attempt(page, MetrikaLandingIssue::Incomplete),
            )
            .await?;
            continue;
        };
        let fact = MetrikaLandingFact {
            page_key: page.key.clone(),
            url: page.url.clone(),
            counter_id: query.counter.into(),
            goal_id: goal.map(str::to_owned),
            start,
            end,
            complete_through: through,
            checked_at: now,
            visits: total.visits,
            visitors: total.visitors,
            target_visits: total.target_visits,
        };
        save(state, user, project, page, &report(page, zone, fact)).await?;
    }
    Ok(())
}
