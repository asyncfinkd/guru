/**
 * The Markdown subset of the live step guides («Как сделать» of «Яндекс Директ · кабинет», the Метрика goal guides):
 * headings `#`–`####`, paragraphs with explicit hard breaks, ordered and bulleted lists nested by indent with
 * indented continuation paragraphs, pipe tables, inline code, links, bold and bare URLs. A line «[[project]] note»
 * is the «Данные выбранного проекта» box.
 */

export type Inline =
  | { kind: 'text'; text: string }
  | { kind: 'strong'; text: string }
  | { kind: 'code'; text: string }
  | { kind: 'link'; label: string; href: string };

export type ListItem = { text: Inline[]; children: Block[] };

export type Block =
  | { kind: 'heading'; level: number; text: Inline[] }
  | { kind: 'code'; text: string }
  | { kind: 'paragraph'; lines: Inline[][] }
  | { kind: 'list'; ordered: boolean; start: number; items: ListItem[] }
  | { kind: 'table'; head: Inline[][]; rows: Inline[][][] }
  | { kind: 'project'; note: string };

const unescape = (s: string) => s.replace(/\\([*.])/g, '$1');

export function parseInline(source: string): Inline[] {
  const out: Inline[] = [];
  const pattern =
    /`([^`]+)`|\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)|\*\*([^*]+)\*\*|https?:\/\/[^\s<]+/g;
  let at = 0;
  const text = (s: string) => {
    if (s) out.push({ kind: 'text', text: unescape(s) });
  };
  for (const m of source.matchAll(pattern)) {
    const index = m.index ?? 0;
    text(source.slice(at, index));
    at = index + m[0].length;
    if (m[1] !== undefined) out.push({ kind: 'code', text: m[1] });
    else if (m[2] !== undefined && m[3] !== undefined)
      out.push({
        kind: 'link',
        label: m[2],
        href: m[3].replaceAll('\\&', '&'),
      });
    else if (m[4] !== undefined)
      out.push({ kind: 'strong', text: unescape(m[4]) });
    else {
      // A bare URL keeps its trailing punctuation outside the link.
      const url = m[0].replace(/[.,!?;:]+$/, '');
      out.push({ kind: 'link', label: url, href: url });
      at = index + url.length;
    }
  }
  text(source.slice(at));
  return out;
}

const FENCE = /^(`{3,})([^`]*)$/;
const HEADING = /^(#{1,4})\s+(.+)$/;
const PROJECT = /^\[\[project\]\]\s*(.*)$/;
const isTableRow = (l: string | undefined) => !!l && /^\|.*\|$/.test(l);
const isTableRule = (l: string | undefined) => !!l && /^\|[\s|:-]+\|$/.test(l);
const cells = (l: string) =>
  l
    .split('|')
    .slice(1, -1)
    .map((c) => parseInline(c.trim()));

/** Join Markdown soft wraps before parsing inlines, retaining explicit hard breaks. */
function paragraphLines(raw: string[]): Inline[][] {
  const lines: Inline[][] = [];
  let text = '';
  for (const line of raw) {
    const hard = /(?: {2,}|\\)$/.test(line);
    const part = (hard ? line.replace(/(?: {2,}|\\)$/, '') : line).trim();
    text += text ? ' ' + part : part;
    if (hard) {
      lines.push(parseInline(text));
      text = '';
    }
  }
  if (text) lines.push(parseInline(text));
  return lines;
}

type Item = { indent: number; ordered: boolean; number: number; text: string };

function listItem(line: string | undefined): Item | null {
  const m =
    line === undefined ? null : /^(\s*)(?:(\d+)\.|(-))\s+(.*)$/.exec(line);
  return m
    ? {
        indent: m[1]!.length,
        ordered: m[2] !== undefined,
        number: Number(m[2] ?? 1),
        text: m[4]!,
      }
    : null;
}

export function parseMarkdown(source: string): Block[] {
  const lines = source.replace(/\r\n?/g, '\n').split('\n');
  let i = 0;
  const skipBlank = (from: number) => {
    let n = from;
    while (n < lines.length && !lines[n]!.trim()) n += 1;
    return n;
  };

  const isPlain = (at: number) => {
    const line = lines[at];
    return (
      !!line?.trim() &&
      !HEADING.test(line) &&
      !FENCE.test(line) &&
      !PROJECT.test(line) &&
      !listItem(line) &&
      !(isTableRow(line) && isTableRule(lines[at + 1]))
    );
  };

  const list = (): Block => {
    const first = listItem(lines[i])!;
    const items: ListItem[] = [];
    while (i < lines.length) {
      const next = skipBlank(i);
      const candidate = listItem(lines[next]);
      if (
        next > i &&
        candidate?.indent === first.indent &&
        candidate.ordered === first.ordered
      )
        i = next;
      const item = listItem(lines[i]);
      if (
        !item ||
        item.indent !== first.indent ||
        item.ordered !== first.ordered
      )
        break;
      i += 1;
      const text = [item.text];
      while (isPlain(i) && lines[i]!.search(/\S/) > item.indent) {
        text.push(lines[i++]!.trim());
      }
      const entry: ListItem = {
        text: parseInline(text.join(' ')),
        children: [],
      };
      while (i < lines.length) {
        const nested = listItem(lines[i]);
        if (nested && nested.indent > item.indent) {
          entry.children.push(list());
          continue;
        }
        const cont = skipBlank(i);
        if (
          cont > i &&
          /^\s+\S/.test(lines[cont] ?? '') &&
          !listItem(lines[cont])
        ) {
          i = cont;
          const para: string[] = [];
          while (
            i < lines.length &&
            /^\s+\S/.test(lines[i]!) &&
            !listItem(lines[i])
          ) {
            para.push(lines[i]!);
            i += 1;
          }
          entry.children.push({
            kind: 'paragraph',
            lines: paragraphLines(para),
          });
          continue;
        }
        break;
      }
      items.push(entry);
    }
    return { kind: 'list', ordered: first.ordered, start: first.number, items };
  };

  const blocks: Block[] = [];
  while (i < lines.length) {
    const line = lines[i]!;
    if (!line.trim()) {
      i += 1;
      continue;
    }
    const fence = FENCE.exec(line);
    if (fence) {
      const closes = (candidate: string) => {
        const marker = FENCE.exec(candidate.trimEnd());
        return marker?.[2] === '' && marker[1]!.length >= fence[1]!.length;
      };
      const code: string[] = [];
      i += 1;
      while (i < lines.length && !closes(lines[i]!)) code.push(lines[i++]!);
      i += 1;
      blocks.push({ kind: 'code', text: code.join('\n') });
      continue;
    }
    const heading = HEADING.exec(line);
    if (heading) {
      blocks.push({
        kind: 'heading',
        level: heading[1]!.length + 2,
        text: parseInline(heading[2]!),
      });
      i += 1;
      continue;
    }
    const project = PROJECT.exec(line);
    if (project) {
      const note = [project[1]!];
      i += 1;
      while (isPlain(i)) note.push(lines[i++]!.trim());
      blocks.push({ kind: 'project', note: note.join(' ').trim() });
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
      blocks.push({ kind: 'table', head, rows });
      continue;
    }
    if (listItem(line)) {
      blocks.push(list());
      continue;
    }
    const para: string[] = [];
    while (isPlain(i)) para.push(lines[i++]!);
    blocks.push({ kind: 'paragraph', lines: paragraphLines(para) });
  }
  return blocks;
}
