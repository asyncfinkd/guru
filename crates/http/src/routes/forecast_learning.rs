//! Gate 5 «Стратегия и прогнозирование» · Продукт/Услуга: «Цикл обучения» (docs/domain/02-gates-3-5.md «Цикл
//! обучения · Продукт/Услуга (live 2.3.526)»). «1. Фиксация до запуска» stores an immutable lock; «2. Журнал
//! исполнения» appends entries until the cycle is closed; «3–5» are computed from the journal once the period has
//! ended; «Закрыть цикл» stores the review, which feeds «6. База знаний» and the next forecast's priors.

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, NaiveDate, Utc};
use guru_db::forecast_learning as store;
use guru_domain::forecasting::Settings;
use guru_domain::forecasting_learning::{
    self as domain, Block, ClosedCycle, Forecast, JournalEntry, JournalInput, KnowledgeRow, Lock,
    LockContext, LockGoal, Refusal, Review,
};
use guru_domain::passport_metrics::{self as periods, PeriodLength, Range};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::forecasting::{product_goal, scope_key};
use crate::routes::goals::GoalMetric;
use crate::routes::product_strategy::require_product;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/forecast/products/{product_id}/learning",
            get(get_product_learning),
        )
        .route(
            "/projects/{id}/forecast/products/{product_id}/learning/lock",
            post(lock_product_forecast),
        )
        .route(
            "/projects/{id}/forecast/products/{product_id}/learning/{lock_id}/journal",
            post(add_learning_journal),
        )
        .route(
            "/projects/{id}/forecast/products/{product_id}/learning/{lock_id}/close",
            post(close_learning_cycle),
        )
}

/// «Канал не указан»: no campaign tool is ported, so every cycle has this channel.
pub const NO_CHANNEL: &str = "Канал не указан";
/// A product without a primary category.
pub const NO_CATEGORY: &str = "Без категории";

/// A journal entry as saved.
#[derive(Debug, Serialize, ToSchema)]
pub struct LearningJournalItem {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub entry: JournalEntry,
}

/// «Цикл закрыт DD.MM.YYYY. Что изменили: …».
#[derive(Debug, Serialize, ToSchema)]
pub struct LearningClosed {
    pub closed_at: DateTime<Utc>,
    pub changed: String,
}

/// A fixed forecast with its journal and review.
#[derive(Debug, Serialize, ToSchema)]
pub struct LearningLockView {
    pub id: Uuid,
    pub locked_at: DateTime<Utc>,
    pub lock: Lock,
    /// The content still matches its hash (else the integrity warning).
    pub intact: bool,
    /// The period has ended: the facts, «3–5» and «Закрыть цикл» are available.
    pub ended: bool,
    pub journal: Vec<LearningJournalItem>,
    /// «3–5. Разбор, обновление, решение»: stored when closed, else computed once the period has ended.
    pub review: Option<Review>,
    /// «Факт» per link in link order once there is a review (`null` → «Недостаточно данных»).
    pub facts: Option<Vec<Option<f64>>>,
    pub closed: Option<LearningClosed>,
}

/// The product goal as «1. Фиксация до запуска» reads it.
#[derive(Debug, Serialize, ToSchema)]
pub struct LearningGoalView {
    pub metric: Option<GoalMetric>,
    pub target: Option<f64>,
    /// A metric and a target.
    pub valid: bool,
}

/// «Цикл обучения» of one product.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductLearning {
    pub product_name: String,
    /// The forecast period when set («Период: Не определено» otherwise).
    pub period: Option<Range>,
    pub goal: LearningGoalView,
    /// Aladdin's column with the niche, channel, calibration and source weights.
    pub forecast: Forecast,
    /// Why «Зафиксировать прогноз до запуска» is disabled.
    pub block: Option<Block>,
    /// Newest first.
    pub locks: Vec<LearningLockView>,
    /// «6. База знаний» of the project.
    pub knowledge: Vec<KnowledgeRow>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LearningLockInput {
    /// «Моя гипотеза» as typed, in link order (budget, impressions, CTR %, site conversion %, sale conversion %,
    /// average check).
    pub hypotheses: [String; 6],
    /// «Что решили делать».
    #[serde(default)]
    pub decision_plan: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LearningCloseInput {
    /// «Что изменили в следующем цикле».
    #[serde(default)]
    pub changed: String,
}

const TEXT_MAX: usize = 2000;

/// «Звено» as legacy names it.
fn link_label(l: domain::Link) -> &'static str {
    match l {
        domain::Link::Budget => "Бюджет",
        domain::Link::Impressions => "Показы",
        domain::Link::Ctr => "CTR",
        domain::Link::SiteConversion => "Конверсия сайта (клик → заявка)",
        domain::Link::SaleConversion => "Конверсия в продажу (заявка → продажа)",
        domain::Link::AverageCheck => "Средний чек",
    }
}

