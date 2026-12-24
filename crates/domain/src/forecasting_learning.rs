//! Gate 5 «Стратегия и прогнозирование» · Продукт/Услуга: «Цикл обучения» (docs/domain/02-gates-3-5.md «Цикл
//! обучения · Продукт/Услуга (live 2.3.526)»).
//!
//! Legacy `gate8-workbench.js` `GURU-LEARNING-LOOP-V1` (`GllMath`, `gllAladdin`, `gllBuildLock`, `gllDiagnose`,
//! `gllUpdate`, `gllDecision`, `gllKnowledge`): six steps per product — 1 fix the forecast before launch, 2 the
//! execution journal, 3 miss diagnosis, 4 model update, 5 decision, 6 knowledge base. A lock is immutable and
//! identified by a content hash; the journal and the closed cycles only grow. The statistics are plain numbers
//! (`f64`): Beta posteriors, binomial tails and normal quantiles have no exact decimal form.
//!
//! No measurement source (Evaluation snapshots of a campaign) is ported, so the facts of a cycle come from its
//! journal and Aladdin's column holds only the product budget and the rates of the last closed cycle.

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::forecasting_funnel::Stage;
use crate::goal::Metric;
use crate::passport_metrics::Range;

/// Stored with every lock (legacy `modelVersion`).
pub const VERSION: &str = "guru-learning-loop-v1";
/// The weight of a prior estimate in a Bayesian update, in observations.
pub const PRIOR_WEIGHT: f64 = 50.0;
/// The 80 % interval of a normal distribution is ±1.2816σ.
const Z80: f64 = 1.2816;

/// A chain link of the forecast (legacy `GLL_LINKS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = LearningLink)]
pub enum Link {
    /// «Бюджет».
    Budget,
    /// «Показы» · Узнал (Aware).
    Impressions,
    /// «CTR» · Понравился (Appeal).
    Ctr,
    /// «Конверсия сайта (клик → заявка)» · Покупает (Act).
    SiteConversion,
    /// «Конверсия в продажу (заявка → продажа)» · Покупает (Act).
    SaleConversion,
    /// «Средний чек» · Покупает (Act).
    AverageCheck,
}

/// How a link's values read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = LearningValueKind)]
pub enum ValueKind {
    /// ₽, no decimals.
    Money,
    /// Pieces.
    Count,
    /// A share 0–1 shown in %.
    Rate,
}

impl Link {
    pub const ALL: [Link; 6] = [
        Link::Budget,
        Link::Impressions,
        Link::Ctr,
        Link::SiteConversion,
        Link::SaleConversion,
        Link::AverageCheck,
    ];

    pub fn kind(self) -> ValueKind {
        match self {
            Link::Budget | Link::AverageCheck => ValueKind::Money,
            Link::Impressions => ValueKind::Count,
            _ => ValueKind::Rate,
        }
    }

    /// «Этап 5A»; the budget has none («—»).
    pub fn stage(self) -> Option<Stage> {
        match self {
            Link::Budget => None,
            Link::Impressions => Some(Stage::Aware),
            Link::Ctr => Some(Stage::Appeal),
            _ => Some(Stage::Act),
        }
    }

    /// The fact counts a rate is made of (legacy `gllRateParts`).
    fn rate_parts(self) -> Option<(FactKey, FactKey)> {
        match self {
            Link::Ctr => Some((FactKey::Clicks, FactKey::Impressions)),
            Link::SiteConversion => Some((FactKey::Leads, FactKey::Clicks)),
            Link::SaleConversion => Some((FactKey::Sales, FactKey::Leads)),
            _ => None,
        }
    }
}

const RATES: [Link; 3] = [Link::Ctr, Link::SiteConversion, Link::SaleConversion];

fn num(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite())
}

/// The statistics of the loop (legacy `GllMath`).
pub mod math {
    use super::*;

