import {
  type CalendarAction,
  type CalendarEventInput,
  type CalendarPlanInput,
  type CalendarRange,
  type CalendarScope,
  unwrap,
} from '@guru/api-client';
import {
  keepPreviousData,
  queryOptions,
  useMutation,
  useQueryClient,
} from '@tanstack/react-query';
import { useState, useEffect } from 'react';

import { api } from '../../lib/api';

export const kc = 'calendar';
/** The heading «Маркетинговый календарь событий»: Gate 5 «Календарь» and `#marketing-calendar` lead here. */
export const CALENDAR_ANCHOR = 'marketing-calendar';

/** What the page shows (legacy keeps it per project in the browser, not in the project data). */
export type CalendarViewState = {
  scope: CalendarScope;
  range: CalendarRange;
  product?: string;
  tool?: string;
  /** Only a day the user chose; otherwise today. */
  date?: string;
};

const storageKey = (projectId: string) => `guru-calendar-view:${projectId}`;

function readView(projectId: string): CalendarViewState {
  const fallback: CalendarViewState = { scope: 'all', range: 'quarter' };
  try {
    const raw =
      typeof window === 'undefined'
        ? null
        : window.localStorage.getItem(storageKey(projectId));
    return raw
      ? { ...fallback, ...(JSON.parse(raw) as Partial<CalendarViewState>) }
      : fallback;
  } catch {
    return fallback;
  }
}

export function useCalendarView(projectId: string) {
  const [view, setView] = useState(() => readView(projectId));
  useEffect(() => {
    try {
      window.localStorage.setItem(storageKey(projectId), JSON.stringify(view));
    } catch {
      // A full or blocked storage only loses the remembered view.
    }
  }, [projectId, view]);
  const change = (patch: Partial<CalendarViewState>) =>
    setView((current) => ({ ...current, ...patch }));
  return [view, change] as const;
}

export const calendarQuery = (projectId: string, view: CalendarViewState) =>
  queryOptions({
    queryKey: ['project', projectId, 'calendar', view],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/calendar', {
          params: {
            path: { id: projectId },
            query: {
              scope: view.scope,
              range: view.range,
              product: view.scope === 'product' ? view.product : undefined,
              tool: view.tool || undefined,
              date: view.date,
            },
          },
        }),
      ),
    placeholderData: keepPreviousData,
  });

/** Every change answers 204 or 201; the calendar (and the Gate 5 counts, the journal) is read again. */
export function useCalendarMutations(projectId: string) {
  const qc = useQueryClient();
  const path = { params: { path: { id: projectId } } };
  const onSuccess = () =>
    Promise.all([
      qc.invalidateQueries({ queryKey: ['project', projectId, 'calendar'] }),
      qc.invalidateQueries({
        queryKey: ['project', projectId],
        predicate: ({ queryKey }) =>
          queryKey.includes('implementation') &&
          queryKey.includes('plan') &&
          (queryKey.includes('visualization') ||
            queryKey.includes('materials')),
      }),
      qc.invalidateQueries({ queryKey: ['project', projectId, 'forecast'] }),
      qc.invalidateQueries({ queryKey: ['project', projectId, 'journal'] }),
    ]);
  const add = useMutation({
    mutationFn: (body: CalendarEventInput) =>
      unwrap(api.POST('/api/projects/{id}/calendar/events', { ...path, body })),
    onSuccess,
  });
  const edit = useMutation({
    mutationFn: ({
      event,
      body,
    }: {
      event: string;
      body: CalendarEventInput;
    }) =>
      unwrap(
        api.PUT('/api/projects/{id}/calendar/events/{event}', {
          params: { path: { id: projectId, event } },
          body,
        }),
      ),
    onSuccess,
  });
  const act = useMutation({
    mutationFn: ({
      event,
      action,
      date,
      revision,
    }: {
      event: string;
      action: CalendarAction;
      date: string;
      revision: string;
    }) =>
      unwrap(
        api.POST('/api/projects/{id}/calendar/events/{event}/actions', {
          params: { path: { id: projectId, event } },
          body: { action, date, revision },
        }),
      ),
    onSuccess,
  });
  const plan = useMutation({
    mutationFn: (body: CalendarPlanInput) =>
      unwrap(api.PUT('/api/projects/{id}/calendar/plans', { ...path, body })),
    onSuccess,
  });
  const note = useMutation({
    mutationFn: (period: string) =>
      unwrap(
        api.PUT('/api/projects/{id}/calendar/note', {
          ...path,
          body: { period },
        }),
      ),
    onSuccess,
  });
  return { add, edit, act, plan, note };
}