/// A refusal as 422: `field` is its code, the message the legacy text.
fn refused(r: Refusal) -> ApiError {
    let message = match r {
        Refusal::NoGoal => "Нельзя зафиксировать прогноз без цели: укажите показатель и целевое значение в цели продукта.".into(),
        Refusal::NoPeriod => "Нельзя зафиксировать прогноз без точного периода.".into(),
        Refusal::Started => "Период прогноза уже начался: фиксация возможна только до запуска.".into(),
        Refusal::Value(l) => format!("Проверьте значение «{}».", link_label(l)),
        Refusal::RateOver(l) => format!("«{}» не может быть больше 100%.", link_label(l)),
        Refusal::Empty => "Недостаточно данных: нет ни гипотезы, ни прогноза Aladdin ни по одному звену.".into(),
        Refusal::Duplicate => "Такой прогноз уже зафиксирован.".into(),
        Refusal::JournalNumber => "Проверьте числа в журнале.".into(),
        Refusal::JournalDate => "Проверьте даты в журнале.".into(),
        Refusal::JournalEmpty => "Журнал: заполните хотя бы одно поле.".into(),
        Refusal::Closed => "Цикл закрыт: журнал не дополняется.".into(),
        Refusal::NotEnded => "Период прогноза ещё не закончился.".into(),
    };
    ApiError::validation(r.code(), message)
}

fn f(v: Option<rust_decimal::Decimal>) -> Option<f64> {
    v.and_then(|d| d.to_f64())
}

struct Model {
    product_name: String,
    timing_periods: Option<(Range, Range)>,
    forecast_period: Option<Range>,
    goal_valid: bool,
    goal: LockGoal,
    metric: Option<GoalMetric>,
    forecast: Forecast,
    locks: Vec<store::LockRow>,
    journal: Vec<store::JournalRow>,
    knowledge: Vec<KnowledgeRow>,
    today: NaiveDate,
}

fn parse_lock(row: &store::LockRow) -> ApiResult<Lock> {
    serde_json::from_value(row.lock.0.clone()).map_err(|e| ApiError::Internal(e.to_string()))
}

fn parse_review(row: &store::LockRow) -> ApiResult<Option<Review>> {
    row.review
        .as_ref()
        .map(|r| serde_json::from_value(r.0.clone()).map_err(|e| ApiError::Internal(e.to_string())))
        .transpose()
}

async fn model(state: &AppState, user: &CurrentUser, pid: Uuid, product: Uuid) -> ApiResult<Model> {
    let pool = &state.pool;
    let today = periods::control_day(Utc::now());
    let settings = guru_db::forecast_periods::get(pool, user.id, pid, &scope_key(Some(product)))
        .await?
        .map(|r| Settings {
            duration: PeriodLength::parse(&r.duration),
            change: r.change,
            custom: r.custom,
            plan_version_id: r.plan_version_id,
        })
        .unwrap_or_default();
    let (pg, evaluation, disabled) = tokio::try_join!(
        product_goal(state, user, pid, product),
        async { Ok::<_, ApiError>(guru_db::evaluation::load(pool, user.id, pid).await?) },
        super::marketing::disabled_for_project(state, user, pid),
    )?;
    let prepared = super::forecast_plan_context::prepare(
        state,
        user,
        pid,
        Some(product),
        &evaluation,
        &disabled,
        &settings,
    )
    .await?;
    let view = prepared.goal(pg.as_ref().map(|g| &g.fields), today);
    let budget = prepared.budget;
    let timing = prepared.timing;
    let products = guru_db::catalog::list_products(pool, user.id, pid).await?;
    let row = products
        .iter()
        .find(|p| p.id == product)
        .ok_or(ApiError::NotFound)?;
    let categories = guru_db::catalog::list_categories(pool, user.id, pid).await?;
    let niche = row
        .primary_category_id
        .and_then(|c| categories.iter().find(|x| x.id == c))
        .map_or_else(|| NO_CATEGORY.to_owned(), |c| c.name.clone());
    // «6. База знаний»: every closed cycle of the project.
    let closed = store::closed(pool, user.id, pid).await?;
    let mut cycles = Vec::new();
    for r in &closed {
        if let (Ok(lock), Ok(Some(review))) = (parse_lock(r), parse_review(r)) {
            cycles.push((lock, review, r.product_id));
        }
    }
    let knowledge = domain::knowledge(
        &cycles
            .iter()
            .map(|(lock, review, _)| ClosedCycle {
                niche: &lock.niche,
                channel: &lock.channel,
                review,
            })
            .collect::<Vec<_>>(),
    );
    let last = cycles
        .iter()
        .rev()
        .find(|(_, _, p)| *p == product)
        .map(|(_, r, _)| r.update.rates.clone());
    let forecast = domain::forecast(f(budget), last.as_ref(), &knowledge, &niche, NO_CHANNEL);
    let fields = pg.as_ref().map(|g| &g.fields);
    Ok(Model {
        product_name: row.name.clone(),
        forecast_period: timing.after.clone().filter(|_| timing.planned),
        timing_periods: timing
            .after
            .clone()
            .filter(|_| timing.planned)
            .and_then(|after| Some((timing.before.clone()?, after))),
        goal_valid: view.valid,
        goal: LockGoal {
            metric: view.metric,
            target: f(view.target),
            deadline: fields
                .and_then(|g| g.deadline)
                .map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or_default(),
            allowed_cost: f(fields.and_then(|g| g.allowed_cost)),
        },
        metric: view.metric.map(Into::into),
        forecast,
        locks: store::locks(pool, user.id, pid, product).await?,
        journal: store::journal(pool, user.id, pid, product).await?,
        knowledge,
        today,
    })
}

