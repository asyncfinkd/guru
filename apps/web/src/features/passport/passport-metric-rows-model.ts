/** `YYYY-MM-DD` → `DD.MM.YYYY`, as the legacy passport shows dates. */
export function day(value: string | undefined, fallback: string) {
  return value && /^\d{4}-\d{2}-\d{2}$/.test(value)
    ? value.split('-').reverse().join('.')
    : fallback;
}
