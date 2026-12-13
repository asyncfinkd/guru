import { queryOptions } from '@tanstack/react-query';
import { unwrap } from '@guru/api-client';
import { api } from '../../lib/api';

export const companyComparisonQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'company-comparison'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/company-comparison', {
          params: { path: { id: projectId } },
        }),
      ),
  });
