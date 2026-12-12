import type { OfferVersion } from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import { history, items, preview } from './audience-view';

describe('target audience rows', () => {
  it('splits by lines and semicolons, de-duplicating only «Хотят»', () => {
    expect(items('подарок\n Подарок ; сюрприз;', 'jtbd')).toEqual([
      'подарок',
      'сюрприз',
    ]);
    expect(items('цена\nцена', 'criteria')).toEqual(['цена', 'цена']);
    expect(items('  ', 'problem')).toEqual([]);
  });

  it('previews the first item, «Выбирают по» the first three', () => {
    expect(preview(['a', 'b', 'c', 'd'], 'criteria')).toEqual({
      text: 'a · b · c',
      rest: ['d'],
    });
    expect(preview(['a', 'b'], 'jtbd')).toEqual({ text: 'a', rest: ['b'] });
    expect(preview([], 'jtbd')).toEqual({ text: '', rest: [] });
  });
});

describe('target audience offer history', () => {
  const v = (field: OfferVersion['field'], value: string): OfferVersion => ({
    field,
    value,
    approved_at: '2026-12-05T10:00:00Z',
    origin: 'gate0',
    rational: '',
    irrational: '',
    social: '',
    jtbd: '',
    problem: '',
    criteria: '',
    objections: '',
  });

  it('lists one wording newest first with the value it replaced', () => {
    const r = history(
      [v('unified', 'a'), v('cta_primary', 'x'), v('unified', 'b')],
      'unified',
    );
    expect(r.map((e) => [e.value, e.before, e.current])).toEqual([
      ['b', 'a', true],
      ['a', undefined, false],
    ]);
  });
});
