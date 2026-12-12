const esc = (v: string) =>
  v
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');

/** A printable page: a heading and one table. */
export function printableTable(
  title: string,
  heading: string,
  columns: string[],
  rows: string[][],
): string {
  const style =
    'body{font-family:Arial,sans-serif;padding:24px;color:#111}h1{font-size:24px}' +
    'table{width:100%;border-collapse:collapse;font-size:11px}' +
    'th,td{border:1px solid #ddd;padding:8px;text-align:left;vertical-align:top}th{background:#f3f3f3}';
  const head = columns.map((c) => `<th>${esc(c)}</th>`).join('');
  const body = rows
    .map((r) => `<tr>${r.map((c) => `<td>${esc(c)}</td>`).join('')}</tr>`)
    .join('');
  return `<!doctype html><html><head><meta charset="utf-8"><title>${esc(title)}</title><style>${style}</style></head><body><h1>${esc(heading)}</h1><table><thead><tr>${head}</tr></thead><tbody>${body}</tbody></table></body></html>`;
}

/** Open the page in a new window and print it; `false` when the browser blocked the window. */
export function openPrintable(html: string): boolean {
  const url = URL.createObjectURL(
    new Blob([html], { type: 'text/html;charset=utf-8' }),
  );
  const w = window.open(url, '_blank');
  if (!w) {
    URL.revokeObjectURL(url);
    return false;
  }
  w.addEventListener('load', () => setTimeout(() => w.print(), 250));
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
  return true;
}
