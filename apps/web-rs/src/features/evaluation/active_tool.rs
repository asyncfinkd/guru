//! The active tool of Gate 4: one tool at a time shows its full card. Port of
//! `active-tool.ts`. The choice is a view preference of this browser.

use guru_contracts::{EvaluationCatalog, EvaluationTool, EvaluationToolView};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Company,
    Product,
}

impl Level {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Company => "company",
            Self::Product => "product",
        }
    }
}

/// Stored by both frontends under the same preference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveView {
    pub scope: Level,
    /// Empty for the company.
    pub product_id: String,
    pub tool: EvaluationTool,
}

impl ActiveView {
    pub fn company(tool: EvaluationTool) -> Self {
        Self {
            scope: Level::Company,
            product_id: String::new(),
            tool,
        }
    }

    pub fn product(id: impl Into<String>, tool: EvaluationTool) -> Self {
        Self {
            scope: Level::Product,
            product_id: id.into(),
            tool,
        }
    }

    fn of(object: &str, tool: EvaluationTool) -> Self {
        if object == "company" {
            Self::company(tool)
        } else {
            Self::product(object, tool)
        }
    }
}

const REGISTRY: &str = "g4-direct-ad-registry-";
const REPORT_FACT: &str = "g4-report-fact/";

/// The tool whose campaign registry the address names.
pub fn direct_registry_view(hash: &str) -> Option<ActiveView> {
    let target = hash.strip_prefix(REGISTRY)?;
    let (target, tool) = match target.strip_suffix(":search") {
        Some(target) => (target, EvaluationTool::YandexSearch),
        None => (target, EvaluationTool::YandexRsya),
    };
    (!target.is_empty()).then(|| ActiveView::of(target, tool))
}

/// The tool whose fact the address names.
pub fn report_fact_view(hash: &str) -> Option<ActiveView> {
    let mut parts = hash.strip_prefix(REPORT_FACT)?.split('/');
    let name = parts.next()?;
    let tool = [
        EvaluationTool::YandexSearch,
        EvaluationTool::YandexRsya,
        EvaluationTool::YandexMetrika,
        EvaluationTool::YandexOrganic,
    ]
    .into_iter()
    .find(|tool| tool.as_str() == name)?;
    let object = parts.next().filter(|object| !object.is_empty())?;
    Some(ActiveView::of(object, tool))
}

pub fn recommendation_iteration_id(hash: &str) -> Option<&str> {
    let mut parts = hash.strip_prefix(REPORT_FACT)?.split('/').skip(2);
    (parts.next()? == "iteration").then_some(())?;
    parts.next().filter(|id| !id.is_empty())
}

/// Every tool a scope lists: the groups, the placements of «Яндекс Директ» and
/// the separate Yandex tools.
pub fn catalog_tools(catalog: &EvaluationCatalog) -> impl Iterator<Item = &EvaluationToolView> {
    let grouped = catalog.groups.iter().flat_map(|group| &group.categories);
    grouped
        .flat_map(|category| category.direct.iter().chain(&category.tools))
        .chain(&catalog.separate)
}

fn lists(catalog: &EvaluationCatalog, tool: EvaluationTool) -> bool {
    catalog_tools(catalog).any(|own| own.tool == tool)
}

