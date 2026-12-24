//! Gate 3 «Реализация» → «Платные инструменты продукта» → «Яндекс Директ / Поиск · Продукт/Услуга»: the product's
//! Search campaign built from its Gate 1 JTBD phrases — group forecasts, phrase cost statuses, budget risk,
//! conversion scenarios, group readiness, the launch summary and control plan, the launch checklist, the weekly
//! budget and target CPA, the campaign status and the approved-plan proposal.
//! docs/domain/02-gates-3-5.md «Яндекс Директ / Поиск · Продукт/Услуга (live 2.3.526)».

use std::collections::{BTreeSet, HashMap, HashSet};

use chrono::{Duration, NaiveDate};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Phrases a group may hold («Не более 200 фраз в группе»).
pub const MAX_PHRASES: usize = 200;
/// Ads of a group («До 3 отдельных объявлений»).
pub const MAX_ADS: usize = 3;
/// «Заголовок (≤ 56)», «Доп. заголовок (≤ 30)», «Текст (≤ 81)».
pub const AD_TITLE_MAX: usize = 56;
pub const AD_EXTRA_TITLE_MAX: usize = 30;
pub const AD_TEXT_MAX: usize = 81;
/// Callouts: at least 4 filled, at most 50 rows, ≤ 25 characters each, ≤ 66 characters together.
pub const CALLOUT_MIN: usize = 4;
pub const CALLOUT_MAX: usize = 50;
pub const CALLOUT_LENGTH: usize = 25;
pub const CALLOUT_TOTAL_LENGTH: usize = 66;
/// Sitelinks of a group: up to 8, «Заголовок (≤ 30)», «Описание (≤ 60)».
pub const SITELINK_MAX: usize = 8;
pub const SITELINK_TITLE_MAX: usize = 30;
pub const SITELINK_DESCRIPTION_MAX: usize = 60;
/// Free texts (minus phrases, targeting, UTM template, plan context).
pub const TEXT_MAX: usize = 10_000;
/// Every phrase metric is monthly: the forecast basis is 30 days.
pub const BASIS_DAYS: i64 = 30;
/// Weekly leads the automatic strategy needs («Цель 10/неделю»).
pub const WEEKLY_GOAL: f64 = 10.0;
/// Monthly → weekly.
pub const WEEKS_PER_MONTH: f64 = 4.33;
/// The base scenario's conversion, used as the forecast CVR.
pub const BASE_CVR: f64 = 5.0;
/// The cautious conversion of the optimisation estimate.
const CAUTIOUS_RATE: f64 = 0.03;
/// Budget below the technical minimum: under 300 ₽ for 30 days or under 50 ₽ a day.
const MIN_BUDGET: f64 = 300.0;
const MIN_DAILY_BUDGET: f64 = 50.0;
/// The default plan context.
pub const DEFAULT_TIME_ZONE: &str = "Europe/Moscow";
pub const DEFAULT_CONVERSION_DEFINITION: &str = "Конверсии";
/// «Часовой пояс IANA» options, in the order live lists them after the chosen one.
pub const TIME_ZONES: [&str; 14] = [
    "Europe/Kaliningrad",
    "Europe/Moscow",
    "Europe/Samara",
    "Asia/Yekaterinburg",
    "Asia/Omsk",
    "Asia/Novosibirsk",
    "Asia/Krasnoyarsk",
    "Asia/Irkutsk",
    "Asia/Yakutsk",
    "Asia/Vladivostok",
    "Asia/Magadan",
    "Asia/Kamchatka",
    "Asia/Almaty",
    "Europe/Minsk",
];
/// «Уровень кампании»: 16 checklist items.
pub const CAMPAIGN_LAUNCH_ITEMS: usize = 16;
/// «Уровень группы N»: 9 checklist items per fixed group.
pub const GROUP_LAUNCH_ITEMS: usize = 9;
/// «Уровень объявления»: the original item numbers kept (12 and 13 live in the group's item 7).
pub const AD_LAUNCH_ITEMS: [usize; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 14];

fn round_to(value: f64, digits: i32) -> f64 {
    let f = 10f64.powi(digits);
    (value * f).round() / f
}

/// `g4sbV392Metric`: a phrase metric as a non-negative number; empty or malformed → none.
pub fn metric(raw: &str) -> Option<f64> {
    let t: String = raw.trim().chars().filter(|c| !c.is_whitespace()).collect();
    if t.is_empty() {
        return None;
    }
    let t: String = t
        .replacen(',', ".", 1)
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    let body = t.strip_prefix('-').unwrap_or(&t);
    // `-?(\d+(\.\d*)?|\.\d+)`.
    let digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
    let valid = match body.split_once('.') {
        Some(("", frac)) => !frac.is_empty() && digits(frac),
        Some((int, frac)) => digits(int) && digits(frac),
        None => !body.is_empty() && digits(body),
    };
    if !valid {
        return None;
    }
    t.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0)
}

/// One phrase of a group with its monthly Gate 1 metrics.
#[derive(Debug, Clone, PartialEq)]
pub struct Phrase {
    /// The normalized phrase (identity).
    pub key: String,
    pub text: String,
    /// «Объём показов/мес».
    pub impressions: Option<f64>,
    /// «Переходы/мес».
    pub clicks: Option<f64>,
    /// «Примерный бюджет, руб.».
    pub budget: Option<f64>,
}

fn unique(phrases: &[Phrase]) -> Vec<&Phrase> {
    let mut seen = HashSet::new();
    phrases
        .iter()
        .filter(|p| !p.key.is_empty() && seen.insert(p.key.as_str()))
        .collect()
}

/// How many phrases have each metric.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchCoverage)]
pub struct Coverage {
    pub impressions: u32,
    pub clicks: u32,
    pub budget: u32,
}

/// A group's forecast for 30 days (`g4sbV128Forecast`).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchForecast)]
pub struct Forecast {
    /// Unique phrases.
    pub count: u32,
    /// Sum of the known impressions, rounded.
    pub impressions: Option<f64>,
    pub clicks: Option<f64>,
    /// Sum of the known budgets, to the kopeck.
    pub budget: Option<f64>,
    pub coverage: Coverage,
}

/// «Прогноз группы»: each metric sums the phrases where it is known; an empty cell is not a zero.
pub fn forecast(phrases: &[Phrase]) -> Forecast {
    let rows = unique(phrases);
    let sum = |f: fn(&Phrase) -> Option<f64>| -> (Option<f64>, u32) {
        let known: Vec<f64> = rows.iter().filter_map(|p| f(p)).collect();
        let n = known.len() as u32;
        ((!known.is_empty()).then(|| known.iter().sum()), n)
    };
    let (impressions, ci) = sum(|p| p.impressions);
    let (clicks, cc) = sum(|p| p.clicks);
    let (budget, cb) = sum(|p| p.budget);
    Forecast {
        count: rows.len() as u32,
        impressions: impressions.map(f64::round),
        clicks,
        budget: budget.map(|b| round_to(b, 2)),
        coverage: Coverage {
            impressions: ci,
            clicks: cc,
            budget: cb,
        },
    }
}

/// The average CPC of a forecast: budget ÷ clicks.
pub fn group_cpc(f: &Forecast) -> Option<f64> {
    match (f.clicks, f.budget) {
        (Some(c), Some(b)) if c > 0.0 => Some(b / c),
        _ => None,
    }
}

/// A phrase's cost status against its group (`G4_V392_COST_STATUS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchCostStatus)]
pub enum CostStatus {
    /// «Переплата» — index ≥ 1.5: «минус-слова или лимит ставки».
    Overpay,
    /// «Норма» — 0.5 ≤ index < 1.5.
    Normal,
    /// «Недобор» — index < 0.5 with at least 3 clicks: «поднять ставку/охват».
    Under,
    /// «Низкий охват» — index < 0.5 with fewer clicks.
    LowReach,
    /// «Нулевой спрос» — no impressions: «заменить формулировку».
    Zero,
    /// «—» — not enough data.
    Missing,
}

/// The cost of one phrase (`g4sbV392PhraseCost`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchPhraseCost)]
pub struct PhraseCost {
    pub cpc: Option<f64>,
    /// The phrase CPC ÷ the group CPC.
    pub index: Option<f64>,
    pub status: CostStatus,
}

/// «Индекс» and «Статус» of a phrase: its CPC (budget ÷ clicks) against the group's.
pub fn phrase_cost(p: &Phrase, group_cpc: Option<f64>) -> PhraseCost {
    let cpc = match (p.clicks, p.budget) {
        (Some(c), Some(b)) if c > 0.0 => Some(b / c),
        _ => None,
    };
    let zero = p.impressions == Some(0.0);
    let index = match (cpc, group_cpc) {
        (Some(c), Some(g)) if !zero && g > 0.0 => Some(c / g),
        _ => None,
    };
    let status = if zero {
        CostStatus::Zero
    } else {
        match index {
            Some(i) if i >= 1.5 => CostStatus::Overpay,
            Some(i) if i >= 0.5 => CostStatus::Normal,
            Some(_) if p.clicks.unwrap_or(0.0) >= 3.0 => CostStatus::Under,
            Some(_) => CostStatus::LowReach,
            None => CostStatus::Missing,
        }
    };
    PhraseCost { cpc, index, status }
}

/// «Бюджет в зоне риска»: the overpaid phrases of a group (`g4sbV395BudgetRisk`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchRisk)]
pub struct Risk {
    pub budget: f64,
    /// Percent of the group budget.
    pub share: f64,
    pub count: u32,
    /// Overpaid phrases with ≤ 3 clicks (a noisy index).
    pub low_click_count: u32,
}

/// None without a group CPC or budget.
pub fn budget_risk(phrases: &[Phrase]) -> Option<Risk> {
    let rows: Vec<Phrase> = unique(phrases).into_iter().cloned().collect();
    let f = forecast(&rows);
    let cpc = group_cpc(&f).filter(|c| *c > 0.0)?;
    let total = f.budget?;
    let overpaid: Vec<&Phrase> = rows
        .iter()
        .filter(|p| phrase_cost(p, Some(cpc)).status == CostStatus::Overpay)
        .collect();
    let budget = round_to(overpaid.iter().filter_map(|p| p.budget).sum(), 2);
    Some(Risk {
        budget,
        share: budget / total * 100.0,
        count: overpaid.len() as u32,
        low_click_count: overpaid
            .iter()
            .filter(|p| p.clicks.unwrap_or(0.0) <= 3.0)
            .count() as u32,
    })
}

/// The three conversion hypotheses.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchScenarioKey)]
pub enum Scenario {
    /// «Осторожный» 3 %.
    Cautious,
    /// «Базовый» 5 %.
    #[default]
    Base,
    /// «Оптимистичный» 8 %.
    Optimistic,
}

