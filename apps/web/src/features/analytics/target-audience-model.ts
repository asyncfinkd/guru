import { queryOptions } from '@tanstack/react-query';
import { unwrap } from '@guru/api-client';
import { api } from '../../lib/api';

export const targetAudienceQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'target-audience'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/target-audience', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const PENDING_KEY = 'guru:audience-portrait';

/** Remembers which portrait the Gate 1 block should show after navigation. */
export function requestPortrait(projectId: string, portraitId: string) {
  try {
    sessionStorage.setItem(PENDING_KEY, `${projectId}:${portraitId}`);
    localStorage.setItem(
      `guru:open:${projectId}:analytics:target-audience`,
      '1',
    );
  } catch {
    // Storage unavailable: Gate 1 opens without selecting the portrait.
  }
}