/// The saved choice while its scope and tool are still there; else «Яндекс
/// Директ → Поиск» of the selected product, then of the company; else the first
/// tool of the product, then of the company.
pub fn resolve_active(
    saved: Option<ActiveView>,
    product_id: Option<&str>,
    company: &EvaluationCatalog,
    product: &EvaluationCatalog,
) -> Option<ActiveView> {
    let search = EvaluationTool::YandexSearch;
    let valid = |view: &ActiveView| match view.scope {
        Level::Company => view.product_id.is_empty() && lists(company, view.tool),
        Level::Product => product_id == Some(view.product_id.as_str()) && lists(product, view.tool),
    };
    let own = |tool| product_id.map(|id| ActiveView::product(id, tool));
    [saved, own(search), Some(ActiveView::company(search))]
        .into_iter()
        .flatten()
        .find(valid)
        .or_else(|| own(product.first_tool?))
        .or_else(|| company.first_tool.map(ActiveView::company))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::evaluation::links;
    use EvaluationTool::{GoogleAnalytics, YandexMetrika, YandexRsya, YandexSearch};
    use guru_contracts::{
        EvaluationCategory, EvaluationCategoryView, EvaluationPlatform, EvaluationPlatformView,
        Uuid,
    };

    fn catalog(
        direct: &[EvaluationTool],
        tools: &[EvaluationTool],
        first_tool: Option<EvaluationTool>,
    ) -> EvaluationCatalog {
        let views = |tools: &[EvaluationTool]| {
            let view = |&tool| EvaluationToolView { status: None, tool };
            tools.iter().map(view).collect::<Vec<_>>()
        };
        EvaluationCatalog {
            blocks: vec![],
            finance_checks: vec![],
            first_tool,
            gate3_sources: vec![],
            groups: vec![EvaluationPlatformView {
                platform: EvaluationPlatform::Yandex,
                categories: vec![EvaluationCategoryView {
                    category: EvaluationCategory::Ads,
                    direct: views(direct),
                    tools: views(tools),
                }],
            }],
            separate: views(&[YandexMetrika]),
        }
    }

    fn full() -> EvaluationCatalog {
        catalog(
            &[YandexSearch, YandexRsya],
            &[GoogleAnalytics],
            Some(YandexMetrika),
        )
    }

    fn no_direct() -> EvaluationCatalog {
        catalog(&[], &[GoogleAnalytics], Some(YandexMetrika))
    }

    #[test]
    fn addresses_name_their_tool() {
        let (product, iteration) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let facts = links::report_fact_hash(YandexSearch, Some(product));
        let hash = format!("{facts}/iteration/{iteration}");
        assert_eq!(
            recommendation_iteration_id(&hash),
            Some(iteration.to_string().as_str())
        );
        let own = ActiveView::product(product.to_string(), YandexSearch);
        assert_eq!(report_fact_view(&hash), Some(own));
        let fact = links::page_fact_hash(YandexRsya, None, "fixed:home");
        assert_eq!(
            report_fact_view(&fact),
            Some(ActiveView::company(YandexRsya))
        );
        assert_eq!(recommendation_iteration_id(&fact), None);
        assert_eq!(report_fact_view("g4-report-fact/email/company"), None);
        assert_eq!(report_fact_view("g4-report-fact/yandex_rsya"), None);

        let registry = |hash| direct_registry_view(hash);
        assert_eq!(
            registry("g4-direct-ad-registry-company"),
            Some(ActiveView::company(YandexRsya))
        );
        assert_eq!(
            registry("g4-direct-ad-registry-goat:search"),
            Some(ActiveView::product("goat", YandexSearch))
        );
        assert_eq!(registry("g4-direct-ad-registry-:search"), None);
    }

    #[test]
    fn the_stored_choice_is_the_one_of_react() {
        let view = ActiveView::product("p1", YandexRsya);
        let text = r#"{"scope":"product","productId":"p1","tool":"yandex_rsya"}"#;
        assert_eq!(serde_json::to_string(&view).expect("a view"), text);
        assert_eq!(
            serde_json::from_str::<ActiveView>(text).expect("a view"),
            view
        );
    }

    #[test]
    fn lists_every_tool_of_a_scope() {
        let full = full();
        let tools: Vec<_> = catalog_tools(&full).map(|view| view.tool).collect();
        assert_eq!(
            tools,
            [YandexSearch, YandexRsya, GoogleAnalytics, YandexMetrika]
        );
    }

    #[test]
    fn keeps_the_choice_while_it_is_there_and_falls_back_in_order() {
        let (full, none) = (full(), no_direct());
        let company = ActiveView::company;
        let own = |tool| ActiveView::product("p1", tool);
        let resolve = |saved, product| resolve_active(saved, product, &full, &full);
        assert_eq!(resolve(None, Some("p1")), Some(own(YandexSearch)));
        assert_eq!(resolve(None, None), Some(company(YandexSearch)));
        let saved = company(GoogleAnalytics);
        assert_eq!(resolve(Some(saved.clone()), Some("p1")), Some(saved));
        let saved = own(YandexRsya);
        assert_eq!(
            resolve(Some(saved.clone()), Some("p1")),
            Some(saved.clone())
        );
        assert_eq!(
            resolve(Some(saved.clone()), Some("p2")),
            Some(ActiveView::product("p2", YandexSearch))
        );
        assert_eq!(
            resolve_active(Some(saved), Some("p1"), &full, &none),
            Some(company(YandexSearch))
        );
        assert_eq!(
            resolve_active(None, Some("p1"), &none, &none),
            Some(own(YandexMetrika))
        );
        assert_eq!(
            resolve_active(None, None, &none, &none),
            Some(company(YandexMetrika))
        );
        assert_eq!(
            resolve_active(None, None, &catalog(&[], &[], None), &none),
            None
        );
    }
}
