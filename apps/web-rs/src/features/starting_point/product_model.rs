//! Pure parts of the Gate 0 product path: the business goal draft, «Из
//! существующих» CTA choices and keyword overlaps. Port of the helpers in
//! `apps/web/src/features/starting-point/product-goal.tsx`, `cta-choices.ts`
//! and `keywords.tsx`.

use crate::forms::serial_save::{decimal_or_null, js_trim, or_null};
use chrono::{Datelike, NaiveDate};
use guru_contracts::{
    CompanyOffer, KeywordOverlap, ProductGoal, ProductGoalMetric, ProductGoalMode,
    ProductGoalRequest, ProductOffer, Uuid,
};
use std::{cmp::Ordering, collections::HashSet};

pub const JTBD_FIELDS: &[&str] = &["situation", "desired_action", "result"];
pub const MAX_JTBD: usize = 4;
pub const MAX_PRODUCT_OFFERS: usize = 3;
pub const PRODUCT_OFFER_FIELDS: &[&str] = &[
    "rational",
    "irrational",
    "social",
    "unified",
    "cta_primary",
    "cta_secondary",
    "cta_alternative",
];
pub const PRODUCT_GOAL_METRICS: [ProductGoalMetric; 5] = [
    ProductGoalMetric::Leads,
    ProductGoalMetric::Sales,
    ProductGoalMetric::Revenue,
    ProductGoalMetric::Profit,
    ProductGoalMetric::Roi,
];

/// Texts kept separately for every metric.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GoalDetail {
    pub range: String,
    pub weekly: String,
    pub description: String,
    pub allowed_cost: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TargetKind {
    None,
    Count,
    Money,
    Rate,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GoalDraft {
    pub metric: Option<ProductGoalMetric>,
    pub mode: ProductGoalMode,
    pub start: String,
    pub end: String,
    pub weeks: String,
    pub budget: String,
    pub planned_sales: String,
    /// `None` = typed before any metric was chosen.
    details: Vec<(Option<ProductGoalMetric>, GoalDetail)>,
}

impl GoalDraft {
    pub fn new(goal: &ProductGoal) -> Self {
        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        let date = |value: &Option<NaiveDate>| value.map(|d| d.to_string()).unwrap_or_default();
        Self {
            metric: goal.metric,
            mode: goal.mode,
            start: date(&goal.start),
            end: date(&goal.end),
            weeks: text(&goal.weeks),
            budget: text(&goal.budget),
            planned_sales: text(&goal.planned_sales),
            details: goal
                .details
                .iter()
                .map(|d| {
                    let detail = GoalDetail {
                        range: text(&d.range),
                        weekly: text(&d.weekly),
                        description: text(&d.description),
                        allowed_cost: text(&d.allowed_cost),
                    };
                    (d.metric, detail)
                })
                .collect(),
        }
    }

    pub fn detail(&self) -> GoalDetail {
        self.details
            .iter()
            .find(|(metric, _)| *metric == self.metric)
            .map(|(_, detail)| detail.clone())
            .unwrap_or_default()
    }

    pub fn edit_detail(&mut self, edit: impl FnOnce(&mut GoalDetail)) {
        let metric = self.metric;
        let index = match self.details.iter().position(|(m, _)| *m == metric) {
            Some(index) => index,
            None => {
                self.details.push((metric, GoalDetail::default()));
                self.details.len() - 1
            }
        };
        edit(&mut self.details[index].1);
    }

    /// The target is per 7 days: weekly mode, except «Окупаемость».
    pub fn weekly_slot(&self) -> bool {
        self.mode == ProductGoalMode::Weekly && self.metric != Some(ProductGoalMetric::Roi)
    }

    pub fn target(&self) -> String {
        let detail = self.detail();
        if self.weekly_slot() {
            detail.weekly
        } else {
            detail.range
        }
    }

    pub fn set_target(&mut self, value: String) {
        let weekly = self.weekly_slot();
        self.edit_detail(|detail| {
            *(if weekly {
                &mut detail.weekly
            } else {
                &mut detail.range
            }) = value;
        });
    }

    /// Texts typed before the first choice move to the chosen metric.
    pub fn choose_metric(&mut self, metric: Option<ProductGoalMetric>) {
        if metric.is_some()
            && self.metric.is_none()
            && !self.details.iter().any(|(m, _)| *m == metric)
            && let Some(untyped) = self.details.iter_mut().find(|(m, _)| m.is_none())
        {
            untyped.0 = metric;
        }
        self.metric = metric;
    }

    pub fn kind(&self) -> TargetKind {
        match self.metric {
            None => TargetKind::None,
            Some(ProductGoalMetric::Leads | ProductGoalMetric::Sales) => TargetKind::Count,
            Some(ProductGoalMetric::Revenue | ProductGoalMetric::Profit) => TargetKind::Money,
            Some(ProductGoalMetric::Roi) => TargetKind::Rate,
        }
    }

    pub fn body(&self) -> ProductGoalRequest {
        let detail = self.detail();
        ProductGoalRequest {
            metric: self.metric,
            mode: self.mode,
            start: self.start.parse().ok(),
            end: self.end.parse().ok(),
            weeks: decimal_or_null(&self.weeks),
            budget: decimal_or_null(&self.budget),
            planned_sales: decimal_or_null(&self.planned_sales),
            target: decimal_or_null(&self.target()),
            description: or_null(&detail.description),
            allowed_cost: decimal_or_null(&detail.allowed_cost),
        }
    }
}

/// `Intl.DateTimeFormat('ru-RU', …)` of a calendar date: «05.01.2027».
pub fn day(date: NaiveDate) -> String {
    format!("{:02}.{:02}.{}", date.day(), date.month(), date.year())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CtaRole {
    Primary,
    Secondary,
    Alternative,
}

impl CtaRole {
    pub const ALL: [Self; 3] = [Self::Primary, Self::Secondary, Self::Alternative];

    pub fn field(self) -> &'static str {
        match self {
            Self::Primary => "cta_primary",
            Self::Secondary => "cta_secondary",
            Self::Alternative => "cta_alternative",
        }
    }

    pub fn of_company(self, offer: &CompanyOffer) -> Option<String> {
        match self {
            Self::Primary => offer.cta_primary.clone(),
            Self::Secondary => offer.cta_secondary.clone(),
            Self::Alternative => offer.cta_alternative.clone(),
        }
    }

    pub fn of_product(self, offer: &ProductOffer) -> Option<String> {
        match self {
            Self::Primary => offer.cta_primary.clone(),
            Self::Secondary => offer.cta_secondary.clone(),
            Self::Alternative => offer.cta_alternative.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CtaChoice {
    pub value: String,
    /// «Компания» or the product name.
    pub name: String,
    /// «Оффер N» within its owner.
    pub ordinal: usize,
    pub company: bool,
}

/// One saved offer's CTA of the chosen level.
pub struct SavedCta {
    pub offer: Uuid,
    /// `None` = a company offer.
    pub product: Option<Uuid>,
    pub value: Option<String>,
}

/// Every saved CTA except the target offer's own, one per owner and wording
/// (case and spaces ignored). Order: the same product first, then other
/// products by name, then the company.
pub fn cta_choices(
    target: (Uuid, Uuid),
    saved: &[SavedCta],
    company_name: &str,
    product_name: impl Fn(Uuid) -> Option<String>,
    compare: impl Fn(&str, &str) -> Ordering,
) -> Vec<CtaChoice> {
    let mut owners: Vec<Option<Uuid>> = Vec::new();
    for cta in saved.iter().filter(|cta| cta.product.is_some()) {
        if !owners.contains(&cta.product) {
            owners.push(cta.product);
        }
    }
    owners.push(None);
    let mut out: Vec<(u8, CtaChoice)> = Vec::new();
    for owner in owners {
        let (rank, name) = match owner {
            None => (2, company_name.to_owned()),
            Some(id) => match product_name(id).filter(|name| !name.is_empty()) {
                Some(name) => (u8::from(id != target.1), name),
                None => continue,
            },
        };
        let mut seen = HashSet::new();
        for (i, cta) in saved.iter().filter(|c| c.product == owner).enumerate() {
            let value = js_trim(cta.value.as_deref().unwrap_or_default());
            if cta.offer == target.0 || value.is_empty() {
                continue;
            }
            let wording = value.to_lowercase();
            if seen.insert(wording.split_whitespace().collect::<Vec<_>>().join(" ")) {
                out.push((
                    rank,
                    CtaChoice {
                        value: value.to_owned(),
                        name: name.clone(),
                        ordinal: i + 1,
                        company: owner.is_none(),
                    },
                ));
            }
        }
    }
    out.sort_by(|(a, x), (b, y)| a.cmp(b).then_with(|| compare(&x.name, &y.name)));
    out.into_iter().map(|(_, choice)| choice).collect()
}

/// A product another product's phrase overlaps with, and how.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OverlapOwner {
    pub id: Uuid,
    pub name: String,
    /// (exact match, phrase)
    pub sources: Vec<(bool, String)>,
}

/// Distinct products with an exact and with a similar phrase, and the products
/// in order of appearance.
pub fn overlap_owners(overlaps: &[KeywordOverlap]) -> (usize, usize, Vec<OverlapOwner>) {
    let products = |kind: &str| {
        overlaps
            .iter()
            .filter(|o| o.kind == kind)
            .map(|o| o.product_id)
            .collect::<HashSet<_>>()
            .len()
    };
    let mut owners: Vec<OverlapOwner> = Vec::new();
    for overlap in overlaps {
        let source = (overlap.kind == "exact", overlap.phrase.clone());
        match owners.iter_mut().find(|o| o.id == overlap.product_id) {
            Some(owner) => owner.sources.push(source),
            None => owners.push(OverlapOwner {
                id: overlap.product_id,
                name: overlap.product_name.clone(),
                sources: vec![source],
            }),
        }
    }
    (products("exact"), products("meaning"), owners)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn goal(value: serde_json::Value) -> ProductGoal {
        let mut base = json!({
            "details": [], "mode": "range", "product_id": Uuid::nil(), "version": 1,
            "plan": {"errors": [], "has_plan": false, "missing": [], "valid": false,
                "weekly_target": false, "weeks": [], "weeks_gap": false}
        });
        base.as_object_mut()
            .unwrap()
            .extend(value.as_object().unwrap().clone());
        serde_json::from_value(base).unwrap()
    }

    #[test]
    fn product_goal_target_uses_the_slot_of_metric_and_mode() {
        let mut draft = GoalDraft::new(&goal(json!({
            "metric": "leads", "mode": "weekly", "start": "2027-01-05",
            "details": [{"metric": "leads", "range": "40", "weekly": "10"},
                {"metric": "roi", "range": "120", "description": "за год"}]
        })));
        assert_eq!(
            (draft.target(), draft.kind()),
            ("10".into(), TargetKind::Count)
        );
        draft.mode = ProductGoalMode::Range;
        assert_eq!(draft.target(), "40");
        draft.mode = ProductGoalMode::Weekly;
        draft.choose_metric(Some(ProductGoalMetric::Roi));
        assert!(!draft.weekly_slot());
        draft.set_target("1 50,5".into());
        let body = draft.body();
        assert_eq!(body.target.as_deref(), Some("150.5"));
        assert_eq!(body.description.as_deref(), Some("за год"));
        assert_eq!(body.start, NaiveDate::from_ymd_opt(2027, 1, 5));
        assert_eq!(body.end, None);
        draft.choose_metric(Some(ProductGoalMetric::Revenue));
        assert_eq!(
            (draft.target(), draft.kind()),
            (String::new(), TargetKind::Money)
        );
    }

    #[test]
    fn product_goal_texts_typed_before_a_metric_move_to_the_first_choice() {
        let mut draft = GoalDraft::new(&goal(json!({})));
        draft.edit_detail(|d| d.description = "Оплата".into());
        let mut chosen = draft.clone();
        chosen.choose_metric(Some(ProductGoalMetric::Sales));
        assert_eq!(chosen.detail().description, "Оплата");
        chosen.choose_metric(None);
        assert_eq!(chosen.detail(), GoalDetail::default());
        // An existing record of the chosen metric wins.
        let mut kept = GoalDraft::new(&goal(json!({
            "details": [{"metric": "sales", "description": "Своё"}]
        })));
        kept.edit_detail(|d| d.description = "Оплата".into());
        kept.choose_metric(Some(ProductGoalMetric::Sales));
        assert_eq!(kept.detail().description, "Своё");
    }

    #[test]
    fn calendar_days_are_shown_in_russian_order() {
        assert_eq!(
            day(NaiveDate::from_ymd_opt(2027, 1, 5).unwrap()),
            "05.01.2027"
        );
    }

    /// The case of `cta-choices.test.ts`.
    #[test]
    fn cta_choices_order_same_product_others_by_name_then_company() {
        let id = Uuid::from_u128;
        let (p1, p2, p3, gone) = (id(1), id(2), id(3), id(4));
        let name = |p: Uuid| match p {
            _ if p == p1 => Some("Эфиопия".to_owned()),
            _ if p == p2 => Some("Бразилия".to_owned()),
            _ if p == p3 => Some("Аэропресс".to_owned()),
            _ => None,
        };
        let cta = |offer: u128, product, value: &str| SavedCta {
            offer: id(offer),
            product,
            value: Some(value.to_owned()),
        };
        let saved = [
            cta(11, None, "Купить"),
            cta(12, None, "Связаться"),
            cta(21, Some(p1), "Заказать"),
            cta(22, Some(p1), " заказать "),
            cta(23, Some(p2), "Купить"),
            cta(24, Some(p3), "Взять"),
            cta(25, Some(gone), "Удалён"),
            cta(26, Some(p1), "Своё"),
        ];
        let shown = |saved: &[SavedCta]| {
            cta_choices((id(26), p1), saved, "Компания", name, |a, b| {
                a.cmp(b)
            })
            .iter()
            .map(|c| format!("{}:{}:{}", c.name, c.value, c.ordinal))
            .collect::<Vec<_>>()
        };
        assert_eq!(
            shown(&saved),
            [
                "Эфиопия:Заказать:1",
                "Аэропресс:Взять:1",
                "Бразилия:Купить:1",
                "Компания:Купить:1",
                "Компания:Связаться:2",
            ]
        );
        let empty = [SavedCta {
            offer: id(11),
            product: None,
            value: None,
        }];
        assert!(shown(&empty).is_empty());
    }

    #[test]
    fn keyword_overlaps_group_phrases_by_product() {
        let overlap = |product: u128, kind: &str, phrase: &str| KeywordOverlap {
            confirmed: false,
            kind: kind.into(),
            phrase: phrase.into(),
            product_id: Uuid::from_u128(product),
            product_name: format!("П{product}"),
        };
        let (exact, similar, owners) = overlap_owners(&[
            overlap(1, "exact", "а"),
            overlap(2, "meaning", "б"),
            overlap(1, "meaning", "в"),
        ]);
        assert_eq!((exact, similar), (1, 2));
        assert_eq!(owners.len(), 2);
        assert_eq!(owners[0].name, "П1");
        assert_eq!(
            owners[0].sources,
            [(true, "а".to_owned()), (false, "в".to_owned())]
        );
    }
}
