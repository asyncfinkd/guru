import { type Schemas, unwrap } from '@guru/api-client';
import { queryOptions } from '@tanstack/react-query';
import { api } from '../../lib/api';
import { type PlanScope, planKey } from './content-plan-query';

const endpoint = '/api/projects/{id}/implementation/plan/materials';
const productEndpoint =
  '/api/projects/{id}/products/{product_id}/implementation/plan/materials';
export const materialQuery = (scope: PlanScope) =>
  queryOptions({
    queryKey: [...planKey(scope), 'materials'],
    queryFn: () =>
      unwrap(
        scope.productId
          ? api.GET(productEndpoint, {
              params: {
                path: { id: scope.projectId, product_id: scope.productId },
              },
            })
          : api.GET(endpoint, { params: { path: { id: scope.projectId } } }),
      ),
  });
export function saveMaterial(scope: PlanScope, body: Schemas['MaterialInput']) {
  return unwrap(
    scope.productId
      ? api.PUT(productEndpoint, {
          params: {
            path: { id: scope.projectId, product_id: scope.productId },
          },
          body,
        })
      : api.PUT(endpoint, { params: { path: { id: scope.projectId } }, body }),
  );
}
