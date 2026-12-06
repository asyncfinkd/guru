/**
 * The Markdown subset of the live step guides («Как сделать» of «Яндекс Директ · кабинет», the Метрика goal guides):
 * headings `#`–`####`, paragraphs (lines joined by line breaks), ordered and bulleted lists nested by indent with
 * indented continuation paragraphs, pipe tables, inline code, links, bold and bare URLs. A line «[[project]] note»
 * is the «Данные выбранного проекта» box.
 */

export type Inline =
  | { kind: "text"; text: string }
  | { kind: "strong"; text: string }
  | { kind: "code"; text: string }
  | { kind: "link"; label: string; href: string };

export type ListItem = { text: Inline[]; children: Block[] };

export type Block =
  | { kind: "heading"; level: number; text: Inline[] }
  | { kind: "paragraph"; lines: Inline[][] }
  | { kind: "list"; ordered: boolean; start: number; items: ListItem[] }
  | { kind: "table"; head: Inline[][]; rows: Inline[][][] }
  | { kind: "project"; note: string };

const unescape = (s: string) => s.replace(/\\([*.])/g, "$1");

export function parseInline(source: string): Inline[] {
  const out: Inline[] = [];
  const pattern = /`([^`]+)`|\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)|\*\*([^*]+)\*\*|https?:\/\/[^\s<]+/g;
  let at = 0;
  const text = (s: string) => {
    if (s) out.push({ kind: "text", text: unescape(s) });
  };
  for (const m of source.matchAll(pattern)) {
    const index = m.index ?? 0;
    text(source.slice(at, index));
    at = index + m[0].length;
    if (m[1] !== undefined) out.push({ kind: "code", text: m[1] });
    else if (m[2] !== undefined && m[3] !== undefined)
      out.push({ kind: "link", label: m[2], href: m[3].replaceAll("\\&", "&") });
    else if (m[4] !== undefined) out.push({ kind: "strong", text: unescape(m[4]) });
    else {
      // A bare URL keeps its trailing punctuation outside the link.
      const url = m[0].replace(/[.,!?;:]+$/, "");
      out.push({ kind: "link", label: url, href: url });
      at = index + url.length;
    }
  }
  text(source.slice(at));
  return out;
}

const HEADING = /^(#{1,4})\s+(.+)$/;
const PROJECT = /^\[\[project\]\]\s*(.*)$/;
const isTableRow = (l: string | undefined) => !!l && /^\|.*\|$/.test(l);
const isTableRule = (l: string | undefined) => !!l && /^\|[\s|:-]+\|$/.test(l);
const cells = (l: string) =>
  l
    .split("|")
    .slice(1, -1)
    .map((c) => parseInline(c.trim()));

type Item = { indent: number; ordered: boolean; number: number; text: string };

function listItem(line: string | undefined): Item | null {
  const m = line === undefined ? null : /^(\s*)(?:(\d+)\.|(-))\s+(.*)$/.exec(line);
  return m ? { indent: m[1]!.length, ordered: m[2] !== undefined, number: Number(m[2] ?? 1), text: m[4]! } : null;
}

export function parseMarkdown(source: string): Block[] {
  const lines = source.replace(/\r\n?/g, "\n").split("\n");
  let i = 0;
  const skipBlank = (from: number) => {
    let n = from;
    while (n < lines.length && !lines[n]!.trim()) n += 1;
    return n;
  };

  const list = (): Block => {
    const first = listItem(lines[i])!;
    const items: ListItem[] = [];
    while (i < lines.length) {
      const next = skipBlank(i);
      const candidate = listItem(lines[next]);
      if (next > i && candidate?.indent === first.indent && candidate.ordered === first.ordered) i = next;
      const item = listItem(lines[i]);
      if (!item || item.indent !== first.indent || item.ordered !== first.ordered) break;
      i += 1;
      const entry: ListItem = { text: parseInline(item.text), children: [] };
      while (i < lines.length) {
        const nested = listItem(lines[i]);
        if (nested && nested.indent > item.indent) {
          entry.children.push(list());
          continue;
        }
        const cont = skipBlank(i);
        if (cont > i && /^\s+\S/.test(lines[cont] ?? "") && !listItem(lines[cont])) {
          i = cont;
          const para: Inline[][] = [];
          while (i < lines.length && /^\s+\S/.test(lines[i]!) && !listItem(lines[i])) {
            para.push(parseInline(lines[i]!.trim()));
            i += 1;
          }
          entry.children.push({ kind: "paragraph", lines: para });
          continue;
        }
        break;
      }
      items.push(entry);
    }
    return { kind: "list", ordered: first.ordered, start: first.number, items };
  };

  const blocks: Block[] = [];
  while (i < lines.length) {
    const line = lines[i]!;
    if (!line.trim()) {
      i += 1;
      continue;
    }
    const heading = HEADING.exec(line);
    if (heading) {
      blocks.push({ kind: "heading", level: heading[1]!.length + 2, text: parseInline(heading[2]!) });
      i += 1;
      continue;
    }
    const project = PROJECT.exec(line);
    if (project) {
      blocks.push({ kind: "project", note: project[1]! });
      i += 1;
      continue;
    }
    if (isTableRow(line) && isTableRule(lines[i + 1])) {
      const head = cells(line);
      i += 2;
      const rows: Inline[][][] = [];
      while (i < lines.length && isTableRow(lines[i])) {
        rows.push(cells(lines[i]!));
        i += 1;
      }
      blocks.push({ kind: "table", head, rows });
      continue;
    }
    if (listItem(line)) {
      blocks.push(list());
      continue;
    }
    const para: Inline[][] = [];
    while (
      i < lines.length &&
      lines[i]!.trim() &&
      !HEADING.test(lines[i]!) &&
      !PROJECT.test(lines[i]!) &&
      !listItem(lines[i]) &&
      !(isTableRow(lines[i]) && isTableRule(lines[i + 1]))
    ) {
      para.push(parseInline(lines[i]!));
      i += 1;
    }
    blocks.push({ kind: "paragraph", lines: para });
  }
  return blocks;
}
