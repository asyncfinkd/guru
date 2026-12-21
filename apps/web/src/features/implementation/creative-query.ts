import { type Schemas, unwrap } from '@guru/api-client';
import { queryOptions } from '@tanstack/react-query';
import { api } from '../../lib/api';
import type { MessageScope } from './message-query';

export const creativeQuery = ({ projectId, productId }: MessageScope) =>
  queryOptions({
    queryKey: [
      'project',
      projectId,
      'implementation',
      'creative',
      productId ?? 'company',
    ],
    queryFn: () =>
      unwrap(
        productId
          ? api.GET(
              '/api/projects/{id}/products/{product_id}/implementation/message/creative',
              { params: { path: { id: projectId, product_id: productId } } },
            )
          : api.GET('/api/projects/{id}/implementation/message/creative', {
              params: { path: { id: projectId } },
            }),
      ),
  });

export function approveCreative(
  { projectId, productId }: MessageScope,
  body: Schemas['CreativeApproval'],
) {
  return unwrap(
    productId
      ? api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/message/creative',
          { params: { path: { id: projectId, product_id: productId } }, body },
        )
      : api.PUT('/api/projects/{id}/implementation/message/creative', {
          params: { path: { id: projectId } },
          body,
        }),
  );
}
