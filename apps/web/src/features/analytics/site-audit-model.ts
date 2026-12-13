import { queryOptions } from '@tanstack/react-query';
import { unwrap } from '@guru/api-client';
import { api } from '../../lib/api';

export const siteAuditQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'site-audit'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/site-audit', {
          params: { path: { id: projectId } },
        }),
      ),
  });
