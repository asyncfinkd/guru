//! View helpers of «Семантика и спрос · Продукт/Услуга»: tab, search, column
//! sort and the export name. Port of `analytics/product-demand-view.ts`.
//! Pure, no IO.

use guru_contracts::{Metric, ProductDemandMembership, ProductDemandPhrase, Relevance};

use super::demand_view::query_number;
use crate::features::starting_point::keyword_csv::{normalize_keyword, slug};

pub const METRICS: [Metric; 6] = [
    Metric::Vol,
    Metric::QueryCount,
    Metric::ForecastClicks,
    Metric::ClickPrice,
    Metric::Bid,
    Metric::ForecastBudget,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortField {
    /// Index in [`METRICS`].
    Metric(usize),
    Relevance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    pub field: SortField,
    pub ascending: bool,
}

impl Default for Sort {
    /// «Примерное количество запросов», descending.
    fn default() -> Self {
        Self {
            field: SortField::Metric(1),
            ascending: false,
        }
    }
}

impl Sort {
    /// A header click: the same column flips, another starts descending.
    pub fn next(self, field: SortField) -> Self {
        Self {
            field,
            ascending: self.field == field && !self.ascending,
        }
    }

    fn value(self, phrase: &ProductDemandPhrase) -> Option<f64> {
        match self.field {
            SortField::Metric(index) => phrase.values.get(index).and_then(|v| query_number(v)),
            SortField::Relevance if phrase.not_relevant => Some(0.0),
            SortField::Relevance => phrase.relevance.map(|relevance| match relevance {
                Relevance::High => 3.0,
                Relevance::Medium => 2.0,
                Relevance::Low => 1.0,
            }),
        }
    }

    /// Empty values last in both directions, ties keep the list order.
    pub fn apply(self, phrases: &mut [&ProductDemandPhrase]) {
        use std::cmp::Ordering;
        phrases.sort_by(|a, b| match (self.value(a), self.value(b)) {
            (Some(a), Some(b)) => {
                let order = a.partial_cmp(&b).unwrap_or(Ordering::Equal);
                if self.ascending {
                    order
                } else {
                    order.reverse()
                }
            }
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
        });
    }
}

/// Narrowing of the tab: «Источник» (`None` = any) and «Только новые из импорта».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Narrow {
    pub membership: Option<ProductDemandMembership>,
    pub new_only: bool,
}

/// `all`, `primary`, `additional:<id>` or `outside` (unassigned and «Компания»).
fn in_filter(bucket: &str, filter: &str) -> bool {
    match filter {
        "all" => true,
        "outside" => matches!(bucket, "pending" | "company"),
        _ => bucket == filter,
    }
}

/// Phrases of the tab matching the search, «Источник» and «Только новые из импорта».
pub fn visible_phrases<'a>(
    phrases: &'a [ProductDemandPhrase],
    filter: &str,
    search: &str,
    narrow: Narrow,
) -> Vec<&'a ProductDemandPhrase> {
    let needle = normalize_keyword(search);
    phrases
        .iter()
        .filter(|p| {
            in_filter(&p.bucket, filter)
                && p.key.contains(&needle)
                && narrow.membership.is_none_or(|m| p.membership == m)
                && (!narrow.new_only || p.new_from_import)
        })
        .collect()
}

/// `keyword-foundation-final-<товар>[-outside-jtbd | -<товар>-primary-jtbd |
/// -<товар>-additional-jtbd-<id>].csv`.
pub fn export_file_name(product: &str, product_id: &str, filter: &str) -> String {
    let group = slug(product, "product");
    let suffix = match filter {
        "all" => String::new(),
        "outside" => "-outside-jtbd".to_owned(),
        "primary" => format!("-{group}-primary-jtbd"),
        _ => {
            // An id of ASCII letters and digits.
            let id = filter.strip_prefix("additional:").unwrap_or_default();
            let id = &id[id.len().saturating_sub(8)..];
            let id = if id.is_empty() { "group" } else { id };
            format!("-{group}-additional-jtbd-{id}")
        }
    };
    format!(
        "keyword-foundation-final-{}{suffix}.csv",
        slug(product, product_id)
    )
}

/// The cases of `product-demand-view.test.ts`.
#[cfg(test)]
mod tests {
    use super::*;

