//! Where the links of Gate 5 lead.

use guru_contracts::{
    AladdinRecommendationKind as Rec, CompanyAladdin, FunnelSource, FunnelStage, FunnelStageKey,
    GateSlug, Uuid,
};

#[cfg(any(test, target_arch = "wasm32"))]
pub(super) fn forecast_product(
    target: Option<Uuid>,
    remembered: Option<Uuid>,
    available: impl Fn(Uuid) -> bool,
) -> Option<Uuid> {
    target
        .filter(|&id| available(id))
        .or_else(|| remembered.filter(|&id| available(id)))
}

/// A gate page with its anchor, or the project passport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Gate(GateSlug, Option<String>),
    Passport,
}

impl Target {
    pub fn page(gate: GateSlug) -> Self {
        Self::Gate(gate, None)
    }
    pub fn at(gate: GateSlug, hash: impl Into<String>) -> Self {
        Self::Gate(gate, Some(hash.into()))
    }
    pub fn href(&self, project: Uuid) -> String {
        match self {
            Self::Passport => format!("/projects/{project}/passport"),
            Self::Gate(gate, hash) => {
                let hash = hash.as_ref().map(|hash| format!("#{hash}"));
                let hash = hash.unwrap_or_default();
                format!("/projects/{project}/gates/{}{hash}", gate.as_str())
            }
        }
    }
    /// The displayed gate number (docs/domain/00-gates-overview.md «The numbering
    /// trap»); none for the passport.
    fn number(&self) -> Option<u8> {
        match self {
            Self::Passport => None,
            Self::Gate(gate, _) => match gate {
                GateSlug::StartingPoint => Some(0),
                GateSlug::Analytics => Some(1),
                GateSlug::TrafficReadiness => Some(2),
                GateSlug::Implementation => Some(3),
                GateSlug::Evaluation => Some(4),
                GateSlug::Forecasting => Some(5),
                _ => None,
            },
        }
    }
}

/// `YYYY-MM-DD` as `DD.MM.YYYY`; nothing for another text.
pub fn day(value: &str) -> Option<String> {
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let parts: Vec<_> = value.split('-').collect();
    match parts[..] {
        [y, m, d]
            if (y.len(), m.len(), d.len()) == (4, 2, 2) && [y, m, d].into_iter().all(digits) =>
        {
            Some(format!("{d}.{m}.{y}"))
        }
        _ => None,
    }
}

fn block(key: &str) -> Target {
    Target::at(GateSlug::StartingPoint, format!("gate0-block-{key}"))
}

/// «Источник» of a checklist item. The product's own blocks use the shared
/// product selection.
pub fn source_target(source: FunnelSource) -> Target {
    use FunnelSource as S;
    use GateSlug::{Analytics, Implementation, StartingPoint, TrafficReadiness};
    match source {
        S::BrandPurpose => block("brand-purpose"),
        S::Segmentation => block("segmentation"),
        S::Channels => Target::at(Implementation, "g4-company-tools"),
        S::Positioning => block("positioning"),
        S::Offer => block("offer"),
        S::SitePages | S::TrustBlock | S::LegalPages => block("marketing-system"),
        S::ProjectComparison => Target::at(Analytics, "analytics-company-comparison"),
        S::KeywordFoundation => block("keyword-foundation"),
        S::Metrika => Target::at(TrafficReadiness, "g2-company-yandex-metrika"),
        S::ProductSegment
        | S::ProductJtbd
        | S::ProductPositioning
        | S::ProductUsp
        | S::ProductOffer => Target::page(StartingPoint),
        S::SmmStrategy
        | S::ProductChannels
        | S::ProductMedia
        | S::ProductPaidSocial
        | S::ProductCampaigns => Target::page(Implementation),
        S::ProductSerp | S::ProductComparison => Target::at(Analytics, "product-comparison-block"),
        S::ProductDemand => Target::at(Analytics, "product-demand-block"),
        S::ProductLanding => Target::at(TrafficReadiness, "g2-product-landing"),
        S::ProductDelivery => Target::at(Analytics, "product-card-block"),
        S::ProductMetrika => Target::at(TrafficReadiness, "g2-product-yandex-metrika"),
    }
}

