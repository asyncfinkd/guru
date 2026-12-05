//! «Хедер · Компания» of «Структура сайта — аудит» (docs/domain/01-gates-0-2.md «Хедер · Компания»;
//! legacy `guruSiteChromeProposalV499`, `guruSiteChromeHeaderV499`, `guruSiteChromeStatusV497`).

use std::collections::BTreeMap;

use uuid::Uuid;

use crate::gate0::BlockStatus;

/// «Есть на сайте» of an item: `check:<key>` = "yes".
pub const CHECK_PREFIX: &str = "check:";
/// «Название пункта» of «СПЕЦИАЛ».
pub const SPECIAL_NAME: &str = "special_name";
/// Main row of the header, in order (categories are nested in `catalog`).
pub const HEADER_ITEMS: [&str; 7] = [
    "logo", "catalog", "on_order", "about", "blog", "delivery", "contacts",
];
/// «Утилитарный слой · по желанию» and «СПЕЦИАЛ»: optional, they never count.
pub const OPTIONAL: [&str; 5] = ["phone", "hours", "search", "cart", "special"];
/// A category nested in «Каталог»: `category:<id>`.
pub const CATEGORY_PREFIX: &str = "category:";

pub fn checked(fields: &BTreeMap<String, String>, key: &str) -> bool {
    fields
        .get(&format!("{CHECK_PREFIX}{key}"))
        .is_some_and(|v| v == "yes")
}

fn item_key(key: &str) -> bool {
    HEADER_ITEMS.contains(&key)
        || OPTIONAL.contains(&key)
        || key
            .strip_prefix(CATEGORY_PREFIX)
            .is_some_and(|id| Uuid::parse_str(id).is_ok())
}

/// Field keys of the header card.
pub fn valid_header_key(key: &str) -> bool {
    key == SPECIAL_NAME || key.strip_prefix(CHECK_PREFIX).is_some_and(item_key)
}

/// A check takes "yes" or "" only.
pub fn check_value(key: &str, value: &str) -> bool {
    !key.starts_with(CHECK_PREFIX) || ["", "yes"].contains(&value)
}

/// docs «Хедер · card status»: every main item and every nested category marked «Есть на сайте» →
/// «Готово», else «Не начато» (the items' own statuses do not count; optional items never count).
pub fn header_status(categories: &[Uuid], fields: &BTreeMap<String, String>) -> BlockStatus {
    let all = HEADER_ITEMS.iter().all(|k| checked(fields, k))
        && categories
            .iter()
            .all(|id| checked(fields, &format!("{CATEGORY_PREFIX}{id}")));
    if all {
        BlockStatus::Ready
    } else {
        BlockStatus::NotStarted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(String, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.clone(), (*v).into()))
            .collect()
    }

    #[test]
    fn site_audit_header_keys() {
        assert!(valid_header_key("check:logo") && valid_header_key("check:cart"));
        assert!(valid_header_key(&format!("check:category:{}", Uuid::nil())));
        assert!(valid_header_key(SPECIAL_NAME) && !valid_header_key("check:category:x"));
        assert!(!valid_header_key("logo") && !valid_header_key("check:footer"));
        assert!(check_value("check:logo", "yes") && !check_value("check:logo", "no"));
    }

    #[test]
    fn site_audit_header_status() {
        let cat = Uuid::nil();
        let mut pairs: Vec<(String, &str)> = HEADER_ITEMS
            .iter()
            .map(|k| (format!("check:{k}"), "yes"))
            .collect();
        assert_eq!(header_status(&[], &map(&pairs)), BlockStatus::Ready);
        assert_eq!(header_status(&[cat], &map(&pairs)), BlockStatus::NotStarted);
        pairs.push((format!("check:category:{cat}"), "yes"));
        assert_eq!(header_status(&[cat], &map(&pairs)), BlockStatus::Ready);
        pairs[0].1 = "";
        assert_eq!(header_status(&[cat], &map(&pairs)), BlockStatus::NotStarted);
        // Optional items alone never make it ready.
        let opt: Vec<(String, &str)> = OPTIONAL
            .iter()
            .map(|k| (format!("check:{k}"), "yes"))
            .collect();
        assert_eq!(header_status(&[], &map(&opt)), BlockStatus::NotStarted);
    }
}
