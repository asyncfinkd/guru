import { ApiError } from '@guru/api-client';
import { useQueryClient } from '@tanstack/react-query';
import { useRef } from 'react';

/** Runs saves one after another so each one sends the version the previous one returned. */
export function useSerial() {
  const chain = useRef<Promise<unknown> | null>(null);
  return (task: () => Promise<unknown>) => {
    chain.current = (chain.current ?? Promise.resolve()).then(task, task);
    return chain.current;
  };
}

/** Refetch everything of a project (passport, catalog, goals, gate statuses). */
export function useInvalidateProject(projectId: string) {
  const queryClient = useQueryClient();
  return () =>
    queryClient.invalidateQueries({ queryKey: ['project', projectId] });
}

export const isConflict = (e: unknown) =>
  e instanceof ApiError && e.status === 409;

export function conflictDetails<T>(error: unknown): { current?: T } | null {
  if (!(error instanceof ApiError) || error.status !== 409) return null;
  const details = error.body?.error.details;
  return details && typeof details === 'object'
    ? (details as { current?: T })
    : {};
}

export const isFieldError = (e: unknown) =>
  e instanceof ApiError && e.body?.error.code === 'validation_failed';

export const orNull = (v: string) => (v.trim() === '' ? null : v);

/** «1 500,5» → «1500.5»; empty → null. The server validates the rest. */
export const decimalOrNull = (v: string) =>
  orNull(v.replace(/\s/g, '').replace(',', '.'));

export type SaveState =
  { kind: 'idle' | 'saving' | 'saved' } | { kind: 'error'; error: unknown };