impl Model {
    fn context<'a>(&'a self, product: Uuid, today: &'a str) -> LockContext<'a> {
        LockContext {
            product_id: product,
            product_name: &self.product_name,
            goal_valid: self.goal_valid,
            goal: self.goal.clone(),
            periods: self.timing_periods.clone(),
            today,
            forecast: &self.forecast,
        }
    }

    fn entries(&self, lock: Uuid) -> Vec<JournalEntry> {
        self.journal
            .iter()
            .filter(|j| j.lock_id == lock)
            .filter_map(|j| serde_json::from_value(j.entry.0.clone()).ok())
            .collect()
    }

    fn ended(&self, lock: &Lock) -> bool {
        periods::date(&lock.period.end).is_some_and(|end| self.today > end)
    }
}

fn view(m: Model, product: Uuid) -> ApiResult<ProductLearning> {
    let today = m.today.format("%Y-%m-%d").to_string();
    let block = domain::block(&m.context(product, &today));
    let mut locks = Vec::new();
    for row in &m.locks {
        let lock = parse_lock(row)?;
        let ended = m.ended(&lock);
        let stored = parse_review(row)?;
        let review = match stored {
            Some(r) => Some(r),
            None if ended => Some(domain::review(&lock, &m.entries(row.id))),
            None => None,
        };
        let facts = review
            .as_ref()
            .map(|r| domain::Link::ALL.map(|l| r.fact.value(l)).to_vec());
        locks.push(LearningLockView {
            id: row.id,
            locked_at: row.locked_at,
            intact: lock.intact() && lock.content_hash == row.content_hash,
            ended,
            journal: m
                .journal
                .iter()
                .filter(|j| j.lock_id == row.id)
                .filter_map(|j| {
                    Some(LearningJournalItem {
                        id: j.id,
                        created_at: j.created_at,
                        entry: serde_json::from_value(j.entry.0.clone()).ok()?,
                    })
                })
                .collect(),
            review,
            facts,
            closed: row.closed_at.map(|closed_at| LearningClosed {
                closed_at,
                changed: row.changed.clone().unwrap_or_default(),
            }),
            lock,
        });
    }
    Ok(ProductLearning {
        product_name: m.product_name,
        period: m.forecast_period,
        goal: LearningGoalView {
            metric: m.metric,
            target: m.goal.target,
            valid: m.goal_valid,
        },
        forecast: m.forecast,
        block,
        locks,
        knowledge: m.knowledge,
    })
}

/// «Цикл обучения» of one product: the lock form, the fixed forecasts and the knowledge base.
#[utoipa::path(get, path = "/api/projects/{id}/forecast/products/{product_id}/learning", tag = "forecasting",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductLearning), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_learning(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<ProductLearning>> {
    require_product(&state, &user, id, product).await?;
    let m = model(&state, &user, id, product).await?;
    Ok(Json(view(m, product)?))
}

