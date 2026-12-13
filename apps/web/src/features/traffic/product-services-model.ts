import { queryOptions } from '@tanstack/react-query';
import { unwrap } from '@guru/api-client';
import { api } from '../../lib/api';

export const productTrafficQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product', productId, 'traffic-readiness'],
    refetchInterval: (query) =>
      query.state.data?.yandex.webmaster_index?.state === 'checking'
        ? 2500
        : false,
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/traffic-readiness', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });
