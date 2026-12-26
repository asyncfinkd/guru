//! Summary of the final recommendations in the visible table.

use guru_contracts::{EvalDecisionReview as Reason, EvalRecommendation as Recommendation};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum DecisionSummary {
    Empty,
    Incomplete,
    Review { pending: usize, total: usize },
    Ready,
}

pub(super) fn summary(
    rows: impl Iterator<Item = (Recommendation, Option<Reason>)>,
) -> DecisionSummary {
    let (mut total, mut pending, mut incomplete) = (0, 0, 0);
    for (recommendation, review) in rows {
        total += 1;
        if recommendation == Recommendation::Check {
            pending += 1;
            if matches!(
                review,
                Some(
                    Reason::OpenPeriod
                        | Reason::MissingSpend
                        | Reason::MissingConversions
                        | Reason::MissingMargin
                )
            ) {
                incomplete += 1;
            }
        }
    }
    match total {
        0 => DecisionSummary::Empty,
        _ if incomplete == total => DecisionSummary::Incomplete,
        _ if pending > 0 => DecisionSummary::Review { pending, total },
        _ => DecisionSummary::Ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_rows_distinguish_mixed_checks_missing_data_and_zero() {
        use DecisionSummary::*;
        use Recommendation::{Check, Continue};
        assert_eq!(summary([].into_iter()), Empty);
        assert_eq!(summary([(Continue, None)].into_iter()), Ready);
        assert_eq!(
            summary([(Check, Some(Reason::MissingSpend))].into_iter()),
            Incomplete
        );
        assert_eq!(
            summary([(Check, Some(Reason::ZeroSpend))].into_iter()),
            Review {
                pending: 1,
                total: 1
            }
        );
        assert_eq!(
            summary([(Continue, None), (Check, Some(Reason::BusinessEvidence))].into_iter()),
            Review {
                pending: 1,
                total: 2
            }
        );
    }
}
