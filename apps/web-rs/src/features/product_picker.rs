//! The shared gate product picker follows the persisted catalog order and membership.

use guru_contracts::{BlockStatus, Catalog, Product, ProductSelection, Uuid};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CategoryChoice {
    Category(Uuid),
    Uncategorized,
}

impl CategoryChoice {
    pub fn from_value(value: &str) -> Option<Self> {
        if value.is_empty() {
            Some(Self::Uncategorized)
        } else {
            value.parse().ok().map(Self::Category)
        }
    }

    pub fn value(self) -> String {
        match self {
            Self::Category(id) => id.to_string(),
            Self::Uncategorized => String::new(),
        }
    }

    pub fn contains(self, product: &Product) -> bool {
        match self {
            Self::Category(id) => {
                product.primary_category_id == Some(id)
                    || product.additional_category_ids.contains(&id)
            }
            Self::Uncategorized => {
                product.primary_category_id.is_none() && product.additional_category_ids.is_empty()
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProductFilter {
    #[default]
    All,
    Filled,
    NotFilled,
}

impl ProductFilter {
    pub fn matches(self, status: Option<BlockStatus>) -> bool {
        match self {
            Self::All => true,
            Self::Filled => status == Some(BlockStatus::Ready),
            Self::NotFilled => matches!(
                status,
                Some(BlockStatus::NotStarted | BlockStatus::InProgress | BlockStatus::Problem)
            ),
        }
    }
}

pub fn category_products(
    catalog: &Catalog,
    choice: CategoryChoice,
) -> impl Iterator<Item = &Product> {
    catalog
        .products
        .iter()
        .filter(move |product| choice.contains(product))
}

pub fn category_options(catalog: &Catalog) -> Vec<CategoryChoice> {
    let mut options = catalog
        .categories
        .iter()
        .map(|cat| CategoryChoice::Category(cat.id))
        .collect::<Vec<_>>();
    if category_products(catalog, CategoryChoice::Uncategorized)
        .next()
        .is_some()
    {
        options.push(CategoryChoice::Uncategorized);
    }
    options
}

pub fn resolve_category(
    catalog: &Catalog,
    selection: Option<&ProductSelection>,
) -> Option<CategoryChoice> {
    let selection = selection?;
    let choice = if selection.uncategorized {
        CategoryChoice::Uncategorized
    } else {
        CategoryChoice::Category(selection.category_id?)
    };
    category_options(catalog)
        .contains(&choice)
        .then_some(choice)
}

pub fn product_choice(
    category: Option<CategoryChoice>,
    product_id: Option<Uuid>,
) -> ProductSelection {
    ProductSelection {
        category_id: match category {
            Some(CategoryChoice::Category(id)) => Some(id),
            _ => None,
        },
        product_id,
        uncategorized: category == Some(CategoryChoice::Uncategorized),
    }
}

pub fn choose_category(catalog: &Catalog, category: Option<CategoryChoice>) -> ProductSelection {
    let first = category
        .and_then(|choice| category_products(catalog, choice).next())
        .map(|product| product.id);
    product_choice(category, first)
}

pub fn product_hint(
    category: Option<CategoryChoice>,
    total: usize,
    visible: usize,
) -> &'static str {
    match (category, total, visible) {
        (None, _, _) => "pickCategoryFirst",
        (_, 0, _) => "noProducts",
        (_, _, 0) => "noFiltered",
        _ => "chooseProduct",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Catalog {
        let products = [(11, Some(1), vec![2]), (12, Some(2), vec![]), (13, None, vec![]), (14, None, vec![2])]
                .into_iter().map(|(id, primary, additional)| serde_json::json!({
                    "id": Uuid::from_u128(id), "name": format!("Product {id}"),
                    "primary_category_id": primary.map(Uuid::from_u128),
                    "additional_category_ids": additional.into_iter().map(Uuid::from_u128).collect::<Vec<_>>(),
                    "continuum": null, "description": null, "version": 1,
                    "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z"
                })).collect::<Vec<_>>();
        serde_json::from_value(serde_json::json!({
            "categories": [
                { "id": Uuid::from_u128(1), "name": "A", "version": 1,
                  "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z" },
                { "id": Uuid::from_u128(2), "name": "B", "version": 1,
                  "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z" }
            ],
            "products": products
        }))
        .unwrap()
    }

    #[test]
    fn category_memberships_and_first_choice_follow_catalog_order() {
        let catalog = catalog();
        let a = CategoryChoice::Category(Uuid::from_u128(1));
        let b = CategoryChoice::Category(Uuid::from_u128(2));
        let uncategorized = CategoryChoice::Uncategorized;
        assert_eq!(category_options(&catalog), vec![a, b, uncategorized]);
        assert_eq!(
            category_products(&catalog, b)
                .map(|p| p.id.as_u128())
                .collect::<Vec<_>>(),
            vec![11, 12, 14]
        );
        assert_eq!(
            choose_category(&catalog, Some(b)).product_id,
            Some(Uuid::from_u128(11))
        );
        assert_eq!(
            choose_category(&catalog, Some(uncategorized)),
            ProductSelection {
                category_id: None,
                product_id: Some(Uuid::from_u128(13)),
                uncategorized: true
            }
        );
        assert_eq!(choose_category(&catalog, None), ProductSelection::default());
        assert_eq!(
            resolve_category(
                &catalog,
                Some(&product_choice(
                    Some(CategoryChoice::Category(Uuid::from_u128(99))),
                    None
                ))
            ),
            None
        );
        assert_eq!(
            resolve_category(&catalog, Some(&product_choice(Some(uncategorized), None))),
            Some(uncategorized)
        );
    }

    #[test]
    fn only_ready_is_filled_and_empty_hints_preserve_precedence() {
        assert!(ProductFilter::All.matches(None));
        assert!(!ProductFilter::Filled.matches(None));
        assert!(!ProductFilter::NotFilled.matches(None));
        for status in [
            BlockStatus::NotStarted,
            BlockStatus::InProgress,
            BlockStatus::Problem,
            BlockStatus::NotRequired,
            BlockStatus::Ready,
        ] {
            assert!(ProductFilter::All.matches(Some(status)));
            assert_eq!(
                ProductFilter::Filled.matches(Some(status)),
                status == BlockStatus::Ready
            );
            assert_eq!(
                ProductFilter::NotFilled.matches(Some(status)),
                !matches!(status, BlockStatus::Ready | BlockStatus::NotRequired)
            );
        }
        let category = Some(CategoryChoice::Uncategorized);
        assert_eq!(product_hint(None, 0, 0), "pickCategoryFirst");
        assert_eq!(product_hint(category, 0, 0), "noProducts");
        assert_eq!(product_hint(category, 2, 0), "noFiltered");
        assert_eq!(product_hint(category, 2, 1), "chooseProduct");
    }
}

pub mod ui;
