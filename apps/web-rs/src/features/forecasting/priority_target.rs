//! The saved source of a priority action.

use guru_contracts::{
    ActionEvidence, ActionKind, CurrentForecast, EvaluationTool, EvidenceKind, EvidenceSource,
    GateSlug, Uuid,
};

use super::targets::{Target, approved_plan_source, goal_target};
use crate::features::evaluation::links::{business_fact_hash, report_fact_hash};

/// `product` and `company` are the two values of a block's anchor.
fn pick(product: bool, own: &'static str, company: &'static str) -> &'static str {
    if product { own } else { company }
}

fn search_group(product: bool, group: Option<Uuid>) -> Target {
    let hash = match group {
        Some(group) => format!(
            "{}-search-group-{group}",
            pick(product, "product", "company")
        ),
        None => pick(
            product,
            "g4-product-direct-search",
            "g4-company-direct-search",
        )
        .into(),
    };
    Target::at(GateSlug::Implementation, hash)
}

fn demand(product: bool) -> Target {
    Target::at(
        GateSlug::Analytics,
        pick(product, "product-demand-block", "analytics-company-demand"),
    )
}

fn card(product: bool) -> Target {
    Target::at(
        GateSlug::Analytics,
        pick(product, "product-card-block", "site-audit-catalog-hub"),
    )
}

fn lifecycle(product: bool) -> Target {
    Target::at(
        GateSlug::Analytics,
        pick(
            product,
            "product-customer-lifecycle",
            "company-customer-lifecycle",
        ),
    )
}

fn materials(product: bool) -> Target {
    Target::at(
        GateSlug::Implementation,
        pick(product, "g4-product-materials", "g4-company-materials"),
    )
}

pub fn priority_target(
    kind: ActionKind,
    product: Option<Uuid>,
    current: Option<&CurrentForecast>,
    evidence: Option<&ActionEvidence>,
) -> Target {
    use ActionKind as K;
    let own = product.is_some();
    let facts = || {
        let hash = current.map(|current| {
            business_fact_hash(
                current.tool,
                product,
                current.campaign.id,
                &current.page_key,
                current.report_ids.first().copied(),
            )
        });
        Target::Gate(GateSlug::Evaluation, hash)
    };
    match kind {
        K::SetGoal => goal_target(own),
        K::SetPeriod => Target::at(GateSlug::Forecasting, "command-goal"),
        K::SelectPlan => approved_plan_source(own),
        K::VerifyBudget => {
            let network = current.is_some_and(|c| c.tool == EvaluationTool::YandexRsya);
            Target::at(
                GateSlug::Implementation,
                format!(
                    "g4-{}-direct-{}",
                    pick(own, "product", "company"),
                    if network { "rsya" } else { "search" }
                ),
            )
        }
        K::ReviewMarket => {
            let scope = product.map_or_else(|| "company".to_owned(), |id| id.to_string());
            Target::at(GateSlug::Analytics, format!("market-assessment-{scope}"))
        }
        K::ReviewPagePrice | K::ReviewDelivery | K::ReviewCheckout | K::ReviewPageContent => {
            evidence.map_or_else(|| card(own), |evidence| contextual_target(evidence, own))
        }
        K::ReviewSearchGroup => search_group(own, evidence.and_then(|e| e.group_id)),
        K::ReviewSearchDemand => demand(own),
        K::ReviewOffer => Target::at(
            GateSlug::StartingPoint,
            pick(own, "gate0-product-foundation", "gate0-block-offer"),
        ),
        K::ReviewJtbd => Target::at(GateSlug::StartingPoint, "gate0-block-product"),
        K::ReviewTool => Target::at(GateSlug::StartingPoint, "gate0-block-marketing-system"),
        K::PrepareCarousel | K::PrepareArticle | K::PrepareVideo => match evidence {
            Some(evidence) if evidence.source == EvidenceSource::Material => {
                contextual_target(evidence, own)
            }
            _ => materials(own),
        },
        K::CompareFormats => materials(own),
        K::CheckLanding if own => Target::at(GateSlug::TrafficReadiness, "g2-product-landing"),
        K::CheckLanding => {
            let hash = match current.map(|current| current.page_key.as_str()) {
                Some("fixed:home") => "site-audit-home",
                Some("fixed:catalog") => "site-audit-catalog-hub",
                Some("fixed:contacts") => "site-audit-contacts",
                Some(page) if page.starts_with("category:") => "site-audit-categories",
                _ => "site-audit",
            };
            Target::at(GateSlug::Analytics, hash)
        }
        K::ReviewLifecycle => lifecycle(own),
        K::Observe => Target::at(GateSlug::Forecasting, "forecast-evidence"),
        K::CheckExposure | K::CheckAd => Target::Gate(
            GateSlug::Evaluation,
            current.map(|current| report_fact_hash(current.tool, product)),
        ),
        K::ReviewOutcome | K::VerifyFact => {
            evidence.map_or_else(facts, |evidence| contextual_target(evidence, own))
        }
        K::ReviewCost | K::CheckSales | K::CheckCause => facts(),
    }
}

