import type { Category, Product } from '@guru/api-client';

/** A product's categories in legacy order: the primary first, then the additional ones. */
export function memberships(p: Product): string[] {
  return [
    ...(p.primary_category_id ? [p.primary_category_id] : []),
    ...p.additional_category_ids,
  ];
}

/** Checking a category appends it; unchecking removes it. The first one is the primary. */
export function toggleMembership(
  p: Product,
  categoryId: string,
  checked: boolean,
) {
  const current = memberships(p).filter((id) => id !== categoryId);
  const next = checked ? [...current, categoryId] : current;
  return {
    primary_category_id: next[0] ?? null,
    additional_category_ids: next.slice(1),
  };
}

export type CatalogGroup = {
  /** `null`: «Без категории». */
  category: Category | null;
  rows: { product: Product; primary: boolean }[];
};

/**
 * Passport «Ассортимент» groups (docs/domain/01-gates-0-2.md «Project passport»): one per category in order,
 * a product in full under its primary category and as a link under additional ones; «Без категории» last, only when non-empty.
 */
export function catalogGroups(
  categories: Category[],
  products: Product[],
): CatalogGroup[] {
  const groups: CatalogGroup[] = categories.map((category) => ({
    category,
    rows: [],
  }));
  const byId = new Map(groups.map((g) => [g.category!.id, g]));
  const uncategorised: CatalogGroup = { category: null, rows: [] };
  for (const product of products) {
    if (!product.primary_category_id) {
      uncategorised.rows.push({ product, primary: true });
    } else {
      byId
        .get(product.primary_category_id)
        ?.rows.push({ product, primary: true });
    }
    for (const id of product.additional_category_ids)
      byId.get(id)?.rows.push({ product, primary: false });
  }
  return uncategorised.rows.length ? [...groups, uncategorised] : groups;
}

/** Products shown for a category in the Gate 0 selector: any membership; `""` means uncategorised. */
export function productsInCategory(
  products: Product[],
  categoryId: string,
): Product[] {
  return categoryId === ''
    ? products.filter(
        (p) => !p.primary_category_id && p.additional_category_ids.length === 0,
      )
    : products.filter(
        (p) =>
          p.primary_category_id === categoryId ||
          p.additional_category_ids.includes(categoryId),
      );
}
