//! Gate 5 «Стратегия и прогнозирование» · Компания: «Прогноз Aladdin», «Рекомендации Aladdin» and «После
//! корректировок · совместная модель» (docs/domain/02-gates-3-5.md «Прогноз и рекомендации Aladdin · Компания
//! (live 2.3.526)»).
//!
//! Aladdin is a rule set, not an AI service (legacy `gsfV14Guidance`, `gsfV14ContentDecisions`, `gsfV14Decisions`,
//! `gsfV14Command`). The forecast value and its probability need measured facts of comparable periods (Evaluation
//! snapshots, passport rows), none of which is ported, so the forecast always reads «Недостаточно данных» and the
//! probability «Не определена»; this module decides which recommendations show, what the forecast note says and
//! which confirmation a recommendation carries. Every recommendation is «Проверить»: the «Изменить» ones (cost over
//! the limit, the period budget) and the referral check need measurements.

use chrono::{Days, NaiveDate};
use serde::Serialize;
use serde_json::json;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::forecasting::{GoalGap, GoalView};
use crate::forecasting_funnel::{Source, Stage, StageView};
use crate::goal::Metric;
use crate::passport_metrics::{self as periods, Range, Timing, Why};

/// What a recommendation asks for; the texts are rendered from these values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = AladdinRecommendationKind)]
pub enum Kind {
    /// «Задать период прогноза»; the basis is why the period is not set.
    SetPeriod { why: Why },
    /// «Уточнить бизнес-цель»: «Для проверки достижения цели укажите <missing | даты выбранного периода>.»; the
    /// action names the last forecast day while the period is set.
    SetGoal {
        missing: Vec<GoalGap>,
        deadline: Option<String>,
    },
    /// «Проверить измерения Паспорта»: the baseline (and, once days passed, the elapsed forecast days) need facts.
    LoadMeasurements {
        days: i64,
        change: String,
        before: Range,
        elapsed: Option<Range>,
    },
    /// «Связать факт с целью»: the goal metric has no series for this scope.
    MeasureOutcome {
        #[schema(value_type = String)]
        metric: Metric,
        /// Leads / CPL ask for spend, clicks and confirmed leads; the rest for paid orders.
        leads: bool,
        before: Range,
    },
    /// «Уточнить дату материала»: a «Блог · Компания» article with a title and no publication date.
    ArticleDate { article: Uuid, title: String },
    /// Product only, «Указать бюджет периода»: the product goal has no budget for the forecast period.
    SetBudget { after: Range },
    /// Product only, «Уточнить …»: an open Gate 0 item of the product's 5A checklist without a value.
    Foundation { field: FoundationField },
}

/// The product field a «Уточнить …» recommendation asks for (legacy `gsfV14ContentDecisions` `foundations`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = AladdinFoundationField)]
pub enum FoundationField {
    /// «Уточнить сегмент аудитории».
    Segments,
    /// «Уточнить задачу покупателя».
    Jtbd,
    /// «Уточнить позиционирование».
    Positioning,
    /// «Уточнить отличие продукта».
    Usp,
    /// «Уточнить оффер и действие покупателя».
    Offers,
}

impl FoundationField {
    pub fn key(self) -> &'static str {
        match self {
            FoundationField::Segments => "segments",
            FoundationField::Jtbd => "jtbd",
            FoundationField::Positioning => "positioning",
            FoundationField::Usp => "usp",
            FoundationField::Offers => "offers",
        }
    }

    fn of(source: Source) -> Option<FoundationField> {
        match source {
            Source::ProductSegment => Some(FoundationField::Segments),
            Source::ProductJtbd => Some(FoundationField::Jtbd),
            Source::ProductPositioning => Some(FoundationField::Positioning),
            Source::ProductUsp => Some(FoundationField::Usp),
            Source::ProductOffer => Some(FoundationField::Offers),
            _ => None,
        }
    }
}

/// One «Рекомендации Aladdin» item («Проверить»).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recommendation {
    /// Legacy id: `set-period`, `set-goal`, `load-measurements`, `measure-outcome`, `source-publication-[…]`.
    pub id: String,
    pub stage: Stage,
    pub kind: Kind,
}

