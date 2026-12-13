import type { NavigatorRoute, NavigatorRouteStep } from '@guru/api-client';

/** The viewed step: the remembered one, never past the current required step (docs/domain/05 «Progress and
 * passing»); by default the current step. */
export function viewedIndex(
  route: NavigatorRoute,
  remembered: number | undefined,
): number {
  const last = route.steps.length - 1;
  const limit = route.current ?? last;
  const index = remembered ?? route.current ?? 0;
  return Math.max(0, Math.min(index, limit, last));
}

/** The list label of a step: «Выполнено», «Текущий», «Осталось» (plus the two kinds that do not count). */
export function listLabel(
  step: NavigatorRouteStep,
  index: number,
  current: number | null | undefined,
) {
  if (step.state === 'done') return 'done';
  if (step.state === 'unavailable') return 'unavailable';
  if (step.state === 'no_source') return 'noSource';
  return index === current ? 'current' : 'left';
}