/// «Открыть источник» of the «Показатели» rail.
pub fn metric_target(stage: FunnelStageKey, product: bool) -> Target {
    match stage {
        FunnelStageKey::Aware | FunnelStageKey::Appeal => Target::Passport,
        FunnelStageKey::Ask | FunnelStageKey::Act => Target::page(GateSlug::Evaluation),
        FunnelStageKey::Advocate if product => Target::page(GateSlug::Implementation),
        FunnelStageKey::Advocate => Target::at(GateSlug::Implementation, "g4-company-tools"),
    }
}

/// Gate 0 «Цель проекта» or «Бизнес-цель · Продукт/Услуга».
pub fn goal_target(product: bool) -> Target {
    block(if product {
        "product-goal"
    } else {
        "project-goal"
    })
}

pub(super) fn approved_plan_source(product: bool) -> Target {
    let anchor = if product {
        "g4-product-paid-tools"
    } else {
        "g4-company-tools"
    };
    Target::at(GateSlug::Implementation, anchor)
}

/// Where a recommendation is fixed.
pub fn rec_target(kind: &Rec, product: bool) -> Target {
    match kind {
        Rec::SetPeriod { .. } => Target::at(GateSlug::Forecasting, "command-goal"),
        Rec::SetGoal { .. } | Rec::SetBudget { .. } => goal_target(product),
        Rec::LoadMeasurements { .. } => Target::Passport,
        Rec::MeasureOutcome { .. } => Target::page(GateSlug::Evaluation),
        Rec::ArticleDate { .. } => Target::at(GateSlug::Implementation, "g4-company-blog"),
        Rec::Foundation { .. } => Target::page(GateSlug::StartingPoint),
    }
}

/// The key (under `forecasting`) of a recommendation's name; «Уточнить …» is
/// named by its field.
pub fn rec_name_key(kind: &Rec) -> String {
    let name = match kind {
        Rec::SetPeriod { .. } => "set_period",
        Rec::SetGoal { .. } => "set_goal",
        Rec::LoadMeasurements { .. } => "load_measurements",
        Rec::MeasureOutcome { .. } => "measure_outcome",
        Rec::ArticleDate { .. } => "article_date",
        Rec::SetBudget { .. } => "set_budget",
        Rec::Foundation { field } => {
            return format!("aladdin.rec.foundation.{}.name", field.as_str());
        }
    };
    format!("aladdin.rec.{name}.name")
}

/// The command panel's own links; a product with a period also has CPC and
/// Юнит-экономика.
pub fn command_links(product: bool, planned: bool) -> Vec<(&'static str, Target)> {
    let mut links = vec![
        ("passport", Target::Passport),
        ("campaigns", Target::page(GateSlug::Implementation)),
        (
            "calendar",
            Target::at(GateSlug::Implementation, "marketing-calendar"),
        ),
    ];
    if product && planned {
        links.push(("cpc", Target::page(GateSlug::Implementation)));
        links.push((
            "unit",
            Target::at(GateSlug::Analytics, "unit-economics-block"),
        ));
    }
    links
}

/// One «Источники» row: `label` is a key under `forecasting`, `gate` is none for
/// the passport.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceRow {
    pub label: String,
    pub gate: Option<u8>,
    pub target: Target,
}

