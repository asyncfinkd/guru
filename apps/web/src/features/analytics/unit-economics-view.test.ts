import { describe, expect, it } from 'vitest';

import {
  addRow,
  complete,
  errorsByPath,
  goalDate,
  issueText,
  money,
  removeRow,
  setPath,
} from './unit-economics-view';

const t = (key: string, o?: Record<string, unknown>) =>
  `${key}${o ? JSON.stringify(o) : ''}`;

describe('unit economics view', () => {
  it('formats money and goal dates like legacy', () => {
    expect(money(1234.5)?.replace(/\s/g, ' ')).toBe('1 234,50 ₽');
    expect(money(null)).toBeNull();
    expect(money(Number.NaN)).toBeNull();
    expect(goalDate('2026-01-31')).toBe('31.01.2026');
    expect(goalDate('')).toBeNull();
  });

  it('words a wrong number with its limit', () => {
    const text = issueText(
      {
        code: 'fees',
        number: null,
        positive: false,
        max: 95,
        path: 'pricing.fees',
      },
      t,
      'p',
    );
    expect(text).toBe(
      'p.issue.fees{"n":""}: p.issue.nonNegative' + 'p.issue.max{"max":95}',
    );
    expect(
      issueText(
        {
          code: 'no_cost',
          number: null,
          positive: null,
          max: null,
          path: null,
        },
        t,
        'p',
      ),
    ).toBe('p.issue.no_cost{"n":""}');
  });

  it('keeps the first error of each input', () => {
    const e = (path: string, code: 'fees' | 'markup') => ({
      code,
      number: null,
      positive: true,
      max: null,
      path,
    });
    const map = errorsByPath([
      e('pricing.fees', 'fees'),
      e('pricing.fees', 'markup'),
    ]);
    expect(map.get('pricing.fees')?.code).toBe('fees');
  });

  it('edits rows and fields of the model', () => {
    let m = complete({});
    expect(m.pricing.round).toBe('100');
    m = addRow(m, 'materials');
    m = addRow(m, 'base_materials');
    expect(m.materials).toHaveLength(1);
    expect(m.product.base_materials[0]?.loss).toBe('0');
    m = setPath(m, 'materials.0.cost', '500');
    m = setPath(m, 'product.base_materials.0.usage', '2');
    expect(m.materials[0]?.cost).toBe('500');
    expect(m.product.base_materials[0]?.usage).toBe('2');
    m = removeRow(m, 'materials', m.materials[0]?.id ?? '');
    expect(m.materials).toHaveLength(0);
  });
});
