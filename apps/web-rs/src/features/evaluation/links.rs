//! Fragments of the Gate 4 page that name a tool, a report or a fact. Port of
//! `active-tool.ts`.

use guru_contracts::{EvaluationTool, Uuid};
use guru_ui::encode_component;

fn scope(product: Option<Uuid>) -> String {
    product.map_or_else(|| "company".to_owned(), |id| id.to_string())
}

pub fn report_fact_hash(tool: EvaluationTool, product: Option<Uuid>) -> String {
    format!("g4-report-fact/{}/{}", tool.as_str(), scope(product))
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
    }
}