impl Scenario {
    pub const ALL: [Scenario; 3] = [Scenario::Cautious, Scenario::Base, Scenario::Optimistic];

    pub fn rate(self) -> f64 {
        match self {
            Scenario::Cautious => 3.0,
            Scenario::Base => 5.0,
            Scenario::Optimistic => 8.0,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Scenario::Cautious => "cautious",
            Scenario::Base => "base",
            Scenario::Optimistic => "optimistic",
        }
    }

    pub fn parse(key: &str) -> Option<Scenario> {
        Scenario::ALL.into_iter().find(|s| s.key() == key)
    }
}

/// How a scenario's CPA compares with the allowed CPA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchCpaComparison)]
pub enum CpaComparison {
    /// «не указан».
    NotSpecified,
    /// «недостаточно данных».
    Insufficient,
    /// «в пределах допустимого».
    Within,
    /// «выше допустимого».
    Above,
}

/// One conversion scenario: leads = clicks × rate; CPA = budget ÷ leads.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchScenario)]
pub struct ScenarioValue {
    pub scenario: Scenario,
    /// Percent.
    pub rate: f64,
    pub conversions: Option<f64>,
    pub cpa: Option<f64>,
    pub comparison: CpaComparison,
}

/// `g4sbV140ConversionScenarios` (the comparison needs the allowed CPA, see [`assess`]).
pub fn scenarios(clicks: Option<f64>, budget: Option<f64>) -> [ScenarioValue; 3] {
    Scenario::ALL.map(|s| {
        let conversions = clicks.map(|c| c * s.rate() / 100.0);
        let cpa = match (budget, conversions) {
            (Some(b), Some(c)) if c > 0.0 => Some(b / c),
            _ => None,
        };
        ScenarioValue {
            scenario: s,
            rate: s.rate(),
            conversions,
            cpa,
            comparison: CpaComparison::NotSpecified,
        }
    })
}

/// A status of a forecast row (`g4sbV140Status`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchRowStatus)]
pub enum RowStatus {
    /// «Ошибка данных».
    Error,
    /// «Нет данных».
    Missing,
    /// «Справочно».
    Reference,
    /// «Требует внимания».
    Attention,
    /// «Достаточно для стратегии».
    Enough,
    /// «В пределах лимита».
    Limit,
    /// «Ниже технического минимума».
    Below,
    /// «Превышен лимит».
    Exceeded,
    /// «Не указан».
    NotSpecified,
    /// «В пределах допустимого».
    CpaWithin,
    /// «Прогноз превышает допустимый CPA».
    CpaExceeded,
    /// «Недостаточно поискового спроса».
    InsufficientDemand,
}

/// The status pill of «4. Прогноз группы».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchForecastOverall)]
pub enum Overall {
    /// «Не готово».
    NotReady,
    /// «Не начато».
    NotStarted,
    /// «Готово к тесту».
    ReadyToTest,
    /// «Готово к запуску».
    ReadyToLaunch,
}

/// A data error of a group forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchForecastError)]
pub enum ForecastError {
    /// «Количество кликов не может превышать количество показов».
    ClicksOverImpressions,
    /// «Желаемое количество заявок не может быть отрицательным».
    NegativeDesiredLeads,
}

/// «Сценарии заявок и CPA» summary line.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = SearchCpaSummary)]
pub enum CpaSummary {
    /// «Допустимый CPA пока не рассчитан».
    NotCalculated,
    /// «Недостаточно данных для сравнения CPA.»
    NoData,
    /// «Ни один сценарий не укладывается…» / «Все сценарии…» / «N из M сценариев…».
    Compared {
        within: u32,
        total: u32,
        allowed: f64,
        minimum: f64,
    },
}

/// «Бюджет под желаемый результат» detail.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = SearchDesiredDetail)]
pub enum DesiredDetail {
    /// «Укажите желаемое количество заявок».
    NoLeads,
    /// «Недостаточно данных о прогнозе кликов».
    NoClicks,
    /// «Недостаточно данных для расчёта прогнозного CPA».
    NoCpa,
    /// «Недостаточно поискового спроса: доступно N кликов, требуется M.»
    InsufficientDemand { clicks: f64, required: f64 },
    /// «Для получения N заявок по … сценарию потребуется примерно X ₽ на 30 дней. Доступно …, требуется ….»
    Enough {
        leads: f64,
        scenario: Scenario,
        budget: f64,
        clicks: f64,
        required: f64,
    },
}

/// «4. Прогноз группы» (`g4sbV140ForecastAssessment`) over 30 days.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchAssessment)]
pub struct Assessment {
    pub forecast: Forecast,
    pub impressions_status: RowStatus,
    pub clicks_status: RowStatus,
    pub budget_status: RowStatus,
    pub budget_below_minimum: bool,
    pub risk: Option<Risk>,
    pub risk_status: RowStatus,
    pub average_cpc: Option<f64>,
    pub average_cpc_status: RowStatus,
    pub scenarios: Vec<ScenarioValue>,
    /// The allowed CPA from the product's unit economics.
    pub allowed_cpa: Option<f64>,
    pub cpa_status: RowStatus,
    pub cpa_summary: CpaSummary,
    pub desired_scenario: Scenario,
    pub required_clicks: Option<f64>,
    pub required_budget: Option<f64>,
    pub desired_status: RowStatus,
    pub desired_detail: DesiredDetail,
    pub phrase_count: u32,
    pub phrase_status: RowStatus,
    pub errors: Vec<ForecastError>,
    pub phrase_limit_exceeded: bool,
    pub overall: Overall,
}

/// What a group forecast is assessed with.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AssessInput {
    /// The campaign strategy (live never sets it on the product card, so it is always none).
    pub strategy_set: bool,
    pub allowed_cpa: Option<f64>,
    /// «Желаемое количество заявок за 30 дней».
    pub desired_leads: Option<f64>,
    pub desired_scenario: Scenario,
}

/// docs «Прогноз группы»: the eight rows, their statuses and the overall pill.
pub fn assess(phrases: &[Phrase], input: AssessInput) -> Assessment {
    let f = forecast(phrases);
    let phrase_count = f.count;
    let days = BASIS_DAYS as f64;
    let mut errors = Vec::new();
    if let (Some(i), Some(c)) = (f.impressions, f.clicks)
        && c > i
    {
        errors.push(ForecastError::ClicksOverImpressions);
    }
    if input.desired_leads.is_some_and(|d| d < 0.0) {
        errors.push(ForecastError::NegativeDesiredLeads);
    }
    let clicks_error = errors.contains(&ForecastError::ClicksOverImpressions);
    let impressions_status = if clicks_error {
        RowStatus::Error
    } else if f.impressions.is_some() {
        RowStatus::Reference
    } else {
        RowStatus::Missing
    };
    let clicks_status = if clicks_error {
        RowStatus::Error
    } else if f.clicks.is_some() {
        RowStatus::Reference
    } else {
        RowStatus::Missing
    };
    let (budget_status, budget_below_minimum) = match f.budget {
        Some(b) if b < MIN_BUDGET || b / days < MIN_DAILY_BUDGET => (RowStatus::Below, true),
        Some(_) => (RowStatus::Limit, false),
        None => (RowStatus::Missing, false),
    };
    let risk = budget_risk(phrases);
    let risk_status = match risk {
        Some(r) if r.count > 0 => RowStatus::Attention,
        Some(_) => RowStatus::Reference,
        None => RowStatus::Missing,
    };
    let average_cpc = group_cpc(&f);
    let average_cpc_status = if average_cpc.is_some() {
        RowStatus::Reference
    } else {
        RowStatus::Missing
    };
    let mut values = scenarios(f.clicks, f.budget);
    let allowed = input.allowed_cpa.filter(|a| *a > 0.0);
    for s in &mut values {
        s.comparison = match (allowed, s.cpa) {
            (None, _) => CpaComparison::NotSpecified,
            (Some(_), None) => CpaComparison::Insufficient,
            (Some(a), Some(c)) if c <= a => CpaComparison::Within,
            (Some(_), Some(_)) => CpaComparison::Above,
        };
    }
    let cpa_status = match allowed {
        None => RowStatus::NotSpecified,
        Some(_) if values.iter().any(|s| s.cpa.is_none()) => RowStatus::Missing,
        Some(a) if values.iter().all(|s| s.cpa.is_some_and(|c| c <= a)) => RowStatus::CpaWithin,
        Some(_) => RowStatus::CpaExceeded,
    };
    let available: Vec<f64> = values.iter().filter_map(|s| s.cpa).collect();
    let cpa_summary = match allowed {
        None => CpaSummary::NotCalculated,
        Some(_) if available.is_empty() => CpaSummary::NoData,
        Some(a) => CpaSummary::Compared {
            within: available.iter().filter(|c| **c <= a).count() as u32,
            total: available.len() as u32,
            allowed: a,
            minimum: available.iter().copied().fold(f64::INFINITY, f64::min),
        },
    };
    let selected = values
        .iter()
        .find(|s| s.scenario == input.desired_scenario)
        .copied()
        .unwrap_or(values[1]);
    let required_clicks = input
        .desired_leads
        .filter(|d| *d >= 0.0)
        .map(|d| d / (selected.rate / 100.0));
    let demand_sufficient = matches!((required_clicks, f.clicks), (Some(r), Some(c)) if c >= r);
    let required_budget = match (demand_sufficient, selected.cpa, input.desired_leads) {
        (true, Some(cpa), Some(d)) => Some(cpa * d),
        _ => None,
    };
    let desired_detail = match (input.desired_leads, f.clicks, selected.cpa) {
        (None, _, _) => DesiredDetail::NoLeads,
        (Some(_), None, _) => DesiredDetail::NoClicks,
        (Some(_), Some(_), None) => DesiredDetail::NoCpa,
        (Some(d), Some(c), Some(_)) => match (demand_sufficient, required_budget) {
            (true, Some(b)) => DesiredDetail::Enough {
                leads: d,
                scenario: selected.scenario,
                budget: b,
                clicks: c,
                required: required_clicks.unwrap_or(0.0),
            },
            _ => DesiredDetail::InsufficientDemand {
                clicks: c,
                required: required_clicks.unwrap_or(0.0),
            },
        },
    };
    let desired_status = if errors.contains(&ForecastError::NegativeDesiredLeads) {
        RowStatus::Error
    } else {
        match desired_detail {
            DesiredDetail::NoLeads | DesiredDetail::NoClicks | DesiredDetail::NoCpa => {
                RowStatus::Missing
            }
            DesiredDetail::InsufficientDemand { .. } => RowStatus::InsufficientDemand,
            DesiredDetail::Enough { .. } => RowStatus::Reference,
        }
    };
    let phrase_status = match phrase_count as usize {
        0 => RowStatus::Missing,
        n if n <= MAX_PHRASES => RowStatus::Limit,
        _ => RowStatus::Exceeded,
    };
    let phrase_limit_exceeded = phrase_count as usize > MAX_PHRASES;
    let mandatory_missing = !input.strategy_set
        || f.impressions.is_none()
        || f.clicks.is_none()
        || f.budget.is_none()
        || phrase_count == 0;
    let attention = [
        impressions_status,
        clicks_status,
        budget_status,
        average_cpc_status,
        cpa_status,
        desired_status,
        phrase_status,
    ]
    .iter()
    .any(|s| {
        matches!(
            s,
            RowStatus::Attention | RowStatus::CpaExceeded | RowStatus::InsufficientDemand
        )
    });
    let overall = if !errors.is_empty() || phrase_limit_exceeded || budget_below_minimum {
        Overall::NotReady
    } else if mandatory_missing {
        Overall::NotStarted
    } else if attention {
        Overall::ReadyToTest
    } else {
        Overall::ReadyToLaunch
    };
    Assessment {
        forecast: f,
        impressions_status,
        clicks_status,
        budget_status,
        budget_below_minimum,
        risk,
        risk_status,
        average_cpc,
        average_cpc_status,
        scenarios: values.to_vec(),
        allowed_cpa: allowed,
        cpa_status,
        cpa_summary,
        desired_scenario: selected.scenario,
        required_clicks,
        required_budget,
        desired_status,
        desired_detail,
        phrase_count,
        phrase_status,
        errors,
        phrase_limit_exceeded,
        overall,
    }
}

