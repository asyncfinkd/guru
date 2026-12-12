import { describe, expect, it } from 'vitest';

import { date, fmt, rangeText } from './learning-format';

const nb = (s: string) => s.replace(/[\u00a0\u202f]/g, ' ');

describe('learning loop formatting', () => {
  /** docs/domain/02-gates-3-5.md «Цикл обучения»: values as legacy `gllFmt` shows them. */
  it('formats rates, money and counts', () => {
    expect(fmt(0.025, 'rate', '—')).toBe('2,5%');
    expect(fmt(0.0025, 'rate', '—')).toBe('0,25%');
    expect(nb(fmt(5000, 'money', '—'))).toBe('5 000 ₽');
    expect(fmt(2.345, 'count', '—')).toBe('2,35');
    expect(nb(fmt(12345.6, 'count', '—'))).toBe('12 346');
    expect(fmt(null, 'count', 'Недостаточно данных')).toBe(
      'Недостаточно данных',
    );
  });

  it('formats ranges and dates', () => {
    const none = 'Недостаточно данных';
    const only = (p50: string) => `${p50} (диапазон: недостаточно данных)`;
    expect(
      nb(rangeText({ p10: null, p50: 5000, p90: null }, 'money', none, only)),
    ).toBe('5 000 ₽ (диапазон: недостаточно данных)');
    expect(
      rangeText({ p10: 0.01, p50: 0.02, p90: 0.03 }, 'rate', none, only),
    ).toBe('1% – 2% – 3%');
    expect(rangeText(null, 'rate', none, only)).toBe(none);
    expect(date('2026-12-11T10:00:00Z', '—')).toBe('11.12.2026');
    expect(date('', 'Не определено')).toBe('Не определено');
  });
});
