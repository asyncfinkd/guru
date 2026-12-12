import type { TFunction } from 'i18next';
import { describe, expect, it } from 'vitest';

import {
  formatLongDay,
  formatMonth,
  formatStamp,
  monthCells,
  templateDateLabel,
} from './marketing-calendar-format';

const t = ((key: string) => key) as unknown as TFunction;

describe('marketing calendar formatting', () => {
  it('names days and months as the quarter grid does', () => {
    expect(formatLongDay('2026-10-01')).toBe('четверг, 1 октября 2026 г.');
    expect(formatMonth('2026-10-01')).toBe('октябрь');
  });

  it('lays a month out Monday first', () => {
    const october = monthCells('2026-10-01');
    expect(october.slice(0, 4)).toEqual([null, null, null, '2026-10-01']);
    expect(october.at(-1)).toBe('2026-10-31');
    expect(monthCells('2027-02-01')).toHaveLength(28);
  });

  it('labels undated occasions with their catalogue date', () => {
    expect(templateDateLabel({ kind: 'month', month: 10 }, t)).toBe('октябрь');
    expect(
      templateDateLabel({ kind: 'days', month: 9, from: 13, to: 14 }, t),
    ).toBe('13–14 сентября');
    expect(templateDateLabel({ kind: 'day', month: 11, day: 4 }, t)).toBe(
      '4 ноября',
    );
    expect(templateDateLabel({ kind: 'movable' }, t)).toBe(
      'calendar.occasion.movable',
    );
  });

  it('prints a completion stamp in UTC', () => {
    expect(formatStamp('2026-12-06T13:38:00.123456Z')).toBe(
      '2026-12-06 13:38:00 UTC',
    );
  });
});