/// One ad of a group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchAd)]
pub struct Ad {
    /// «Заголовок (≤ 56)».
    pub title: String,
    /// «Доп. заголовок (≤ 30)».
    pub extra_title: String,
    /// «Текст (≤ 81)».
    pub text: String,
}

impl Ad {
    /// A pair a combinatorial ad can use: a title and a text.
    pub fn complete(&self) -> bool {
        !self.title.trim().is_empty() && !self.text.trim().is_empty()
    }

    /// Counted on the group card («N объявлений»): a title or a text.
    pub fn counted(&self) -> bool {
        !self.title.trim().is_empty() || !self.text.trim().is_empty()
    }

    fn any(&self) -> bool {
        [&self.title, &self.extra_title, &self.text]
            .iter()
            .any(|v| !v.trim().is_empty())
    }
}

/// One sitelink of a group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchSitelink)]
pub struct Sitelink {
    pub title: String,
    pub description: String,
    pub url: String,
}

/// Total length of the filled callouts (`g4GroupCalloutTotalLength`).
pub fn callout_length(callouts: &[String]) -> usize {
    callouts
        .iter()
        .filter(|c| !c.trim().is_empty())
        .map(|c| c.chars().count())
        .sum()
}

/// Filled callouts.
pub fn callout_count(callouts: &[String]) -> usize {
    callouts.iter().filter(|c| !c.trim().is_empty()).count()
}

/// What a group still lacks for «Зафиксировать группу».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = SearchMissing)]
pub enum Missing {
    /// «ключевых фраз (0 из 1)».
    Phrases,
    /// «минус-фраз».
    Minus,
    /// «объявлений (N из 2)».
    Ads { count: u32 },
    /// «уточнений (N из 4)».
    Callouts { count: u32 },
    /// «сократить уточнения (N из 66 символов)».
    CalloutLength { length: u32 },
}

/// A group as the rules read it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Group {
    pub phrases: Vec<Phrase>,
    pub minus: String,
    pub ads: Vec<Ad>,
    pub callouts: Vec<String>,
}

/// `g4sbGroupSaveReadiness`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchReadiness)]
pub struct Readiness {
    pub ready: bool,
    pub missing: Vec<Missing>,
    pub phrases: u32,
    pub complete_ads: u32,
    pub callouts_ready: bool,
    pub callout_length: u32,
    pub filled_callouts: u32,
}

/// docs «Фиксация группы»: a phrase, minus phrases, two complete ads, four callouts within 66 characters.
pub fn save_readiness(g: &Group) -> Readiness {
    let phrases = g
        .phrases
        .iter()
        .filter(|p| !p.text.trim().is_empty())
        .count() as u32;
    let complete_ads = g.ads.iter().filter(|a| a.complete()).count() as u32;
    let filled = callout_count(&g.callouts) as u32;
    let length = callout_length(&g.callouts) as u32;
    let mut missing = Vec::new();
    if phrases == 0 {
        missing.push(Missing::Phrases);
    }
    if g.minus.trim().is_empty() {
        missing.push(Missing::Minus);
    }
    if complete_ads < 2 {
        missing.push(Missing::Ads {
            count: complete_ads,
        });
    }
    if (filled as usize) < CALLOUT_MIN {
        missing.push(Missing::Callouts { count: filled });
    }
    if length as usize > CALLOUT_TOTAL_LENGTH {
        missing.push(Missing::CalloutLength { length });
    }
    Readiness {
        ready: missing.is_empty(),
        missing,
        phrases,
        complete_ads,
        callouts_ready: filled as usize >= CALLOUT_MIN && length as usize <= CALLOUT_TOTAL_LENGTH,
        callout_length: length,
        filled_callouts: filled,
    }
}

/// «Зафиксировать группу» is allowed: ready and no forecast error nor over 200 phrases.
pub fn can_fix(g: &Group, a: &Assessment) -> bool {
    save_readiness(g).ready && a.errors.is_empty() && !a.phrase_limit_exceeded
}

