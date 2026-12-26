//! Fragments of the Gate 4 page that name a tool, a report or a fact.

use guru_contracts::{EvaluationTool, Uuid};
use guru_ui::encode_component;

fn scope(product: Option<Uuid>) -> String {
    product.map_or_else(|| "company".to_owned(), |id| id.to_string())
}

pub fn direct_registry_hash(product: Option<Uuid>) -> String {
    format!("g4-direct-ad-registry-{}", scope(product))
}

pub fn report_fact_hash(tool: EvaluationTool, product: Option<Uuid>) -> String {
    format!("g4-report-fact/{}/{}", tool.as_str(), scope(product))
}

#[cfg(target_arch = "wasm32")]
pub fn report_history_id(tool: EvaluationTool, product: Option<Uuid>, report: Uuid) -> String {
    format!("{}/history/{report}", report_fact_hash(tool, product))
}

pub fn webmaster_monitoring_hash() -> String {
    report_fact_hash(EvaluationTool::YandexOrganic, None)
}

/// The fact of one page.
pub fn page_fact_hash(tool: EvaluationTool, product: Option<Uuid>, page_key: &str) -> String {
    format!(
        "{}/{}",
        report_fact_hash(tool, product),
        encode_component(page_key)
    )
}

pub fn business_fact_hash(
    tool: EvaluationTool,
    product: Option<Uuid>,
    campaign: Uuid,
    page_key: &str,
    report: Option<Uuid>,
) -> String {
    format!(
        "{}/business/{campaign}/{}/{}",
        report_fact_hash(tool, product),
        encode_component(page_key),
        report.map(|id| id.to_string()).unwrap_or_default(),
    )
}

/// One query of a landing page of «Яндекс Вебмастер».
pub fn webmaster_query_hash(product: Option<Uuid>, page_key: &str, query: &str) -> String {
    format!(
        "{}/{}",
        page_fact_hash(EvaluationTool::YandexOrganic, product, page_key),
        encode_component(query)
    )
}

pub fn recommendation_iteration_hash(
    tool: EvaluationTool,
    product: Option<Uuid>,
    iteration: Uuid,
) -> String {
    format!("{}/iteration/{iteration}", report_fact_hash(tool, product))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_match_react() {
        let (campaign, product) = (Uuid::from_u128(1), Uuid::from_u128(2));
        assert_eq!(
            report_fact_hash(EvaluationTool::YandexRsya, None),
            "g4-report-fact/yandex_rsya/company"
        );
        assert_eq!(
            business_fact_hash(
                EvaluationTool::YandexSearch,
                Some(product),
                campaign,
                "fixed:home",
                None
            ),
            format!("g4-report-fact/yandex_search/{product}/business/{campaign}/fixed%3Ahome/")
        );
        assert_eq!(
            webmaster_query_hash(None, "fixed:home", "a b"),
            "g4-report-fact/yandex_organic/company/fixed%3Ahome/a%20b"
        );
        assert_eq!(
            recommendation_iteration_hash(EvaluationTool::YandexSearch, None, campaign),
            format!("g4-report-fact/yandex_search/company/iteration/{campaign}")
        );
    }
}
