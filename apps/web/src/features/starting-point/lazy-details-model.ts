/** Whether the address hash points at `anchor` itself (`#anchor`) or into it (`#anchor-…`). */
export function hashOpens(
  hash: string,
  anchor: string | undefined,
): 'self' | 'inside' | null {
  if (!anchor) return null;
  if (hash === `#${anchor}`) return 'self';
  return hash.startsWith(`#${anchor}-`) ? 'inside' : null;
}
