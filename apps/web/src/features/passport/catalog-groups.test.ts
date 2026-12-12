import type { Category, Product } from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import {
  catalogGroups,
  productsInCategory,
  toggleMembership,
} from './catalog-groups';

const cat = (id: string): Category => ({
  id,
  name: id,
  version: 1,
  created_at: '',
  updated_at: '',
});
const prod = (
  id: string,
  primary: string | null,
  additional: string[] = [],
): Product => ({
  id,
  name: id,
  continuum: null,
  description: null,
  primary_category_id: primary,
  additional_category_ids: additional,
  version: 1,
  created_at: '',
  updated_at: '',
});

describe('Project passport: Ассортимент groups', () => {
  it('puts products under the primary in full and under additional as links; «Без категории» last', () => {
    const groups = catalogGroups(
      [cat('coffee'), cat('tea')],
      [prod('a', 'coffee', ['tea']), prod('b', null)],
    );
    expect(groups.map((g) => g.category?.id ?? null)).toEqual([
      'coffee',
      'tea',
      null,
    ]);
    expect(groups[0]?.rows).toEqual([
      { product: expect.objectContaining({ id: 'a' }), primary: true },
    ]);
    expect(groups[1]?.rows).toEqual([
      { product: expect.objectContaining({ id: 'a' }), primary: false },
    ]);
  });

  it('hides «Без категории» when empty', () => {
    expect(catalogGroups([cat('coffee')], [prod('a', 'coffee')]).length).toBe(
      1,
    );
  });

  it('toggles memberships with the first one as primary', () => {
    const p = prod('a', 'coffee', ['tea']);
    expect(toggleMembership(p, 'coffee', false)).toEqual({
      primary_category_id: 'tea',
      additional_category_ids: [],
    });
    expect(toggleMembership(p, 'milk', true)).toEqual({
      primary_category_id: 'coffee',
      additional_category_ids: ['tea', 'milk'],
    });
  });

  it('selects products of a category by any membership', () => {
    const products = [prod('a', 'coffee', ['tea']), prod('b', null)];
    expect(productsInCategory(products, 'tea').map((p) => p.id)).toEqual(['a']);
    expect(productsInCategory(products, '').map((p) => p.id)).toEqual(['b']);
  });
});
