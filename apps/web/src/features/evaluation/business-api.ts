import { unwrap } from '@guru/api-client';
import { queryOptions } from '@tanstack/react-query';

import { api } from '../../lib/api';
import { evaluationKey } from './import-api';

export const businessPath = '/api/projects/{id}/evaluation/business';
export const businessKey = (projectId: string) => [
  ...evaluationKey(projectId),
  'business',
];
export const businessQuery = (
  projectId: string,
  productId: string | null,
  variants = false,
) =>
  queryOptions({
    queryKey: variants
      ? [...businessKey(projectId), productId, 'variants']
      : [...businessKey(projectId), productId],
    queryFn: () =>
      unwrap(
        api.GET(businessPath, {
          params: {
            path: { id: projectId },
            query: {
              product_id: productId ?? undefined,
              ...(variants ? { variants: true } : {}),
            },
          },
        }),
      ),
  });
