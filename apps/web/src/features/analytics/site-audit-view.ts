/** View helpers of «Структура сайта — аудит · Компания» (docs/domain/01-gates-0-2.md). No status math here. */

/** «3 фактоида»: three inputs while the text has exactly three lines (or is empty), else one text area. */
export function facts(raw: string): [string, string, string] | null {
  if (raw === "") return ["", "", ""];
  const lines = raw.split(/\r?\n/);
  return lines.length === 3 ? [lines[0]!, lines[1]!, lines[2]!] : null;
}

/** Joins the three facts back; all empty → "". */
export function joinFacts(values: readonly string[]): string {
  const joined = values.join("\n");
  return joined.trim() === "" ? "" : joined;
}

/** Characters of a category description, as the «N симв.» meter counts them. */
export const charCount = (value: string) => [...value].length;

/** Index of the first section that is not ready (opened initially), or -1. */
export function firstOpen(statuses: readonly string[]): number {
  return statuses.findIndex((s) => s !== "ready");
}

/** «Товары 1-12 из 30» preview of «Пагинация + перелинковка»: up to 12 per page, the rest split evenly. */
export function pagination(total: number, current: { page: number; shown: number; more: boolean }) {
  const pages = Math.max(1, Math.ceil(total / 12));
  const size = Math.ceil(total / pages);
  const page = Math.min(pages, Math.max(1, current.page));
  const shown = Math.min(total, Math.max(size, current.shown));
  const start = total ? (current.more ? 1 : (page - 1) * size + 1) : 0;
  const end = total ? (current.more ? shown : Math.min(total, page * size)) : 0;
  return { pages, size, page, shown, start, end };
}

/** docs «Tilda codes · defaults» (`guruTildaParseCodesV528`): the codes of a template label such as
 * «Tilda: BF504 + T183/T188» or «ST340 / ST340A / ST340B»; a bare number takes the previous code's letters. */
export function tildaCodes(label: string): string[] {
  const source = label.replace(/^Tilda\s*:\s*/i, "");
  const tokens = source.match(/(?:[A-Za-z]{1,5})?\d{2,5}[A-Za-z]?/g) ?? [];
  let prefix = "";
  return [
    ...new Set(
      tokens.map((token) => {
        const value = token.toUpperCase();
        const letters = /^[A-Z]+/.exec(value)?.[0];
        if (letters) prefix = letters;
        return letters ? value : `${prefix}${value}`;
      }),
    ),
  ];
}

/** «Экспорт CSV» of «Семантика страницы»: `page-semantics-<slug>.csv` (legacy name slug, else `page`). */
export function semanticsFileName(name: string): string {
  const slug =
    name
      .toLocaleLowerCase("ru-RU")
      .replace(/[^\p{L}\p{N}]+/gu, "-")
      .replace(/^-+|-+$/g, "") || "page";
  return `page-semantics-${slug}.csv`;
}
