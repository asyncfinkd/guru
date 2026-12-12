/** View helpers for «Спрос · Компания» (docs/domain/01-gates-0-2.md «Спрос · Компания»). Pure, no IO. */

export type DemandSort = 'none' | 'desc' | 'asc';
type Row = { phrase: string; values: string[] };

/** «Примерное количество запросов» as a number; empty or non-numeric → null. */
export function queryNumber(value: string | undefined): number | null {
  const text = (value ?? '').replace(/\s+/g, '');
  if (!text) return null;
  const n = Number(text.replace(',', '.'));
  return Number.isFinite(n) ? n : null;
}

/** Sort by queries (index 1); empty values last, ties keep list order. */
export function sortRows<T extends Row>(rows: T[], sort: DemandSort): T[] {
  if (sort === 'none') return rows;
  const dir = sort === 'asc' ? 1 : -1;
  return rows
    .map((row, order) => ({ row, order, n: queryNumber(row.values[1]) }))
    .sort((a, b) => {
      if (a.n === null && b.n === null) return a.order - b.order;
      if (a.n === null) return 1;
      if (b.n === null) return -1;
      return (a.n - b.n) * dir || a.order - b.order;
    })
    .map((x) => x.row);
}

const cell = (value: string) =>
  /[",\r\n]/.test(value) ? `"${value.replace(/"/g, '""')}"` : value;

/** «Ключевое слово» + the six metric headers, one line per word; CRLF. */
export function demandCsv(headers: string[], rows: Row[]): string {
  const lines = [headers];
  rows
    .filter((r) => r.phrase.trim())
    .forEach((r) =>
      lines.push([r.phrase.trim(), ...r.values.map((v) => v.trim())]),
    );
  return lines.map((line) => line.map(cell).join(',')).join('\r\n');
}

/** `brand-demand-company-<slug>.csv`. */
export function demandFileName(projectName: string, projectId: string): string {
  const slug =
    projectName
      .toLocaleLowerCase('ru-RU')
      .replace(/[^\p{L}\p{N}]+/gu, '-')
      .replace(/^-+|-+$/g, '') || projectId;
  return `brand-demand-company-${slug}.csv`;
}
