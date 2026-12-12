/** CSV export/import for «Фундамент ключевых слов» (docs/domain/01-gates-0-2.md). Pure, no IO. */

export type KeywordRowOut = { value: string; source: string; status: string };
export type ParsedKeyword = { value: string; source?: string; status?: string };
export type ParsedKeywords = {
  format: 'guru' | 'external';
  entries: ParsedKeyword[];
};

const cell = (value: string) =>
  /[",\r\n]/.test(value) ? `"${value.replace(/"/g, '""')}"` : value;

/** `phrase,source,status`, non-empty phrases only. */
export function keywordsCsv(rows: KeywordRowOut[]): string {
  const lines = [['phrase', 'source', 'status']];
  rows
    .filter((r) => r.value.trim())
    .forEach((r) => lines.push([r.value.trim(), r.source, r.status]));
  return lines.map((line) => line.map(cell).join(',')).join('\r\n');
}

/** `keyword-foundation-<product-slug>.csv` (product list). */
export function productKeywordsFileName(
  productName: string,
  productId: string,
): string {
  const slug =
    productName
      .toLocaleLowerCase('ru-RU')
      .replace(/[^\p{L}\p{N}]+/gu, '-')
      .replace(/^-+|-+$/g, '') || productId;
  return `keyword-foundation-${slug}.csv`;
}

/** `keyword-foundation-middle-<product-slug>.csv` (Gate 1 «Кандидаты из карточки»). */
export function productCardKeywordsFileName(
  productName: string,
  productId: string,
): string {
  return productKeywordsFileName(productName, productId).replace(
    /^keyword-foundation-/,
    'keyword-foundation-middle-',
  );
}

/** `keyword-foundation-company-<slug>.csv`. */
export function keywordsFileName(
  projectName: string,
  projectId: string,
): string {
  const slug =
    projectName
      .toLocaleLowerCase('ru-RU')
      .replace(/[^\p{L}\p{N}]+/gu, '-')
      .replace(/^-+|-+$/g, '') || projectId;
  return `keyword-foundation-company-${slug}.csv`;
}

/**
 * `,` `;` or tab: the one with the most occurrences (outside quotes) on a single line among the first 100 lines, so a
 * metadata line above the header (\u00AB\u041F\u0440\u043E\u0433\u043D\u043E\u0437\u00BB of a Wordstat export) does not hide it; ties keep that order.
 */
export function csvDelimiter(text: string): string {
  const scores: Record<string, number> = { ',': 0, ';': 0, '\t': 0 };
  for (const line of text
    .replace(/^\uFEFF/, '')
    .split(/\r?\n/)
    .slice(0, 100)) {
    const counts: Record<string, number> = { ',': 0, ';': 0, '\t': 0 };
    let quoted = false;
    for (let i = 0; i < line.length; i += 1) {
      const ch = line.charAt(i);
      if (ch === '"' && quoted && line[i + 1] === '"') {
        i += 1;
      } else if (ch === '"') {
        quoted = !quoted;
      } else if (!quoted && ch in counts) {
        counts[ch] = (counts[ch] ?? 0) + 1;
      }
    }
    for (const d of Object.keys(scores))
      scores[d] = Math.max(scores[d] ?? 0, counts[d] ?? 0);
  }
  return Object.entries(scores).sort((a, b) => b[1] - a[1])[0]?.[0] ?? ',';
}

/** RFC 4180-ish rows; blank rows dropped. */
export function csvRows(
  text: string,
  delimiter = csvDelimiter(text),
): string[][] {
  const source = text.replace(/^\uFEFF/, '');
  const rows: string[][] = [];
  let row: string[] = [];
  let value = '';
  let quoted = false;
  const push = () => {
    row.push(value);
    if (row.some((v) => v.trim())) rows.push(row);
    row = [];
    value = '';
  };
  for (let i = 0; i < source.length; i += 1) {
    const ch = source[i];
    const next = source[i + 1];
    if (ch === '"' && quoted && next === '"') {
      value += '"';
      i += 1;
    } else if (ch === '"') {
      quoted = !quoted;
    } else if (ch === delimiter && !quoted) {
      row.push(value);
      value = '';
    } else if ((ch === '\n' || ch === '\r') && !quoted) {
      if (ch === '\r' && next === '\n') i += 1;
      push();
    } else {
      value += ch;
    }
  }
  push();
  return rows;
}

const HEADERS = new Set([
  'phrase',
  'keyword',
  'keywords',
  'query',
  'фраза',
  'запрос',
  'ключевая фраза',
  'ключевое слово',
]);

/** Same key as the server's duplicate check: lower-case, ё→е, punctuation → space. */
export function normalizeKeyword(value: string): string {
  return value
    .toLocaleLowerCase('ru-RU')
    .replace(/ё/g, 'е')
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim()
    .replace(/\s+/g, ' ');
}

/** A table read from a file: a CSV, or one sheet of an XLS / XLSX workbook. */
export type KeywordTable = { rows: string[][] };

/**
 * Phrases from tables (every sheet of a workbook, in order). Per table: our `phrase,source,status` header keeps
 * source and status; any other table: first column, imported/draft. A header row is optional; rows from «Итого» on
 * are ignored. Empty phrases and repeats across all tables are dropped. `guru` when any table has our header.
 */
export function parseKeywordTables(tables: KeywordTable[]): ParsedKeywords {
  const seen = new Set<string>();
  const entries: ParsedKeyword[] = [];
  let anyOwn = false;
  tables.forEach(({ rows }) => {
    const headerIndex = rows.findIndex((r) =>
      HEADERS.has((r[0] ?? '').trim().toLocaleLowerCase('ru-RU')),
    );
    const heading =
      headerIndex >= 0
        ? (rows[headerIndex] ?? []).map((v) =>
            v.trim().toLocaleLowerCase('ru-RU'),
          )
        : [];
    const own =
      heading[0] === 'phrase' &&
      heading[1] === 'source' &&
      heading[2] === 'status';
    if (own) anyOwn = true;
    const start = headerIndex >= 0 ? headerIndex + 1 : 0;
    const total = rows.findIndex(
      (r, i) => i >= start && /^итого(?:\s|$)/iu.test((r[0] ?? '').trim()),
    );
    rows.slice(start, total >= 0 ? total : rows.length).forEach((r) => {
      const value = (r[0] ?? '').trim();
      const key = normalizeKeyword(value);
      if (!key || seen.has(key)) return;
      seen.add(key);
      const rawSource = (r[1] ?? '').trim();
      const rawStatus = (r[2] ?? '').trim();
      const source =
        own && ['manual', 'generated', 'imported'].includes(rawSource)
          ? rawSource
          : undefined;
      const status =
        own && ['draft', 'confirmed'].includes(rawStatus)
          ? rawStatus
          : undefined;
      entries.push({ value, source, status });
    });
  });
  return { format: anyOwn ? 'guru' : 'external', entries };
}

/** A CSV file: one table. */
export function parseKeywordCsv(text: string): ParsedKeywords {
  return parseKeywordTables([{ rows: csvRows(text) }]);
}

/** File kinds the import accepts (legacy `guruV248ReadKeywordFile`). */
export const isKeywordFile = (name: string) => /\.(csv|xls|xlsx)$/iu.test(name);
