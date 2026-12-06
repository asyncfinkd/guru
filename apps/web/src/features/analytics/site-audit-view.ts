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

const UPLOADED = /^\/api\/projects\/[^/]+\/site-images\/[^/#]+/;

/** An image value as `<img src>` (legacy `guruHubImageSrcV502`): http(s), a site path or a data image; an uploaded
 * image (`/api/projects/…/site-images/…#name`) is read from the API. Anything else shows nothing. */
export function imageSrc(value: string, apiUrl: string): string {
  const v = value.trim();
  const uploaded = UPLOADED.exec(v);
  if (uploaded) return apiUrl.replace(/\/$/, "") + uploaded[0];
  return /^(?:https?:\/\/|\/(?!\/)|data:image\/(?:png|jpeg|webp|gif);base64,)/i.test(v) ? v : "";
}

/** The file name of an uploaded image (shown under the preview), else "". */
export function uploadedName(value: string): string {
  const v = value.trim();
  if (!UPLOADED.test(v)) return "";
  try {
    return decodeURIComponent(v.split("#")[1] ?? "");
  } catch {
    return "";
  }
}

export const isUploaded = (value: string) => UPLOADED.test(value.trim());

/** The final CTA form's phone field (legacy `goatProductFinalPhoneMaskV552`): «+7 (XXX) XXX-XX-XX» from the digits
 * typed, a leading 7 or 8 dropped, at most ten local digits. */
export function phoneMask(raw: string): string {
  const digits = raw.replace(/\D/g, "");
  if (!digits) return "";
  const local = (digits[0] === "7" || digits[0] === "8" ? digits.slice(1) : digits).slice(0, 10);
  if (!local) return "+7";
  let out = `+7 (${local.slice(0, 3)}`;
  if (local.length >= 3) out += ")";
  if (local.length > 3) out += ` ${local.slice(3, 6)}`;
  if (local.length > 6) out += `-${local.slice(6, 8)}`;
  if (local.length > 8) out += `-${local.slice(8, 10)}`;
  return out;
}

/** One card of a site-like page section: a heading and its lines. */
export interface SiteItem {
  title: string;
  body: string[];
}

/** The cards of a list text on a site-like page (pains, cases, steps, packages, FAQ, other services): blocks separated
 * by an empty line, else one card per line. A card's first line is its heading; a one-line card is split at its
 * first « → », « — » or «? » (question / answer). Presentation only, nothing is stored. */
export function siteItems(raw: string): SiteItem[] {
  const text = raw.replace(/\r\n?/g, "\n").trim();
  if (!text) return [];
  const blocks = /\n\s*\n/.test(text) ? text.split(/\n\s*\n/) : text.split("\n");
  return blocks
    .map((block) =>
      block
        .split("\n")
        .map((line) => line.trim())
        .filter(Boolean),
    )
    .filter((lines) => lines.length > 0)
    .map(([first, ...rest]) => {
      if (rest.length) return { title: first!, body: rest };
      const split = /^(.+?\?)\s+(.+)$/.exec(first!) ?? /^(.+?)\s+(?:→|—|->)\s+(.+)$/.exec(first!);
      return split ? { title: split[1]!.trim(), body: [split[2]!.trim()] } : { title: first!, body: [] };
    });
}

/** Button texts of a «Кнопки» text: split at « / », «;» or a line break («Оформить заявку / Консультация»). */
export function siteButtons(raw: string): string[] {
  return raw
    .split(/\s+\/\s+|;|\n/)
    .map((s) => s.trim())
    .filter(Boolean);
}
