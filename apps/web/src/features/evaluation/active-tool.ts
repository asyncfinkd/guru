import type { EvaluationCatalog, EvaluationTool } from '@guru/api-client';
import { useSyncExternalStore } from 'react';

/**
 * The active tool of Gate 4 (docs/domain/02-gates-3-5.md «Active tool»): one tool at a time shows its full card.
 * Clicking a tool's header makes it the active one. It is a view preference (legacy `ui.g5EvalToolView`), kept per
 * project in this browser, never project data.
 */
export type ActiveView = {
  scope: 'company' | 'product';
  productId: string;
  tool: EvaluationTool;
};

/** Every tool a scope lists (groups, «Яндекс Директ» placements and the separate Yandex tools). */
export function catalogTools(c: EvaluationCatalog): EvaluationTool[] {
  return [
    ...c.groups.flatMap((g) =>
      g.categories.flatMap((cat) =>
        [...cat.direct, ...cat.tools].map((x) => x.tool),
      ),
    ),
    ...c.separate.map((x) => x.tool),
  ];
}

/**
 * Which tool is active: the saved choice when its scope still matches (company, or the selected product) and the
 * tool is still listed; else «Яндекс Директ → Поиск» of the selected product, then of the company; else the first
 * tool of the selected product, then of the company (legacy `renderGate5Integrated`).
 */
export function resolveActive(
  saved: ActiveView | null,
  productId: string | null,
  company: EvaluationCatalog,
  product: EvaluationCatalog,
): ActiveView | null {
  const valid = (v: ActiveView) =>
    v.scope === 'company'
      ? v.productId === '' && catalogTools(company).includes(v.tool)
      : !!productId &&
        v.productId === productId &&
        catalogTools(product).includes(v.tool);
  const candidates: ActiveView[] = [
    ...(saved ? [saved] : []),
    ...(productId
      ? [
          {
            scope: 'product' as const,
            productId,
            tool: 'yandex_search' as const,
          },
        ]
      : []),
    { scope: 'company', productId: '', tool: 'yandex_search' },
  ];
  const found = candidates.find(valid);
  if (found) return found;
  if (productId && product.first_tool)
    return { scope: 'product', productId, tool: product.first_tool };
  return company.first_tool
    ? { scope: 'company', productId: '', tool: company.first_tool }
    : null;
}

export const sameView = (a: ActiveView | null, b: ActiveView) =>
  !!a &&
  a.scope === b.scope &&
  a.productId === b.productId &&
  a.tool === b.tool;

const storageKey = (projectId: string) => `guru.evaluation.active.${projectId}`;
const listeners = new Set<() => void>();
/** This tab's choices; also what keeps a choice when storage is unavailable. */
const memory = new Map<string, string>();

function read(projectId: string): string {
  const key = storageKey(projectId);
  const kept = memory.get(key);
  if (kept !== undefined) return kept;
  try {
    return localStorage.getItem(key) ?? '';
  } catch {
    return '';
  }
}

function parse(raw: string): ActiveView | null {
  try {
    const v = JSON.parse(raw) as Partial<ActiveView>;
    if (
      (v.scope === 'company' || v.scope === 'product') &&
      typeof v.productId === 'string' &&
      v.tool
    )
      return { scope: v.scope, productId: v.productId, tool: v.tool };
  } catch {
    // Nothing saved or unreadable: the default applies.
  }
  return null;
}

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => listeners.delete(listener);
};

/** The saved active tool of a project and a setter. */
export function useSavedActive(
  projectId: string,
): [ActiveView | null, (view: ActiveView) => void] {
  const raw = useSyncExternalStore(subscribe, () => read(projectId));
  const set = (view: ActiveView) => {
    const value = JSON.stringify(view);
    memory.set(storageKey(projectId), value);
    try {
      localStorage.setItem(storageKey(projectId), value);
    } catch {
      // Storage unavailable: the choice lives until reload.
    }
    for (const l of listeners) l();
  };
  return [parse(raw), set];
}
