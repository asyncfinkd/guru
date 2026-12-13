import { describe, expect, it } from 'vitest';

import {
  canLeave,
  cell,
  columns,
  companies,
  companiesDefault,
  type Competitor,
  currentPhrase,
  countByRelevance,
  guideOrder,
  nextPhrase,
  pageOptions,
  type Phrase,
  queries,
  queriesDefault,
  sortCompanies,
  sortQueries,
  yandexOrder,
} from './comparison-view';

const zero = { total: 0, close: 0, far: 0, neighbor: 0, unclassified: 0 };
const p = (key: string, extra: Partial<Phrase> = {}): Phrase => ({
  key,
  value: key,
  finished: false,
  counts: zero,
  ...extra,
});
const c = (
  id: string,
  kind: Competitor['kind'],
  found: string[],
): Competitor => ({
  id,
  title: id,
  domain: '',
  site_domain: `${id}.ru`,
  kind,
  found,
});
const label = (k: Competitor['kind']) =>
  k === 'close'
    ? 'Близкий конкурент'
    : k === 'far'
      ? 'Дальний конкурент'
      : k === 'neighbor'
        ? 'Сосед по выдаче'
        : 'Не классифицирован';

it('counts all company queries without relevance, independent of the current list filter', () => {
  const phrases = [
    p('a'),
    p('b', { relevance: null }),
    p('rated', { relevance: 'high' }),
  ];
  expect(
    queries(phrases, [], { ...queriesDefault, search: 'rated' }).shown,
  ).toBe(1);
  expect(countByRelevance(phrases, 'unrated')).toBe(2);
  expect(countByRelevance([p('rated', { relevance: 'high' })], 'unrated')).toBe(
    0,
  );
});

describe('company comparison search guide', () => {
  const list = [
    p('купить пиццу'),
    p('доставка пиццы'),
    p('пицца', { relevance: 'high', frequency: 900 }),
    p('суши', { frequency: 10 }),
  ];

  it('orders phrases like «Ключевые слова компании»: queries desc, empty last, ties keep list order', () => {
    const rows = [
      p('a', { frequency: 10 }),
      p('b'),
      p('c', { frequency: 30 }),
      p('d', { frequency: 10 }),
      p('e', { frequency: 0 }),
    ];
    expect(guideOrder(rows).map((x) => x.key)).toEqual([
      'c',
      'a',
      'd',
      'e',
      'b',
    ]);
    expect(guideOrder(rows, 'asc').map((x) => x.key)).toEqual([
      'e',
      'a',
      'd',
      'c',
      'b',
    ]);
    expect(guideOrder(rows, 'none')).toBe(rows);
  });

  it('starts with the first unrated phrase in that order', () => {
    const ordered = guideOrder(list);
    expect(ordered.map((x) => x.key)).toEqual([
      'пицца',
      'суши',
      'купить пиццу',
      'доставка пиццы',
    ]);
    expect(currentPhrase(ordered, null)?.key).toBe('суши');
    expect(currentPhrase(ordered, 'пицца')?.key).toBe('пицца');
    expect(currentPhrase(ordered, 'нет')?.key).toBe('суши');
    expect(currentPhrase([], null)).toBeNull();
  });

  it('goes to the next unrated phrase in that order, cyclic', () => {
    const ordered = guideOrder(list);
    expect(nextPhrase(ordered, 'суши')?.key).toBe('купить пиццу');
    expect(nextPhrase(ordered, 'доставка пиццы')?.key).toBe('суши');
    expect(nextPhrase([p('a', { relevance: 'low' })], 'a')?.key).toBe('a');
  });

  it('moves on only after finish and rating', () => {
    expect(canLeave(p('a', { finished: true }))).toBe(false);
    expect(canLeave(p('a', { finished: true, relevance: 'low' }))).toBe(true);
  });
});