/// A «Блог · Компания» article as Aladdin reads it.
#[derive(Debug, Clone, Copy)]
pub struct ArticleRef<'a> {
    pub id: Uuid,
    pub title: &'a str,
    pub publication_date: &'a str,
}

/// A catalog product as the company forecast reads it (catalog order).
#[derive(Debug, Clone, Copy)]
pub struct ProductRef<'a> {
    pub name: &'a str,
    /// An approved budget for the exact forecast period.
    pub budget: bool,
}

/// Why a product has no forecast (legacy `gsfV14Product` reason).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = AladdinProductGap)]
pub enum ProductGap {
    /// «Нет полного сопоставимого факта за завершённую часть периода»
    NoActual,
    /// «Нет утверждённого бюджета на точный период»
    NoBudget,
    /// «Нет полного сопоставимого исходного периода»
    NoBaseline,
}

/// The first sentence of the forecast note (legacy `model.missing`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = AladdinMissing)]
pub enum Missing {
    /// The period is not set: why.
    Period { why: Why },
    /// «<product>: <reason>» of the first product.
    Product { name: String, gap: ProductGap },
    /// «Не хватает подтверждённого измерения выбранного показателя.»
    Measurement,
    /// Product scope: the product's own reason, without its name.
    Gap { gap: ProductGap },
}