/// A group card's status (`g4sbGroupReadiness`): name, JTBD, phrases, the three forecast values and an ad title.
pub fn group_status(g: &Group) -> crate::gate0::BlockStatus {
    use crate::gate0::BlockStatus;
    let f = forecast(&g.phrases);
    // The name and the JTBD are always set: a group is created inside its JTBD and named after it.
    let filled = 2
        + usize::from(!g.phrases.is_empty())
        + usize::from(f.impressions.is_some())
        + usize::from(f.clicks.is_some())
        + usize::from(f.budget.is_some());
    let has_ad = g.ads.iter().any(|a| !a.title.trim().is_empty());
    if filled == 6 && has_ad {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// A group with content: a group exists, so this is only about an editing group of a JTBD.
pub fn has_work(g: &Group) -> bool {
    !g.phrases.is_empty()
        || !g.minus.trim().is_empty()
        || g.ads.iter().any(Ad::any)
        || g.callouts.iter().any(|c| !c.trim().is_empty())
}

/// The JTBD pill (`g4sbV166JtbdReadiness`) over its groups: `(fixed, group)`.
pub fn jtbd_status(groups: &[(bool, &Group)]) -> crate::gate0::BlockStatus {
    use crate::gate0::BlockStatus;
    let fixed: Vec<&Group> = groups.iter().filter(|(f, _)| *f).map(|(_, g)| *g).collect();
    let working = groups.iter().any(|(f, g)| !*f && has_work(g));
    if !fixed.is_empty() && !working {
        if fixed.iter().all(|g| save_readiness(g).ready) {
            BlockStatus::Ready
        } else {
            BlockStatus::InProgress
        }
    } else if !fixed.is_empty() || working {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    }
}

/// Phrases held by more than one group: each key counts once per extra group (`g4sbV407SavedDuplicateCount`).
pub fn duplicate_count<'a>(groups: impl IntoIterator<Item = &'a [Phrase]>) -> u32 {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut duplicates = 0;
    for phrases in groups {
        let own: BTreeSet<&str> = phrases.iter().map(|p| p.key.as_str()).collect();
        for key in own {
            if !seen.insert(key) {
                duplicates += 1;
            }
        }
    }
    duplicates
}

/// Weekly leads per scenario.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchWeekly)]
pub struct Weekly {
    pub cautious: f64,
    pub base: f64,
    pub optimistic: f64,
}

impl Weekly {
    pub fn get(&self, s: Scenario) -> f64 {
        match s {
            Scenario::Cautious => self.cautious,
            Scenario::Base => self.base,
            Scenario::Optimistic => self.optimistic,
        }
    }
}

/// A recommendation of the launch summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = SearchRecommendation)]
pub enum Recommendation {
    /// «Проверить минус-слова и ставки в переплаченных фразах перед запуском».
    Risk,
    /// «Цель по заявкам не достигается при базовом сценарии…».
    Goal,
    /// «N групп(ы) с менее чем 2 объявлениями…».
    Ads { count: u32 },
    /// «N групп(ы) без уточнений».
    Callouts { count: u32 },
    /// «Есть неразрешённые дубли фраз между группами…».
    Duplicates,
}

/// «Итоговая сводка перед запуском» over the fixed groups (`g4sbV405LaunchSummaryData`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchSummary)]
pub struct Summary {
    pub groups: u32,
    /// Sum of the known group budgets (30 days).
    pub budget: f64,
    pub budget_known: u32,
    pub clicks_known: u32,
    pub risk_budget: f64,
    pub risk_count: u32,
    pub risk_known: u32,
    pub risk_share: Option<f64>,
    pub weekly: Weekly,
    pub ads_ready: u32,
    pub callouts_ready: u32,
    pub no_callouts: u32,
    pub less_than_two_ads: u32,
    pub duplicate_count: u32,
    pub has_complete_clicks: bool,
    pub has_complete_risk: bool,
    pub recommendations: Vec<Recommendation>,
}

/// docs «Итоговая сводка перед запуском»: weekly leads = monthly leads ÷ 4.33.
pub fn summary(fixed: &[&Group], duplicate_count: u32) -> Summary {
    let mut s = Summary {
        groups: fixed.len() as u32,
        budget: 0.0,
        budget_known: 0,
        clicks_known: 0,
        risk_budget: 0.0,
        risk_count: 0,
        risk_known: 0,
        risk_share: None,
        weekly: Weekly::default(),
        ads_ready: 0,
        callouts_ready: 0,
        no_callouts: 0,
        less_than_two_ads: 0,
        duplicate_count,
        has_complete_clicks: false,
        has_complete_risk: false,
        recommendations: Vec::new(),
    };
    for g in fixed {
        let f = forecast(&g.phrases);
        if let Some(b) = f.budget {
            s.budget += b;
            s.budget_known += 1;
        }
        if f.clicks.is_some() {
            s.clicks_known += 1;
        }
        for sc in scenarios(f.clicks, f.budget) {
            if let Some(c) = sc.conversions {
                let w = c / WEEKS_PER_MONTH;
                match sc.scenario {
                    Scenario::Cautious => s.weekly.cautious += w,
                    Scenario::Base => s.weekly.base += w,
                    Scenario::Optimistic => s.weekly.optimistic += w,
                }
            }
        }
        if let Some(r) = budget_risk(&g.phrases) {
            s.risk_budget += r.budget;
            s.risk_count += r.count;
            s.risk_known += 1;
        }
        let r = save_readiness(g);
        if r.complete_ads >= 2 {
            s.ads_ready += 1;
        } else {
            s.less_than_two_ads += 1;
        }
        if r.callouts_ready {
            s.callouts_ready += 1;
        }
        if r.filled_callouts == 0 {
            s.no_callouts += 1;
        }
    }
    s.budget = round_to(s.budget, 2);
    s.risk_budget = round_to(s.risk_budget, 2);
    s.risk_share = (s.budget > 0.0).then_some(s.risk_budget / s.budget * 100.0);
    s.has_complete_clicks = s.groups > 0 && s.clicks_known == s.groups;
    s.has_complete_risk = s.groups > 0 && s.risk_known == s.groups && s.budget_known == s.groups;
    if s.has_complete_risk && s.risk_share.is_some_and(|r| r > 30.0) {
        s.recommendations.push(Recommendation::Risk);
    }
    if s.has_complete_clicks && s.weekly.base < WEEKLY_GOAL {
        s.recommendations.push(Recommendation::Goal);
    }
    if s.less_than_two_ads > 0 {
        s.recommendations.push(Recommendation::Ads {
            count: s.less_than_two_ads,
        });
    }
    if s.no_callouts > 0 {
        s.recommendations.push(Recommendation::Callouts {
            count: s.no_callouts,
        });
    }
    if duplicate_count > 0 {
        s.recommendations.push(Recommendation::Duplicates);
    }
    s
}

/// Where the forecast period comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchPeriodSource)]
pub enum PeriodSource {
    /// «Настройки кампании Поиска».
    Settings,
    /// «30-дневная база текущего бюджета».
    Basis,
}

/// The forecast period (`g4sbV419Period`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchPeriod)]
pub struct Period {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub days: i64,
    pub source: PeriodSource,
    pub basis_days: i64,
}

/// docs «Период прогноза»: the campaign dates; one date completes the other over 30 days; none (live never has
/// them on the product card) → today + 29 days.
pub fn period(start: Option<NaiveDate>, end: Option<NaiveDate>, today: NaiveDate) -> Period {
    let span = Duration::days(BASIS_DAYS - 1);
    let (s, e, source) = match (start, end) {
        (Some(s), Some(e)) if e >= s => (s, e, PeriodSource::Settings),
        (Some(s), None) => (s, s + span, PeriodSource::Settings),
        (None, Some(e)) => (e - span, e, PeriodSource::Settings),
        _ => (today, today + span, PeriodSource::Basis),
    };
    Period {
        start: s,
        end: e,
        days: (e - s).num_days() + 1,
        source,
        basis_days: BASIS_DAYS,
    }
}

/// Sum of a metric over the fixed groups, only when every group has it (`g4sbV419ForecastTotals`).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchTotals)]
pub struct Totals {
    pub impressions: Option<f64>,
    pub clicks: Option<f64>,
    pub budget: Option<f64>,
}

pub fn totals(fixed: &[&Group]) -> Totals {
    let forecasts: Vec<Forecast> = fixed.iter().map(|g| forecast(&g.phrases)).collect();
    let sum = |f: fn(&Forecast) -> Option<f64>| -> Option<f64> {
        if forecasts.is_empty() {
            return None;
        }
        forecasts.iter().map(f).sum::<Option<f64>>()
    };
    Totals {
        impressions: sum(|f| f.impressions),
        clicks: sum(|f| f.clicks),
        budget: sum(|f| f.budget),
    }
}

/// A plan compares whole metrics. A partially reported phrase total is still unknown.
pub fn plan_totals(fixed: &[&Group]) -> Totals {
    let forecasts: Vec<_> = fixed.iter().map(|g| forecast(&g.phrases)).collect();
    let sum = |metric: fn(&Forecast) -> (Option<f64>, u32)| {
        if forecasts.is_empty() {
            return None;
        }
        forecasts
            .iter()
            .map(|f| {
                let (value, covered) = metric(f);
                value.filter(|v| covered == f.count && v.is_finite())
            })
            .sum::<Option<f64>>()
            .filter(|v| v.is_finite())
    };
    Totals {
        impressions: sum(|f| (f.impressions, f.coverage.impressions)),
        clicks: sum(|f| (f.clicks, f.coverage.clicks)),
        budget: sum(|f| (f.budget, f.coverage.budget)),
    }
}

/// Expected values at a checkpoint or for the period.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchExpected)]
pub struct Expected {
    pub impressions: Option<f64>,
    pub clicks: Option<f64>,
    pub spend: Option<f64>,
    pub leads: Option<f64>,
    /// Percent.
    pub ctr: Option<f64>,
    pub cpc: Option<f64>,
    /// Percent.
    pub cvr: Option<f64>,
    pub cpa: Option<f64>,
}

/// The «Период / Бюджет / Заявки по сценариям / Статус цели» lines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchDirectMetrics)]
pub struct DirectMetrics {
    pub period: Period,
    /// The period budget: the 30-day budget × days ÷ 30.
    pub budget: Option<f64>,
    pub daily: Option<f64>,
    pub weekly: Option<f64>,
    /// Per scenario (cautious, base, optimistic): weekly and period leads, and the days between two leads.
    pub scenarios: Vec<ScenarioLeads>,
    /// None without data; otherwise whether the base scenario reaches 10 a week.
    pub goal_reached: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchScenarioLeads)]
pub struct ScenarioLeads {
    pub scenario: Scenario,
    pub weekly: Option<f64>,
    pub period: Option<f64>,
    /// «примерно 1 заявка каждые N дня»: 7 ÷ weekly.
    pub interval_days: Option<f64>,
}

/// docs «Итоговая сводка перед запуском»: the budget scaled to the period, a day and a week; leads per scenario.
pub fn direct_metrics(s: &Summary, p: Period) -> DirectMetrics {
    let budget = (s.budget_known > 0).then(|| {
        if p.days == p.basis_days {
            s.budget
        } else {
            round_to(s.budget * p.days as f64 / p.basis_days as f64, 2)
        }
    });
    let daily = budget.map(|b| b / p.days as f64);
    let weekly = daily.map(|d| d * 7.0);
    let scenarios = Scenario::ALL
        .iter()
        .map(|sc| {
            let w = s.has_complete_clicks.then(|| s.weekly.get(*sc));
            ScenarioLeads {
                scenario: *sc,
                weekly: w,
                period: w.map(|w| w * p.days as f64 / 7.0),
                interval_days: w.filter(|w| *w > 0.0).map(|w| 7.0 / w),
            }
        })
        .collect();
    DirectMetrics {
        period: p,
        budget,
        daily,
        weekly,
        scenarios,
        goal_reached: s
            .has_complete_clicks
            .then_some(s.weekly.base >= WEEKLY_GOAL),
    }
}

/// «План контроля после запуска»: the day-7 and day-14 expectations and the period forecast (no fact yet).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchControl)]
pub struct Control {
    pub day7: Expected,
    pub day14: Expected,
    pub period: Expected,
    /// «N фраз, X ₽, Y% бюджета» when the risk is known for every group.
    pub risk: Option<Risk>,
}

/// docs «План контроля после запуска» (`g4sbV421Checkpoint`, `g4sbV419ControlModel` without a fact).
pub fn control(s: &Summary, t: Totals, p: Period) -> Control {
    let budget = (s.budget_known > 0).then_some(s.budget);
    let base_30 = s.has_complete_clicks.then_some(s.weekly.base * 30.0 / 7.0);
    let ctr = match (t.impressions, t.clicks) {
        (Some(i), Some(c)) if i > 0.0 => Some(c / i * 100.0),
        _ => None,
    };
    let cpc = match (t.clicks, budget) {
        (Some(c), Some(b)) if c > 0.0 => Some(b / c),
        _ => None,
    };
    let cvr = s.has_complete_clicks.then_some(BASE_CVR);
    let checkpoint = |day: f64| -> Expected {
        let scale = day / 30.0;
        Expected {
            impressions: t.impressions.map(|v| v * scale),
            clicks: t.clicks.map(|v| v * scale),
            spend: budget.map(|b| b * scale),
            leads: if day == 7.0 && s.has_complete_clicks {
                Some(s.weekly.base)
            } else {
                base_30.map(|l| l * scale)
            },
            ctr,
            cpc,
            cvr,
            cpa: match (base_30, budget) {
                (Some(l), Some(b)) if l > 0.0 => Some(b / l),
                _ => None,
            },
        }
    };
    let period_leads = s
        .has_complete_clicks
        .then_some(s.weekly.base * p.days as f64 / 7.0);
    let period = Expected {
        impressions: t.impressions,
        clicks: t.clicks,
        spend: budget,
        leads: period_leads,
        ctr,
        cpc,
        cvr,
        cpa: match (period_leads, budget) {
            (Some(l), Some(b)) if l > 0.0 => Some(b / l),
            _ => None,
        },
    };
    Control {
        day7: checkpoint(7.0),
        day14: checkpoint(14.0),
        period,
        risk: s.has_complete_risk.then(|| Risk {
            budget: s.risk_budget,
            share: s.risk_share.unwrap_or(0.0),
            count: s.risk_count,
            low_click_count: 0,
        }),
    }
}

/// «Путь к цели 10 заявок/неделю» (`g4sbV429OptimizationModel`), the input of the weekly budget.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Optimization {
    pub campaign_cpc: Option<f64>,
    pub overpay_budget: f64,
    pub overpay_clicks: f64,
    pub extra_clicks: Option<f64>,
    pub extra_leads: Option<f64>,
    pub under_budget: f64,
    pub under_clicks: f64,
    pub under_cpc: Option<f64>,
    /// Impressions − clicks of the «Недобор» phrases.
    pub theoretical_reserve: f64,
}

