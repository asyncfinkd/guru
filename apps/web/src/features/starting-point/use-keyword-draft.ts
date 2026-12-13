import { type Keyword, unwrap } from '@guru/api-client';
import { useLayoutEffect, useRef, useState } from 'react';

import { api } from '../../lib/api';
import {
  conflictDetails,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';

/** Saves an editable keyword against the newest version and restores the server value on conflict. */
export function useKeywordDraft(projectId: string, keyword: Keyword) {
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [value, setValue] = useState(keyword.value);
  const [error, setError] = useState<unknown>(null);
  const latest = useRef(keyword);
  useLayoutEffect(() => {
    if (keyword.version > latest.current.version) latest.current = keyword;
  }, [keyword]);
  const saved = useRef(keyword.value);
  const path = { params: { path: { id: projectId, keyword_id: keyword.id } } };
  const save = () => {
    const next = value;
    if (next === saved.current) return;
    void serial(async () => {
      setError(null);
      try {
        const current = latest.current;
        latest.current = await unwrap(
          api.PATCH('/api/projects/{id}/keywords/{keyword_id}', {
            params: {
              ...path.params,
              header: { 'If-Match': String(current.version) },
            },
            body: { value: next },
          }),
        );
        saved.current = next;
      } catch (err) {
        const current = conflictDetails<Keyword>(err)?.current;
        if (current) {
          latest.current = current;
          saved.current = current.value;
          setValue(current.value);
        }
        setError(err);
      }
      await invalidate();
    });
  };

  return { value, setValue, error, save };
}
