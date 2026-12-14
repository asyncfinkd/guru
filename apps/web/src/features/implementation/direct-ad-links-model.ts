import type { Schemas } from '@guru/api-client';

export const directAdLinksEndpoint =
  '/api/projects/{id}/implementation/direct-ad-links/{placement}/{group}';
export type DirectAdScope = {
  projectId: string;
  productId?: string;
  placement: Schemas['CompanyLaunchPlacement'];
  group: string;
};

export const directAdLinksKey = (scope: DirectAdScope) =>
  [
    'project',
    scope.projectId,
    'direct-ad-links',
    scope.placement,
    scope.group,
    scope.productId,
  ] as const;

export const directAdLinksParams = (scope: DirectAdScope) => ({
  path: { id: scope.projectId, placement: scope.placement, group: scope.group },
  query: { product_id: scope.productId },
});
