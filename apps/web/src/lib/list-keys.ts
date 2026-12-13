/** Distinguish repeated values in a read-only list without keying unrelated entries by position. */
export function withListKeys<T>(
  items: readonly T[],
  identity: (item: T) => string = (item) => JSON.stringify(item),
): { item: T; key: string }[] {
  const counts = new Map<string, number>();
  return items.map((item) => {
    const id = identity(item);
    const occurrence = (counts.get(id) ?? 0) + 1;
    counts.set(id, occurrence);
    return { item, key: JSON.stringify([id, occurrence]) };
  });
}
