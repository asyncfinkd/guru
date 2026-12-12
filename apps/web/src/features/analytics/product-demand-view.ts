/**
 * View helpers for «Семантика и спрос · Продукт/Услуга» (docs/domain/01-gates-0-2.md
 * «Спрос, ценность, позиционирование · Продукт/Услуга»): tab filter, search, column sort, export name. Pure, no IO.
 */
import { queryNumber } from './demand-view';

export type SortField =
  | 'vol'
  | 'query_count'
  | 'forecast_clicks'
  | 'click_price'
  | 'bid'
  | 'forecast_budget'
  | 'relevance';
export type Sort = { field: SortField; direction: 'asc' | 'desc' };
export const DEFAULT_SORT: Sort = { field: 'query_count', direction: 'desc' };
export const METRIC_FIELDS: SortField[] = [
  'vol',
  'query_count',
  'forecast_clicks',
  'click_price',
  'bid',
  'forecast_budget',
];

type Phrase = {
  key: string;
  values: string[];
  bucket: string;
  relevance?: 'high' | 'medium' | 'low' | null;
  membership?: Membership;
  new_from_import?: boolean;
  not_relevant?: boolean;
};

/** «Источник» filter: in a JTBD group, in the «Семантика страницы» of the product's page, both or neither. */
export type Membership = 'jtbd' | 'page' | 'both' | 'neither';

/** Narrowing of the tab: «Источник» (`all` = any) and «Только новые из импорта». */
export type Narrow = { membership: Membership | 'all'; newOnly: boolean };
export const NO_NARROW: Narrow = { membership: 'all', newOnly: false };

/** `all`, `primary`, `additional:<id>` or `outside` (unassigned and «Компания»). */
export function inFilter(bucket: string, filter: string): boolean {
  if (filter === 'all') return true;
  if (filter === 'outside') return bucket === 'pending' || bucket === 'company';
  return bucket === filter;
}

/** Search on the normalized phrase (lower case, `ё` → `е`, punctuation as spaces). */
export function normalizeSearch(value: string): string {
  return value
    .toLocaleLowerCase('ru-RU')
    .replace(/ё/g, 'е')
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim();
}

const RELEVANCE = { high: 3, medium: 2, low: 1 } as const;

function sortValue(phrase: Phrase, field: SortField): number | null {
  if (field === 'relevance') {
    if (phrase.not_relevant) return 0;
    return phrase.relevance ? RELEVANCE[phrase.relevance] : null;
  }
  return queryNumber(phrase.values[METRIC_FIELDS.indexOf(field)]);
}

/** `guruGate1KeywordSortCompareV561`: empty values last in both directions, ties keep list order. */
export function sortPhrases<T extends Phrase>(phrases: T[], sort: Sort): T[] {
  const dir = sort.direction === 'asc' ? 1 : -1;
  return phrases
    .map((phrase, order) => ({
      phrase,
      order,
      n: sortValue(phrase, sort.field),
    }))
    .sort((a, b) => {
      if (a.n === null && b.n === null) return a.order - b.order;
      if (a.n === null) return 1;
      if (b.n === null) return -1;
      return (a.n - b.n) * dir || a.order - b.order;
    })
    .map((x) => x.phrase);
}

/** A header click: the same column flips, another starts descending. */
export function nextSort(current: Sort, field: SortField): Sort {
  return current.field === field && current.direction === 'desc'
    ? { field, direction: 'asc' }
    : { field, direction: 'desc' };
}

/** Phrases of the tab matching the search, «Источник» and «Только новые из импорта». */
export function visiblePhrases<T extends Phrase>(
  phrases: T[],
  filter: string,
  search: string,
  narrow: Narrow = NO_NARROW,
): T[] {
  const needle = normalizeSearch(search);
  return phrases.filter(
    (p) =>
      inFilter(p.bucket, filter) &&
      (!needle || p.key.includes(needle)) &&
      (narrow.membership === 'all' || p.membership === narrow.membership) &&
      (!narrow.newOnly || !!p.new_from_import),
  );
}

const slug = (name: string, fallback: string) =>
  name
    .toLocaleLowerCase('ru-RU')
    .replace(/[^\p{L}\p{N}]+/gu, '-')
    .replace(/^-+|-+$/g, '') || fallback;

/** `keyword-foundation-final-<товар>[-outside-jtbd | -<товар>-primary-jtbd | -<товар>-additional-jtbd-<id>].csv`. */
export function exportFileName(
  product: string,
  productId: string,
  filter: string,
): string {
  const base = slug(product, productId);
  const group = slug(product, 'product');
  const suffix =
    filter === 'all'
      ? ''
      : filter === 'outside'
        ? '-outside-jtbd'
        : filter === 'primary'
          ? `-${group}-primary-jtbd`
          : `-${group}-additional-jtbd-${filter.slice('additional:'.length).slice(-8) || 'group'}`;
  return `keyword-foundation-final-${base}${suffix}.csv`;
}
