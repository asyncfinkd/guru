import {
  type ImplementationMessage,
  type MessageStage,
  unwrap,
} from '@guru/api-client';
import { queryOptions } from '@tanstack/react-query';

import { api } from '../../lib/api';

/** Whose message: the company's (`productId` absent) or one catalog product's. */
export type MessageScope = { projectId: string; productId?: string };

export const messageQuery = ({ projectId, productId }: MessageScope) =>
  queryOptions({
    queryKey: productId
      ? [
          'project',
          projectId,
          'products',
          productId,
          'implementation',
          'message',
        ]
      : ['project', projectId, 'implementation', 'message'],
    queryFn: () =>
      unwrap(
        productId
          ? api.GET(
              '/api/projects/{id}/products/{product_id}/implementation/message',
              {
                params: { path: { id: projectId, product_id: productId } },
              },
            )
          : api.GET('/api/projects/{id}/implementation/message', {
              params: { path: { id: projectId } },
            }),
      ),
  });

/** «Логика формирования + Проверка и источники»: the message facts from Gate 0–2 and the 10-question review. */
export const messageLogicQuery = ({ projectId, productId }: MessageScope) =>
  queryOptions({
    queryKey: productId
      ? [
          'project',
          projectId,
          'products',
          productId,
          'implementation',
          'message',
          'logic',
        ]
      : ['project', projectId, 'implementation', 'message', 'logic'],
    queryFn: () =>
      unwrap(
        productId
          ? api.GET(
              '/api/projects/{id}/products/{product_id}/implementation/message/logic',
              {
                params: { path: { id: projectId, product_id: productId } },
              },
            )
          : api.GET('/api/projects/{id}/implementation/message/logic', {
              params: { path: { id: projectId } },
            }),
      ),
  });

/** «Применить вариант». */
export const putMessageVariant = (
  { projectId, productId }: MessageScope,
  body: { stage: MessageStage; variant: number; text: string },
): Promise<ImplementationMessage> =>
  unwrap(
    productId
      ? api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/message/variant',
          {
            params: { path: { id: projectId, product_id: productId } },
            body,
          },
        )
      : api.PUT('/api/projects/{id}/implementation/message/variant', {
          params: { path: { id: projectId } },
          body,
        }),
  );

/** «Выбрать» / «Снять выбор» (`variant: null`). */
export const putMessageChoice = (
  { projectId, productId }: MessageScope,
  body: { stage: MessageStage; variant: number | null },
): Promise<ImplementationMessage> =>
  unwrap(
    productId
      ? api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/message/choice',
          {
            params: { path: { id: projectId, product_id: productId } },
            body,
          },
        )
      : api.PUT('/api/projects/{id}/implementation/message/choice', {
          params: { path: { id: projectId } },
          body,
        }),
  );
