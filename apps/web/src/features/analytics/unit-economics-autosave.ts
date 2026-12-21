import {
  type ProductUnitEconomics,
  type UnitModel,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useEffect, useMemo, useRef, useState } from 'react';

import { api } from '../../lib/api';
import { conflictDetails, isConflict } from '../../lib/autosave';
import { complete } from './unit-economics-view';

type Draft = {
  id: string;
  version: number;
  model: UnitModel;
  delay: number;
};

function readDraft(key: string): Draft | null {
  try {
    const raw = sessionStorage.getItem(key);
    if (!raw) return null;
    const draft = JSON.parse(raw) as Draft;
    return typeof draft?.id === 'string' &&
      Number.isSafeInteger(draft.version) &&
      draft.version >= 0 &&
      draft.model &&
      typeof draft.model === 'object'
      ? draft
      : null;
  } catch {
    return null;
  }
}

function storeDraft(key: string, draft: Draft | null) {
  try {
    if (draft) sessionStorage.setItem(key, JSON.stringify(draft));
    else sessionStorage.removeItem(key);
    return true;
  } catch {
    return false;
  }
}

export function useUnitEconomicsAutosave(
  userId: string,
  projectId: string,
  productId: string,
  data: ProductUnitEconomics,
) {
  const key = `guru:unit-economics-draft:${userId}:${projectId}:${productId}`;
  const [draft, setDraft] = useState(() => readDraft(key));
  const latest = useRef(draft);
  const qc = useQueryClient();
  const update = (next: Draft | null) => {
    latest.current = next;
    setDraft(next);
  };
  const cacheSaved = (saved: ProductUnitEconomics) =>
    qc.setQueryData<ProductUnitEconomics>(
      ['project', projectId, 'unit-economics', productId],
      (current) =>
        !current || current.version <= saved.version ? saved : current,
    );
  const { mutate, isPending, error, reset } = useMutation({
    mutationFn: (pending: Draft) =>
      unwrap(
        api.PUT('/api/projects/{id}/products/{product_id}/unit-economics', {
          params: {
            path: { id: projectId, product_id: productId },
            header: { 'If-Match': String(pending.version) },
          },
          body: pending.model,
        }),
      ),
    onSuccess: (saved, sent) => {
      cacheSaved(saved);
      const current = latest.current;
      if (current) {
        const next =
          current.id === sent.id
            ? null
            : { ...current, version: saved.version };
        // An older mount can finish after the user edits the same calculator again.
        if (readDraft(key)?.id === current.id) storeDraft(key, next);
        update(next);
      }
      void qc.invalidateQueries({
        queryKey: ['project', projectId, 'unit-economics'],
        exact: true,
      });
      void qc.invalidateQueries({
        queryKey: ['project', projectId, 'product-goal', productId],
      });
      void qc.invalidateQueries({
        queryKey: ['project', projectId, 'evaluation'],
      });
      void qc.invalidateQueries({
        queryKey: ['project', projectId, 'forecast'],
      });
      void qc.invalidateQueries({
        queryKey: [
          'project',
          projectId,
          'products',
          productId,
          'implementation',
          'paid-tools',
        ],
      });
    },
  });
  useEffect(() => {
    if (!draft || isPending || error) return;
    const timer = setTimeout(() => mutate(draft), draft.delay);
    return () => clearTimeout(timer);
  }, [draft, error, isPending, mutate]);

  const conflict = isConflict(error);
  const current = conflictDetails<ProductUnitEconomics>(error)?.current;
  const model = useMemo(
    () => complete(draft?.model ?? data.model),
    [draft?.model, data.model],
  );
  return {
    model,
    saving: draft !== null && !error,
    error,
    conflict,
    change: (model: UnitModel, immediate = false) => {
      const next = {
        id: crypto.randomUUID(),
        version: latest.current?.version ?? data.version,
        model,
        delay: immediate ? 0 : 500,
      };
      if (!storeDraft(key, next)) next.delay = 0;
      update(next);
      if (error && !conflict) reset();
    },
    retry: reset,
    useSaved: current
      ? () => {
          storeDraft(key, null);
          cacheSaved(current);
          update(null);
          reset();
        }
      : undefined,
  };
}
