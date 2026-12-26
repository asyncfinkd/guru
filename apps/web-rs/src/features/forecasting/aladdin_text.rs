//! Why Aladdin recommends something and what its forecast lacks. Port of
//! `texts` and `missingText` in `company-aladdin.tsx`.

use guru_contracts::{
    AladdinFoundationField, AladdinMissing, AladdinRecommendationKind as Rec, FunnelSource,
    PassportRange,
};

use super::targets::day;
use crate::features::starting_point::company::ta;
use crate::i18n::t;

fn range(range: &PassportRange) -> String {
    let day = |value| day(value).unwrap_or_default();
    format!("{} – {}", day(&range.start), day(&range.end))
}

/// The product checklist item a «Уточнить …» recommendation reads.
fn foundation_source(field: AladdinFoundationField) -> FunnelSource {
    match field {
        AladdinFoundationField::Segments => FunnelSource::ProductSegment,
        AladdinFoundationField::Jtbd => FunnelSource::ProductJtbd,
        AladdinFoundationField::Positioning => FunnelSource::ProductPositioning,
        AladdinFoundationField::Usp => FunnelSource::ProductUsp,
        AladdinFoundationField::Offers => FunnelSource::ProductOffer,
    }
}

/// What to do; `scope` is «компании» or the product's name.
pub fn action(kind: &Rec, scope: &str) -> String {
    let own = |args: &[(&str, &str)]| {
        ta(
            &format!("forecasting.aladdin.rec.{}.action", name(kind)),
            args,
        )
    };
    match kind {
        Rec::SetPeriod { .. } | Rec::ArticleDate { .. } => own(&[]),
        Rec::SetGoal { deadline, .. } => {
            let deadline = deadline.as_deref().filter(|date| !date.is_empty());
            let deadline = deadline.map(|date| format!(" {}", day(date).unwrap_or_default()));
            own(&[
                ("scope", scope),
                ("deadline", &deadline.unwrap_or_default()),
            ])
        }
        Rec::LoadMeasurements { change, days, .. } => own(&[
            ("scope", scope),
            ("days", &days.to_string()),
            ("change", &day(change).unwrap_or_default()),
        ]),
        Rec::MeasureOutcome { before, leads, .. } => {
            let fields = if *leads { "leads" } else { "sales" };
            own(&[
                ("scope", scope),
                (
                    "fields",
                    &t(&format!("forecasting.aladdin.rec.measure_outcome.{fields}")),
                ),
                ("before", &range(before)),
            ])
        }
        Rec::SetBudget { after } => own(&[("range", &range(after))]),
        Rec::Foundation { field } => {
            let source = foundation_source(*field).as_str();
            let what = format!("forecasting.aladdin.rec.foundation.{}.what", field.as_str());
            own(&[
                (
                    "label",
                    &t(&format!("forecasting.funnel.source.{source}.label")),
                ),
                ("what", &t(&what)),
            ])
        }
    }
}

/// What it changes: a guidance has no numeric effect.
pub fn effect(kind: &Rec) -> String {
    match kind {
        Rec::ArticleDate { .. } | Rec::Foundation { .. } => {
            t(&format!("forecasting.aladdin.rec.{}.effect", name(kind)))
        }
        _ => t("forecasting.aladdin.guidanceEffect"),
    }
}

fn name(kind: &Rec) -> &'static str {
    match kind {
        Rec::SetPeriod { .. } => "set_period",
        Rec::SetGoal { .. } => "set_goal",
        Rec::LoadMeasurements { .. } => "load_measurements",
        Rec::MeasureOutcome { .. } => "measure_outcome",
        Rec::ArticleDate { .. } => "article_date",
        Rec::SetBudget { .. } => "set_budget",
        Rec::Foundation { .. } => "foundation",
    }
}

pub fn basis(kind: &Rec) -> String {
    let own =
        |name: &str, args: &[(&str, &str)]| ta(&format!("forecasting.aladdin.rec.{name}"), args);
    match kind {
        Rec::SetPeriod { why } => t(&format!("passportMetrics.why.{}", why.as_str())),
        Rec::SetGoal { deadline, missing } => {
            let date = deadline.as_deref().and_then(day).unwrap_or_default();
            let gaps = missing.iter().map(|gap| {
                ta(
                    &format!("forecasting.goal.gap.{}", gap.as_str()),
                    &[("date", &date)],
                )
            });
            let fields = if missing.is_empty() {
                t("forecasting.goal.needDates")
            } else {
                gaps.collect::<Vec<_>>().join(", ")
            };
            own("set_goal.basis", &[("fields", &fields)])
        }
        Rec::LoadMeasurements {
            before, elapsed, ..
        } => {
            let elapsed = elapsed
                .as_ref()
                .map(|elapsed| own("load_measurements.elapsed", &[("range", &range(elapsed))]));
            own(
                "load_measurements.basis",
                &[
                    ("before", &range(before)),
                    ("elapsed", &elapsed.unwrap_or_default()),
                ],
            )
        }
        Rec::MeasureOutcome { metric, .. } => {
            let label = t(&format!("forecasting.goal.metric.{metric}"));
            own("measure_outcome.basis", &[("label", &label)])
        }
        Rec::ArticleDate { title, .. } => own("article_date.basis", &[("title", title)]),
        Rec::SetBudget { .. } => own("set_budget.basis", &[]),
        Rec::Foundation { field } => t(&format!(
            "forecasting.funnel.source.{}.gap",
            foundation_source(*field).as_str()
        )),
    }
}

pub fn missing_text(missing: &AladdinMissing) -> String {
    let gap = |gap: &str| t(&format!("forecasting.aladdin.missing.gap.{gap}"));
    match missing {
        AladdinMissing::Period { why } => t(&format!("passportMetrics.why.{}", why.as_str())),
        AladdinMissing::Product { gap: own, name } => ta(
            "forecasting.aladdin.missing.product",
            &[("name", name), ("gap", &gap(own.as_str()))],
        ),
        AladdinMissing::Gap { gap: own } => gap(own.as_str()),
        AladdinMissing::Measurement => t("forecasting.aladdin.missing.measurement"),
    }
}
