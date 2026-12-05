//! Product catalog: categories and products (docs/domain/01-gates-0-2.md «Passport and catalog rules»).

use std::collections::BTreeSet;

use thiserror::Error;
use uuid::Uuid;

use crate::text::{self, TextError};

pub const NAME_MAX_CHARS: usize = 200;
pub const DESCRIPTION_MAX_CHARS: usize = 2000;

/// «Тип продукта или услуги»: where the offer sits between a pure product and a pure service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Continuum {
    PureProduct,
    ProductWithService,
    Hybrid,
    ServiceWithProduct,
    PureService,
}

impl Continuum {
    pub const ALL: [Continuum; 5] = [
        Continuum::PureProduct,
        Continuum::ProductWithService,
        Continuum::Hybrid,
        Continuum::ServiceWithProduct,
        Continuum::PureService,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Continuum::PureProduct => "pure_product",
            Continuum::ProductWithService => "product_with_service",
            Continuum::Hybrid => "hybrid",
            Continuum::ServiceWithProduct => "service_with_product",
            Continuum::PureService => "pure_service",
        }
    }

    pub fn from_key(key: &str) -> Option<Continuum> {
        Continuum::ALL.into_iter().find(|c| c.key() == key)
    }
}

/// Factual product description: optional, ≤ 2000 chars.
pub fn product_description(raw: Option<&str>) -> Result<Option<String>, TextError> {
    text::optional_text(raw, DESCRIPTION_MAX_CHARS)
}

pub fn normalize_name(raw: &str) -> Result<String, TextError> {
    text::name(raw, NAME_MAX_CHARS)
}

/// Case-insensitive key used for the per-project uniqueness of names.
pub fn name_key(name: &str) -> String {
    name.to_lowercase()
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CategoryLinkError {
    #[error("category does not belong to this project")]
    UnknownCategory(Uuid),
}

/// A product's category links after validation: primary (optional) and additional ones without the primary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryLinks {
    pub primary: Option<Uuid>,
    pub additional: Vec<Uuid>,
}

/// Validate a product's categories against the project's categories.
/// Duplicates are dropped; the primary is removed from the additional list; order of first appearance is kept.
pub fn category_links(
    primary: Option<Uuid>,
    additional: &[Uuid],
    project_categories: &BTreeSet<Uuid>,
) -> Result<CategoryLinks, CategoryLinkError> {
    for id in primary.iter().chain(additional) {
        if !project_categories.contains(id) {
            return Err(CategoryLinkError::UnknownCategory(*id));
        }
    }
    let mut seen = BTreeSet::new();
    let additional = additional
        .iter()
        .copied()
        .filter(|id| Some(*id) != primary && seen.insert(*id))
        .collect();
    Ok(CategoryLinks {
        primary,
        additional,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(n: usize) -> Vec<Uuid> {
        (0..n).map(|_| Uuid::now_v7()).collect()
    }

    /// «Passport and catalog rules»: primary is never also additional; all categories in the same project.
    #[test]
    fn catalog_category_links_rules() {
        let c = ids(3);
        let project: BTreeSet<Uuid> = c.iter().copied().collect();
        let links = category_links(Some(c[0]), &[c[1], c[0], c[1], c[2]], &project).unwrap();
        assert_eq!(
            links,
            CategoryLinks {
                primary: Some(c[0]),
                additional: vec![c[1], c[2]]
            }
        );

        let none = category_links(None, &[], &project).unwrap();
        assert_eq!(
            none,
            CategoryLinks {
                primary: None,
                additional: vec![]
            },
            "uncategorised products are allowed"
        );

        let foreign = Uuid::now_v7();
        assert_eq!(
            category_links(Some(foreign), &[], &project),
            Err(CategoryLinkError::UnknownCategory(foreign))
        );
        assert_eq!(
            category_links(None, &[c[0], foreign], &project),
            Err(CategoryLinkError::UnknownCategory(foreign))
        );
    }

    /// «Project passport»: product type keys.
    #[test]
    fn passport_product_continuum_keys_round_trip() {
        for c in Continuum::ALL {
            assert_eq!(Continuum::from_key(c.key()), Some(c));
        }
        assert_eq!(Continuum::from_key("service"), None);
        assert_eq!(product_description(Some("   ")), Ok(None));
        assert!(product_description(Some(&"я".repeat(2001))).is_err());
    }

    /// «Passport and catalog rules»: names unique per project ignoring case.
    #[test]
    fn catalog_name_key_ignores_case() {
        assert_eq!(
            name_key(&normalize_name(" Кофе  в Зёрнах ").unwrap()),
            name_key("кофе в зёрнах")
        );
    }
}
