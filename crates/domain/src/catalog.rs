//! Product catalog: categories and products (docs/domain/01-gates-0-2.md «Passport and catalog rules»).

use std::collections::BTreeSet;

use thiserror::Error;
use uuid::Uuid;

use crate::text::{self, TextError};

pub const NAME_MAX_CHARS: usize = 200;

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

    /// «Passport and catalog rules»: names unique per project ignoring case.
    #[test]
    fn catalog_name_key_ignores_case() {
        assert_eq!(
            name_key(&normalize_name(" Кофе  в Зёрнах ").unwrap()),
            name_key("кофе в зёрнах")
        );
    }
}