/// The anchor of the evidence that took part in the decision.
pub fn contextual_target(evidence: &ActionEvidence, product: bool) -> Target {
    use EvidenceSource as S;
    // An empty field is absent.
    let field = evidence.field.as_deref().filter(|field| !field.is_empty());
    match evidence.source {
        S::PublishedPage => match field {
            None => card(product),
            Some(field) if !product => {
                Target::at(GateSlug::Analytics, format!("catalog-hub-field-{field}"))
            }
            Some(field) if field.starts_with("condition:") => {
                Target::at(GateSlug::Analytics, "product-card-conditions")
            }
            Some(field) => Target::at(GateSlug::Analytics, format!("product-card-field-{field}")),
        },
        S::Wordstat => demand(product),
        S::SearchGroup => search_group(product, evidence.group_id),
        S::Comparison => Target::at(
            GateSlug::Analytics,
            pick(
                product,
                "product-comparison-block",
                "analytics-company-comparison",
            ),
        ),
        S::Gate0 => {
            let hash = match (product, evidence.kind) {
                (true, EvidenceKind::Jtbd | EvidenceKind::MissingJtbd) => "gate0-block-product",
                (true, _) => "gate0-product-foundation",
                (false, EvidenceKind::Audience) => "gate0-block-segmentation",
                (false, _) => "gate0-block-offer",
            };
            Target::at(GateSlug::StartingPoint, hash)
        }
        S::Traffic => {
            let hash = match (product, evidence.kind) {
                (true, EvidenceKind::MissingTracking) => "g2-group-yandex",
                (true, _) => "g2-product-landing",
                (false, _) => "g2-company-domain",
            };
            Target::at(GateSlug::TrafficReadiness, hash)
        }
        S::Marketing => Target::at(GateSlug::StartingPoint, "gate0-block-marketing-system"),
        S::Media => card(product),
        S::Material => match field {
            Some(field) => Target::at(
                GateSlug::Implementation,
                format!("creative-material-{field}"),
            ),
            None => materials(product),
        },
        S::Creative => Target::at(
            GateSlug::Implementation,
            pick(product, "g4-product-message", "g4-company-message"),
        ),
        S::Lifecycle => lifecycle(product),
        S::Article => Target::at(
            GateSlug::Implementation,
            field.map_or_else(
                || "g4-company-blog".to_owned(),
                |field| format!("blog-article-{field}"),
            ),
        ),
    }
}

/// Both answers were computed from the same plan, goal, fact and limits.
pub fn same_current_evidence(a: Option<&CurrentForecast>, b: Option<&CurrentForecast>) -> bool {
    let (a, b) = match (a, b) {
        (None, None) => return true,
        (Some(a), Some(b)) => (a, b),
        _ => return false,
    };
    a.plan_version == b.plan_version
        && a.company_goal_id == b.company_goal_id
        && a.campaign.id == b.campaign.id
        && a.campaign.external_id == b.campaign.external_id
        && a.campaign.account == b.campaign.account
        && a.page_key == b.page_key
        && a.page_url == b.page_url
        && a.tool == b.tool
        && a.schedule.version == b.schedule.version
        && a.schedule.metric == b.schedule.metric
        && a.schedule.total == b.schedule.total
        && a.schedule.period == b.schedule.period
        && a.estimate.actual == b.estimate.actual
        && a.estimate.projected == b.estimate.projected
        && a.estimate.gap == b.estimate.gap
        && a.estimate.complete_through == b.estimate.complete_through
        && a.estimate.days_left == b.estimate.days_left
        && a.estimate.bottleneck == b.estimate.bottleneck
        && a.missed_intervals == b.missed_intervals
        && a.budget_limit == b.budget_limit
        && a.budget_projection == b.budget_projection
        && a.checked_at == b.checked_at
        && a.report_ids == b.report_ids
        && a.market_conflict == b.market_conflict
        && a.market_unit == b.market_unit
        && a.financial == b.financial
        && a.market == b.market
        && a.basis == b.basis
        && a.economics == b.economics
        && a.lifecycle_advice == b.lifecycle_advice
        && a.funnel_measurements == b.funnel_measurements
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evidence(kind: &str, source: &str, field: Option<&str>) -> ActionEvidence {
        serde_json::from_value(serde_json::json!({
            "kind": kind, "source": source, "certainty": "confirmed", "items": [], "field": field
        }))
        .unwrap()
    }

    #[test]
    fn contextual_checks_open_their_own_saved_source() {
        let goat = Some(Uuid::from_u128(1));
        let target =
            |kind, evidence: Option<&ActionEvidence>| priority_target(kind, goat, None, evidence);
        let materials = Target::at(GateSlug::Implementation, "g4-product-materials");
        assert_eq!(target(ActionKind::PrepareCarousel, None), materials);
        assert_eq!(target(ActionKind::CompareFormats, None), materials);
        let article = evidence("format_scheduled", "material", Some("article-1"));
        assert_eq!(
            target(ActionKind::PrepareArticle, Some(&article)),
            Target::at(GateSlug::Implementation, "creative-material-article-1")
        );
        let delivery = evidence(
            "delivery_mismatch",
            "published_page",
            Some("delivery_description"),
        );
        assert_eq!(
            target(ActionKind::ReviewDelivery, Some(&delivery)),
            Target::at(
                GateSlug::Analytics,
                "product-card-field-delivery_description"
            )
        );
        let mut group = evidence("search_phrase_excluded", "wordstat", None);
        group.group_id = Some(Uuid::from_u128(7));
        assert_eq!(
            target(ActionKind::ReviewSearchGroup, Some(&group)),
            Target::at(
                GateSlug::Implementation,
                format!("product-search-group-{}", Uuid::from_u128(7))
            )
        );
    }

    #[test]
    fn facts_without_a_current_forecast_open_the_gate() {
        for kind in [
            ActionKind::CheckCause,
            ActionKind::CheckAd,
            ActionKind::VerifyFact,
        ] {
            assert_eq!(
                priority_target(kind, None, None, None),
                Target::page(GateSlug::Evaluation)
            );
        }
    }
}