pub fn optimization(fixed: &[&Group], s: &Summary) -> Optimization {
    let mut campaign_budget = 0.0;
    let mut campaign_clicks = 0.0;
    let mut o = Optimization::default();
    let mut overpay_rows = 0.0;
    for g in fixed {
        let rows: Vec<Phrase> = unique(&g.phrases).into_iter().cloned().collect();
        let cpc = group_cpc(&forecast(&rows));
        for p in &rows {
            campaign_budget += p.budget.unwrap_or(0.0);
            campaign_clicks += p.clicks.unwrap_or(0.0);
            match phrase_cost(p, cpc).status {
                CostStatus::Overpay => {
                    overpay_rows += p.budget.unwrap_or(0.0);
                    o.overpay_clicks += p.clicks.unwrap_or(0.0);
                }
                CostStatus::Under => {
                    if let (Some(i), Some(c)) = (p.impressions, p.clicks) {
                        o.under_budget += p.budget.unwrap_or(0.0);
                        o.under_clicks += c;
                        o.theoretical_reserve += i - c;
                    }
                }
                _ => {}
            }
        }
    }
    o.overpay_budget = if s.has_complete_risk {
        s.risk_budget
    } else {
        overpay_rows
    };
    o.campaign_cpc = (campaign_clicks > 0.0).then_some(campaign_budget / campaign_clicks);
    o.extra_clicks = o
        .campaign_cpc
        .filter(|c| *c > 0.0)
        .map(|c| o.overpay_budget / c - o.overpay_clicks);
    o.extra_leads = o.extra_clicks.map(|c| c * CAUTIOUS_RATE);
    o.under_cpc = (o.under_clicks > 0.0).then_some(o.under_budget / o.under_clicks);
    o
}

/// «Бюджет - В неделю» (`g4sbV431WeeklyBudgetModel`): the current weekly budget plus the budget of the «Недобор»
/// clicks still needed for 10 leads a week after optimising the overpaid phrases.
pub fn weekly_budget(fixed: &[&Group], s: &Summary) -> Option<f64> {
    let current = (s.budget_known > 0).then_some(s.budget / WEEKS_PER_MONTH)?;
    let o = optimization(fixed, s);
    let cautious = s.has_complete_clicks.then_some(s.weekly.cautious);
    let after = match (cautious, o.extra_leads) {
        (Some(c), Some(e)) => Some(c + e),
        _ => None,
    };
    let needed = match after {
        Some(a) if a < WEEKLY_GOAL => (WEEKLY_GOAL - a) / CAUTIOUS_RATE,
        _ => 0.0,
    };
    let taken = needed.min(o.theoretical_reserve);
    let extra = o.under_cpc.map_or(0.0, |c| taken * c);
    Some(current + extra)
}

/// «Предложено системой» target CPA (`g4sbV435TargetCpaModel`): the weekly budget shown (to the kopeck) ÷ 10.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchTargetCpa)]
pub struct TargetCpa {
    pub weekly_budget: Option<f64>,
    pub target_cpa: Option<f64>,
}

pub fn target_cpa(weekly: Option<f64>) -> TargetCpa {
    let shown = weekly
        .filter(|w| w.is_finite() && *w > 0.0)
        .map(|w| ((w + f64::EPSILON) * 100.0).round() / 100.0);
    TargetCpa {
        weekly_budget: shown,
        target_cpa: shown.map(|w| w / WEEKLY_GOAL),
    }
}

/// «Готовность фраз этой группы» (`g4sbV407GroupPhraseState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchPhraseState)]
pub struct PhraseState {
    pub overpay: u32,
    pub under: u32,
    pub zero: u32,
    pub missing: u32,
    /// Phrases, none overpaid, under-reached, zero or without metrics.
    pub ready: bool,
}

pub fn phrase_state(phrases: &[Phrase]) -> PhraseState {
    let rows: Vec<Phrase> = unique(phrases).into_iter().cloned().collect();
    let cpc = group_cpc(&forecast(&rows));
    let mut s = PhraseState::default();
    for p in &rows {
        match phrase_cost(p, cpc).status {
            CostStatus::Overpay => s.overpay += 1,
            CostStatus::Under => s.under += 1,
            CostStatus::Zero => s.zero += 1,
            CostStatus::Missing => s.missing += 1,
            _ => {}
        }
    }
    s.ready = !rows.is_empty() && s.overpay + s.under + s.zero + s.missing == 0;
    s
}

/// A checklist key of a fixed group: `group:<id>:<n>` and `group:<id>:ad:<n>`.
pub fn group_check_keys(group_id: &str) -> Vec<String> {
    (1..=GROUP_LAUNCH_ITEMS)
        .map(|n| format!("group:{group_id}:{n}"))
        .chain(
            AD_LAUNCH_ITEMS
                .iter()
                .map(|n| format!("group:{group_id}:ad:{n}")),
        )
        .collect()
}

/// A valid checklist key for the given groups.
pub fn valid_check_key(key: &str, group_ids: &[String]) -> bool {
    if let Some(n) = key.strip_prefix("campaign:") {
        return n
            .parse::<usize>()
            .is_ok_and(|n| (1..=CAMPAIGN_LAUNCH_ITEMS).contains(&n));
    }
    group_ids
        .iter()
        .any(|id| group_check_keys(id).iter().any(|k| k == key))
}

/// «Готово N из M» of step 2 (`g4sbV407LaunchModel`): the manual checks of the campaign, every fixed group and its
/// ad level, plus the automatic rows (weekly leads, duplicates, and each group's phrases and callouts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchLaunchCount)]
pub struct LaunchCount {
    pub ready: u32,
    pub total: u32,
    pub weekly_ready: bool,
    pub duplicates_ready: bool,
}

/// `fixed`: `(group id, group)` in launch order.
pub fn launch_count(
    fixed: &[(String, &Group)],
    s: &Summary,
    checks: &BTreeSet<String>,
) -> LaunchCount {
    let manual: Vec<String> = (1..=CAMPAIGN_LAUNCH_ITEMS)
        .map(|n| format!("campaign:{n}"))
        .chain(fixed.iter().flat_map(|(id, _)| group_check_keys(id)))
        .collect();
    let weekly_ready = s.has_complete_clicks && s.weekly.base >= WEEKLY_GOAL;
    let duplicates_ready = s.groups > 0 && s.duplicate_count == 0;
    let auto_ready = u32::from(weekly_ready)
        + u32::from(duplicates_ready)
        + fixed
            .iter()
            .map(|(_, g)| {
                u32::from(phrase_state(&g.phrases).ready)
                    + u32::from(save_readiness(g).callouts_ready)
            })
            .sum::<u32>();
    LaunchCount {
        ready: manual.iter().filter(|k| checks.contains(*k)).count() as u32 + auto_ready,
        total: manual.len() as u32 + 2 + fixed.len() as u32 * 2,
        weekly_ready,
        duplicates_ready,
    }
}

/// The card status (`G4_SEARCH_STATUS_LABELS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchCampaignStatus)]
pub enum CampaignStatus {
    /// «Не начато».
    NotStarted,
    /// «В работе».
    InProgress,
    /// «Готово к запуску».
    ReadyToLaunch,
}

/// docs «Статус карточки»: no fixed group → not started; every fixed group with phrases, the three forecast values
/// and an ad title → ready to launch; otherwise in progress.
pub fn campaign_status(fixed: &[&Group]) -> CampaignStatus {
    use crate::gate0::BlockStatus;
    if fixed.is_empty() {
        return CampaignStatus::NotStarted;
    }
    if fixed.iter().all(|g| group_status(g) == BlockStatus::Ready) {
        CampaignStatus::ReadyToLaunch
    } else {
        CampaignStatus::InProgress
    }
}

/// «Запуск №N»: fixed groups with a full forecast ranked by CPC ↑, clicks ↓, impressions ↓, then their order
/// (`g4sbV131LaunchPriorities`). Returns the rank per input index (none without a full forecast).
pub fn launch_priorities(groups: &[(bool, &Group)]) -> Vec<Option<u32>> {
    struct Ranked {
        index: usize,
        cpc: f64,
        clicks: f64,
        impressions: f64,
    }
    let mut ranked: Vec<Ranked> = groups
        .iter()
        .enumerate()
        .filter(|(_, (fixed, _))| *fixed)
        .filter_map(|(index, (_, g))| {
            let f = forecast(&g.phrases);
            let (i, c, b) = (
                f.impressions.unwrap_or(0.0),
                f.clicks.unwrap_or(0.0),
                f.budget.unwrap_or(0.0),
            );
            (i != 0.0 && c != 0.0 && b != 0.0).then_some(Ranked {
                index,
                cpc: b / c,
                clicks: c,
                impressions: i,
            })
        })
        .collect();
    ranked.sort_by(|a, b| {
        a.cpc
            .total_cmp(&b.cpc)
            .then(b.clicks.total_cmp(&a.clicks))
            .then(b.impressions.total_cmp(&a.impressions))
            .then(a.index.cmp(&b.index))
    });
    let mut out = vec![None; groups.len()];
    for (rank, r) in ranked.iter().enumerate() {
        out[r.index] = Some(rank as u32 + 1);
    }
    out
}

/// The approved-plan context («Валюта ISO», «Часовой пояс IANA», «Определение конверсии», …).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchPlanContext)]
pub struct PlanContext {
    pub currency: String,
    pub time_zone: String,
    pub conversion_definition: String,
    pub attribution_model: String,
    pub vat_mode: String,
    pub coverage: String,
}

/// What the plan still lacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchPlanMissing)]
pub enum PlanMissing {
    /// «даты начала и окончания кампании в настройках Поиска».
    Dates,
    /// «нет зафиксированных групп».
    Groups,
    /// «прогноз кликов».
    Clicks,
    /// «прогноз бюджета».
    Budget,
    /// «валюта ISO (RUB, USD…)».
    Currency,
    /// «часовой пояс IANA».
    TimeZone,
    /// «определение конверсии».
    ConversionDefinition,
}

/// «Прогноз сейчас» of step 3 (`g4spProductProposal`): the forecast scaled from 30 days to the period.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = SearchPlanProposal)]
pub struct PlanProposal {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub impressions: Option<f64>,
    pub clicks: Option<f64>,
    pub spend: Option<f64>,
    pub conversions: Option<f64>,
    /// Everything the approval needs, in the live order (the forecast's, then the context's).
    pub missing: Vec<PlanMissing>,
}