    fn p(key: &str, queries: &str, bucket: &str) -> ProductDemandPhrase {
        ProductDemandPhrase {
            anomaly: false,
            bucket: bucket.into(),
            frequency: None,
            intent: None,
            key: key.into(),
            membership: ProductDemandMembership::Neither,
            new_from_import: false,
            not_relevant: false,
            on_page: false,
            page_metrics: None,
            phrase: key.into(),
            relevance: None,
            sources: vec![],
            stored: true,
            values: ["", queries, "", "", "", ""].map(String::from).to_vec(),
        }
    }

    fn sorted(rows: &[ProductDemandPhrase], sort: Sort) -> String {
        let mut rows: Vec<_> = rows.iter().collect();
        sort.apply(&mut rows);
        rows.into_iter().map(|row| row.key.as_str()).collect()
    }

    fn keys(rows: Vec<&ProductDemandPhrase>) -> Vec<&str> {
        rows.into_iter().map(|row| row.key.as_str()).collect()
    }

    #[test]
    fn product_demand_sorts_by_a_column_empty_last_stable_ties() {
        let rows = [("a", ""), ("b", "5"), ("c", "1 000"), ("d", "5")]
            .map(|(key, queries)| p(key, queries, "pending"));
        let descending = Sort::default();
        let ascending = descending.next(SortField::Metric(1));
        assert_eq!(sorted(&rows, descending), "cbda");
        assert_eq!(sorted(&rows, ascending), "bdca");
        assert!(ascending.ascending);
        assert_eq!(ascending.next(SortField::Metric(1)), descending);
        assert_eq!(
            ascending.next(SortField::Metric(4)),
            Sort {
                field: SortField::Metric(4),
                ascending: false
            }
        );
        let mut rated = ["a", "b", "c", "d"].map(|key| p(key, "", "pending"));
        rated[0].relevance = Some(Relevance::Low);
        rated[2].relevance = Some(Relevance::High);
        rated[3].relevance = Some(Relevance::High);
        rated[3].not_relevant = true;
        let relevance = descending.next(SortField::Relevance);
        assert_eq!(sorted(&rated, relevance), "cadb");
        assert_eq!(sorted(&rated, relevance.next(SortField::Relevance)), "dacb");
    }

    #[test]
    fn product_demand_filters_by_tab_and_search() {
        let rows = [
            p("пицца москва", "1", "primary"),
            p("пицца на дом", "1", "company"),
            p("суши", "1", "additional:x"),
        ];
        let visible =
            |filter, search| keys(visible_phrases(&rows, filter, search, Narrow::default()));
        assert_eq!(visible("outside", ""), ["пицца на дом"]);
        assert_eq!(visible("all", " Пицца ").len(), 2);
        assert_eq!(visible("additional:x", ""), ["суши"]);
    }

    #[test]
    fn product_demand_narrows_by_membership_and_new_from_import() {
        let mut rows = [
            p("a", "1", "primary"),
            p("b", "1", "pending"),
            p("c", "1", "pending"),
        ];
        rows[0].membership = ProductDemandMembership::Both;
        rows[1].membership = ProductDemandMembership::Page;
        rows[2].new_from_import = true;
        let visible = |filter, membership, new_only| {
            let narrow = Narrow {
                membership,
                new_only,
            };
            keys(visible_phrases(&rows, filter, "", narrow))
        };
        let both = Some(ProductDemandMembership::Both);
        assert_eq!(
            visible("all", Some(ProductDemandMembership::Page), false),
            ["b"]
        );
        assert_eq!(visible("all", None, true), ["c"]);
        assert_eq!(visible("primary", both, false), ["a"]);
        assert!(visible("outside", both, false).is_empty());
    }

    #[test]
    fn product_demand_names_the_export() {
        for (name, filter, file) in [
            ("Маргарита XL", "all", "маргарита-xl"),
            ("Маргарита", "outside", "маргарита-outside-jtbd"),
            ("Маргарита", "primary", "маргарита-маргарита-primary-jtbd"),
            (
                "!!",
                "additional:0123456789abcdef",
                "id-product-additional-jtbd-89abcdef",
            ),
        ] {
            assert_eq!(
                export_file_name(name, "id", filter),
                format!("keyword-foundation-final-{file}.csv")
            );
        }
    }
}
