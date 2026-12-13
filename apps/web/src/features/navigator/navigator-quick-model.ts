import type { NavigatorPath } from '@guru/api-client';

/** The viewed step of a quick route: the remembered step (a sidebar click or ◀ / ▶) while it is on the path, else
 * the first step not done, else the first (legacy `nowGuideCurrent`). */
export function quickIndex(
  path: NavigatorPath,
  remembered: string | undefined,
): number {
  const at = remembered
    ? path.steps.findIndex((s) => `${s.gate}:${s.key}` === remembered)
    : -1;
  if (at >= 0) return at;
  return path.next ?? 0;
}
