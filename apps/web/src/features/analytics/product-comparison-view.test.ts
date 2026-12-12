import { describe, expect, it } from 'vitest';

import {
  canGoNext,
  cleanPrice,
  columnsPage,
  currentPhrase,
  looksLikeDomain,
  nextPhrase,
  pageSize,
  photoProblem,
  processed,
  queriesDefault,
  queryRows,
  searchUrl,
  sortQueries,
  sourceUrl,
} from './product-comparison-view';

const counts = (total: number) => ({
  total,
  direct: 0,
  substitute: 0,
  potential: 0,
  unrelated: 0,
  unclassified: 0,
});
const p = (
  key: string,
  frequency: number | null,
  finished = false,
  relevance: 'high' | 'low' | null = null,
  found = 0,
) => ({
  key,
  phrase: key,
  frequency,
  finished,
  relevance,
  counts: counts(found),
});

describe('«Поисковый запрос»', () => {
  it('picks the chosen phrase, else unfinished by frequency', () => {
    const list = [p('в', 10, true), p('б', null), p('а', 5)];
    expect(currentPhrase(list, null)?.key).toBe('а');
    expect(currentPhrase(list, 'в')?.key).toBe('в');
    expect(currentPhrase(list, 'нет')?.key).toBe('а');
    expect(currentPhrase([], null)).toBeNull();
  });
  it('moves on only when finished and rated or nobody found', () => {
    expect(processed(p('a', 1, true, 'high'))).toBe(true);
    expect(processed(p('a', 1, true))).toBe(false);
    expect(canGoNext(p('a', 1, true, null, 0), 2)).toBe(true);
    expect(canGoNext(p('a', 1, true, null, 1), 2)).toBe(false);
    expect(canGoNext(p('a', 1, true, 'low', 1), 1)).toBe(false);
    expect(nextPhrase([p('a', 1), p('b', 1)], 'b')?.key).toBe('a');
  });
});

describe('«Запросы и релевантность»', () => {
  const list = [
    p('пицца', 5, true, 'high', 2),
    p('суши', 10, false, null, 0),
    p('паста', null, true, 'low', 1),
  ];
  it('filters, searches and sorts', () => {
    expect(queryRows(list, queriesDefault).rows.map((r) => r.key)).toEqual([
      'суши',
      'пицца',
      'паста',
    ]);
    expect(
      queryRows(list, { ...queriesDefault, rating: 'unrated' }).rows.map(
        (r) => r.key,
      ),
    ).toEqual(['суши']);
    expect(queryRows(list, { ...queriesDefault, search: 'П' }).shown).toBe(2);
    const found = sortQueries(queriesDefault, 'found');
    expect(found.direction).toBe('desc');
    expect(queryRows(list, found).rows[0]?.key).toBe('пицца');
    expect(sortQueries(found, 'found').direction).toBe('asc');
  });
});

describe('«Сравнение · Продукт/Услуга» columns', () => {
  it('pages two columns per page by type', () => {
    const c = [
      { kind: 'direct' as const },
      { kind: 'substitute' as const },
      { kind: 'direct' as const },
    ];
    expect(columnsPage(c, '', 1)).toMatchObject({
      total: 3,
      page: 1,
      lastPage: 1,
      start: 2,
    });
    expect(columnsPage(c, 'direct', 5)).toMatchObject({
      total: 2,
      page: 0,
      lastPage: 0,
    });
  });

  it('pages one column per page on a narrow screen', () => {
    const c = [
      { kind: 'direct' as const },
      { kind: 'substitute' as const },
      { kind: 'direct' as const },
    ];
    expect(pageSize(true)).toBe(1);
    expect(pageSize(false)).toBe(2);
    expect(columnsPage(c, '', 2, pageSize(true))).toMatchObject({
      total: 3,
      page: 2,
      lastPage: 2,
      start: 2,
    });
    expect(columnsPage(c, '', 2, pageSize(true)).rows).toHaveLength(1);
  });
});

describe('texts', () => {
  it('normalizes addresses and prices', () => {
    expect(looksLikeDomain('https://www.Dodo.ru/pizza')).toBe('dodo.ru');
    expect(looksLikeDomain('12345')).toBe('');
    expect(cleanPrice('1 200,5,0 ₽')).toBe('1200,50');
    expect(searchUrl('https://dodo.ru/pizza/')).toBe('dodo.ru/pizza');
    expect(searchUrl('')).toBe('');
    expect(sourceUrl('', 'dodo.ru')).toBe('https://dodo.ru/');
    expect(sourceUrl('', '')).toBe('');
  });
});

describe('Сравнение проектов · Продукт/Услуга · photo upload', () => {
  it('takes JPG, PNG or WebP up to 12 MB', () => {
    expect(photoProblem({ type: 'image/jpeg', size: 1000 })).toBeNull();
    expect(
      photoProblem({ type: 'image/webp', size: 12 * 1024 * 1024 }),
    ).toBeNull();
    expect(photoProblem({ type: 'image/gif', size: 10 })).toBe('invalid');
    expect(
      photoProblem({ type: 'image/png', size: 12 * 1024 * 1024 + 1 }),
    ).toBe('tooLarge');
  });
});
