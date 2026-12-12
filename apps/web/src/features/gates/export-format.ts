/** Size of an exported file as the legacy result panel shows it (docs/domain/03 «Gate header exports»). */
export type FileSize = { key: 'bytes' | 'kilobytes' | 'megabytes'; n: string };

/** ≥ 1 МБ: one decimal with a comma; ≥ 1 КБ: whole kilobytes; else bytes. */
export function fileSize(bytes: number): FileSize {
  if (bytes >= 1024 * 1024)
    return {
      key: 'megabytes',
      n: (bytes / 1024 / 1024).toFixed(1).replace('.', ','),
    };
  if (bytes >= 1024)
    return { key: 'kilobytes', n: String(Math.round(bytes / 1024)) };
  return { key: 'bytes', n: String(bytes) };
}

/** Seconds with one decimal and a comma, as «Время: 0,4 с.». */
export function seconds(ms: number): string {
  return (ms / 1000).toFixed(1).replace('.', ',');
}

/** The file name from `Content-Disposition: attachment; filename="…"`, else `fallback`. */
export function attachmentName(
  disposition: string | null,
  fallback: string,
): string {
  const m = disposition ? /filename="([^"]+)"/.exec(disposition) : null;
  return m?.[1] ?? fallback;
}
