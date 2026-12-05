//! Tilda block codes of «Структура сайта — аудит» (docs/domain/01-gates-0-2.md «Tilda codes»; legacy
//! `site-tilda-blocks.js`): one project-level list per logical site block, edited with «✎».

use crate::site_audit::AuditCard;

/// Codes typed in one row.
pub const MAX_CODE: usize = 32;
/// Rows of one block.
pub const MAX_ROWS: usize = 50;

/// A block key `<card>:<section>`: a page card (or `product` «Карточка товара», `service` «Страница услуги») and a section key of lower-case
/// letters, digits and `_`.
pub fn valid_block(key: &str) -> bool {
    key.split_once(':').is_some_and(|(card, section)| {
        (AuditCard::from_key(card).is_some() || ["product", "service"].contains(&card))
            && !section.is_empty()
            && section.len() <= 64
            && section
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    })
}

fn valid_code(code: &str) -> bool {
    let mut chars = code.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && code.len() <= 32
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

/// docs «Tilda codes · save» (`guruTildaSaveV528`): the rows upper-cased and split on spaces , ; / +; blanks
/// dropped; `Err(code)` names the first code that is not letters, digits, `_` or `-`; repeats kept once.
pub fn codes(rows: &[String]) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for row in rows {
        let upper = row.to_uppercase();
        for code in upper
            .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '/' | '+'))
            .filter(|c| !c.is_empty())
        {
            if !valid_code(code) {
                return Err(code.to_owned());
            }
            if !out.iter().any(|c| c == code) {
                out.push(code.to_owned());
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| (*v).to_owned()).collect()
    }

    #[test]
    fn site_audit_tilda_save() {
        assert_eq!(
            codes(&rows(&["st340 / st340a", " ", "TS201+TS207,st340"])),
            Ok(rows(&["ST340", "ST340A", "TS201", "TS207"]))
        );
        assert_eq!(codes(&rows(&[""])), Ok(vec![]));
        assert_eq!(codes(&rows(&["ST340", "Т183"])), Err("Т183".into()));
        assert_eq!(codes(&rows(&["-A1"])), Err("-A1".into()));
    }

    #[test]
    fn site_audit_tilda_block() {
        assert!(valid_block("home:hero") && valid_block("legal-offer:legal_offer_hero"));
        assert!(valid_block("product:final_cta") && valid_block("service:service_faq"));
        assert!(!valid_block("nope:hero") && !valid_block("home:") && !valid_block("home:Hero"));
    }
}