    /// ln Γ(x), Lanczos (g = 7).
    pub fn lgamma(x: f64) -> f64 {
        const C: [f64; 8] = [
            676.5203681218851,
            -1259.1392167224028,
            771.323_428_777_653_1,
            -176.615_029_162_140_6,
            12.507343278686905,
            -0.13857109526572012,
            9.984_369_578_019_572e-6,
            1.5056327351493116e-7,
        ];
        if x < 0.5 {
            return (PI / (PI * x).sin().abs()).ln() - lgamma(1.0 - x);
        }
        let x = x - 1.0;
        let mut a = 0.999_999_999_999_809_9;
        let t = x + 7.5;
        for (i, c) in C.iter().enumerate() {
            a += c / (x + i as f64 + 1.0);
        }
        0.5 * (2.0 * PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
    }

    fn betacf(x: f64, a: f64, b: f64) -> f64 {
        let tiny = |v: f64| if v.abs() < 1e-300 { 1e-300 } else { v };
        let mut c = 1.0;
        let mut d = 1.0 / tiny(1.0 - (a + b) * x / (a + 1.0));
        let mut h = d;
        for m in 1..=300 {
            let m = f64::from(m);
            let m2 = 2.0 * m;
            let aa = m * (b - m) * x / ((a + m2 - 1.0) * (a + m2));
            d = 1.0 / tiny(1.0 + aa * d);
            c = tiny(1.0 + aa / c);
            h *= d * c;
            let aa = -(a + m) * (a + b + m) * x / ((a + m2) * (a + m2 + 1.0));
            d = 1.0 / tiny(1.0 + aa * d);
            c = tiny(1.0 + aa / c);
            let delta = d * c;
            h *= delta;
            if (delta - 1.0).abs() < 1e-12 {
                break;
            }
        }
        h
    }

    /// The regularized incomplete beta I_x(a, b) = P(p ≤ x) for p ~ Beta(a, b).
    pub fn beta_cdf(x: f64, a: f64, b: f64) -> f64 {
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        let front = (lgamma(a + b) - lgamma(a) - lgamma(b) + a * x.ln() + b * (1.0 - x).ln()).exp();
        if x < (a + 1.0) / (a + b + 2.0) {
            front * betacf(x, a, b) / a
        } else {
            1.0 - front * betacf(1.0 - x, b, a) / b
        }
    }

    /// The q-quantile of Beta(a, b) by bisection (80 steps).
    pub fn beta_quantile(q: f64, a: f64, b: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..80 {
            let mid = (lo + hi) / 2.0;
            if beta_cdf(mid, a, b) < q {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) / 2.0
    }

    /// The standard normal quantile (Acklam).
    pub fn norm_quantile(p: f64) -> f64 {
        const A: [f64; 6] = [
            -39.69683028665376,
            220.9460984245205,
            -275.9285104469687,
            138.357751867269,
            -30.66479806614716,
            2.506628277459239,
        ];
        const B: [f64; 5] = [
            -54.47609879822406,
            161.5858368580409,
            -155.6989798598866,
            66.80131188771972,
            -13.28068155288572,
        ];
        const C: [f64; 6] = [
            -0.007784894002430293,
            -0.3223964580411365,
            -2.400758277161838,
            -2.549732539343734,
            4.374664141464968,
            2.938163982698783,
        ];
        const D: [f64; 4] = [
            0.007784695709041462,
            0.3224671290700398,
            2.445134137142996,
            3.754408661907416,
        ];
        let low = 0.02425;
        let tail = |q: f64| {
            (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
                / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
        };
        if p < low {
            return tail((-2.0 * p.ln()).sqrt());
        }
        if p > 1.0 - low {
            return -tail((-2.0 * (1.0 - p).ln()).sqrt());
        }
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    }

    /// P(X ≤ k) for X ~ Binomial(n, p).
    pub fn binom_cdf(k: f64, n: f64, p: f64) -> f64 {
        if !(k.is_finite() && n.is_finite() && p.is_finite()) || n < 0.0 || k < 0.0 {
            return f64::NAN;
        }
        if k >= n || p <= 0.0 {
            return 1.0;
        }
        if p >= 1.0 {
            return 0.0;
        }
        let mut sum = 0.0;
        let mut i = 0.0;
        while i <= k.floor() {
            sum += (lgamma(n + 1.0) - lgamma(i + 1.0) - lgamma(n - i + 1.0)
                + i * p.ln()
                + (n - i) * (1.0 - p).ln())
            .exp();
            i += 1.0;
        }
        sum.min(1.0)
    }

    /// How many clicks show at least one event with 95 % confidence.
    pub fn clicks_for_one(p: f64) -> Option<f64> {
        (p.is_finite() && p > 0.0 && p < 1.0).then(|| (0.05f64.ln() / (1.0 - p).ln()).ceil())
    }

    /// The range of a rate: Beta from k of n (or a prior's a, b plus k of n), widened by the calibration factor (the
    /// effective volume divided by factor²).
    pub fn rate_range(
        k: Option<f64>,
        n: Option<f64>,
        factor: f64,
        prior: Option<(f64, f64)>,
    ) -> Option<Band> {
        let (k, n) = (num(k)?, num(n)?);
        if n < 0.0 || k < 0.0 || k > n || (prior.is_none() && n <= 0.0) {
            return None;
        }
        let (a, b) = match prior {
            Some((pa, pb)) => (pa + k, pb + n - k),
            None => (k + 0.5, n - k + 0.5),
        };
        let f = if factor.is_finite() && factor > 1.0 {
            factor
        } else {
            1.0
        };
        let (a, b) = ((a / (f * f)).max(0.05), (b / (f * f)).max(0.05));
        Some(Band {
            p10: Some(beta_quantile(0.1, a, b)),
            p50: Some(beta_quantile(0.5, a, b)),
            p90: Some(beta_quantile(0.9, a, b)),
            a: Some(a),
            b: Some(b),
        })
    }

    /// A Bayesian update: a prior estimate p with `weight` observations plus k successes of n.
    pub fn update_rate(
        p: Option<f64>,
        weight: f64,
        k: Option<f64>,
        n: Option<f64>,
    ) -> Option<RateUpdate> {
        let (p, k, n) = (num(p)?, num(k)?, num(n)?);
        if p <= 0.0 || p >= 1.0 || n < 0.0 || k < 0.0 || k > n {
            return None;
        }
        let w = if weight.is_finite() && weight > 0.0 {
            weight
        } else {
            PRIOR_WEIGHT
        };
        let (a, b) = (p * w + k, (1.0 - p) * w + (n - k));
        Some(RateUpdate {
            prior: p,
            weight: w,
            k,
            n,
            a,
            b,
            mean: a / (a + b),
            p10: beta_quantile(0.1, a, b),
            p90: beta_quantile(0.9, a, b),
        })
    }

    /// The range of a volume from the spread of the daily pace (needs ≥ 3 observations).
    pub fn count_range(point: Option<f64>, daily: &[f64], factor: f64) -> Option<Band> {
        let point = num(point)?;
        let rows: Vec<f64> = daily.iter().copied().filter(|v| v.is_finite()).collect();
        let only = Band {
            p50: Some(point),
            ..Band::default()
        };
        if rows.len() < 3 {
            return Some(only);
        }
        let len = rows.len() as f64;
        let mean = rows.iter().sum::<f64>() / len;
        if mean <= 0.0 || mean.is_nan() {
            return Some(only);
        }
        let sd = (rows.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (len - 1.0)).sqrt();
        let f = if factor.is_finite() && factor > 1.0 {
            factor
        } else {
            1.0
        };
        let half = Z80 * sd / mean * point * f;
        Some(Band {
            p10: Some((point - half).max(0.0)),
            p50: Some(point),
            p90: Some(point + half),
            a: None,
            b: None,
        })
    }

    /// Calibration: when facts fall into the 80 % range less often than 80 % (≥ 5 cases), ranges widen.
    pub fn calibration_factor(hits: u32, total: u32) -> f64 {
        if total < 5 {
            return 1.0;
        }
        let coverage = f64::from(hits) / f64::from(total);
        if coverage >= 0.8 {
            return 1.0;
        }
        let z = norm_quantile((1.0 + coverage.max(0.05)) / 2.0);
        (Z80 / z).min(4.0)
    }

    /// The weight of a source by how often it was closer to the fact (Laplace smoothing).
    pub fn source_weights(hypothesis: u32, aladdin: u32) -> Weights {
        let h = f64::from(hypothesis + 1) / f64::from(hypothesis + aladdin + 2);
        Weights {
            hypothesis: h,
            aladdin: 1.0 - h,
        }
    }

    /// FNV-1a 32 over the UTF-16 code units (legacy `charCodeAt`), 8 hex digits.
    pub fn hash(text: &str) -> String {
        let mut h: u32 = 0x811c_9dc5;
        for u in text.encode_utf16() {
            h ^= u32::from(u);
            h = h.wrapping_mul(0x0100_0193);
        }
        format!("{h:08x}")
    }
}

/// A P10 – P50 – P90 range; `a`, `b` are the Beta parameters of a rate.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningBand)]
pub struct Band {
    pub p10: Option<f64>,
    pub p50: Option<f64>,
    pub p90: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub b: Option<f64>,
}

/// «гипотеза X %, Aladdin Y %».
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningWeights)]
pub struct Weights {
    pub hypothesis: f64,
    pub aladdin: f64,
}

/// A Bayesian update of one rate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningRateUpdate)]
pub struct RateUpdate {
    pub prior: f64,
    pub weight: f64,
    pub k: f64,
    pub n: f64,
    pub a: f64,
    pub b: f64,
    pub mean: f64,
    pub p10: f64,
    pub p90: f64,
}

/// One link of a lock: «Моя гипотеза» and «Прогноз Aladdin».
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningChainItem)]
pub struct ChainItem {
    pub link: Option<Link>,
    /// A rate as a share 0–1.
    pub hypothesis: Option<f64>,
    pub aladdin: Option<Band>,
}

impl ChainItem {
    /// Aladdin's P50, else the hypothesis (legacy `gllPoint`).
    fn point(&self) -> Option<f64> {
        num(self.aladdin.as_ref().and_then(|a| a.p50)).or(num(self.hypothesis))
    }
}

/// Derived volumes of a lock (Aladdin's forecast values).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningDerived)]
pub struct Derived {
    pub clicks: Band,
    pub leads: Band,
    pub sales: Band,
    pub revenue: Band,
}

/// The goal a lock was made for.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningGoal)]
pub struct LockGoal {
    #[schema(value_type = Option<String>)]
    pub metric: Option<Metric>,
    pub target: Option<f64>,
    /// `YYYY-MM-DD` or "".
    pub deadline: String,
    pub allowed_cost: Option<f64>,
}

/// «1. Фиксация до запуска»: an immutable forecast of one product (legacy `gllBuildLock`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningLock)]
pub struct Lock {
    pub model_version: String,
    pub product_id: Uuid,
    pub product_name: String,
    /// The product's category («Без категории»).
    pub niche: String,
    /// The campaign's tool («Канал не указан»).
    pub channel: String,
    pub calibration_factor: f64,
    pub weights: Weights,
    pub goal: LockGoal,
    pub period: Range,
    pub baseline: Range,
    /// In [`Link::ALL`] order.
    pub chain: Vec<ChainItem>,
    pub derived: Derived,
    /// «Что решили делать».
    pub decision_plan: String,
    pub content_hash: String,
}

#[derive(Serialize)]
struct LockBody<'a> {
    product_id: Uuid,
    period: &'a Range,
    goal: &'a LockGoal,
    chain: &'a [ChainItem],
    derived: &'a Derived,
    decision_plan: &'a str,
}

impl Lock {
    /// The content hash over what the lock promises (legacy `gllLockBody`).
    pub fn body_hash(&self) -> String {
        let body = LockBody {
            product_id: self.product_id,
            period: &self.period,
            goal: &self.goal,
            chain: &self.chain,
            derived: &self.derived,
            decision_plan: &self.decision_plan,
        };
        math::hash(&serde_json::to_string(&body).unwrap_or_default())
    }

    /// The content still matches its hash.
    pub fn intact(&self) -> bool {
        self.body_hash() == self.content_hash
    }

    pub fn item(&self, link: Link) -> ChainItem {
        self.chain
            .iter()
            .find(|c| c.link == Some(link))
            .cloned()
            .unwrap_or_default()
    }
}

