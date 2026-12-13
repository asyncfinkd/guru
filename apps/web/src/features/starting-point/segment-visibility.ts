/** «Все» or a non-empty subset of segment ids (docs/domain/01-gates-0-2.md «Сегментация · Компания»). */
export type Visibility = { mode: 'all' } | { mode: 'selected'; ids: string[] };

/** Legacy chip rule: from «Все» a click shows only that segment; then clicks add/remove, never leaving it empty. */
export function toggleVisibility(
  current: Visibility,
  clicked: string | null,
  allIds: string[],
): Visibility {
  if (clicked === null) return { mode: 'all' };
  let ids: string[];
  if (current.mode === 'all') ids = [clicked];
  else if (current.ids.includes(clicked))
    ids =
      current.ids.length > 1
        ? current.ids.filter((id) => id !== clicked)
        : current.ids;
  else ids = [...current.ids, clicked];
  return ids.length >= allIds.length
    ? { mode: 'all' }
    : { mode: 'selected', ids };
}

/** Ids of the segments to show; stale ids are ignored, an empty result falls back to all. */
export function visibleIds(v: Visibility, allIds: string[]): Set<string> {
  if (v.mode === 'all') return new Set(allIds);
  const availableIds = new Set(allIds);
  const valid = v.ids.filter((id) => availableIds.has(id));
  return new Set(valid.length ? valid : allIds);
}
