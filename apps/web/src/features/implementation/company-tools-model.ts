import { queryOptions } from '@tanstack/react-query';
import { unwrap } from '@guru/api-client';
import { api } from '../../lib/api';

export const companyToolsQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'implementation', 'tools'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/implementation/tools', {
          params: { path: { id: projectId } },
        }),
      ),
  });
