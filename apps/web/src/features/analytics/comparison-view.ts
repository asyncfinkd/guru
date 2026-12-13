/**
 * Screen-state projections for «Сравнение проектов · Компания» (docs/domain/01-gates-0-2.md
 * «Сравнение проектов · Компания» → «Behaviour»). Pure, no IO; the server owns stored data and the status.
 */
import type {
  ComparisonPhrase,
  CompetitorKind,
  PhraseRelevance,
} from '@guru/api-client';
import type { DemandSort } from './demand-view';

export type Phrase = {
  key: string;
  value: string;
  frequency?: number | null;
  relevance?: PhraseRelevance | null;
  finished: boolean;
  counts: {
    total: number;
    close: number;
    far: number;
    neighbor: number;
    unclassified: number;
  };
};
export type Competitor = {
  id: string;
  title: string;
  domain: string;
  site_domain: string;
  kind?: CompetitorKind | null;
  found: string[];
};

const ru = (a: string, b: string) => a.localeCompare(b, 'ru');
const freq = (p: Phrase) => p.frequency ?? -1;

/**
 * «Поисковый запрос» order: the «Ключевые слова компании» order — by «Примерное количество запросов»
 * (`none` keeps the demand list order); phrases without a frequency last, ties keep list order.
 */
export function guideOrder<T extends Phrase>(
  phrases: T[],
  sort: DemandSort = 'desc',
): T[] {
  if (sort === 'none') return phrases;
  const dir = sort === 'asc' ? 1 : -1;
  return phrases
    .map((phrase, order) => ({ phrase, order, n: phrase.frequency ?? null }))
    .sort((a, b) => {
      if (a.n === null && b.n === null) return a.order - b.order;
      if (a.n === null) return 1;
      if (b.n === null) return -1;
      return (a.n - b.n) * dir || a.order - b.order;
    })
    .map((x) => x.phrase);
}

/** Current phrase: the chosen one if it still exists, else the first unrated in `ordered`, else the first. */
export function currentPhrase<T extends Phrase>(
  ordered: T[],
  chosen: string | null,
): T | null {
  const found = chosen ? ordered.find((p) => p.key === chosen) : undefined;
  return found ?? ordered.find((p) => !p.relevance) ?? ordered[0] ?? null;
}

/** «Следующий поисковый запрос»: among unrated (or all) in `ordered`, the one after `current` (cyclic). */
export function nextPhrase<T extends Phrase>(
  ordered: T[],
  current: string,
): T | null {
  const unrated = ordered.filter((p) => !p.relevance);
  const choices = unrated.length ? unrated : ordered;
  const index = choices.findIndex((p) => p.key === current);
  return choices[(index + 1) % choices.length] ?? null;
}

/** Search may move on only when the current phrase is finished and rated. */
export const canLeave = (p: Phrase | null) =>
  !p || (p.finished && !!p.relevance);

export const phraseProgress = (phrases: ComparisonPhrase[]) => ({
  processed: phrases.filter((phrase) => phrase.processed).length,
  total: phrases.length,
});

// ---- «Компании · N» ----

export type CompaniesView = {
  search: string;
  type: string;
  sort: 'found' | 'name';
  direction: 'asc' | 'desc';
};
export const companiesDefault: CompaniesView = {
  search: '',
  type: '',
  sort: 'found',
  direction: 'desc',
};

type CompanyRow = Competitor & {
  typeLabel: string;
  queries: Phrase[];
  count: number;
  index: number;
};

export function companies(
  phrases: Phrase[],
  competitors: Competitor[],
  typeLabel: (kind: CompetitorKind | null | undefined) => string,
  view: CompaniesView,
) {
  const needle = view.search.trim().toLocaleLowerCase('ru');
  const linked = new Set(competitors.flatMap((c) => c.found));
  const all: CompanyRow[] = competitors.map((c, index) => {
    const found = new Set(c.found);
    const queries = phrases.filter((p) => found.has(p.key));
    return {
      ...c,
      index,
      typeLabel: typeLabel(c.kind),
      queries,
      count: queries.length,
    };
  });
  const order = ['close', 'far', 'neighbor'].map((k) =>
    typeLabel(k as CompetitorKind),
  );
  const rank = (label: string) =>
    order.indexOf(label) < 0 ? order.length : order.indexOf(label);
  const types = [...new Set(all.map((r) => r.typeLabel))]
    .sort((a, b) => rank(a) - rank(b))
    .map((label) => ({
      label,
      count: all.filter((r) => r.typeLabel === label).length,
    }));
  const dir = view.direction === 'asc' ? 1 : -1;
  const rows = all
    .filter(
      (r) =>
        (!view.type || r.typeLabel === view.type) &&
        (!needle ||
          [
            r.title,
            r.site_domain || r.domain,
            ...r.queries.map((q) => q.value),
          ].some((v) => v.toLocaleLowerCase('ru').includes(needle))),
    )
    .sort(
      (a, b) =>
        (view.sort === 'name' ? ru(a.title, b.title) : a.count - b.count) *
          dir || a.index - b.index,
    );
  return {
    rows,
    types,
    total: all.length,
    unmatched: phrases.filter((p) => !linked.has(p.key)),
  };
}

/** Clicking a column head: the same column flips; found starts desc, name asc. */
export function sortCompanies(
  view: CompaniesView,
  sort: CompaniesView['sort'],
): CompaniesView {
  const direction =
    view.sort === sort
      ? view.direction === 'asc'
        ? 'desc'
        : 'asc'
      : sort === 'found'
        ? 'desc'
        : 'asc';
  return { ...view, sort, direction };
}