/// docs «Утверждённый план → Gate 4».
pub fn plan_proposal(s: &Summary, t: Totals, p: Period, ctx: &PlanContext) -> PlanProposal {
    let scale = |v: f64| v * p.days as f64 / p.basis_days as f64;
    let clicks = t
        .clicks
        .map(|c| round_to(scale(c), 1))
        .filter(|n| n.is_finite());
    let spend = t
        .budget
        .map(|b| round_to(scale(b), 2))
        .filter(|n| n.is_finite());
    let mut missing = Vec::new();
    if p.source == PeriodSource::Basis {
        missing.push(PlanMissing::Dates);
    }
    if s.groups == 0 {
        missing.push(PlanMissing::Groups);
    }
    if clicks.is_none() {
        missing.push(PlanMissing::Clicks);
    }
    if spend.is_none() {
        missing.push(PlanMissing::Budget);
    }
    if !valid_currency(&ctx.currency) {
        missing.push(PlanMissing::Currency);
    }
    if !TIME_ZONES.contains(&ctx.time_zone.as_str()) {
        missing.push(PlanMissing::TimeZone);
    }
    if ctx.conversion_definition.trim().is_empty() {
        missing.push(PlanMissing::ConversionDefinition);
    }
    PlanProposal {
        period_start: p.start,
        period_end: p.end,
        impressions: t
            .impressions
            .map(|i| scale(i).round())
            .filter(|n| n.is_finite()),
        clicks,
        spend,
        conversions: clicks
            .filter(|_| s.has_complete_clicks)
            .map(|_| round_to(s.weekly.base * p.days as f64 / 7.0, 2))
            .filter(|n| n.is_finite()),
        missing,
    }
}

/// An ISO currency code: three capital Latin letters.
pub fn valid_currency(value: &str) -> bool {
    value.len() == 3 && value.chars().all(|c| c.is_ascii_uppercase())
}

/// The approved-plan field a user edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchField)]
pub enum Field {
    Geography,
    Age,
    Gender,
    SearchQueries,
    Interests,
    Communities,
    CustomerBases,
    SiteVisitors,
    Lookalikes,
    UtmTemplate,
    Currency,
    TimeZone,
    ConversionDefinition,
    AttributionModel,
    VatMode,
    Coverage,
}

impl Field {
    /// The audience targeting fields in live order.
    pub const TARGETING: [Field; 9] = [
        Field::Geography,
        Field::Age,
        Field::Gender,
        Field::SearchQueries,
        Field::Interests,
        Field::Communities,
        Field::CustomerBases,
        Field::SiteVisitors,
        Field::Lookalikes,
    ];