/// «Источники»: every link of the page in render order, once per target (the
/// first label wins).
pub fn forecast_sources(
    product: bool,
    planned: bool,
    stages: &[FunnelStage],
    aladdin: Option<&CompanyAladdin>,
) -> Vec<SourceRow> {
    let mut rows: Vec<SourceRow> = Vec::new();
    let mut add = |label: String, target: Target| {
        if rows.iter().all(|row| row.target != target) {
            let gate = target.number();
            rows.push(SourceRow {
                label,
                gate,
                target,
            });
        }
    };
    for (label, target) in command_links(product, planned) {
        add(format!("inputs.{label}Link"), target);
    }
    add("goal.open".into(), goal_target(product));
    let recs = aladdin.map_or(&[][..], |aladdin| &aladdin.recommendations);
    let next = aladdin.and_then(|aladdin| aladdin.forecast.next.as_ref());
    let command = aladdin.map_or(&[][..], |aladdin| &aladdin.command);
    for id in next.into_iter().chain(command) {
        if let Some(rec) = recs.iter().find(|rec| &rec.id == id) {
            add(rec_name_key(&rec.kind), rec_target(&rec.kind, product));
        }
    }
    for stage in stages {
        for entry in &stage.entries {
            add("funnel.sourceLink".into(), source_target(entry.source));
        }
        let metrics = metric_target(stage.stage, product);
        add("funnel.openSource".into(), metrics);
        for rec in recs.iter().filter(|rec| rec.stage == stage.stage) {
            add("aladdin.openSource".into(), rec_target(&rec.kind, product));
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_contracts::{AladdinFoundationField, FunnelEntry};

    #[test]
    fn a_valid_target_overrides_remembered_scope_without_selecting_a_foreign_product() {
        let goat = Uuid::from_u128(1);
        let hat = Uuid::from_u128(2);
        let foreign = Uuid::from_u128(3);
        let available = |id| id == goat || id == hat;
        assert_eq!(
            forecast_product(Some(goat), Some(hat), available),
            Some(goat)
        );
        assert_eq!(forecast_product(Some(hat), None, available), Some(hat));
        assert_eq!(forecast_product(None, Some(hat), available), Some(hat));
        assert_eq!(
            forecast_product(Some(foreign), Some(goat), available),
            Some(goat)
        );
        assert_eq!(forecast_product(Some(foreign), None, available), None);
        assert_eq!(forecast_product(None, Some(foreign), available), None);
        assert_eq!(forecast_product(None, None, available), None);
    }

    fn aladdin() -> CompanyAladdin {
        serde_json::from_value(serde_json::json!({
            "forecast": {
                "metric": null, "missing": {"kind": "period", "why": "days"}, "next": "set-period",
                "priority": {"id": "priority", "can_confirm": false, "accepted": false, "history": [],
                    "choice": {"kind": "set_goal", "stage": "act", "review_on": "2026-12-10",
                        "alternatives": [], "evidence": [], "formats": []}}
            },
            "command": ["set-period", "set-goal"],
            "after": {"status": "no_data", "value": null, "unit": "count",
                "change": {"kind": "unknown"}, "budget": null, "stages": []},
            "recommendations": [
                {"id": "set-period", "stage": "aware", "confirmed": false, "can_confirm": false,
                    "kind": {"kind": "set_period", "why": "days"}},
                {"id": "set-goal", "stage": "aware", "confirmed": false, "can_confirm": false,
                    "kind": {"kind": "set_goal", "missing": ["metric", "target"], "deadline": null}}
            ]
        }))
        .unwrap()
    }

    /// docs/domain/02-gates-3-5.md «Источники».
    #[test]
    fn company_sources_keep_the_render_order_without_duplicates() {
        let entry = |source| FunnelEntry {
            source,
            ready: false,
            fact: None,
        };
        let stage = FunnelStage {
            stage: FunnelStageKey::Aware,
            complete: false,
            entries: vec![
                entry(FunnelSource::BrandPurpose),
                entry(FunnelSource::Segmentation),
            ],
            metrics: vec![],
        };
        let rows = forecast_sources(false, false, &[stage], Some(&aladdin()));
        let shown: Vec<_> = rows.iter().map(|r| (r.label.as_str(), r.gate)).collect();
        assert_eq!(
            shown,
            [
                ("inputs.passportLink", None),
                ("inputs.campaignsLink", Some(3)),
                ("inputs.calendarLink", Some(3)),
                ("goal.open", Some(0)),
                ("aladdin.rec.set_period.name", Some(5)),
                ("funnel.sourceLink", Some(0)),
                ("funnel.sourceLink", Some(0)),
            ]
        );
    }

    #[test]
    fn a_planned_product_adds_unit_economics_and_its_goal() {
        let rows = forecast_sources(true, true, &[], None);
        let shown: Vec<_> = rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            shown,
            [
                "inputs.passportLink",
                "inputs.campaignsLink",
                "inputs.calendarLink",
                "inputs.unitLink",
                "goal.open"
            ]
        );
        assert_eq!(rows[4].target, block("product-goal"));
    }

    #[test]
    fn only_a_full_date_is_a_day() {
        assert_eq!(day("2026-12-05").as_deref(), Some("05.12.2026"));
        assert_eq!(day(""), None);
        assert_eq!(day("2026-1-5"), None);
        assert_eq!(day("2026-12-0x"), None);
    }

    #[test]
    fn a_foundation_recommendation_is_named_by_its_field() {
        let kind = Rec::Foundation {
            field: AladdinFoundationField::Usp,
        };
        assert_eq!(rec_name_key(&kind), "aladdin.rec.foundation.usp.name");
    }
}
