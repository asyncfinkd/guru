import { useSyncExternalStore } from 'react';

/** Navigator UI state per project, in localStorage (docs/domain/05-navigator.md «UI state»). Progress is never stored:
 * it is recomputed from the source data on every load. Written only by user actions, never on render. */
export type Level = 'company' | 'product';
export type Quick = 'company' | 'product';

export type FormState = {
  direction: string | null;
  goal: string | null;
  level: Level | null;
  productId: string | null;
};
export type ActiveRoute = {
  goal: string;
  level: Level;
  productId: string | null;
};

export type NavigatorState = {
  /** What the panel shows: the selection form, the active goal route or a quick route. */
  view: 'form' | 'route' | Quick;
  form: FormState;
  active: ActiveRoute | null;
  /** The viewed step index per route context (`routeKey`). */
  viewed: Record<string, number>;
  /** The viewed step key per quick-route context (`company`, `product:<id>`). */
  quick: Record<string, string>;
  /** The product of «Продукт или услуга целиком». */
  quickProductId: string | null;
};

export const emptyForm: FormState = {
  direction: null,
  goal: null,
  level: null,
  productId: null,
};

export const initialState: NavigatorState = {
  view: 'form',
  form: emptyForm,
  active: null,
  viewed: {},
  quick: {},
  quickProductId: null,
};

/** One stored progress context per project + goal + level (+ product id). */
export const routeKey = (r: ActiveRoute) =>
  `${r.goal}:${r.level}${r.level === 'product' ? `:${r.productId ?? ''}` : ''}`;
export const quickKey = (scope: Quick, productId: string | null) =>
  scope === 'company' ? 'company' : `product:${productId ?? ''}`;

/** The form's reset rules: a new direction clears goal, level and product; a new goal clears level and product; the
 * company level drops the product. Never touches progress. */
export function editForm(
  form: FormState,
  change: Partial<FormState>,
): FormState {
  if ('direction' in change && change.direction !== form.direction)
    return { ...emptyForm, direction: change.direction ?? null };
  if ('goal' in change && change.goal !== form.goal)
    return {
      direction: form.direction,
      goal: change.goal ?? null,
      level: null,
      productId: null,
    };
  if ('level' in change && change.level !== form.level)
    return {
      ...form,
      level: change.level ?? null,
      productId: change.level === 'product' ? form.productId : null,
    };
  return { ...form, ...change };
}

/** «Открыть маршрут» is available once the applicable fields are filled (a product only on the product level). */
export const canOpen = (f: FormState, productIds: string[]) =>
  !!f.direction &&
  !!f.goal &&
  !!f.level &&
  (f.level === 'company' ||
    (!!f.productId && productIds.includes(f.productId)));

const storageKey = (projectId: string) => `guru.navigator.v1:${projectId}`;
const EVENT = 'guru:navigator';

function read(projectId: string): NavigatorState {
  try {
    const raw = localStorage.getItem(storageKey(projectId));
    return raw
      ? { ...initialState, ...(JSON.parse(raw) as Partial<NavigatorState>) }
      : initialState;
  } catch {
    return initialState;
  }
}

const cache = new Map<string, { raw: string | null; state: NavigatorState }>();

function snapshot(projectId: string): NavigatorState {
  const raw = localStorage.getItem(storageKey(projectId));
  const hit = cache.get(projectId);
  if (hit && hit.raw === raw) return hit.state;
  const state = read(projectId);
  cache.set(projectId, { raw, state });
  return state;
}

/** Applies a change and stores it (only when something changed). */
export function updateNavigator(
  projectId: string,
  change: (s: NavigatorState) => NavigatorState,
) {
  const prev = snapshot(projectId);
  const next = change(prev);
  if (next === prev || JSON.stringify(next) === JSON.stringify(prev)) return;
  try {
    localStorage.setItem(storageKey(projectId), JSON.stringify(next));
  } catch {
    // Storage full or blocked: the panel still works for this page view.
  }
  window.dispatchEvent(new Event(EVENT));
}

function subscribe(onChange: () => void) {
  const onStorage = (e: StorageEvent) =>
    e.key?.startsWith('guru.navigator.') && onChange();
  window.addEventListener(EVENT, onChange);
  window.addEventListener('storage', onStorage);
  return () => {
    window.removeEventListener(EVENT, onChange);
    window.removeEventListener('storage', onStorage);
  };
}

export function useNavigatorState(projectId: string): NavigatorState {
  return useSyncExternalStore(
    subscribe,
    () => snapshot(projectId),
    () => initialState,
  );
}

/** A sidebar step click makes it the current step of «Компания целиком» (docs/domain/00 «Sidebar block lists»). */
export function rememberCompanyStep(
  projectId: string,
  gate: string,
  key: string,
) {
  updateNavigator(projectId, (s) => ({
    ...s,
    quick: { ...s.quick, company: `${gate}:${key}` },
  }));
}

/** A product-scope sidebar click makes it the current step of «Продукт или услуга целиком». */
export function rememberProductStep(
  projectId: string,
  productId: string,
  gate: string,
  key: string,
) {
  updateNavigator(projectId, (s) => ({
    ...s,
    quick: { ...s.quick, [quickKey('product', productId)]: `${gate}:${key}` },
  }));
}
