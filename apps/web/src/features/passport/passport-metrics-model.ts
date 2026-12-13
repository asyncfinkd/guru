import { queryOptions } from '@tanstack/react-query';
import { unwrap } from '@guru/api-client';
import { api } from '../../lib/api';

export const passportMetricsQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'passport-metrics'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/passport-metrics', {
          params: { path: { id: projectId } },
        }),
      ),
    // A passport fetch is queued or running: ask again until its facts are in.
    refetchInterval: (q) => (q.state.data?.fetching ? 3000 : false),
  });
