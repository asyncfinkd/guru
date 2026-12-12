import { describe, expect, it } from 'vitest';

import { ctaChoices } from './cta-choices';

describe('«Продукт, сегмент и задача клиента»: «Из существующих» CTA', () => {
  const names: Record<string, string> = {
    p1: 'Эфиопия',
    p2: 'Бразилия',
    p3: 'Аэропресс',
  };
  const company = [
    { id: 'c1', cta_primary: 'Купить' },
    { id: 'c2', cta_primary: 'Связаться' },
  ];
  const products = [
    { id: 'o1', product_id: 'p1', cta_primary: 'Заказать' },
    { id: 'o2', product_id: 'p1', cta_primary: ' заказать ' },
    { id: 'o3', product_id: 'p2', cta_primary: 'Купить' },
    { id: 'o4', product_id: 'p3', cta_primary: 'Взять' },
    { id: 'o5', product_id: 'gone', cta_primary: 'Удалён' },
    { id: 'me', product_id: 'p1', cta_primary: 'Своё' },
  ];

  it('orders the same product, other products by name, then the company; dedupes per owner', () => {
    const out = ctaChoices(
      'cta_primary',
      { id: 'me', productId: 'p1' },
      company,
      products,
      (id) => names[id],
    );
    expect(out.map((c) => `${c.name}:${c.value}:${c.ordinal}`)).toEqual([
      'Эфиопия:Заказать:1',
      'Аэропресс:Взять:1',
      'Бразилия:Купить:1',
      'Компания:Купить:1',
      'Компания:Связаться:2',
    ]);
  });

  it('skips empty values and other levels', () => {
    expect(
      ctaChoices(
        'cta_secondary',
        { id: 'me', productId: 'p1' },
        company,
        products,
        (id) => names[id],
      ),
    ).toEqual([]);
  });
});