/// All decisions of the company scope, in stage order (legacy `gsfV14Decisions`): the guidance first, then the
/// source checks.
pub fn recommendations(
    timing: &Timing,
    goal: &GoalView,
    today: NaiveDate,
    articles: &[ArticleRef<'_>],
) -> Vec<Recommendation> {
    let mut out = guidance(timing, goal, today, None);
    out.extend(article_date(articles));
    out
}

/// All decisions of a product scope (legacy `gsfV14Decisions` with a product): the guidance (with «Указать бюджет
/// периода» while the period runs without a budget), then per stage the open Gate 0 items without a value
/// («Уточнить …»), then the product's undated article. `articles` are the ones linked to the product.
pub fn product_recommendations(
    timing: &Timing,
    goal: &GoalView,
    today: NaiveDate,
    budget: bool,
    stages: &[StageView],
    articles: &[ArticleRef<'_>],
) -> Vec<Recommendation> {
    let mut out = guidance(timing, goal, today, Some(budget));
    let mut content: Vec<Recommendation> = stages
        .iter()
        .flat_map(|stage| {
            stage.entries.iter().filter_map(move |e| {
                let field = FoundationField::of(e.source)?;
                (!e.ready && e.fact.is_none()).then(|| Recommendation {
                    id: format!("source-foundation-{}", json!([field.key(), ""])),
                    stage: stage.stage,
                    kind: Kind::Foundation { field },
                })
            })
        })
        .collect();
    content.extend(article_date(articles));
    // Every content decision sits in its stage after the guidance (which is A1).
    for stage in Stage::ALL {
        out.extend(content.iter().filter(|r| r.stage == stage).cloned());
    }
    out
}

/// «Уточнить дату материала»: the first titled article without a valid publication date.
fn article_date(articles: &[ArticleRef<'_>]) -> Option<Recommendation> {
    // Legacy also checks SMM publications first; they are not ported.
    articles
        .iter()
        .find(|a| {
            !a.title.is_empty()
                && crate::implementation_blog::day(a.publication_date.trim()).is_none()
        })
        .map(|a| Recommendation {
            id: format!("source-publication-{}", json!(["article", a.id])),
            stage: Stage::Aware,
            kind: Kind::ArticleDate {
                article: a.id,
                title: quote(a.title),
            },
        })
}

/// «Задать период прогноза», «Уточнить бизнес-цель», «Проверить измерения Паспорта», «Связать факт с целью»
/// and, for a product (`budget` = it has one for the period), «Указать бюджет периода» (legacy `gsfV14Guidance`).
fn guidance(
    timing: &Timing,
    goal: &GoalView,
    today: NaiveDate,
    budget: Option<bool>,
) -> Vec<Recommendation> {
    let mut out = Vec::new();
    let push = |out: &mut Vec<Recommendation>, id: &str, kind| {
        out.push(Recommendation {
            id: id.into(),
            stage: Stage::Aware,
            kind,
        })
    };
    let plan = planned(timing);
    let Some((before, after)) = plan else {
        push(
            &mut out,
            "set-period",
            Kind::SetPeriod {
                why: timing.why.unwrap_or(Why::Days),
            },
        );
        if !goal.valid {
            push(
                &mut out,
                "set-goal",
                Kind::SetGoal {
                    missing: goal.missing.clone(),
                    deadline: None,
                },
            );
        }
        return out;
    };
    let last = periods::date(&after.end);
    if !goal.valid || (!goal.current && last.is_some_and(|d| d >= today)) {
        push(
            &mut out,
            "set-goal",
            Kind::SetGoal {
                missing: goal.missing.clone(),
                deadline: Some(after.end.clone()),
            },
        );
    }
    if budget == Some(false) && last.is_some_and(|d| d >= today) {
        push(
            &mut out,
            "set-budget",
            Kind::SetBudget {
                after: after.clone(),
            },
        );
    }
    // No passport measurement nor pace estimate is ported, so the history is always missing.
    let elapsed = (timing.elapsed > 0)
        .then(|| periods::date(&after.start))
        .flatten()
        .and_then(|s| {
            let end = s.checked_add_days(Days::new(u64::try_from(timing.elapsed - 1).ok()?))?;
            Some(Range {
                start: after.start.clone(),
                end: end.format("%Y-%m-%d").to_string(),
            })
        });
    push(
        &mut out,
        "load-measurements",
        Kind::LoadMeasurements {
            days: timing.n,
            change: periods::date(&after.start)
                .and_then(|d| d.checked_sub_days(Days::new(1)))
                .map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or_default(),
            before: before.clone(),
            elapsed,
        },
    );
    // Every goal metric is an outcome (leads, sales, CPL, CPA, revenue, ROI, profit) and none is measured.
    if let Some(metric) = goal.metric {
        push(
            &mut out,
            "measure-outcome",
            Kind::MeasureOutcome {
                metric,
                leads: matches!(metric, Metric::Leads | Metric::Cpl),
                before: before.clone(),
            },
        );
    }
    out
}

fn planned(t: &Timing) -> Option<(&Range, &Range)> {
    t.planned
        .then_some(())
        .and(t.before.as_ref().zip(t.after.as_ref()))
}

/// «…» of a title: trimmed, its first line, at most 150 characters (legacy `quote`).
fn quote(value: &str) -> String {
    value
        .trim()
        .split('\n')
        .next()
        .unwrap_or("")
        .chars()
        .take(150)
        .collect()
}

/// The forecast note's first sentence (legacy `model.missing`): why the period is not set, else the first product's
/// gap, else the missing measurement (always something until measurements are ported).
pub fn missing(timing: &Timing, products: &[ProductRef<'_>]) -> Missing {
    if !timing.planned {
        return Missing::Period {
            why: timing.why.unwrap_or(Why::Days),
        };
    }
    match products.first() {
        Some(p) => Missing::Product {
            name: p.name.to_owned(),
            gap: if timing.elapsed > 0 {
                ProductGap::NoActual
            } else if !p.budget {
                ProductGap::NoBudget
            } else {
                ProductGap::NoBaseline
            },
        },
        None => Missing::Measurement,
    }
}

/// The product note's first sentence (legacy `model.missing` with a product): its own reason without the name.
pub fn product_missing(timing: &Timing, budget: bool) -> Missing {
    match missing(timing, &[ProductRef { name: "", budget }]) {
        Missing::Product { gap, .. } => Missing::Gap { gap },
        other => other,
    }
}

/// The first guidance item (legacy `guidance[0]`): its basis ends the forecast note and its name is the link.
pub fn next(all: &[Recommendation]) -> Option<&Recommendation> {
    all.iter()
        .find(|r| !matches!(r.kind, Kind::ArticleDate { .. } | Kind::Foundation { .. }))
}

/// The «Рекомендации Aladdin» line of the command panel: the first four recommendations (legacy `slice(0,4)`).
pub fn command_links(all: &[Recommendation]) -> Vec<String> {
    all.iter().take(4).map(|r| r.id.clone()).collect()
}

/// What a confirmation is bound to (legacy `gsfV14Signature`): the scope, the goal, the forecast period and the
/// recommendation itself. Any change of them shows the recommendation unconfirmed again.
pub fn signature(scope: &str, goal: &GoalView, timing: &Timing, r: &Recommendation) -> String {
    let period = planned(timing).map(|(b, a)| json!([b.start, b.end, a.start, a.end, timing.n]));
    json!([
        scope,
        goal.metric,
        goal.target.map(|d| d.normalize().to_string()),
        goal.deadline.map(|d| d.format("%Y-%m-%d").to_string()),
        period,
        r.id,
        "check",
        r.kind,
    ])
    .to_string()
}

/// «Подтвердить» is enabled only while the forecast period is set and the recommendation is not confirmed.
pub fn can_confirm(timing: &Timing, confirmed: bool) -> bool {
    timing.planned && !confirmed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecasting::{self, Settings};
    use crate::goal::GoalFields;
    use crate::passport_metrics::PeriodLength;
    use rust_decimal::Decimal;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn timing(change: &str, duration: Option<&str>, today: NaiveDate) -> Timing {
        forecasting::timing(
            &Settings {
                change: change.into(),
                duration: duration.and_then(PeriodLength::parse),
                custom: String::new(),
                plan_version_id: None,
            },
            today,
        )
    }

    fn ids(r: &[Recommendation]) -> Vec<&str> {
        r.iter().map(|r| r.id.as_str()).collect()
    }

    /// 02 «Прогноз и рекомендации Aladdin»: no period, no goal → set the period, refine the goal (live «test»).
    #[test]
    fn aladdin_recommendations_without_period() {
        let today = d("2026-12-06");
        let t = timing("", None, today);
        let g = forecasting::goal(None, &t, today);
        let r = recommendations(&t, &g, today, &[]);
        assert_eq!(ids(&r), ["set-period", "set-goal"]);
        assert_eq!(r[0].kind, Kind::SetPeriod { why: Why::Days });
        assert_eq!(
            r[1].kind,
            Kind::SetGoal {
                missing: vec![GoalGap::Metric, GoalGap::Target],
                deadline: None
            }
        );
        assert!(r.iter().all(|r| r.stage == Stage::Aware));
        // A valid goal needs no refinement while the period is missing.
        let fields = GoalFields {
            metric: Some(Metric::Leads),
            target_value: Some(Decimal::from(10)),
            ..Default::default()
        };
        let g = forecasting::goal(Some(&fields), &t, today);
        assert_eq!(ids(&recommendations(&t, &g, today, &[])), ["set-period"]);
        // A date alone asks for the duration first.
        let t = timing("2026-12-10", None, today);
        assert_eq!(
            recommendations(&t, &g, today, &[])[0].kind,
            Kind::SetPeriod { why: Why::Days }
        );
    }

    /// 02 «Прогноз и рекомендации Aladdin»: with a period, the passport measurements and the outcome series.
    #[test]
    fn aladdin_recommendations_with_period() {
        let today = d("2026-12-06");
        let t = timing("2026-12-01", Some("7"), today);
        let mut fields = GoalFields {
            metric: Some(Metric::Cpl),
            target_value: Some(Decimal::from(900)),
            deadline: Some(d("2026-12-08")),
            ..Default::default()
        };
        let g = forecasting::goal(Some(&fields), &t, today);
        assert!(g.current);
        let r = recommendations(&t, &g, today, &[]);
        assert_eq!(ids(&r), ["load-measurements", "measure-outcome"]);
        assert_eq!(
            r[0].kind,
            Kind::LoadMeasurements {
                days: 7,
                change: "2026-12-01".into(),
                before: Range {
                    start: "2026-11-24".into(),
                    end: "2026-11-30".into()
                },
                elapsed: Some(Range {
                    start: "2026-12-02".into(),
                    end: "2026-12-05".into()
                }),
            }
        );
        assert!(matches!(
            r[1].kind,
            Kind::MeasureOutcome { leads: true, .. }
        ));
        // A deadline off the period while the period still runs → refine the goal, first.
        fields.deadline = Some(d("2026-12-31"));
        fields.metric = Some(Metric::Revenue);
        let g = forecasting::goal(Some(&fields), &t, today);
        let r = recommendations(&t, &g, today, &[]);
        assert_eq!(
            ids(&r),
            ["set-goal", "load-measurements", "measure-outcome"]
        );
        assert_eq!(
            r[0].kind,
            Kind::SetGoal {
                missing: vec![GoalGap::Deadline],
                deadline: Some("2026-12-08".into())
            }
        );
        assert!(matches!(
            r[2].kind,
            Kind::MeasureOutcome { leads: false, .. }
        ));
        // A finished period with a mismatched deadline is not refined any more; no metric → no outcome series.
        let past = timing("2026-11-01", Some("7"), today);
        let g = forecasting::goal(
            Some(&GoalFields {
                target_value: Some(Decimal::from(1)),
                description: Some("Расти".into()),
                ..Default::default()
            }),
            &past,
            today,
        );
        assert!(!g.valid);
        assert_eq!(
            ids(&recommendations(&past, &g, today, &[])),
            ["set-goal", "load-measurements"]
        );
        // A future period has no elapsed days.
        let t = timing("2026-12-20", Some("14"), today);
        let r = recommendations(&t, &g, today, &[]);
        assert!(matches!(
            r[1].kind,
            Kind::LoadMeasurements {
                elapsed: None,
                days: 14,
                ..
            }
        ));
    }

    /// 02 «Прогноз и рекомендации Aladdin»: the first titled article without a publication date.
    #[test]
    fn aladdin_recommendations_article_date() {
        let today = d("2026-12-06");
        let t = timing("", None, today);
        let g = forecasting::goal(None, &t, today);
        let (a, b, c) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
        let articles = [
            ArticleRef {
                id: a,
                title: "",
                publication_date: "",
            },
            ArticleRef {
                id: b,
                title: "Пицца",
                publication_date: "2026-12-01",
            },
            ArticleRef {
                id: c,
                title: "  Как выбрать\nвторая строка",
                publication_date: "01.12.2026",
            },
        ];
        let r = recommendations(&t, &g, today, &articles);
        assert_eq!(r.len(), 3);
        assert_eq!(r[2].id, format!("source-publication-[\"article\",\"{c}\"]"));
        assert_eq!(
            r[2].kind,
            Kind::ArticleDate {
                article: c,
                title: "Как выбрать".into()
            }
        );
        assert_eq!(quote(&"я".repeat(200)).chars().count(), 150);
        // Four at most on the command line.
        assert_eq!(command_links(&r).len(), 3);
        assert_eq!(next(&r).map(|r| r.id.as_str()), Some("set-period"));
        assert_eq!(next(&r[2..]), None);
    }

    /// 02 «Прогноз и рекомендации Aladdin»: the note's first sentence.
    #[test]
    fn aladdin_forecast_missing() {
        let today = d("2026-12-06");
        let none = timing("", Some("custom"), today);
        assert_eq!(missing(&none, &[]), Missing::Period { why: Why::Days });
        let soon = timing("2026-12-10", Some("7"), today);
        assert_eq!(missing(&soon, &[]), Missing::Measurement);
        let p = |budget| ProductRef {
            name: "Пицца",
            budget,
        };
        assert_eq!(
            missing(&soon, &[p(false)]),
            Missing::Product {
                name: "Пицца".into(),
                gap: ProductGap::NoBudget
            }
        );
        assert_eq!(
            missing(&soon, &[p(true)]),
            Missing::Product {
                name: "Пицца".into(),
                gap: ProductGap::NoBaseline
            }
        );
        let running = timing("2026-12-01", Some("7"), today);
        assert_eq!(
            missing(&running, &[p(true)]),
            Missing::Product {
                name: "Пицца".into(),
                gap: ProductGap::NoActual
            }
        );
    }

    /// 02 «Прогноз и рекомендации Aladdin»: a confirmation is bound to the goal, period and recommendation.
    #[test]
    fn aladdin_confirmation_signature() {
        let today = d("2026-12-06");
        let t = timing("2026-12-10", Some("7"), today);
        let g = forecasting::goal(None, &t, today);
        let r = recommendations(&t, &g, today, &[]);
        let s = signature("company", &g, &t, &r[0]);
        assert_eq!(s, signature("company", &g, &t, &r[0]));
        assert_ne!(s, signature("company", &g, &t, &r[1]));
        let t2 = timing("2026-12-11", Some("7"), today);
        let r2 = recommendations(&t2, &g, today, &[]);
        assert_ne!(s, signature("company", &g, &t2, &r2[0]));
        assert!(can_confirm(&t, false));
        assert!(!can_confirm(&t, true));
        assert!(!can_confirm(&timing("", None, today), false));
    }

    /// 02 «Прогноз · Продукт/Услуга»: the product guidance, «Указать бюджет периода» and «Уточнить …» (live
    /// «Маргарита»: Задать период прогноза · Уточнить бизнес-цель · Уточнить сегмент аудитории · Уточнить задачу
    /// покупателя, then A2 Уточнить позиционирование · отличие продукта · оффер и действие покупателя).
    #[test]
    fn product_forecast_recommendations() {
        use crate::forecasting_product::{ProductSources, product_stages};
        let today = d("2026-12-06");
        let stages = product_stages(&ProductSources::default());
        let none = timing("", None, today);
        let g = forecasting::goal(None, &none, today);
        let r = product_recommendations(&none, &g, today, false, &stages, &[]);
        assert_eq!(
            ids(&r),
            [
                "set-period",
                "set-goal",
                "source-foundation-[\"segments\",\"\"]",
                "source-foundation-[\"jtbd\",\"\"]",
                "source-foundation-[\"positioning\",\"\"]",
                "source-foundation-[\"usp\",\"\"]",
                "source-foundation-[\"offers\",\"\"]",
            ]
        );
        assert_eq!(r[4].stage, Stage::Appeal);
        assert_eq!(command_links(&r).len(), 4);
        assert_eq!(next(&r).map(|r| r.id.as_str()), Some("set-period"));
        assert_eq!(next(&r[2..]), None);
        // A running period without a budget asks for one; a past one does not.
        let soon = timing("2026-12-10", Some("7"), today);
        let g = forecasting::goal(None, &soon, today);
        let r = product_recommendations(&soon, &g, today, false, &[], &[]);
        assert_eq!(ids(&r), ["set-goal", "set-budget", "load-measurements"]);
        assert_eq!(
            r[1].kind,
            Kind::SetBudget {
                after: Range {
                    start: "2026-12-11".into(),
                    end: "2026-12-17".into()
                }
            }
        );
        let r = product_recommendations(&soon, &g, today, true, &[], &[]);
        assert_eq!(ids(&r), ["set-goal", "load-measurements"]);
        let past = timing("2026-11-01", Some("7"), today);
        let r = product_recommendations(&past, &g, today, false, &[], &[]);
        assert_eq!(ids(&r), ["set-goal", "load-measurements"]);
        // A value or a ready block silences «Уточнить …»; a linked undated article is checked.
        let filled = product_stages(&ProductSources {
            segment: Some("Семьи"),
            ..Default::default()
        });
        let a = ArticleRef {
            id: Uuid::from_u128(7),
            title: "Пицца дома",
            publication_date: "",
        };
        let r = product_recommendations(&none, &g, today, false, &filled, &[a]);
        assert_eq!(ids(&r)[2], "source-foundation-[\"jtbd\",\"\"]");
        assert!(matches!(r[3].kind, Kind::ArticleDate { .. }));
        assert_eq!(r[4].stage, Stage::Appeal);
    }

    /// 02 «Прогноз · Продукт/Услуга»: the product note names no product.
    #[test]
    fn product_forecast_missing() {
        let today = d("2026-12-06");
        assert_eq!(
            product_missing(&timing("", None, today), false),
            Missing::Period { why: Why::Days }
        );
        let soon = timing("2026-12-10", Some("7"), today);
        assert_eq!(
            product_missing(&soon, false),
            Missing::Gap {
                gap: ProductGap::NoBudget
            }
        );
        assert_eq!(
            product_missing(&soon, true),
            Missing::Gap {
                gap: ProductGap::NoBaseline
            }
        );
    }
}