// ---- «Запросы и релевантность · N» ----

export type QueriesView = {
  search: string;
  relevance: string;
  sort: '' | 'close' | 'far' | 'neighbor';
  direction: 'asc' | 'desc';
};
export const queriesDefault: QueriesView = {
  search: '',
  relevance: '',
  sort: '',
  direction: 'desc',
};
const RELEVANCE_ORDER = ['high', 'medium', 'low', 'unrated'] as const;
export type RelevanceKey = (typeof RELEVANCE_ORDER)[number];

const relevanceKey = (p: Phrase): RelevanceKey => p.relevance ?? 'unrated';

export function countByRelevance(
  phrases: readonly Phrase[],
  key: RelevanceKey,
) {
  return phrases.filter((phrase) => relevanceKey(phrase) === key).length;
}

/** Searched = finished or somebody was found by it; otherwise cells stay empty. */
const searched = (p: Phrase) => p.finished || p.counts.total > 0;

export function queries(
  phrases: Phrase[],
  competitors: Competitor[],
  view: QueriesView,
) {
  const outcome = { close: 0, other: 0, empty: 0 };
  for (const p of phrases) {
    if (p.counts.close > 0) outcome.close++;
    else if (p.counts.far > 0 || p.counts.neighbor > 0) outcome.other++;
    else outcome.empty++;
  }
  const needle = view.search.trim().toLocaleLowerCase('ru');
  const names = (p: Phrase) =>
    competitors.filter((c) => c.found.includes(p.key)).map((c) => c.title);
  const indexed = phrases.map((p, index) => ({ p, index }));
  const filtered = indexed.filter(
    ({ p }) =>
      (!view.relevance || relevanceKey(p) === view.relevance) &&
      (!needle ||
        [p.value, ...names(p)].some((v) =>
          v.toLocaleLowerCase('ru').includes(needle),
        )),
  );
  const dir = view.direction === 'asc' ? 1 : -1;
  const fallback = (a: (typeof indexed)[0], b: (typeof indexed)[0]) =>
    b.p.counts.close - a.p.counts.close ||
    b.p.counts.far - a.p.counts.far ||
    b.p.counts.neighbor - a.p.counts.neighbor ||
    a.index - b.index;
  const counts = RELEVANCE_ORDER.map((key) => ({
    key,
    count: countByRelevance(phrases, key),
  })).filter((c) => c.count);
  const groups = counts
    .map(({ key }) => ({
      key,
      rows: filtered
        .filter(({ p }) => relevanceKey(p) === key)
        .sort(
          (a, b) =>
            (view.sort
              ? (a.p.counts[view.sort] - b.p.counts[view.sort]) * dir
              : 0) || fallback(a, b),
        )
        .map(({ p }) => p),
    }))
    .filter((g) => g.rows.length);
  return {
    outcome,
    counts,
    groups,
    shown: filtered.length,
    total: phrases.length,
  };
}

/** A number column sorts desc, a second click asc; «Запрос» returns to the default. */
export function sortQueries(
  view: QueriesView,
  column: 'query' | 'close' | 'far' | 'neighbor',
): QueriesView {
  if (column === 'query') return { ...view, sort: '', direction: 'desc' };
  return {
    ...view,
    sort: column,
    direction:
      view.sort === column && view.direction === 'desc' ? 'asc' : 'desc',
  };
}

/** Table cell: empty when not searched, «–» for 0. */
export function cell(p: Phrase, kind: 'close' | 'far' | 'neighbor'): string {
  if (!searched(p)) return '';
  return p.counts[kind] ? String(p.counts[kind]) : '–';
}

// ---- «Сравнение · Компания» ----

const YANDEX_RANK: Record<RelevanceKey, number> = {
  high: 0,
  medium: 1,
  unrated: 2,
  low: 3,
};

/** «Что вставить в Яндекс»: high, medium, unrated, low; frequency desc; text. */
export function yandexOrder<T extends Phrase>(phrases: T[]): T[] {
  return [...phrases].sort(
    (a, b) =>
      YANDEX_RANK[relevanceKey(a)] - YANDEX_RANK[relevanceKey(b)] ||
      freq(b) - freq(a) ||
      ru(a.value, b.value),
  );
}

const PAGE_SIZE = 3;

/** Competitors of the type filter and page; an empty type falls back to «Все». */
export function columns<T extends Competitor>(
  competitors: T[],
  filter: string,
  page: number,
) {
  const counts = { close: 0, far: 0, neighbor: 0 };
  competitors.forEach((c) => {
    if (c.kind) counts[c.kind]++;
  });
  const active = filter && counts[filter as keyof typeof counts] ? filter : '';
  const rows = active
    ? competitors.filter((c) => c.kind === active)
    : competitors;
  const lastPage = Math.max(0, Math.ceil(rows.length / PAGE_SIZE) - 1);
  const current = Math.min(Math.max(0, page), lastPage);
  const start = current * PAGE_SIZE;
  const end = Math.min(start + PAGE_SIZE, rows.length);
  return {
    counts,
    filter: active,
    rows: rows.slice(start, end),
    page: current,
    lastPage,
    start,
    end,
    count: rows.length,
  };
}

/** `{start+1}–{end}` options for the page select. */
export function pageOptions(count: number): string[] {
  const out: string[] = [];
  for (let start = 0; start < count; start += PAGE_SIZE)
    out.push(`${start + 1}–${Math.min(start + PAGE_SIZE, count)}`);
  return out;
}