/// Aladdin's column for a new lock (legacy `gllAladdin`).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[schema(as = LearningForecast)]
pub struct Forecast {
    /// In [`Link::ALL`] order; `None` → «Недостаточно данных».
    pub chain: Vec<Option<Band>>,
    pub derived: Derived,
    /// > 1: «расширен калибровкой ×N».
    pub factor: f64,
    pub weights: Weights,
    pub niche: String,
    pub channel: String,
}

/// The rates of the last closed cycle of the product, which become the next priors.
pub type Posteriors = Vec<LinkRate>;

/// The updated estimate of one rate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningLinkRate)]
pub struct LinkRate {
    pub link: Link,
    pub update: RateUpdate,
}

/// «Промахи»: how often a miss type occurred.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningMissCount)]
pub struct MissCount {
    pub miss: Miss,
    pub count: u32,
}

/// Aladdin's forecast per link: the product budget for the period; each rate from the last closed cycle's
/// posterior, widened by the calibration of the niche and channel. Without measured campaign facts there is no
/// volume, average check or derived value.
pub fn forecast(
    budget: Option<f64>,
    last: Option<&Posteriors>,
    knowledge: &[KnowledgeRow],
    niche: &str,
    channel: &str,
) -> Forecast {
    let group = knowledge
        .iter()
        .find(|g| g.niche == niche && g.channel == channel);
    let factor = group.map_or(1.0, |g| g.calibration);
    let chain = Link::ALL
        .into_iter()
        .map(|link| match link {
            Link::Budget => num(budget).map(|v| Band {
                p50: Some(v),
                ..Band::default()
            }),
            l if l.rate_parts().is_some() => last
                .and_then(|r| r.iter().find(|x| x.link == l))
                .and_then(|x| {
                    math::rate_range(Some(0.0), Some(0.0), factor, Some((x.update.a, x.update.b)))
                }),
            // Impressions and the average check need the baseline's campaign facts.
            _ => None,
        })
        .collect();
    Forecast {
        chain,
        derived: Derived::default(),
        factor,
        weights: group.map_or(math::source_weights(0, 0), |g| g.weights),
        niche: niche.to_owned(),
        channel: channel.to_owned(),
    }
}

/// Why a lock cannot be made yet (the form's note, legacy `gllSection` `block`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = LearningBlock)]
pub enum Block {
    /// «Нет цели продукта (показатель и целевое значение).»
    NoGoal,
    /// «Нет точного периода прогноза.»
    NoPeriod,
    /// «Период прогноза уже начался.»
    Started,
}

/// What a lock is made against.
#[derive(Debug, Clone)]
pub struct LockContext<'a> {
    pub product_id: Uuid,
    pub product_name: &'a str,
    /// The product goal is valid (a metric and a target).
    pub goal_valid: bool,
    pub goal: LockGoal,
    /// The baseline and forecast periods when the forecast period is set.
    pub periods: Option<(Range, Range)>,
    /// `YYYY-MM-DD`.
    pub today: &'a str,
    pub forecast: &'a Forecast,
}

/// The form's block (legacy order: goal, period, started).
pub fn block(c: &LockContext<'_>) -> Option<Block> {
    if !c.goal_valid {
        Some(Block::NoGoal)
    } else if c.periods.is_none() {
        Some(Block::NoPeriod)
    } else if c
        .periods
        .as_ref()
        .is_some_and(|(_, after)| after.start.as_str() < c.today)
    {
        Some(Block::Started)
    } else {
        None
    }
}

/// Why a write was refused (legacy refusal texts; the UI words them).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("no product goal")]
    NoGoal,
    #[error("no forecast period")]
    NoPeriod,
    #[error("the forecast period has started")]
    Started,
    #[error("invalid value")]
    Value(Link),
    #[error("a rate over 100%")]
    RateOver(Link),
    #[error("nothing to fix")]
    Empty,
    #[error("already fixed")]
    Duplicate,
    #[error("journal numbers")]
    JournalNumber,
    #[error("journal dates")]
    JournalDate,
    #[error("an empty journal entry")]
    JournalEmpty,
    #[error("the cycle is closed")]
    Closed,
    #[error("the forecast period has not ended")]
    NotEnded,
}

impl Refusal {
    /// A stable code for the API.
    pub fn code(self) -> &'static str {
        match self {
            Refusal::NoGoal => "no_goal",
            Refusal::NoPeriod => "no_period",
            Refusal::Started => "started",
            Refusal::Value(_) => "value",
            Refusal::RateOver(_) => "rate_over",
            Refusal::Empty => "empty",
            Refusal::Duplicate => "duplicate",
            Refusal::JournalNumber => "journal_number",
            Refusal::JournalDate => "journal_date",
            Refusal::JournalEmpty => "journal_empty",
            Refusal::Closed => "closed",
            Refusal::NotEnded => "not_ended",
        }
    }

    /// The link a value refusal names.
    pub fn link(self) -> Option<Link> {
        match self {
            Refusal::Value(l) | Refusal::RateOver(l) => Some(l),
            _ => None,
        }
    }
}

/// A typed value that is not a number ≥ 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a number ≥ 0")]
pub struct Invalid;

/// A typed number as legacy reads it (`gllParse`): spaces dropped, the first «,» is a decimal point; empty →
/// `None`; not a number ≥ 0 → `Err`.
pub fn parse(value: &str) -> Result<Option<f64>, Invalid> {
    let text: String = value.chars().filter(|c| !c.is_whitespace()).collect();
    let text = text.replacen(',', ".", 1);
    if text.is_empty() {
        return Ok(None);
    }
    match text.parse::<f64>() {
        Ok(v) if v.is_finite() && v >= 0.0 => Ok(Some(v)),
        _ => Err(Invalid),
    }
}

/// «Зафиксировать прогноз до запуска» (legacy `gllBuildLock`). `hypotheses` are as typed, in [`Link::ALL`] order;
/// rates in %.
pub fn build_lock(
    c: &LockContext<'_>,
    hypotheses: &[String; 6],
    decision_plan: &str,
    existing: &[String],
) -> Result<Lock, Refusal> {
    if !c.goal_valid {
        return Err(Refusal::NoGoal);
    }
    let Some((before, after)) = c.periods.clone() else {
        return Err(Refusal::NoPeriod);
    };
    if after.start.as_str() < c.today {
        return Err(Refusal::Started);
    }
    let mut chain = Vec::new();
    for (i, link) in Link::ALL.into_iter().enumerate() {
        let raw = parse(&hypotheses[i]).map_err(|_| Refusal::Value(link))?;
        let hypothesis = match (raw, link.kind()) {
            (Some(v), ValueKind::Rate) => Some(v / 100.0),
            (v, _) => v,
        };
        if link.kind() == ValueKind::Rate && hypothesis.is_some_and(|h| h > 1.0) {
            return Err(Refusal::RateOver(link));
        }
        chain.push(ChainItem {
            link: Some(link),
            hypothesis,
            aladdin: c.forecast.chain.get(i).cloned().flatten(),
        });
    }
    if !chain.iter().any(|item| {
        num(item.hypothesis).is_some() || num(item.aladdin.as_ref().and_then(|a| a.p50)).is_some()
    }) {
        return Err(Refusal::Empty);
    }
    let mut lock = Lock {
        model_version: format!("gate8-evidence-model-v3.2 + {VERSION}"),
        product_id: c.product_id,
        product_name: c.product_name.to_owned(),
        niche: c.forecast.niche.clone(),
        channel: c.forecast.channel.clone(),
        calibration_factor: c.forecast.factor,
        weights: c.forecast.weights,
        goal: c.goal.clone(),
        period: after,
        baseline: before,
        chain,
        derived: c.forecast.derived.clone(),
        decision_plan: decision_plan.trim().to_owned(),
        content_hash: String::new(),
    };
    lock.content_hash = lock.body_hash();
    if existing.contains(&lock.content_hash) {
        return Err(Refusal::Duplicate);
    }
    Ok(lock)
}

/// «Да» / «Нет» of a journal check («Не проверено» = absent).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = LearningYesNo)]
pub enum YesNo {
    Yes,
    No,
}