    pub fn column(self) -> &'static str {
        match self {
            Field::Geography => "geography",
            Field::Age => "age",
            Field::Gender => "gender",
            Field::SearchQueries => "search_queries",
            Field::Interests => "interests",
            Field::Communities => "communities",
            Field::CustomerBases => "customer_bases",
            Field::SiteVisitors => "site_visitors",
            Field::Lookalikes => "lookalikes",
            Field::UtmTemplate => "utm_template",
            Field::Currency => "currency",
            Field::TimeZone => "time_zone",
            Field::ConversionDefinition => "conversion_definition",
            Field::AttributionModel => "attribution_model",
            Field::VatMode => "vat_mode",
            Field::Coverage => "coverage",
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SearchError {
    #[error("text too long")]
    TooLong,
    #[error("invalid time zone")]
    TimeZone,
}

/// Trim and bound a field; the currency is upper-cased (legacy), the time zone must be one of the options.
pub fn normalize_field(field: Field, value: &str) -> Result<String, SearchError> {
    let v = value.trim();
    match field {
        Field::Currency => {
            if v.chars().count() > 3 {
                return Err(SearchError::TooLong);
            }
            Ok(v.to_uppercase())
        }
        Field::TimeZone => {
            if v.is_empty() || TIME_ZONES.contains(&v) {
                Ok(v.to_owned())
            } else {
                Err(SearchError::TimeZone)
            }
        }
        _ if v.chars().count() > TEXT_MAX => Err(SearchError::TooLong),
        _ => Ok(v.to_owned()),
    }
}

/// The effective plan context: stored values, else the defaults (time zone, «Конверсии»).
pub fn plan_context(stored: &HashMap<Field, String>) -> PlanContext {
    let get = |f: Field| stored.get(&f).cloned().unwrap_or_default();
    let or = |f: Field, d: &str| {
        let v = get(f);
        if v.trim().is_empty() { d.to_owned() } else { v }
    };
    PlanContext {
        currency: get(Field::Currency),
        time_zone: or(Field::TimeZone, DEFAULT_TIME_ZONE),
        conversion_definition: or(Field::ConversionDefinition, DEFAULT_CONVERSION_DEFINITION),
        attribution_model: get(Field::AttributionModel),
        vat_mode: get(Field::VatMode),
        coverage: get(Field::Coverage),
    }
}

/// «Предложено системой» campaign name: «<канал> - <товар>».
pub fn campaign_name(product: &str) -> String {
    format!("Яндекс Директ / Поиск - {}", product.trim())
}

/// «Ссылка в объявлении»: the product URL without its query and fragment; empty when it is not an http(s) URL.
pub fn landing_url(url: &str) -> String {
    let u = url.trim();
    let Some(rest) = u
        .strip_prefix("https://")
        .map(|r| ("https://", r))
        .or_else(|| u.strip_prefix("http://").map(|r| ("http://", r)))
    else {
        return String::new();
    };
    let (scheme, rest) = rest;
    let cut = rest.find(['?', '#']).unwrap_or(rest.len());
    let rest = &rest[..cut];
    if rest.is_empty() || rest.starts_with('/') || rest.contains(char::is_whitespace) {
        return String::new();
    }
    if rest.contains('/') {
        format!("{scheme}{rest}")
    } else {
        format!("{scheme}{rest}/")
    }
}

pub fn valid_plan_landing(raw: &str) -> bool {
    url::Url::parse(raw).is_ok_and(|url| {
        matches!(url.scheme(), "http" | "https")
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
    })
}

/// «Итоговая ссылка с UTM»: the landing with the template's parameters (`?` or `&`); empty without both.
pub fn final_url(landing: &str, template: &str) -> String {
    let t = template.trim().trim_start_matches(['?', '&']);
    if landing.is_empty() || t.is_empty() {
        return String::new();
    }
    let sep = if landing.contains('?') { '&' } else { '?' };
    format!("{landing}{sep}{t}")
}

/// The recommended UTM template of a Search campaign.
pub const UTM_TEMPLATE: &str = "utm_source=yandex&utm_medium=cpc&utm_campaign={campaign_id}&utm_content={ad_id}&utm_term={keyword}";

/// «Желаемое количество заявок за 30 дней»: a number, negative ones kept so the form can flag them.
pub fn desired_leads(raw: &str) -> Option<f64> {
    let t = raw.trim();
    match t.strip_prefix('-') {
        Some(rest) => metric(rest).map(|v| -v),
        None => metric(t),
    }
}

/// What a user edits inside a group besides its phrases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    pub minus: String,
    pub desired_leads: String,
    pub desired_scenario: Scenario,
    pub ads: Vec<Ad>,
    pub callouts: Vec<String>,
    pub sitelinks: Vec<Sitelink>,
}

impl Default for Content {
    /// A new group: one empty ad, four empty callouts, one empty sitelink.
    fn default() -> Self {
        Content {
            minus: String::new(),
            desired_leads: String::new(),
            desired_scenario: Scenario::Base,
            ads: vec![Ad::default()],
            callouts: vec![String::new(); CALLOUT_MIN],
            sitelinks: vec![Sitelink::default()],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchAdField)]
pub enum AdField {
    Title,
    ExtraTitle,
    Text,
}

impl AdField {
    pub fn max(self) -> usize {
        match self {
            AdField::Title => AD_TITLE_MAX,
            AdField::ExtraTitle => AD_EXTRA_TITLE_MAX,
            AdField::Text => AD_TEXT_MAX,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = SearchSitelinkField)]
pub enum SitelinkField {
    Title,
    Description,
    Url,
}

impl SitelinkField {
    pub fn max(self) -> usize {
        match self {
            SitelinkField::Title => SITELINK_TITLE_MAX,
            SitelinkField::Description => SITELINK_DESCRIPTION_MAX,
            SitelinkField::Url => SITELINK_URL_MAX,
        }
    }
}

/// Longest sitelink URL.
pub const SITELINK_URL_MAX: usize = 2048;

/// One edit of a group's content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "op", rename_all = "snake_case")]
#[schema(as = SearchContentEdit)]
pub enum Edit {
    /// «Минус-фразы этой группы».
    Minus { value: String },
    /// «Желаемое количество заявок за 30 дней».
    DesiredLeads { value: String },
    /// «Сценарий».
    DesiredScenario { value: Scenario },
    /// «Объявление N»: one field.
    Ad {
        index: u32,
        field: AdField,
        value: String,
    },
    /// «+ Добавить объявление» (up to 3).
    AdAdd,
    /// «Уточнение N».
    Callout { index: u32, value: String },
    /// «+ Добавить уточнение» (up to 50).
    CalloutAdd,
    /// «Удалить» a callout (one input always stays).
    CalloutRemove { index: u32 },
    /// «Быстрая ссылка N»: one field.
    Sitelink {
        index: u32,
        field: SitelinkField,
        value: String,
    },
    /// «+ Добавить быструю ссылку» (up to 8).
    SitelinkAdd,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EditError {
    #[error("text too long")]
    TooLong,
    #[error("no such item")]
    NoItem,
    #[error("limit reached")]
    Limit,
}

fn bounded(value: &str, max: usize) -> Result<String, EditError> {
    if value.chars().count() > max {
        Err(EditError::TooLong)
    } else {
        Ok(value.to_owned())
    }
}

/// docs «Редактирование группы»: applies one edit with the field limits (ad 56/30/81, callout 25, sitelink 30/60).
pub fn apply(content: &Content, edit: &Edit) -> Result<Content, EditError> {
    let mut c = content.clone();
    let at = |len: usize, index: u32| -> Result<usize, EditError> {
        let i = index as usize;
        if i < len {
            Ok(i)
        } else {
            Err(EditError::NoItem)
        }
    };
    match edit {
        Edit::Minus { value } => c.minus = bounded(value, TEXT_MAX)?,
        Edit::DesiredLeads { value } => c.desired_leads = bounded(value.trim(), 32)?,
        Edit::DesiredScenario { value } => c.desired_scenario = *value,
        Edit::Ad {
            index,
            field,
            value,
        } => {
            let i = at(c.ads.len(), *index)?;
            let v = bounded(value, field.max())?;
            let ad = &mut c.ads[i];
            match field {
                AdField::Title => ad.title = v,
                AdField::ExtraTitle => ad.extra_title = v,
                AdField::Text => ad.text = v,
            }
        }
        Edit::AdAdd => {
            if c.ads.len() >= MAX_ADS {
                return Err(EditError::Limit);
            }
            c.ads.push(Ad::default());
        }
        Edit::Callout { index, value } => {
            let i = at(c.callouts.len(), *index)?;
            c.callouts[i] = bounded(value, CALLOUT_LENGTH)?;
        }
        Edit::CalloutAdd => {
            if c.callouts.len() >= CALLOUT_MAX {
                return Err(EditError::Limit);
            }
            c.callouts.push(String::new());
        }
        Edit::CalloutRemove { index } => {
            let i = at(c.callouts.len(), *index)?;
            if c.callouts.len() <= 1 {
                return Err(EditError::Limit);
            }
            c.callouts.remove(i);
        }
        Edit::Sitelink {
            index,
            field,
            value,
        } => {
            let i = at(c.sitelinks.len(), *index)?;
            let v = bounded(value, field.max())?;
            let s = &mut c.sitelinks[i];
            match field {
                SitelinkField::Title => s.title = v,
                SitelinkField::Description => s.description = v,
                SitelinkField::Url => s.url = v,
            }
        }
        Edit::SitelinkAdd => {
            if c.sitelinks.len() >= SITELINK_MAX {
                return Err(EditError::Limit);
            }
            c.sitelinks.push(Sitelink::default());
        }
    }
    Ok(c)
}

/// Why «Добавить» refuses a phrase.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PhraseError {
    #[error("phrase excluded for the campaign")]
    Excluded,
    #[error("phrase is in another group")]
    Taken,
    #[error("phrase limit reached")]
    Limit,
}

/// docs «Ключевые фразы группы»: adds `key` unless it is excluded, held by another group or over 200 phrases.
pub fn add_phrase(
    own: &[String],
    key: &str,
    excluded: &[String],
    taken: &HashSet<String>,
) -> Result<Vec<String>, PhraseError> {
    if own.iter().any(|k| k == key) {
        return Ok(own.to_vec());
    }
    if excluded.iter().any(|k| k == key) {
        return Err(PhraseError::Excluded);
    }
    if taken.contains(key) {
        return Err(PhraseError::Taken);
    }
    if own.len() >= MAX_PHRASES {
        return Err(PhraseError::Limit);
    }
    let mut out = own.to_vec();
    out.push(key.to_owned());
    Ok(out)
}

/// The phrases a new group starts with: the JTBD's phrases not excluded and not held by another group (≤ 200).
pub fn initial_phrases(
    jtbd: &[String],
    excluded: &[String],
    taken: &HashSet<String>,
    not_relevant: &HashSet<String>,
) -> Vec<String> {
    jtbd.iter()
        .filter(|k| !not_relevant.contains(*k))
        .filter(|k| !excluded.contains(k) && !taken.contains(*k))
        .take(MAX_PHRASES)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(key: &str, i: Option<f64>, c: Option<f64>, b: Option<f64>) -> Phrase {
        Phrase {
            key: key.to_owned(),
            text: key.to_owned(),
            impressions: i,
            clicks: c,
            budget: b,
        }
    }

    fn ad(t: &str, x: &str) -> Ad {
        Ad {
            title: t.to_owned(),
            extra_title: String::new(),
            text: x.to_owned(),
        }
    }

    fn ready_group(phrases: Vec<Phrase>) -> Group {
        Group {
            phrases,
            minus: "-бесплатно".to_owned(),
            ads: vec![ad("A", "a"), ad("B", "b")],
            callouts: ["Быстро", "Вкусно", "Горячо", "Рядом"]
                .map(String::from)
                .to_vec(),
        }
    }

    #[test]
    fn direct_search_metric_parsing() {
        assert_eq!(metric(" 1 200 "), Some(1200.0));
        assert_eq!(metric("12,5"), Some(12.5));
        assert_eq!(metric("240 ₽"), Some(240.0));
        assert_eq!(metric(""), None);
        assert_eq!(metric("—"), None);
        assert_eq!(metric("-5"), None);
    }

    #[test]
    fn direct_search_group_forecast_sums_known_metrics() {
        let f = forecast(&[
            p("a", Some(100.4), Some(10.0), Some(100.004)),
            p("b", None, Some(5.0), Some(50.0)),
            p("a", Some(999.0), Some(999.0), Some(999.0)),
        ]);
        assert_eq!(f.count, 2);
        assert_eq!(f.impressions, Some(100.0));
        assert_eq!(f.clicks, Some(15.0));
        assert_eq!(f.budget, Some(150.0));
        assert_eq!(
            f.coverage,
            Coverage {
                impressions: 1,
                clicks: 2,
                budget: 2
            }
        );
        assert_eq!(group_cpc(&f), Some(10.0));
        assert_eq!(forecast(&[]).impressions, None);
    }

    #[test]
    fn direct_search_phrase_cost_status() {
        // Group CPC 10 ₽.
        let cost = |pp: Phrase| phrase_cost(&pp, Some(10.0));
        assert_eq!(
            cost(p("x", Some(100.0), Some(10.0), Some(150.0))).status,
            CostStatus::Overpay
        );
        assert_eq!(
            cost(p("x", Some(100.0), Some(10.0), Some(100.0))).status,
            CostStatus::Normal
        );
        assert_eq!(
            cost(p("x", Some(100.0), Some(10.0), Some(40.0))).status,
            CostStatus::Under
        );
        assert_eq!(
            cost(p("x", Some(100.0), Some(2.0), Some(8.0))).status,
            CostStatus::LowReach
        );
        assert_eq!(
            cost(p("x", Some(0.0), Some(2.0), Some(8.0))).status,
            CostStatus::Zero
        );
        assert_eq!(
            cost(p("x", Some(10.0), None, Some(8.0))).status,
            CostStatus::Missing
        );
        assert_eq!(
            cost(p("x", Some(10.0), Some(10.0), Some(150.0))).index,
            Some(1.5)
        );
    }

    #[test]
    fn direct_search_budget_risk() {
        let rows = [
            p("a", Some(100.0), Some(10.0), Some(400.0)),
            p("b", Some(100.0), Some(30.0), Some(200.0)),
            p("c", Some(100.0), Some(2.0), Some(100.0)),
        ];
        // Group CPC 700 / 42 ≈ 16.67; a: 40 (2.4) and c: 50 (3.0) overpay.
        let r = budget_risk(&rows).unwrap();
        assert_eq!(r.count, 2);
        assert_eq!(r.budget, 500.0);
        assert!((r.share - 500.0 / 700.0 * 100.0).abs() < 1e-9);
        assert_eq!(r.low_click_count, 1);
        assert_eq!(budget_risk(&[p("a", Some(1.0), None, None)]), None);
    }

    #[test]
    fn direct_search_conversion_scenarios() {
        let s = scenarios(Some(100.0), Some(1000.0));
        assert_eq!(s[0].conversions, Some(3.0));
        assert_eq!(s[1].conversions, Some(5.0));
        assert_eq!(s[2].conversions, Some(8.0));
        assert_eq!(s[1].cpa, Some(200.0));
        let none = scenarios(None, Some(10.0));
        assert!(
            none.iter()
                .all(|s| s.conversions.is_none() && s.cpa.is_none())
        );
        assert_eq!(scenarios(Some(0.0), Some(10.0))[0].cpa, None);
    }

    #[test]
    fn direct_search_forecast_assessment() {
        let rows = [p("a", Some(1000.0), Some(100.0), Some(3000.0))];
        let a = assess(&rows, AssessInput::default());
        // Live never sets a strategy on the product card: the pill stays «Не начато».
        assert_eq!(a.overall, Overall::NotStarted);
        assert_eq!(a.budget_status, RowStatus::Limit);
        assert_eq!(a.phrase_status, RowStatus::Limit);
        assert_eq!(a.cpa_status, RowStatus::NotSpecified);
        assert_eq!(a.cpa_summary, CpaSummary::NotCalculated);
        assert_eq!(a.desired_detail, DesiredDetail::NoLeads);
        // Below the technical minimum: 1 000 ₽ / 30 days < 50 ₽ a day.
        let low = assess(
            &[p("a", Some(10.0), Some(5.0), Some(1000.0))],
            AssessInput::default(),
        );
        assert!(low.budget_below_minimum);
        assert_eq!(low.overall, Overall::NotReady);
        // Clicks above impressions is a data error.
        let bad = assess(
            &[p("a", Some(1.0), Some(5.0), Some(5000.0))],
            AssessInput::default(),
        );
        assert_eq!(bad.errors, vec![ForecastError::ClicksOverImpressions]);
        assert_eq!(bad.clicks_status, RowStatus::Error);
        // Desired leads: 5 at 5 % need 100 clicks; budget = CPA 600 × 5.
        let d = assess(
            &rows,
            AssessInput {
                desired_leads: Some(5.0),
                ..Default::default()
            },
        );
        assert_eq!(d.required_clicks, Some(100.0));
        assert_eq!(d.required_budget, Some(3000.0));
        assert_eq!(d.desired_status, RowStatus::Reference);
        let more = assess(
            &rows,
            AssessInput {
                desired_leads: Some(6.0),
                ..Default::default()
            },
        );
        assert_eq!(more.desired_status, RowStatus::InsufficientDemand);
        // An allowed CPA compares every scenario.
        let cpa = assess(
            &rows,
            AssessInput {
                allowed_cpa: Some(700.0),
                strategy_set: true,
                ..Default::default()
            },
        );
        assert_eq!(cpa.scenarios[0].comparison, CpaComparison::Above);
        assert_eq!(cpa.scenarios[1].comparison, CpaComparison::Within);
        assert_eq!(cpa.cpa_status, RowStatus::CpaExceeded);
        assert_eq!(cpa.overall, Overall::ReadyToTest);
        assert_eq!(
            cpa.cpa_summary,
            CpaSummary::Compared {
                within: 2,
                total: 3,
                allowed: 700.0,
                minimum: 375.0
            }
        );
    }

    #[test]
    fn direct_search_group_fixation_readiness() {
        let empty = save_readiness(&Group::default());
        assert!(!empty.ready);
        assert_eq!(
            empty.missing,
            vec![
                Missing::Phrases,
                Missing::Minus,
                Missing::Ads { count: 0 },
                Missing::Callouts { count: 0 }
            ]
        );
        let g = ready_group(vec![p("a", None, None, None)]);
        assert!(save_readiness(&g).ready);
        let mut long = g.clone();
        long.callouts = vec![
            "x".repeat(25),
            "y".repeat(25),
            "z".repeat(10),
            "w".repeat(7),
        ];
        assert_eq!(
            save_readiness(&long).missing,
            vec![Missing::CalloutLength { length: 67 }]
        );
    }

    #[test]
    fn direct_search_launch_summary() {
        let g1 = ready_group(vec![p("a", Some(1000.0), Some(100.0), Some(1000.0))]);
        let mut g2 = ready_group(vec![p("b", Some(500.0), Some(50.0), Some(500.0))]);
        g2.ads.pop();
        g2.callouts.clear();
        let s = summary(&[&g1, &g2], 0);
        assert_eq!(s.groups, 2);
        assert_eq!(s.budget, 1500.0);
        assert!(s.has_complete_clicks);
        assert!((s.weekly.base - 150.0 * 0.05 / 4.33).abs() < 1e-9);
        assert_eq!(s.ads_ready, 1);
        assert_eq!(s.callouts_ready, 1);
        assert_eq!(
            s.recommendations,
            vec![
                Recommendation::Goal,
                Recommendation::Ads { count: 1 },
                Recommendation::Callouts { count: 1 }
            ]
        );
        assert_eq!(
            duplicate_count([g1.phrases.as_slice(), g1.phrases.as_slice()]),
            1
        );
    }

    #[test]
    fn direct_search_forecast_period() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 6).unwrap();
        let p = period(None, None, today);
        assert_eq!(p.end, NaiveDate::from_ymd_opt(2027, 1, 4).unwrap());
        assert_eq!(p.days, 30);
        assert_eq!(p.source, PeriodSource::Basis);
        let s = period(Some(today), None, today);
        assert_eq!(s.source, PeriodSource::Settings);
        assert_eq!(s.days, 30);
    }