/// «Зафиксировать прогноз до запуска»: refusals are 422 with `field` = the refusal code (`no_goal`, `no_period`,
/// `started`, `value`, `rate_over`, `empty`, `duplicate`) and, for a value, `message` = the link.
#[utoipa::path(post, path = "/api/projects/{id}/forecast/products/{product_id}/learning/lock", tag = "forecasting",
    request_body = LearningLockInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = ProductLearning), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn lock_product_forecast(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product)): Path<(Uuid, Uuid)>,
    Json(input): Json<LearningLockInput>,
) -> ApiResult<Json<ProductLearning>> {
    require_product(&state, &user, id, product).await?;
    let plan: String = input.decision_plan.chars().take(TEXT_MAX).collect();
    let m = model(&state, &user, id, product).await?;
    let today = m.today.format("%Y-%m-%d").to_string();
    let existing: Vec<String> = m.locks.iter().map(|l| l.content_hash.clone()).collect();
    let lock = domain::build_lock(
        &m.context(product, &today),
        &input.hypotheses,
        &plan,
        &existing,
    )
    .map_err(refused)?;
    let (Some(start), Some(end)) = (
        periods::date(&lock.period.start),
        periods::date(&lock.period.end),
    ) else {
        return Err(refused(Refusal::NoPeriod));
    };
    let json = serde_json::to_value(&lock).map_err(|e| ApiError::Internal(e.to_string()))?;
    let stored = store::insert_lock(
        &state.pool,
        id,
        &store::NewLock {
            product_id: product,
            content_hash: &lock.content_hash,
            period_start: start,
            period_end: end,
            lock: &json,
        },
    )
    .await?;
    if stored.is_none() {
        return Err(refused(Refusal::Duplicate));
    }
    let m = model(&state, &user, id, product).await?;
    Ok(Json(view(m, product)?))
}

async fn lock_row(
    state: &AppState,
    user: &CurrentUser,
    id: Uuid,
    product: Uuid,
    lock_id: Uuid,
) -> ApiResult<(Model, Lock, bool)> {
    let m = model(state, user, id, product).await?;
    let row = m
        .locks
        .iter()
        .find(|l| l.id == lock_id)
        .ok_or(ApiError::NotFound)?;
    let lock = parse_lock(row)?;
    let closed = row.closed_at.is_some();
    Ok((m, lock, closed))
}

/// «Добавить запись» to «2. Журнал исполнения»: refusals are 422 with `field` = `journal_number`, `journal_date`,
/// `journal_empty` or `closed`.
#[utoipa::path(post, path = "/api/projects/{id}/forecast/products/{product_id}/learning/{lock_id}/journal", tag = "forecasting",
    request_body = JournalInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("lock_id" = Uuid, Path)),
    responses((status = 200, body = ProductLearning), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_learning_journal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product, lock_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<JournalInput>,
) -> ApiResult<Json<ProductLearning>> {
    require_product(&state, &user, id, product).await?;
    let (_, _, closed) = lock_row(&state, &user, id, product, lock_id).await?;
    if closed {
        return Err(refused(Refusal::Closed));
    }
    let entry = domain::journal_entry(&input).map_err(refused)?;
    let json = serde_json::to_value(&entry).map_err(|e| ApiError::Internal(e.to_string()))?;
    store::append(&state.pool, lock_id, &json).await?;
    let m = model(&state, &user, id, product).await?;
    Ok(Json(view(m, product)?))
}

/// «Закрыть цикл и сохранить в базу знаний»: only after the period has ended; refusals are 422 with `field` =
/// `not_ended` or `closed`.
#[utoipa::path(post, path = "/api/projects/{id}/forecast/products/{product_id}/learning/{lock_id}/close", tag = "forecasting",
    request_body = LearningCloseInput,
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path), ("lock_id" = Uuid, Path)),
    responses((status = 200, body = ProductLearning), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn close_learning_cycle(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product, lock_id)): Path<(Uuid, Uuid, Uuid)>,
    Json(input): Json<LearningCloseInput>,
) -> ApiResult<Json<ProductLearning>> {
    require_product(&state, &user, id, product).await?;
    let (m, lock, closed) = lock_row(&state, &user, id, product, lock_id).await?;
    if closed {
        return Err(ApiError::validation("closed", "Цикл уже закрыт."));
    }
    if !m.ended(&lock) {
        return Err(refused(Refusal::NotEnded));
    }
    let review = domain::review(&lock, &m.entries(lock_id));
    let json = serde_json::to_value(&review).map_err(|e| ApiError::Internal(e.to_string()))?;
    let changed: String = input.changed.trim().chars().take(TEXT_MAX).collect();
    if !store::close(&state.pool, lock_id, &changed, &json).await? {
        return Err(ApiError::validation("closed", "Цикл уже закрыт."));
    }
    let m = model(&state, &user, id, product).await?;
    Ok(Json(view(m, product)?))
}