/// «2. Журнал исполнения»: one entry (legacy `GLL_JOURNAL_FIELDS`); absent = not filled.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningJournalEntry)]
pub struct JournalEntry {
    /// «Дата записи».
    pub date: Option<String>,
    /// «Потрачено, ₽».
    pub spend: Option<f64>,
    /// «Дата запуска».
    pub launch_date: Option<String>,
    /// «Публикаций».
    pub publications: Option<f64>,
    /// «Объявления прошли модерацию».
    pub moderation: Option<YesNo>,
    /// «Цель Метрики срабатывает».
    pub goal_ok: Option<YesNo>,
    /// «Тестовая заявка дошла до CRM».
    pub test_lead_ok: Option<YesNo>,
    /// «Показы (если нет отчёта Директа)».
    pub impressions: Option<f64>,
    /// «Клики».
    pub clicks: Option<f64>,
    /// «Заявки».
    pub leads: Option<f64>,
    /// «Продажи».
    pub sales: Option<f64>,
    /// «Выручка, ₽».
    pub revenue: Option<f64>,
    /// «Отказы, %».
    pub bounce: Option<f64>,
    /// «Внешние факторы: сезонность, ставки конкурентов, спрос Вордстата».
    pub external: Option<String>,
    /// «Комментарий».
    pub note: Option<String>,
}

/// A journal entry as typed: numbers and dates as text, checks `yes` / `no` / "".
#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[schema(as = LearningJournalInput)]
pub struct JournalInput {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub spend: String,
    #[serde(default)]
    pub launch_date: String,
    #[serde(default)]
    pub publications: String,
    #[serde(default)]
    pub moderation: String,
    #[serde(default)]
    pub goal_ok: String,
    #[serde(default)]
    pub test_lead_ok: String,
    #[serde(default)]
    pub impressions: String,
    #[serde(default)]
    pub clicks: String,
    #[serde(default)]
    pub leads: String,
    #[serde(default)]
    pub sales: String,
    #[serde(default)]
    pub revenue: String,
    #[serde(default)]
    pub bounce: String,
    #[serde(default)]
    pub external: String,
    #[serde(default)]
    pub note: String,
}

/// Max characters of a journal text.
pub const JOURNAL_TEXT_MAX: usize = 2000;

/// Reads a journal entry (legacy: numbers must parse, at least one field filled).
pub fn journal_entry(i: &JournalInput) -> Result<JournalEntry, Refusal> {
    let number = |v: &str| parse(v).map_err(|_| Refusal::JournalNumber);
    let date = |v: &str| {
        let v = v.trim();
        if v.is_empty() {
            Ok(None)
        } else if crate::passport_metrics::date(v).is_some() {
            Ok(Some(v.to_owned()))
        } else {
            Err(Refusal::JournalDate)
        }
    };
    let check = |v: &str| match v.trim() {
        "yes" => Some(YesNo::Yes),
        "no" => Some(YesNo::No),
        _ => None,
    };
    let text = |v: &str| {
        let v: String = v.trim().chars().take(JOURNAL_TEXT_MAX).collect();
        (!v.is_empty()).then_some(v)
    };
    let e = JournalEntry {
        date: date(&i.date)?,
        spend: number(&i.spend)?,
        launch_date: date(&i.launch_date)?,
        publications: number(&i.publications)?,
        moderation: check(&i.moderation),
        goal_ok: check(&i.goal_ok),
        test_lead_ok: check(&i.test_lead_ok),
        impressions: number(&i.impressions)?,
        clicks: number(&i.clicks)?,
        leads: number(&i.leads)?,
        sales: number(&i.sales)?,
        revenue: number(&i.revenue)?,
        bounce: number(&i.bounce)?,
        external: text(&i.external),
        note: text(&i.note),
    };
    if e == JournalEntry::default() {
        return Err(Refusal::JournalEmpty);
    }
    Ok(e)
}

/// The journal's summary: the last filled value of every field (legacy `gllJournalSummary`).
pub fn summary(entries: &[JournalEntry]) -> JournalEntry {
    let mut s = JournalEntry::default();
    for e in entries {
        macro_rules! last {
            ($($f:ident),*) => { $( if e.$f.is_some() { s.$f = e.$f.clone(); } )* };
        }
        last!(
            date,
            spend,
            launch_date,
            publications,
            moderation,
            goal_ok,
            test_lead_ok,
            impressions,
            clicks,
            leads,
            sales,
            revenue,
            bounce,
            external,
            note
        );
    }
    s
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FactKey {
    Impressions,
    Clicks,
    Leads,
    Sales,
}

/// The fact of a cycle (legacy `gllFacts`): the journal's summary (no campaign report is ported).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningFact)]
pub struct Fact {
    pub spend: Option<f64>,
    pub impressions: Option<f64>,
    pub clicks: Option<f64>,
    pub leads: Option<f64>,
    pub sales: Option<f64>,
    pub revenue: Option<f64>,
}

impl Fact {
    pub fn of(journal: &JournalEntry) -> Fact {
        Fact {
            spend: journal.spend,
            impressions: journal.impressions,
            clicks: journal.clicks,
            leads: journal.leads,
            sales: journal.sales,
            revenue: journal.revenue,
        }
    }

    fn get(&self, k: FactKey) -> Option<f64> {
        num(match k {
            FactKey::Impressions => self.impressions,
            FactKey::Clicks => self.clicks,
            FactKey::Leads => self.leads,
            FactKey::Sales => self.sales,
        })
    }

    /// The fact of a link (legacy `gllFactValue`).
    pub fn value(&self, link: Link) -> Option<f64> {
        match link {
            Link::Budget => num(self.spend),
            Link::AverageCheck => {
                let sales = num(self.sales).filter(|s| *s > 0.0)?;
                Some(num(self.revenue)? / sales)
            }
            Link::Impressions => num(self.impressions),
            l => {
                let (a, b) = l.rate_parts()?;
                let den = self.get(b).filter(|d| *d > 0.0)?;
                Some(self.get(a)? / den)
            }
        }
    }
}

/// How the leads compare with the forecast range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = LearningOutcome)]
pub enum Outcome {
    Nodata,
    Miss,
    Above,
    Hit,
}

/// A step's verdict: «в порядке» / «найдена причина» / «не подтверждено» / «недостаточно данных».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = LearningStepStatus)]
pub enum StepStatus {
    Ok,
    Problem,
    Unconfirmed,
    Nodata,
}

/// «Тип промаха».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = LearningMiss)]
pub enum Miss {
    /// «Измерение».
    Measurement,
    /// «Исполнение».
    Execution,
    /// «Объём».
    Volume,
    /// «Звено».
    Link,
    /// «Внешний фактор».
    External,
}

/// Why the data step reads as it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = LearningDataReason)]
pub enum DataReason {
    /// «Цель Метрики не срабатывает: факт заявок недостоверен.»
    GoalNotFiring,
    /// «Тестовая заявка не дошла до CRM: факт заявок недостоверен.»
    LeadNotDelivered,
    /// «Ноль заявок, а работа цели Метрики и доставка тестовой заявки в CRM не подтверждены в журнале.»
    ZeroLeads,
    /// «Цель и доставка заявки подтверждены.»
    Confirmed,
    /// «Проверка цели и тестовой заявки не отмечена в журнале.»
    NotMarked,
}

/// One step of «3–5. Разбор» (legacy `gllDiagnose` steps); the UI words them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = LearningStep)]
pub enum Step {
    /// «Данные».
    Data {
        status: StepStatus,
        reason: DataReason,
    },
    /// «Факт»: «Недостаточно данных: нет факта заявок или прогноза заявок.»
    Fact,
    /// «Результат»: in the range («Факт заявок в диапазоне прогноза.») or above.
    Result { above: bool },
    /// «Исполнение».
    Execution {
        status: StepStatus,
        /// «Объявления не прошли модерацию.»
        moderation_failed: bool,
        spent: Option<f64>,
        budget: Option<f64>,
    },
    /// «Объём».
    Volume {
        status: StepStatus,
        p: Option<f64>,
        clicks: Option<f64>,
        leads: Option<f64>,
        chance: Option<f64>,
    },
    /// «Изучает (Ask)»: bounce has no forecast range.
    Bounce { bounce: Option<f64> },
    /// «<stage> · <link>».
    Link {
        link: Link,
        status: StepStatus,
        value: Option<f64>,
        low: Option<f64>,
        high: Option<f64>,
    },
    /// «Внешние факторы».
    External {
        status: StepStatus,
        text: Option<String>,
    },
}

/// «3. Разбор промаха».
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningDiagnosis)]
pub struct Diagnosis {
    pub outcome: Outcome,
    pub steps: Vec<Step>,
    pub miss: Option<Miss>,
    pub broken_link: Option<Link>,
    pub clicks_needed: Option<f64>,
}