    #[test]
    fn direct_search_direct_metrics_and_control_plan() {
        let g = ready_group(vec![p("a", Some(3000.0), Some(300.0), Some(3000.0))]);
        let s = summary(&[&g], 0);
        let today = NaiveDate::from_ymd_opt(2026, 12, 6).unwrap();
        let per = period(None, None, today);
        let m = direct_metrics(&s, per);
        assert_eq!(m.budget, Some(3000.0));
        assert_eq!(m.daily, Some(100.0));
        assert_eq!(m.weekly, Some(700.0));
        let base = m.scenarios[1];
        assert!((base.weekly.unwrap() - 15.0 / 4.33).abs() < 1e-9);
        assert!((base.period.unwrap() - 15.0 / 4.33 * 30.0 / 7.0).abs() < 1e-9);
        assert_eq!(m.goal_reached, Some(false));
        let c = control(&s, totals(&[&g]), per);
        assert_eq!(c.day7.clicks, Some(70.0));
        assert_eq!(c.day7.leads, Some(s.weekly.base));
        assert_eq!(c.day7.ctr, Some(10.0));
        assert_eq!(c.day7.cpc, Some(10.0));
        assert_eq!(c.day14.spend, Some(1400.0));
        assert_eq!(c.period.cvr, Some(5.0));
        assert!(c.risk.is_some());
    }

    #[test]
    fn direct_search_weekly_budget_and_target_cpa() {
        let g = ready_group(vec![
            p("a", Some(1000.0), Some(100.0), Some(1000.0)),
            p("b", Some(1000.0), Some(10.0), Some(30.0)),
        ]);
        let s = summary(&[&g], 0);
        let w = weekly_budget(&[&g], &s).unwrap();
        // 1 030 ÷ 4.33 plus the «Недобор» clicks of «b» (CPC 3 ₽) needed for 10 a week, within its 990 reserve.
        assert!(w > 1030.0 / 4.33);
        let t = target_cpa(Some(w));
        assert_eq!(t.target_cpa, Some(t.weekly_budget.unwrap() / 10.0));
        assert_eq!(target_cpa(None).target_cpa, None);
    }

    #[test]
    fn direct_search_launch_checklist_count() {
        let g = ready_group(vec![p("a", Some(1000.0), Some(100.0), Some(1000.0))]);
        let none = summary(&[], 0);
        let c = launch_count(&[], &none, &BTreeSet::new());
        assert_eq!((c.ready, c.total), (0, 18));
        let s = summary(&[&g], 0);
        let checks: BTreeSet<String> = ["campaign:1".to_owned(), "group:g:1".to_owned()].into();
        let c = launch_count(&[("g".to_owned(), &g)], &s, &checks);
        // 16 + 9 + 12 manual, 2 + 2 automatic; ready: 2 checks + duplicates + phrases + callouts.
        assert_eq!(c.total, 16 + 21 + 4);
        assert_eq!(c.ready, 5);
        assert!(valid_check_key("campaign:16", &[]));
        assert!(!valid_check_key("campaign:17", &[]));
        assert!(valid_check_key("group:g:ad:14", &["g".to_owned()]));
        assert!(!valid_check_key("group:g:ad:12", &["g".to_owned()]));
    }

    #[test]
    fn direct_search_campaign_status() {
        assert_eq!(campaign_status(&[]), CampaignStatus::NotStarted);
        let g = ready_group(vec![p("a", Some(1000.0), Some(100.0), Some(1000.0))]);
        assert_eq!(campaign_status(&[&g]), CampaignStatus::ReadyToLaunch);
        let partial = ready_group(vec![p("a", None, Some(100.0), Some(1000.0))]);
        assert_eq!(campaign_status(&[&g, &partial]), CampaignStatus::InProgress);
        assert_eq!(
            jtbd_status(&[(true, &g), (false, &Group::default())]),
            crate::gate0::BlockStatus::Ready
        );
        assert_eq!(
            jtbd_status(&[(false, &g)]),
            crate::gate0::BlockStatus::InProgress
        );
        assert_eq!(jtbd_status(&[]), crate::gate0::BlockStatus::NotStarted);
    }

    #[test]
    fn direct_search_launch_priorities() {
        let cheap = ready_group(vec![p("a", Some(100.0), Some(10.0), Some(50.0))]);
        let dear = ready_group(vec![p("b", Some(100.0), Some(10.0), Some(100.0))]);
        let none = ready_group(vec![p("c", None, None, None)]);
        assert_eq!(
            launch_priorities(&[
                (true, &dear),
                (true, &cheap),
                (true, &none),
                (false, &cheap)
            ]),
            vec![Some(2), Some(1), None, None]
        );
    }

    #[test]
    fn direct_search_approved_plan_proposal() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 6).unwrap();
        let per = period(None, None, today);
        let ctx = plan_context(&HashMap::new());
        assert_eq!(ctx.time_zone, "Europe/Moscow");
        assert_eq!(ctx.conversion_definition, "Конверсии");
        let s = summary(&[], 0);
        let p0 = plan_proposal(&s, totals(&[]), per, &ctx);
        assert_eq!(
            p0.missing,
            vec![
                PlanMissing::Dates,
                PlanMissing::Groups,
                PlanMissing::Clicks,
                PlanMissing::Budget,
                PlanMissing::Currency
            ]
        );
        let g = ready_group(vec![p("a", Some(3000.0), Some(300.0), Some(3000.0))]);
        let s = summary(&[&g], 0);
        let dated = period(Some(today), Some(today + Duration::days(14)), today);
        let mut stored = HashMap::new();
        stored.insert(Field::Currency, "RUB".to_owned());
        let p1 = plan_proposal(&s, totals(&[&g]), dated, &plan_context(&stored));
        assert!(p1.missing.is_empty());
        assert_eq!(p1.clicks, Some(150.0));
        assert_eq!(p1.spend, Some(1500.0));
        assert_eq!(p1.impressions, Some(1500.0));
        assert_eq!(
            normalize_field(Field::Currency, " rub "),
            Ok("RUB".to_owned())
        );
        assert_eq!(
            normalize_field(Field::TimeZone, "Mars/Base"),
            Err(SearchError::TimeZone)
        );
    }

    #[test]
    fn direct_search_campaign_urls() {
        assert_eq!(
            landing_url("https://pizza.ru/margarita?utm_source=x#top"),
            "https://pizza.ru/margarita"
        );
        assert_eq!(landing_url("https://pizza.ru"), "https://pizza.ru/");
        assert_eq!(landing_url("pizza.ru"), "");
        assert_eq!(
            final_url("https://pizza.ru/", "utm_source=yandex"),
            "https://pizza.ru/?utm_source=yandex"
        );
        assert_eq!(final_url("https://pizza.ru/", ""), "");
        assert_eq!(
            campaign_name("Маргарита"),
            "Яндекс Директ / Поиск - Маргарита"
        );
    }

    #[test]
    fn direct_search_group_editing() {
        let c = Content::default();
        assert_eq!(
            (c.ads.len(), c.callouts.len(), c.sitelinks.len()),
            (1, 4, 1)
        );
        let c = apply(
            &c,
            &Edit::Ad {
                index: 0,
                field: AdField::Title,
                value: "Пицца".into(),
            },
        )
        .unwrap();
        assert_eq!(c.ads[0].title, "Пицца");
        let long = "а".repeat(AD_TITLE_MAX + 1);
        assert_eq!(
            apply(
                &c,
                &Edit::Ad {
                    index: 0,
                    field: AdField::Title,
                    value: long
                }
            ),
            Err(EditError::TooLong)
        );
        let c = apply(&c, &Edit::AdAdd)
            .and_then(|c| apply(&c, &Edit::AdAdd))
            .unwrap();
        assert_eq!(apply(&c, &Edit::AdAdd), Err(EditError::Limit));
        assert_eq!(
            apply(
                &c,
                &Edit::Callout {
                    index: 9,
                    value: "x".into()
                }
            ),
            Err(EditError::NoItem)
        );
        let c = apply(&c, &Edit::CalloutRemove { index: 0 }).unwrap();
        assert_eq!(c.callouts.len(), 3);
        assert_eq!(desired_leads("-2"), Some(-2.0));
        assert_eq!(desired_leads("12"), Some(12.0));
        assert_eq!(desired_leads("abc"), None);
    }

    #[test]
    fn direct_search_group_phrases() {
        let jtbd: Vec<String> = ["a", "b", "c", "d"].map(String::from).to_vec();
        let excluded = vec!["b".to_owned()];
        let taken: HashSet<String> = ["c".to_owned()].into();
        assert_eq!(
            initial_phrases(&jtbd, &excluded, &taken, &HashSet::new()),
            vec!["a", "d"]
        );
        let flagged = HashSet::from(["d".to_owned()]);
        assert_eq!(
            initial_phrases(&jtbd, &excluded, &taken, &flagged),
            vec!["a"]
        );
        assert_eq!(add_phrase(&[], "d", &excluded, &taken).unwrap(), vec!["d"]);
        let own = vec!["a".to_owned()];
        assert_eq!(
            add_phrase(&own, "b", &excluded, &taken),
            Err(PhraseError::Excluded)
        );
        assert_eq!(
            add_phrase(&own, "c", &excluded, &taken),
            Err(PhraseError::Taken)
        );
        assert_eq!(
            add_phrase(&own, "d", &excluded, &taken).unwrap(),
            vec!["a", "d"]
        );
        let full: Vec<String> = (0..MAX_PHRASES).map(|i| i.to_string()).collect();
        assert_eq!(
            add_phrase(&full, "x", &[], &HashSet::new()),
            Err(PhraseError::Limit)
        );
    }
}
