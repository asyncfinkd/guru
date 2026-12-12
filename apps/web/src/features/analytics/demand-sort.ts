import { useSyncExternalStore } from 'react';
import type { DemandSort } from './demand-view';

/**
 * «Сортировка по «Примерное количество запросов»» of «Ключевые слова компании», shared with
 * «Сравнение · Компания» «Поисковый запрос» (same order). Screen state per project, kept in this browser.
 */
const key = (projectId: string) => `${projectId}:analytics:demand-sort`;
const listeners = new Set<() => void>();

function read(projectId: string): DemandSort {
  try {
    const saved = localStorage.getItem(key(projectId));
    return saved === 'none' || saved === 'asc' ? saved : 'desc';
  } catch {
    return 'desc';
  }
}

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => listeners.delete(listener);
};

export function useDemandSort(
  projectId: string,
): [DemandSort, (sort: DemandSort) => void] {
  const sort = useSyncExternalStore(subscribe, () => read(projectId));
  const setSort = (next: DemandSort) => {
    try {
      localStorage.setItem(key(projectId), next);
    } catch {
      // Storage unavailable: the order resets to the default.
    }
    for (const l of listeners) l();
  };
  return [sort, setSort];
}