/// Diagnosis order: data → execution → volume → the first broken 5A link → external (legacy `gllDiagnose`).
pub fn diagnose(lock: &Lock, fact: &Fact, journal: &JournalEntry) -> Diagnosis {
    let leads = &lock.derived.leads;
    let mut outcome = Outcome::Nodata;
    if let (Some(l), Some(p50)) = (num(fact.leads), num(leads.p50)) {
        let low = num(leads.p10).unwrap_or(p50);
        let high = num(leads.p90).unwrap_or(p50);
        outcome = if l < low {
            Outcome::Miss
        } else if l > high {
            Outcome::Above
        } else {
            Outcome::Hit
        };
    }
    let confirmed = journal.goal_ok == Some(YesNo::Yes) && journal.test_lead_ok == Some(YesNo::Yes);
    let mut miss: Option<Miss> = None;
    let mut steps = Vec::new();
    let data = if journal.goal_ok == Some(YesNo::No) {
        Some(DataReason::GoalNotFiring)
    } else if journal.test_lead_ok == Some(YesNo::No) {
        Some(DataReason::LeadNotDelivered)
    } else if fact.leads == Some(0.0) && !confirmed {
        Some(DataReason::ZeroLeads)
    } else {
        None
    };
    if data.is_some() {
        miss = Some(Miss::Measurement);
    }
    steps.push(Step::Data {
        status: match (data, confirmed) {
            (Some(_), _) => StepStatus::Problem,
            (None, true) => StepStatus::Ok,
            (None, false) => StepStatus::Unconfirmed,
        },
        reason: data.unwrap_or(if confirmed {
            DataReason::Confirmed
        } else {
            DataReason::NotMarked
        }),
    });
    let done = |steps, miss, link, clicks| Diagnosis {
        outcome,
        steps,
        miss,
        broken_link: link,
        clicks_needed: clicks,
    };
    if miss.is_none() && outcome == Outcome::Nodata {
        steps.push(Step::Fact);
        return done(steps, None, None, None);
    }
    if miss.is_none() && matches!(outcome, Outcome::Hit | Outcome::Above) {
        steps.push(Step::Result {
            above: outcome == Outcome::Above,
        });
        return done(steps, None, None, None);
    }
    // Execution.
    if miss.is_none() {
        let budget = lock.item(Link::Budget);
        let budget = num(budget.hypothesis).or(budget.point());
        let spent = num(fact.spend);
        let moderation = journal.moderation == Some(YesNo::No);
        let under = matches!((budget, spent), (Some(b), Some(s)) if b > 0.0 && s < b * 0.8);
        if moderation || under {
            miss = Some(Miss::Execution);
        }
        steps.push(Step::Execution {
            status: if miss.is_some() {
                StepStatus::Problem
            } else if spent.is_some() {
                StepStatus::Ok
            } else {
                StepStatus::Unconfirmed
            },
            moderation_failed: moderation,
            spent,
            budget,
        });
    }
    // Volume.
    let mut clicks_needed = None;
    if miss.is_none() {
        let p = lock.item(Link::SiteConversion).point();
        let (n, k) = (num(fact.clicks), num(fact.leads));
        match (p, n, k) {
            (Some(p), Some(n), Some(k)) if p > 0.0 => {
                let chance = math::binom_cdf(k, n, p);
                if chance >= 0.05 {
                    let observed = if n > 0.0 { k / n } else { 0.0 };
                    clicks_needed = if k == 0.0 {
                        math::clicks_for_one(p)
                    } else if observed < p {
                        Some(((1.645 * (p * (1.0 - p)).sqrt() / (p - observed)).powi(2)).ceil())
                    } else {
                        None
                    };
                    miss = Some(Miss::Volume);
                }
                steps.push(Step::Volume {
                    status: if miss.is_some() {
                        StepStatus::Problem
                    } else {
                        StepStatus::Ok
                    },
                    p: Some(p),
                    clicks: Some(n),
                    leads: Some(k),
                    chance: Some(chance),
                });
            }
            _ => steps.push(Step::Volume {
                status: StepStatus::Nodata,
                p: None,
                clicks: None,
                leads: None,
                chance: None,
            }),
        }
    }
    // The first 5A link below its range.
    let mut broken = None;
    if miss.is_none() {
        for link in [
            Some(Link::Impressions),
            Some(Link::Ctr),
            None,
            Some(Link::SiteConversion),
            Some(Link::SaleConversion),
            Some(Link::AverageCheck),
        ] {
            let Some(link) = link else {
                steps.push(Step::Bounce {
                    bounce: num(journal.bounce),
                });
                continue;
            };
            let item = lock.item(link);
            let value = fact.value(link);
            let band = item.aladdin.unwrap_or_default();
            let (low, high) = (num(band.p10), num(band.p90));
            let (Some(v), Some(l)) = (value, low) else {
                steps.push(Step::Link {
                    link,
                    status: StepStatus::Nodata,
                    value,
                    low,
                    high,
                });
                continue;
            };
            let problem = v < l;
            steps.push(Step::Link {
                link,
                status: if problem {
                    StepStatus::Problem
                } else {
                    StepStatus::Ok
                },
                value,
                low,
                high,
            });
            if problem {
                miss = Some(Miss::Link);
                broken = Some(link);
                break;
            }
        }
    }
    // External factors.
    if miss.is_none() {
        let text = journal
            .external
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned);
        if text.is_some() {
            miss = Some(Miss::External);
        }
        steps.push(Step::External {
            status: if text.is_some() {
                StepStatus::Problem
            } else {
                StepStatus::Nodata
            },
            text,
        });
    }
    done(steps, miss, broken, clicks_needed)
}

/// «Попадание в 80%-диапазон: X из Y».
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningCoverage)]
pub struct Coverage {
    pub hits: u32,
    pub total: u32,
}

/// «Ближе к факту: гипотеза — X, Aladdin — Y».
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningCloser)]
pub struct Closer {
    pub hypothesis: u32,
    pub aladdin: u32,
}

/// «4. Обновление модели».
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningUpdate)]
pub struct Update {
    /// The updated rates (CTR, site conversion, sale conversion) that have a prior and a fact.
    pub rates: Vec<LinkRate>,
    pub coverage: Coverage,
    pub sources: Closer,
}

/// Updates the link estimates, the range coverage and which source was closer (legacy `gllUpdate`); a measurement
/// miss updates nothing.
pub fn update(lock: &Lock, fact: &Fact, d: &Diagnosis) -> Update {
    let mut u = Update::default();
    if d.miss == Some(Miss::Measurement) {
        return u;
    }
    for link in RATES {
        let item = lock.item(link);
        let weight = match item
            .aladdin
            .as_ref()
            .and_then(|a| Some((num(a.a)?, num(a.b)?)))
        {
            Some((a, b)) if a != 0.0 && b != 0.0 => PRIOR_WEIGHT.min(a + b),
            _ => PRIOR_WEIGHT,
        };
        let (num_key, den_key) = link
            .rate_parts()
            .unwrap_or((FactKey::Clicks, FactKey::Clicks));
        if let Some(r) =
            math::update_rate(item.point(), weight, fact.get(num_key), fact.get(den_key))
        {
            u.rates.push(LinkRate { link, update: r });
        }
    }
    for link in Link::ALL {
        let item = lock.item(link);
        let Some(value) = fact.value(link) else {
            continue;
        };
        let band = item.aladdin.clone().unwrap_or_default();
        if let (Some(lo), Some(hi)) = (num(band.p10), num(band.p90)) {
            u.coverage.total += 1;
            if value >= lo && value <= hi {
                u.coverage.hits += 1;
            }
        }
        if let (Some(h), Some(a)) = (num(item.hypothesis), num(band.p50)) {
            let (dh, da) = ((h - value).abs(), (a - value).abs());
            if dh < da {
                u.sources.hypothesis += 1;
            } else if da < dh {
                u.sources.aladdin += 1;
            }
        }
    }
    u
}

