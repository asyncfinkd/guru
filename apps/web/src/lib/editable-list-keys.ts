import { useState } from 'react';

import { withListKeys } from './list-keys';

type ListIdentity = {
  sourceKey: string;
  id: number;
};

type KeySnapshot = {
  rows: ListIdentity[];
  nextId: number;
};

function reconcileKeys(
  sourceKeys: string[],
  previous: KeySnapshot,
): KeySnapshot {
  if (
    sourceKeys.length === previous.rows.length &&
    sourceKeys.every((key, index) => key === previous.rows[index]?.sourceKey)
  ) {
    return previous;
  }

  const known = new Map(previous.rows.map((row) => [row.sourceKey, row.id]));
  const retained = new Set(sourceKeys.map((key) => known.get(key)));
  const sameLength = sourceKeys.length === previous.rows.length;
  let nextId = previous.nextId;

  const rows = sourceKeys.map((sourceKey, index) => {
    const exact = known.get(sourceKey);
    if (exact !== undefined) return { sourceKey, id: exact };

    // An in-place edit changes the saved value while the editable row stays mounted.
    const old = previous.rows[index];
    if (sameLength && old && !retained.has(old.id)) {
      return { sourceKey, id: old.id };
    }

    return { sourceKey, id: nextId++ };
  });

  return { rows, nextId };
}

/** The API identifies some editable rows by position. Keep a separate React identity across refreshes. */
export function useEditableListRows<T>(items: readonly T[]) {
  const values = withListKeys(items);
  const keys = values.map(({ key }) => key);
  const [snapshot, setSnapshot] = useState(() =>
    reconcileKeys(keys, { rows: [], nextId: 1 }),
  );
  const current = reconcileKeys(keys, snapshot);
  if (current !== snapshot) setSnapshot(current);

  return current.rows.map(({ id }, index) => ({ id, item: items[index]! }));
}
