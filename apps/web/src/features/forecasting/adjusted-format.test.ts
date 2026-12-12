import { describe, expect, it } from 'vitest';

import { formatChange, formatValue } from './adjusted-format';

const texts = { unknown: '—', same: 'Без изменений', points: 'п. п.' };
const norm = (s: string) => s.replace(/\s/g, ' ');

describe('02 «После корректировок · Изменение»', () => {
  it('formats values with their unit', () => {
    expect(formatValue(null, 'count', 'Недостаточно данных')).toBe(
      'Недостаточно данных',
    );
    expect(norm(formatValue(1234.567, 'rub', 'x'))).toBe('1 234,57 ₽');
    expect(formatValue(4, 'percent', 'x')).toBe('4%');
    expect(formatValue(8, 'count', 'x')).toBe('8');
  });

  it('formats the change after − before', () => {
    expect(formatChange({ kind: 'unknown' }, 'count', texts)).toBe('—');
    expect(formatChange({ kind: 'same' }, 'count', texts)).toBe(
      'Без изменений',
    );
    expect(formatChange({ kind: 'delta', value: 2 }, 'count', texts)).toBe(
      '+2',
    );
    expect(
      norm(formatChange({ kind: 'delta', value: -2000 }, 'rub', texts)),
    ).toBe('-2 000 ₽');
    expect(formatChange({ kind: 'delta', value: 1.5 }, 'percent', texts)).toBe(
      '+1,5 п. п.',
    );
  });
});
