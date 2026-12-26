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