/// «5. Решение».
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = LearningDecision)]
pub enum Decision {
    /// «Остановить»: P(cost > allowed) > 0.9.
    Stop {
        stop_chance: f64,
        sales: bool,
        allowed: f64,
    },
    /// «Масштабировать».
    Scale { stop_chance: Option<f64> },
    /// «Добрать объём» after a volume miss.
    Volume {
        stop_chance: Option<f64>,
        clicks_needed: Option<f64>,
        /// Clicks still to add.
        more: Option<f64>,
    },
    /// «Добрать объём» after an external factor.
    Repeat { stop_chance: Option<f64> },
    /// «Чинить звено: измерение».
    FixMeasurement { stop_chance: Option<f64> },
    /// «Чинить звено: исполнение».
    FixExecution { stop_chance: Option<f64> },
    /// «Чинить звено: <stage>».
    FixLink {
        stop_chance: Option<f64>,
        link: Option<Link>,
    },
    /// «Недостаточно данных».
    Nodata { stop_chance: Option<f64> },
}

/// The decision for the next cycle (legacy `gllDecision`): stop when the cost is likely over the goal's allowed
/// cost, else follow the diagnosis.
pub fn decision(lock: &Lock, fact: &Fact, d: &Diagnosis) -> Decision {
    let goal = &lock.goal;
    let sales = goal.metric == Some(Metric::Sales);
    let target = if sales { fact.sales } else { fact.leads };
    let mut stop_chance = None;
    if let (Some(allowed), Some(spend), Some(clicks), Some(t)) = (
        num(goal.allowed_cost),
        num(fact.spend),
        num(fact.clicks),
        num(target),
    ) && allowed > 0.0
        && clicks > 0.0
    {
        let site = lock.item(Link::SiteConversion).point();
        let sale = lock.item(Link::SaleConversion).point();
        let prior = if sales {
            site.zip(sale).map(|(a, b)| a * b)
        } else {
            site
        };
        if let Some(post) = math::update_rate(prior, PRIOR_WEIGHT, Some(t), Some(clicks)) {
            stop_chance = Some(math::beta_cdf(spend / clicks / allowed, post.a, post.b));
        }
    }
    let enough =
        !matches!(d.miss, Some(Miss::Volume | Miss::Measurement)) && d.outcome != Outcome::Nodata;
    if let (true, Some(chance), Some(allowed)) = (enough, stop_chance, num(goal.allowed_cost))
        && chance > 0.9
    {
        return Decision::Stop {
            stop_chance: chance,
            sales,
            allowed,
        };
    }
    if matches!(d.outcome, Outcome::Hit | Outcome::Above) && d.miss.is_none() {
        return Decision::Scale { stop_chance };
    }
    match d.miss {
        Some(Miss::Volume) => Decision::Volume {
            stop_chance,
            clicks_needed: d.clicks_needed,
            more: d
                .clicks_needed
                .zip(num(fact.clicks))
                .map(|(need, have)| (need - have).max(0.0)),
        },
        Some(Miss::Measurement) => Decision::FixMeasurement { stop_chance },
        Some(Miss::Execution) => Decision::FixExecution { stop_chance },
        Some(Miss::Link) => Decision::FixLink {
            stop_chance,
            link: d.broken_link,
        },
        Some(Miss::External) => Decision::Repeat { stop_chance },
        None => Decision::Nodata { stop_chance },
    }
}

/// «3–5. Разбор, обновление, решение» of one lock.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = LearningReview)]
pub struct Review {
    pub journal: JournalEntry,
    pub fact: Fact,
    pub diagnosis: Diagnosis,
    pub update: Update,
    pub decision: Decision,
}

/// The review of an ended lock from its journal entries (legacy `gllReview`).
pub fn review(lock: &Lock, journal: &[JournalEntry]) -> Review {
    let journal = summary(journal);
    let fact = Fact::of(&journal);
    let diagnosis = diagnose(lock, &fact, &journal);
    let update = update(lock, &fact, &diagnosis);
    let decision = decision(lock, &fact, &diagnosis);
    Review {
        journal,
        fact,
        diagnosis,
        update,
        decision,
    }
}

/// A closed cycle as the knowledge base reads it.
#[derive(Debug, Clone)]
pub struct ClosedCycle<'a> {
    pub niche: &'a str,
    pub channel: &'a str,
    pub review: &'a Review,
}

/// «Нормы» of a niche and channel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, ToSchema)]
#[schema(as = LearningNorms)]
pub struct Norms {
    pub ctr: Option<f64>,
    pub site_conversion: Option<f64>,
    pub sale_conversion: Option<f64>,
}

/// «6. База знаний»: one niche and channel.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[schema(as = LearningKnowledgeRow)]
pub struct KnowledgeRow {
    pub niche: String,
    pub channel: String,
    pub cycles: u32,
    pub hits: u32,
    pub total: u32,
    pub calibration: f64,
    pub weights: Weights,
    pub norms: Norms,
    /// «Промахи» in order of first appearance.
    pub misses: Vec<MissCount>,
}

