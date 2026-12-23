//! Passport «Ассортимент» groups. Port of `passport/catalog-groups.ts`.

use guru_contracts::{Category, Product, Uuid};

/// A product's categories in legacy order: the primary first, then the additional ones.
pub fn memberships(product: &Product) -> Vec<Uuid> {
    product
        .primary_category_id
        .into_iter()
        .chain(product.additional_category_ids.iter().copied())
        .collect()
}

/// Checking a category appends it; unchecking removes it. The first one is the primary.
pub fn toggle_membership(product: &mut Product, category: Uuid, checked: bool) {
    let mut next = memberships(product);
    next.retain(|id| *id != category);
    if checked {
        next.push(category);
    }
    let mut next = next.into_iter();
    product.primary_category_id = next.next();
    product.additional_category_ids = next.collect();
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupRow {
    pub product: Product,
    /// Shown in full; otherwise a link to the full entry.
    pub primary: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogGroup {
    /// `None`: «Без категории».
    pub category: Option<Category>,
    pub rows: Vec<GroupRow>,
}

impl CatalogGroup {
    pub fn id(&self) -> Option<Uuid> {
        self.category.as_ref().map(|category| category.id)
    }
}

/// One group per category in order, a product in full under its primary category
/// and as a link under additional ones; «Без категории» last, only when non-empty.
pub fn catalog_groups(categories: &[Category], products: &[Product]) -> Vec<CatalogGroup> {
    let mut groups: Vec<CatalogGroup> = categories
        .iter()
        .map(|category| CatalogGroup {
            category: Some(category.clone()),
            rows: Vec::new(),
        })
        .collect();
    let mut uncategorised = CatalogGroup {
        category: None,
        rows: Vec::new(),
    };
    for product in products {
        let row = |primary| GroupRow {
            product: product.clone(),
            primary,
        };
        match product.primary_category_id {
            None => uncategorised.rows.push(row(true)),
            Some(id) => {
                if let Some(group) = groups.iter_mut().find(|group| group.id() == Some(id)) {
                    group.rows.push(row(true));
                }
            }
        }
        for id in &product.additional_category_ids {
            if let Some(group) = groups.iter_mut().find(|group| group.id() == Some(*id)) {
                group.rows.push(row(false));
            }
        }
    }
    if !uncategorised.rows.is_empty() {
        groups.push(uncategorised);
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const AT: &str = "2026-12-01T00:00:00Z";

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn category(n: u128) -> Category {
        serde_json::from_value(json!({
            "id": id(n), "name": n.to_string(), "version": 1, "created_at": AT, "updated_at": AT,
        }))
        .unwrap()
    }

    fn product(n: u128, primary: Option<u128>, additional: &[u128]) -> Product {
        serde_json::from_value(json!({
            "id": id(n), "name": n.to_string(), "continuum": null, "description": null,
            "primary_category_id": primary.map(id),
            "additional_category_ids": additional.iter().map(|n| id(*n)).collect::<Vec<_>>(),
            "version": 1, "created_at": AT, "updated_at": AT,
        }))
        .unwrap()
    }

    const COFFEE: u128 = 1;
    const TEA: u128 = 2;
    const MILK: u128 = 3;

    #[test]
    fn full_rows_under_the_primary_and_links_under_additional_uncategorised_last() {
        let groups = catalog_groups(
            &[category(COFFEE), category(TEA)],
            &[product(10, Some(COFFEE), &[TEA]), product(11, None, &[])],
        );
        let shape: Vec<_> = groups
            .iter()
            .map(|group| {
                let rows: Vec<_> = group
                    .rows
                    .iter()
                    .map(|row| (row.product.id, row.primary))
                    .collect();
                (group.id(), rows)
            })
            .collect();
        assert_eq!(
            shape,
            [
                (Some(id(COFFEE)), vec![(id(10), true)]),
                (Some(id(TEA)), vec![(id(10), false)]),
                (None, vec![(id(11), true)]),
            ]
        );
    }

    #[test]
    fn uncategorised_is_hidden_when_empty() {
        let groups = catalog_groups(&[category(COFFEE)], &[product(10, Some(COFFEE), &[])]);
        assert_eq!(groups.len(), 1);
    }

    #[test]
    fn toggling_keeps_the_first_membership_as_primary() {
        let original = product(10, Some(COFFEE), &[TEA]);
        let mut unchecked = original.clone();
        toggle_membership(&mut unchecked, id(COFFEE), false);
        assert_eq!(memberships(&unchecked), [id(TEA)]);
        assert_eq!(unchecked.primary_category_id, Some(id(TEA)));
        assert!(unchecked.additional_category_ids.is_empty());
        let mut checked = original;
        toggle_membership(&mut checked, id(MILK), true);
        assert_eq!(checked.primary_category_id, Some(id(COFFEE)));
        assert_eq!(checked.additional_category_ids, [id(TEA), id(MILK)]);
    }
}
