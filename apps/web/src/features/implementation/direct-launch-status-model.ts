import { type Schemas, unwrap } from '@guru/api-client';
import { queryOptions } from '@tanstack/react-query';

import { api } from '../../lib/api';

export type DirectLaunchScope = {
  projectId: string;
  placement: Schemas['CompanyLaunchPlacement'];
} & ({ productId: string } | { group: string });

function getStatus(scope: DirectLaunchScope) {
  const { projectId: id, placement } = scope;
  return 'productId' in scope
    ? unwrap(
        api.GET(
          '/api/projects/{id}/products/{product_id}/implementation/direct-status/{placement}',
          { params: { path: { id, placement, product_id: scope.productId } } },
        ),
      )
    : unwrap(
        api.GET(
          '/api/projects/{id}/implementation/company-launch/{placement}/{group}/direct-status',
          { params: { path: { id, placement, group: scope.group } } },
        ),
      );
}

export const directLaunchStatusQuery = (
  scope: DirectLaunchScope,
  pageKey?: string,
  pageUrl?: string,
) =>
  queryOptions({
    queryKey: [
      'project',
      scope.projectId,
      'direct-launch-status',
      scope,
      pageKey,
      pageUrl,
    ],
    queryFn: () => getStatus(scope),
  });
