/**
 * Screen-state projections for «Сравнение проектов · Продукт/Услуга» (docs/domain/01-gates-0-2.md
 * «Сравнение проектов · Продукт/Услуга»). Pure, no IO; the server owns stored data, types and the status.
 */
import type {
  ProductCompetitorKind,
  ProductComparisonPhrase,
} from '@guru/api-client';

type Phrase = Pick<
  ProductComparisonPhrase,
  'key' | 'phrase' | 'frequency' | 'finished' | 'relevance' | 'counts'
>;

const ru = (a: string, b: string) => a.localeCompare(b, 'ru');
const freq = (p: Pick<Phrase, 'frequency'>) => p.frequency ?? -1;

/** The current phrase: the chosen one, else unfinished first, then by frequency (none last), then by text. */
export function currentPhrase<T extends Phrase>(
  phrases: T[],
  chosen: string | null,
): T | null {
  const found = chosen ? phrases.find((p) => p.key === chosen) : undefined;
  if (found) return found;
  return (
    [...phrases].sort(
      (a, b) =>
        Number(a.finished) - Number(b.finished) ||
        freq(b) - freq(a) ||
        ru(a.phrase, b.phrase),
    )[0] ?? null
  );
}

/** «Обработан»: the search is finished and the phrase is rated. */
export const processed = (p: Phrase) => p.finished && !!p.relevance;

/** «Следующий поисковый запрос»: finished, rated or nobody found, and at least two phrases. */
export const canGoNext = (p: Phrase, total: number) =>
  p.finished && (!!p.relevance || p.counts.total === 0) && total > 1;

/** The phrase after `current` in list order (cyclic). */
export function nextPhrase<T extends Phrase>(
  phrases: T[],
  current: string,
): T | null {
  const index = phrases.findIndex((p) => p.key === current);
  return phrases[(index + 1) % phrases.length] ?? null;
}

export type QuerySort = 'phrase' | 'relevance' | 'found' | 'frequency';
export type QueriesView = {
  search: string;
  rating: string;
  sort: QuerySort;
  direction: 'asc' | 'desc';
};
export const queriesDefault: QueriesView = {
  search: '',
  rating: '',
  sort: 'frequency',
  direction: 'desc',
};
const RELEVANCE_LABEL: Record<string, string> = {
  high: 'Высокая',
  medium: 'Средняя',
  low: 'Низкая',
  '': 'Не оценена',
};

/** «Запросы и релевантность»: filtered by relevance and search, sorted; `shown` counts the visible rows. */
export function queryRows<T extends Phrase>(phrases: T[], view: QueriesView) {
  const needle = view.search.trim().toLocaleLowerCase('ru');
  const sign = view.direction === 'asc' ? 1 : -1;
  const rated = phrases.filter(
    (p) => !view.rating || (p.relevance ?? 'unrated') === view.rating,
  );
  const rows = rated
    .filter((p) => !needle || p.phrase.toLocaleLowerCase('ru').includes(needle))
    .sort((a, b) => {
      const result =
        view.sort === 'found'
          ? a.counts.total - b.counts.total
          : view.sort === 'relevance'
            ? ru(
                RELEVANCE_LABEL[a.relevance ?? ''] ?? '',
                RELEVANCE_LABEL[b.relevance ?? ''] ?? '',
              )
            : view.sort === 'phrase'
              ? ru(a.phrase, b.phrase)
              : freq(a) - freq(b);
      return sign * result || ru(a.phrase, b.phrase);
    });
  return { rows, shown: rows.length };
}

/** A click on a column: the same column flips descending → ascending, another starts descending. */
export function sortQueries(view: QueriesView, sort: QuerySort): QueriesView {
  return {
    ...view,
    sort,
    direction: view.sort === sort && view.direction === 'desc' ? 'asc' : 'desc',
  };
}

/** Columns per page of «Сравнение · Продукт/Услуга»: two, one on a screen up to `NARROW_WIDTH` px. */
export const PAGE_SIZE = 2;
export const NARROW_WIDTH = 700;
export const pageSize = (narrow: boolean) => (narrow ? 1 : PAGE_SIZE);

/** The competitors of a type filter («Все», «Прямые конкуренты», «Заменители») on one page. */
export function columnsPage<T extends { kind: ProductCompetitorKind }>(
  competitors: T[],
  filter: string,
  page: number,
  size = PAGE_SIZE,
) {
  const rows = filter
    ? competitors.filter((c) => c.kind === filter)
    : competitors;
  const lastPage = Math.max(0, Math.ceil(rows.length / size) - 1);
  const current = Math.min(page, lastPage);
  const start = current * size;
  return {
    rows: rows.slice(start, start + size),
    total: rows.length,
    page: current,
    lastPage,
    start,
  };
}

/** Same rule as the server, for the form's live hint only (docs «Domain normalization»). */
export function looksLikeDomain(value: string): string {
  const raw = value.trim().replace(/^https?:\/\//i, '');
  const host = (raw.split(/[/?#]/, 1)[0] ?? '')
    .replace(/:\d+$/, '')
    .replace(/\.$/, '')
    .toLowerCase();
  return host.includes('.') ? host.replace(/^www\./, '') : '';
}

/** «Цена»: digits and one decimal separator (`g1BergenCleanPriceV579`). */
export function cleanPrice(value: string): string {
  const numeric = value.replace(/[^\d.,]/g, '');
  const i = numeric.search(/[.,]/);
  return i < 0
    ? numeric
    : numeric.slice(0, i + 1) + numeric.slice(i + 1).replace(/[.,]/g, '');
}

/** The address shown in the search preview: host and path without the trailing slash (`g1BergenSearchUrlV569`). */
export function searchUrl(value: string): string {
  try {
    const raw = value.trim();
    if (!raw) return '';
    const url = new URL(/^https?:\/\//i.test(raw) ? raw : `https://${raw}`);
    return /^https?:$/.test(url.protocol)
      ? `${url.hostname}${decodeURI(url.pathname).replace(/\/$/, '')}`
      : '';
  } catch {
    return '';
  }
}

/** «Открыть источник ↗» of a competitor column: its landing page, else its domain. */
export function sourceUrl(landing: string, domain: string): string {
  const raw = landing.trim() || domain.trim();
  if (!raw) return '';
  try {
    return new URL(/^https?:\/\//i.test(raw) ? raw : `https://${raw}`).href;
  } catch {
    return '';
  }
}

/** «Загрузить фото продукта» (`g1BergenPrepareSearchPhotoV569`): JPG, PNG or WebP of at most 12 MB, else the error key. */
export function photoProblem(file: {
  type: string;
  size: number;
}): 'invalid' | 'tooLarge' | null {
  if (!/^image\/(?:jpeg|png|webp)$/i.test(file.type)) return 'invalid';
  return file.size > 12 * 1024 * 1024 ? 'tooLarge' : null;
}