/// The norms of the project's closed cycles per niche and channel (legacy `gllKnowledge`).
pub fn knowledge(cycles: &[ClosedCycle<'_>]) -> Vec<KnowledgeRow> {
    struct Acc {
        row: KnowledgeRow,
        closer: Closer,
        sums: [f64; 4],
    }
    let mut groups: Vec<Acc> = Vec::new();
    for c in cycles {
        let i = match groups
            .iter()
            .position(|g| g.row.niche == c.niche && g.row.channel == c.channel)
        {
            Some(i) => i,
            None => {
                groups.push(Acc {
                    row: KnowledgeRow {
                        niche: c.niche.to_owned(),
                        channel: c.channel.to_owned(),
                        cycles: 0,
                        hits: 0,
                        total: 0,
                        calibration: 1.0,
                        weights: math::source_weights(0, 0),
                        norms: Norms::default(),
                        misses: Vec::new(),
                    },
                    closer: Closer::default(),
                    sums: [0.0; 4],
                });
                groups.len() - 1
            }
        };
        let g = &mut groups[i];
        let r = c.review;
        g.row.cycles += 1;
        g.row.hits += r.update.coverage.hits;
        g.row.total += r.update.coverage.total;
        g.closer.hypothesis += r.update.sources.hypothesis;
        g.closer.aladdin += r.update.sources.aladdin;
        if let Some(m) = r.diagnosis.miss {
            match g.row.misses.iter_mut().find(|x| x.miss == m) {
                Some(x) => x.count += 1,
                None => g.row.misses.push(MissCount { miss: m, count: 1 }),
            }
        }
        if r.diagnosis.miss != Some(Miss::Measurement) {
            let f = &r.fact;
            for (i, v) in [f.impressions, f.clicks, f.leads, f.sales]
                .into_iter()
                .enumerate()
            {
                if let Some(v) = num(v) {
                    g.sums[i] += v;
                }
            }
        }
    }
    groups
        .into_iter()
        .map(|g| {
            let [imp, clicks, leads, sales] = g.sums;
            let ratio = |a: f64, b: f64| (b > 0.0).then_some(a / b);
            KnowledgeRow {
                calibration: math::calibration_factor(g.row.hits, g.row.total),
                weights: math::source_weights(g.closer.hypothesis, g.closer.aladdin),
                norms: Norms {
                    ctr: ratio(clicks, imp),
                    site_conversion: ratio(leads, clicks),
                    sale_conversion: ratio(sales, leads),
                },
                ..g.row
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() < eps
    }

    fn range(start: &str, end: &str) -> Range {
        Range {
            start: start.into(),
            end: end.into(),
        }
    }

    fn ctx<'a>(forecast: &'a Forecast, periods: Option<(Range, Range)>) -> LockContext<'a> {
        LockContext {
            product_id: Uuid::from_u128(1),
            product_name: "Маргарита",
            goal_valid: true,
            goal: LockGoal {
                metric: Some(Metric::Leads),
                target: Some(40.0),
                deadline: "2026-12-17".into(),
                allowed_cost: Some(300.0),
            },
            periods,
            today: "2026-12-06",
            forecast,
        }
    }

    fn week() -> Option<(Range, Range)> {
        Some((
            range("2026-12-03", "2026-12-09"),
            range("2026-12-11", "2026-12-17"),
        ))
    }

    fn inputs(values: [&str; 6]) -> [String; 6] {
        values.map(str::to_owned)
    }

    /// 02 «Цикл обучения» math: Beta quantiles, normal quantile, binomial tail, FNV-1a.
    #[test]
    fn learning_loop_math() {
        assert!(close(math::lgamma(5.0), 24f64.ln(), 1e-10));
        assert!(close(math::beta_cdf(0.5, 2.0, 2.0), 0.5, 1e-9));
        assert!(close(math::beta_quantile(0.5, 3.0, 3.0), 0.5, 1e-9));
        // Beta(1,1) is uniform.
        assert!(close(math::beta_quantile(0.1, 1.0, 1.0), 0.1, 1e-9));
        assert!(close(math::norm_quantile(0.9), 1.2815515655, 1e-6));
        assert!(close(math::norm_quantile(0.01), -2.326347874, 1e-6));
        assert!(close(
            math::binom_cdf(0.0, 10.0, 0.1),
            0.9f64.powi(10),
            1e-12
        ));
        assert_eq!(math::binom_cdf(10.0, 10.0, 0.3), 1.0);
        assert_eq!(math::clicks_for_one(0.02), Some(149.0));
        assert_eq!(math::hash(""), "811c9dc5");
        assert_eq!(math::hash("a"), "e40c292c");
        // Non-ASCII hashes by UTF-16 code units, as legacy `charCodeAt`.
        assert_eq!(math::hash("я").len(), 8);
    }

    /// 02 «Цикл обучения»: rate ranges (Beta(k+0.5, n−k+0.5)), widened by the calibration factor (a, b ÷ f²).
    #[test]
    fn learning_loop_rate_ranges() {
        let r = math::rate_range(Some(2.0), Some(100.0), 1.0, None).unwrap();
        assert!(close(r.a.unwrap(), 2.5, 1e-12) && close(r.b.unwrap(), 98.5, 1e-12));
        assert!(r.p10.unwrap() < r.p50.unwrap() && r.p50.unwrap() < r.p90.unwrap());
        let wide = math::rate_range(Some(2.0), Some(100.0), 2.0, None).unwrap();
        assert!(close(wide.a.unwrap(), 0.625, 1e-12));
        assert!(wide.p90.unwrap() - wide.p10.unwrap() > r.p90.unwrap() - r.p10.unwrap());
        assert_eq!(math::rate_range(Some(0.0), Some(0.0), 1.0, None), None);
        assert_eq!(math::rate_range(Some(5.0), Some(3.0), 1.0, None), None);
        // With a prior nothing observed still gives its range.
        assert!(math::rate_range(Some(0.0), Some(0.0), 1.0, Some((5.0, 45.0))).is_some());
        // Count ranges: point ± 1.2816·(sd/mean)·point·f, ≥ 3 observations.
        let c = math::count_range(Some(100.0), &[10.0, 12.0, 8.0], 1.0).unwrap();
        assert!(close(c.p90.unwrap() - 100.0, 1.2816 * 0.2 * 100.0, 1e-9));
        assert_eq!(
            math::count_range(Some(100.0), &[1.0], 1.0).unwrap().p10,
            None
        );
        // The Bayesian update with prior weight 50.
        let u = math::update_rate(Some(0.02), PRIOR_WEIGHT, Some(3.0), Some(100.0)).unwrap();
        assert!(close(u.a, 4.0, 1e-12) && close(u.b, 146.0, 1e-12));
        assert!(close(u.mean, 4.0 / 150.0, 1e-12));
    }

    /// 02 «Цикл обучения»: calibration f = min(4, 1.2816 / z((1+cov)/2)) when coverage < 0.8 over ≥ 5 cases; source
    /// weights by Laplace smoothing.
    #[test]
    fn learning_loop_calibration() {
        assert_eq!(math::calibration_factor(1, 4), 1.0);
        assert_eq!(math::calibration_factor(4, 5), 1.0);
        let f = math::calibration_factor(2, 5);
        assert!(close(f, 1.2816 / math::norm_quantile(0.7), 1e-12) && f > 1.0);
        assert_eq!(
            math::calibration_factor(0, 10),
            4.0f64.min(1.2816 / math::norm_quantile(0.525))
        );
        let w = math::source_weights(0, 0);
        assert_eq!((w.hypothesis, w.aladdin), (0.5, 0.5));
        assert!(close(
            math::source_weights(3, 1).hypothesis,
            4.0 / 6.0,
            1e-12
        ));
    }

    /// 02 «Цикл обучения» «1. Фиксация до запуска»: the block, the parsing and the refusals.
    #[test]
    fn learning_loop_lock() {
        let f = forecast(Some(5000.0), None, &[], "Пицца", "Канал не указан");
        assert_eq!(f.chain[0].as_ref().unwrap().p50, Some(5000.0));
        assert!(f.chain[1..].iter().all(Option::is_none));
        let mut c = ctx(&f, week());
        assert_eq!(block(&c), None);
        let typed = inputs(["", "10 000", "2,5", "3", "", "900"]);
        let lock = build_lock(&c, &typed, " Запустить поиск ", &[]).unwrap();
        assert!(lock.intact());
        assert_eq!(lock.item(Link::Impressions).hypothesis, Some(10000.0));
        assert_eq!(lock.item(Link::Ctr).hypothesis, Some(0.025));
        assert_eq!(lock.item(Link::Budget).hypothesis, None);
        assert_eq!(lock.item(Link::Budget).aladdin.unwrap().p50, Some(5000.0));
        assert_eq!(lock.decision_plan, "Запустить поиск");
        assert_eq!(
            build_lock(
                &c,
                &typed,
                "Запустить поиск",
                std::slice::from_ref(&lock.content_hash)
            ),
            Err(Refusal::Duplicate)
        );
        let mut tampered = lock.clone();
        tampered.decision_plan.push('!');
        assert!(!tampered.intact());
        assert_eq!(
            build_lock(&c, &inputs(["", "", "120", "", "", ""]), "", &[]),
            Err(Refusal::RateOver(Link::Ctr))
        );
        assert_eq!(
            build_lock(&c, &inputs(["x", "", "", "", "", ""]), "", &[]),
            Err(Refusal::Value(Link::Budget))
        );
        assert_eq!(parse("-1"), Err(Invalid));
        assert_eq!(parse(" 1 5 "), Ok(Some(15.0)));
        assert_eq!(parse("1e3"), Ok(Some(1000.0)));
        let empty = forecast(None, None, &[], "Пицца", "Канал не указан");
        assert_eq!(
            build_lock(
                &ctx(&empty, week()),
                &inputs(["", "", "", "", "", ""]),
                "",
                &[]
            ),
            Err(Refusal::Empty)
        );
        c.today = "2026-12-12";
        assert_eq!(block(&c), Some(Block::Started));
        assert_eq!(build_lock(&c, &typed, "", &[]), Err(Refusal::Started));
        c.periods = None;
        assert_eq!(block(&c), Some(Block::NoPeriod));
        c.goal_valid = false;
        assert_eq!(block(&c), Some(Block::NoGoal));
    }

    /// 02 «Цикл обучения» «2. Журнал исполнения»: numbers parse, one field at least, the last value wins.
    #[test]
    fn learning_loop_journal() {
        let e = journal_entry(&JournalInput {
            spend: "1 500".into(),
            goal_ok: "yes".into(),
            ..Default::default()
        })
        .unwrap();
        assert_eq!((e.spend, e.goal_ok), (Some(1500.0), Some(YesNo::Yes)));
        assert_eq!(
            journal_entry(&JournalInput::default()),
            Err(Refusal::JournalEmpty)
        );
        assert_eq!(
            journal_entry(&JournalInput {
                clicks: "много".into(),
                ..Default::default()
            }),
            Err(Refusal::JournalNumber)
        );
        assert_eq!(
            journal_entry(&JournalInput {
                date: "12.12.2026".into(),
                ..Default::default()
            }),
            Err(Refusal::JournalDate)
        );
        let later = JournalEntry {
            spend: Some(2000.0),
            leads: Some(4.0),
            ..Default::default()
        };
        let s = summary(&[e, later]);
        assert_eq!(
            (s.spend, s.leads, s.goal_ok),
            (Some(2000.0), Some(4.0), Some(YesNo::Yes))
        );
    }

    fn lock_with(site: Option<Band>, budget: Option<f64>, leads: Band) -> Lock {
        let f = Forecast {
            chain: vec![None; 6],
            derived: Derived {
                leads,
                ..Derived::default()
            },
            factor: 1.0,
            weights: math::source_weights(0, 0),
            niche: "Пицца".into(),
            channel: "Канал не указан".into(),
        };
        let c = ctx(&f, week());
        let mut lock = build_lock(
            &c,
            &inputs([
                &budget.map(|b| b.to_string()).unwrap_or_default(),
                "",
                "",
                "2",
                "",
                "",
            ]),
            "",
            &[],
        )
        .unwrap();
        if let Some(site) = site {
            lock.chain[3].aladdin = Some(site);
        }
        lock
    }

    /// 02 «Цикл обучения» «3. Разбор промаха»: data → fact; a journal without a leads forecast stops at «Факт».
    #[test]
    fn learning_loop_diagnosis_order() {
        let lock = lock_with(None, Some(1000.0), Band::default());
        // No forecast of leads: «Данные» then «Факт».
        let j = JournalEntry {
            leads: Some(3.0),
            ..Default::default()
        };
        let d = diagnose(&lock, &Fact::of(&j), &j);
        assert_eq!(d.outcome, Outcome::Nodata);
        assert_eq!(d.steps.len(), 2);
        assert!(matches!(d.steps[1], Step::Fact));
        assert_eq!(
            decision(&lock, &Fact::of(&j), &d),
            Decision::Nodata { stop_chance: None }
        );
        // A goal not firing is a measurement miss even without a forecast.
        let j = JournalEntry {
            goal_ok: Some(YesNo::No),
            ..Default::default()
        };
        let r = review(&lock, &[j]);
        assert_eq!(r.diagnosis.miss, Some(Miss::Measurement));
        assert!(matches!(
            r.diagnosis.steps[0],
            Step::Data {
                status: StepStatus::Problem,
                reason: DataReason::GoalNotFiring
            }
        ));
        assert!(matches!(r.decision, Decision::FixMeasurement { .. }));
        assert!(r.update.rates.is_empty());
        // Zero leads with unconfirmed checks.
        let j = JournalEntry {
            leads: Some(0.0),
            ..Default::default()
        };
        assert_eq!(review(&lock, &[j]).diagnosis.miss, Some(Miss::Measurement));
    }

    /// 02 «Цикл обучения» «3. Разбор промаха»: execution (spend < 80 % of the budget), volume (binomial CDF ≥ 0.05),
    /// the first broken link, external factors.
    #[test]
    fn learning_loop_diagnosis_miss() {
        let leads = Band {
            p10: Some(20.0),
            p50: Some(30.0),
            p90: Some(40.0),
            ..Band::default()
        };
        let ok = |j: JournalEntry| JournalEntry {
            goal_ok: Some(YesNo::Yes),
            test_lead_ok: Some(YesNo::Yes),
            ..j
        };
        let lock = lock_with(None, Some(1000.0), leads.clone());
        let j = ok(JournalEntry {
            spend: Some(500.0),
            leads: Some(5.0),
            ..Default::default()
        });
        let r = review(&lock, &[j]);
        assert_eq!(r.diagnosis.outcome, Outcome::Miss);
        assert_eq!(r.diagnosis.miss, Some(Miss::Execution));
        assert!(matches!(r.decision, Decision::FixExecution { .. }));
        // Few clicks: 0 leads of 50 clicks at 2 % is likely by chance.
        let j = ok(JournalEntry {
            spend: Some(1000.0),
            clicks: Some(50.0),
            leads: Some(1.0),
            ..Default::default()
        });
        let r = review(&lock, &[j]);
        assert_eq!(r.diagnosis.miss, Some(Miss::Volume));
        let Decision::Volume {
            clicks_needed,
            more,
            ..
        } = r.decision
        else {
            panic!("{:?}", r.decision)
        };
        assert!(clicks_needed.is_none() || more.is_some());
        // Many clicks, few leads, a site-conversion range above the fact: the link breaks at «Покупает».
        let site = math::rate_range(Some(20.0), Some(1000.0), 1.0, None).unwrap();
        let lock = lock_with(Some(site), Some(1000.0), leads);
        let j = ok(JournalEntry {
            spend: Some(1000.0),
            clicks: Some(5000.0),
            leads: Some(5.0),
            external: Some("Сезон".into()),
            ..Default::default()
        });
        let r = review(&lock, &[j]);
        assert_eq!(r.diagnosis.miss, Some(Miss::Link));
        assert_eq!(r.diagnosis.broken_link, Some(Link::SiteConversion));
        assert!(matches!(
            r.decision,
            Decision::FixLink {
                link: Some(Link::SiteConversion),
                ..
            }
        ));
        assert_eq!(r.update.coverage, Coverage { hits: 0, total: 1 });
        assert_eq!(r.update.rates.len(), 1);
    }

    /// 02 «Цикл обучения» «5. Решение»: a hit scales; a cost far over the allowed one stops.
    #[test]
    fn learning_loop_decision() {
        let leads = Band {
            p10: Some(2.0),
            p50: Some(5.0),
            p90: Some(8.0),
            ..Band::default()
        };
        let lock = lock_with(None, None, leads);
        let ok = JournalEntry {
            goal_ok: Some(YesNo::Yes),
            test_lead_ok: Some(YesNo::Yes),
            spend: Some(10000.0),
            clicks: Some(100.0),
            leads: Some(5.0),
            ..Default::default()
        };
        let r = review(&lock, std::slice::from_ref(&ok));
        assert_eq!(r.diagnosis.outcome, Outcome::Hit);
        // CPC 100 ₽ at ≈ 4 % → CPL ≈ 2 500 ₽, far over the 300 ₽ allowed.
        assert!(
            matches!(r.decision, Decision::Stop { stop_chance, sales: false, .. } if stop_chance > 0.9)
        );
        let cheap = JournalEntry {
            spend: Some(100.0),
            ..ok
        };
        let r = review(&lock, &[cheap]);
        assert!(matches!(r.decision, Decision::Scale { .. }));
    }

    /// 02 «Цикл обучения» «6. База знаний»: norms per niche and channel; the next forecast uses the last posterior.
    #[test]
    fn learning_loop_knowledge() {
        let lock = lock_with(None, None, Band::default());
        let j = JournalEntry {
            impressions: Some(1000.0),
            clicks: Some(50.0),
            leads: Some(2.0),
            ..Default::default()
        };
        let r = review(&lock, &[j]);
        assert_eq!(r.update.rates.len(), 1);
        let k = knowledge(&[
            ClosedCycle {
                niche: "Пицца",
                channel: "Канал не указан",
                review: &r,
            },
            ClosedCycle {
                niche: "Пицца",
                channel: "Канал не указан",
                review: &r,
            },
        ]);
        assert_eq!(k.len(), 1);
        assert_eq!(k[0].cycles, 2);
        assert_eq!(k[0].norms.ctr, Some(0.05));
        assert_eq!(k[0].norms.site_conversion, Some(0.04));
        // Legacy sums missing facts as zero: no sales of 4 leads is 0 %.
        assert_eq!(k[0].norms.sale_conversion, Some(0.0));
        assert_eq!(k[0].calibration, 1.0);
        let f = forecast(None, Some(&r.update.rates), &k, "Пицца", "Канал не указан");
        assert!(f.chain[3].is_some());
        assert!(f.chain[2].is_none());
    }
}
