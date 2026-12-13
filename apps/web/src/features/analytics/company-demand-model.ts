import { queryOptions } from '@tanstack/react-query';
import { unwrap } from '@guru/api-client';
import { api } from '../../lib/api';

export const companyDemandQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'company-demand'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/company-demand', {
          params: { path: { id: projectId } },
        }),
      ),
  });
