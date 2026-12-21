import { unwrap } from '@guru/api-client';
import { queryOptions } from '@tanstack/react-query';
import { api } from '../../lib/api';

export type LifecycleScope = { projectId: string; productId?: string };
export const lifecycleEndpoint = '/api/projects/{id}/customer-lifecycle';
export const lifecycleParams = (scope: LifecycleScope) => ({
  path: { id: scope.projectId },
  query: { product_id: scope.productId },
});
export const lifecycleQuery = (scope: LifecycleScope) =>
  queryOptions({
    queryKey: [
      'project',
      scope.projectId,
      'customer-lifecycle',
      scope.productId ?? null,
    ],
    queryFn: () =>
      unwrap(api.GET(lifecycleEndpoint, { params: lifecycleParams(scope) })),
  });
