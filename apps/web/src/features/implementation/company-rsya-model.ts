import { queryOptions } from '@tanstack/react-query';
import { unwrap } from '@guru/api-client';
import { api } from '../../lib/api';

export const companyRsyaQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'implementation', 'company-rsya'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/implementation/company-rsya', {
          params: { path: { id: projectId } },
        }),
      ),
  });
