import { describe, expect, it } from 'vitest';

import i18n from '../../i18n';
import { failureMessages, fmt, fmtDate, issueMessage } from './import-api';

const t = i18n.t.bind(i18n);

describe('Import pipeline · messages', () => {
  it('writes the preview issues as live does', () => {
    expect(issueMessage(t, { kind: 'not_confirmed' })).toBe(
      'Подтвердите источник, определения показателей и принадлежность перед импортом.',
    );
    expect(issueMessage(t, { kind: 'row_outside_period', row: 7 })).toBe(
      'Строка 7: дата за пределами периода.',
    );
    expect(
      issueMessage(t, {
        kind: 'file',
        issue: {
          kind: 'row',
          row: 3,
          problem: { kind: 'not_number', value: 'abc' },
        },
      }),
    ).toBe('Строка 3: не число: abc');
  });

  it('writes why a file was refused', () => {
    expect(failureMessages(t, { parse: { kind: 'no_headers' } })).toEqual([
      'Не найдены заголовки показателей. Используйте CSV/XLSX со строкой заголовков.',
    ]);
    expect(
      failureMessages(t, { search: { kind: 'wrong_panel', panel: 'queries' } }),
    ).toEqual(['Загрузите файл в инструмент «Поисковые запросы».']);
    expect(
      failureMessages(t, {
        commit: { kind: 'issues', issues: [{ kind: 'currency_required' }] },
      }),
    ).toEqual(['Укажите валюту ISO (RUB, USD и т.д.).']);
    expect(failureMessages(t, { search: { kind: 'not_xlsx' } })).toEqual([
      'Поддерживается формат XLSX.',
    ]);
  });

  it('formats API decimals and dates; unknown stays a dash', () => {
    expect(fmt('4500.5')).toBe('4 500,5');
    expect(fmt(null)).toBe('—');
    expect(fmtDate('2026-11-01')).toBe('01.11.2026');
  });
});
