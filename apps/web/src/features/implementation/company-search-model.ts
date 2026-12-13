import { queryOptions } from '@tanstack/react-query';
import { unwrap } from '@guru/api-client';
import { api } from '../../lib/api';

export const companySearchQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'implementation', 'company-search'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/implementation/company-search', {
          params: { path: { id: projectId } },
        }),
      ),
  });
