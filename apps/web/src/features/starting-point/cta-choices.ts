/** «Из существующих»: CTA choices of one level (docs/domain/01-gates-0-2.md «Продукт, сегмент и задача клиента»). */
export type CtaRole = 'cta_primary' | 'cta_secondary' | 'cta_alternative';
type OfferCtas = { id: string } & Partial<Record<CtaRole, string | null>>;

export type CtaChoice = {
  value: string;
  /** «Компания» or the product name. */
  name: string;
  /** «Оффер N» within its owner. */
  ordinal: number;
  scope: 'company' | 'product';
};

const norm = (v: string) =>
  v.toLocaleLowerCase('ru-RU').replace(/\s+/g, ' ').trim();

/**
 * Every saved CTA of `role` except the target offer's own, one per owner and wording (case and spaces ignored).
 * Order: the same product first, then other products by name, then the company.
 */
export function ctaChoices(
  role: CtaRole,
  target: { id: string; productId: string },
  company: OfferCtas[],
  products: (OfferCtas & { product_id: string })[],
  productName: (id: string) => string | undefined,
): CtaChoice[] {
  const seen = new Set<string>();
  const out: (CtaChoice & { rank: number })[] = [];
  const add = (
    group: string,
    offers: OfferCtas[],
    make: (ordinal: number, value: string) => CtaChoice & { rank: number },
  ) =>
    offers.forEach((o, i) => {
      const value = o[role]?.trim();
      if (o.id === target.id || !value) return;
      const key = `${group}\u0000${norm(value)}`;
      if (seen.has(key)) return;
      seen.add(key);
      out.push(make(i + 1, value));
    });
  const byProduct = new Map<string, (OfferCtas & { product_id: string })[]>();
  products.forEach((o) =>
    byProduct.set(o.product_id, [...(byProduct.get(o.product_id) ?? []), o]),
  );
  byProduct.forEach((offers, productId) => {
    const name = productName(productId);
    if (!name) return;
    add(productId, offers, (ordinal, value) => ({
      value,
      name,
      ordinal,
      scope: 'product',
      rank: productId === target.productId ? 0 : 1,
    }));
  });
  add('company', company, (ordinal, value) => ({
    value,
    name: 'Компания',
    ordinal,
    scope: 'company',
    rank: 3,
  }));
  return out
    .sort((a, b) => a.rank - b.rank || a.name.localeCompare(b.name, 'ru'))
    .map((c) => ({
      value: c.value,
      name: c.name,
      ordinal: c.ordinal,
      scope: c.scope,
    }));
}