describe('company comparison companies view', () => {
  const phrases = [p('a'), p('b'), p('c')];
  const comps = [
    c('x', 'far', ['a']),
    c('y', 'close', ['a', 'b']),
    c('z', null, []),
  ];

  it('sorts by found desc, keeps list order on ties, lists phrases without competitors', () => {
    const r = companies(phrases, comps, label, companiesDefault);
    expect(r.rows.map((x) => x.id)).toEqual(['y', 'x', 'z']);
    expect(r.unmatched.map((x) => x.key)).toEqual(['c']);
    expect(r.types.map((t) => t.label)).toEqual([
      'Близкий конкурент',
      'Дальний конкурент',
      'Не классифицирован',
    ]);
  });

  it('filters by type and search', () => {
    expect(
      companies(phrases, comps, label, {
        ...companiesDefault,
        type: 'Дальний конкурент',
      }).rows.map((x) => x.id),
    ).toEqual(['x']);
    expect(
      companies(phrases, comps, label, {
        ...companiesDefault,
        search: 'B',
      }).rows.map((x) => x.id),
    ).toEqual(['y']);
  });

  it('toggles sort direction', () => {
    expect(sortCompanies(companiesDefault, 'found')).toMatchObject({
      sort: 'found',
      direction: 'asc',
    });
    expect(sortCompanies(companiesDefault, 'name')).toMatchObject({
      sort: 'name',
      direction: 'asc',
    });
  });
});

describe('company comparison queries view', () => {
  const phrases = [
    p('a', {
      relevance: 'low',
      finished: true,
      counts: { ...zero, total: 1, far: 1 },
    }),
    p('b', { counts: { ...zero, total: 2, close: 2 } }),
    p('c', { relevance: 'low', finished: true }),
    p('d'),
  ];

  it('counts the outcome and groups by relevance', () => {
    const r = queries(phrases, [], queriesDefault);
    expect(r.outcome).toEqual({ close: 1, other: 1, empty: 2 });
    expect(r.groups.map((g) => [g.key, g.rows.map((x) => x.key)])).toEqual([
      ['low', ['a', 'c']],
      ['unrated', ['b', 'd']],
    ]);
    expect(r.counts).toEqual([
      { key: 'low', count: 2 },
      { key: 'unrated', count: 2 },
    ]);
  });

  it('shows empty cells before search and – for zero', () => {
    expect(cell(phrases[3]!, 'close')).toBe('');
    expect(cell(phrases[2]!, 'close')).toBe('–');
    expect(cell(phrases[1]!, 'close')).toBe('2');
  });

  it('sorts by a column desc then asc', () => {
    const v = sortQueries(queriesDefault, 'far');
    expect(v).toMatchObject({ sort: 'far', direction: 'desc' });
    expect(sortQueries(v, 'far')).toMatchObject({ direction: 'asc' });
    expect(sortQueries(v, 'query')).toMatchObject({ sort: '' });
  });
});

describe('company comparison columns', () => {
  it('orders Yandex phrases high, medium, unrated, low', () => {
    const r = yandexOrder([
      p('l', { relevance: 'low' }),
      p('u'),
      p('h', { relevance: 'high' }),
      p('m', { relevance: 'medium' }),
    ]);
    expect(r.map((x) => x.key)).toEqual(['h', 'm', 'u', 'l']);
  });

  it('pages by three and drops an empty filter', () => {
    const list = ['1', '2', '3', '4'].map((id) =>
      c(id, id === '4' ? 'far' : 'close', []),
    );
    expect(columns(list, '', 1)).toMatchObject({
      start: 3,
      end: 4,
      page: 1,
      lastPage: 1,
      count: 4,
    });
    expect(columns(list, 'neighbor', 0).filter).toBe('');
    expect(columns(list, 'far', 0).rows.map((x) => x.id)).toEqual(['4']);
    expect(pageOptions(4)).toEqual(['1–3', '4–4']);
  });
});
