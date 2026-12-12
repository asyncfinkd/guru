import { describe, expect, it } from 'vitest';

import {
  demandCsv,
  demandFileName,
  queryNumber,
  sortRows,
} from './demand-view';

const row = (phrase: string, q: string) => ({
  phrase,
  values: ['', q, '', '', '', ''],
});

describe('Спрос · Компания', () => {
  it('sorts by queries, empty last, stable ties', () => {
    const rows = [
      row('a', ''),
      row('b', '5'),
      row('c', '1 000'),
      row('d', '5'),
      row('e', 'x'),
    ];
    expect(sortRows(rows, 'desc').map((r) => r.phrase)).toEqual([
      'c',
      'b',
      'd',
      'a',
      'e',
    ]);
    expect(sortRows(rows, 'asc').map((r) => r.phrase)).toEqual([
      'b',
      'd',
      'c',
      'a',
      'e',
    ]);
    expect(sortRows(rows, 'none')).toBe(rows);
    expect(queryNumber('1,5')).toBe(1.5);
  });

  it('exports CSV', () => {
    const csv = demandCsv(
      ['Ключевое слово', 'Цена клика, руб.'],
      [{ phrase: 'пицца', values: ['12'] }, row(' ', '1')],
    );
    expect(csv).toBe('Ключевое слово,"Цена клика, руб."\r\nпицца,12');
    expect(demandFileName('Моя Пицца!', 'id')).toBe(
      'brand-demand-company-моя-пицца.csv',
    );
    expect(demandFileName('!!', 'id')).toBe('brand-demand-company-id.csv');
  });
});
