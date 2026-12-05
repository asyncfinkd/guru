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
