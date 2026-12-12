import {
  type VkAds,
  type VkAdsCreativeField,
  type VkAdsField,
  type VkAdsOverride,
  type VkAdsStage,
  type VkAdsTargetField,
  unwrap,
} from '@guru/api-client';
import {
  queryOptions,
  useMutation,
  useQueryClient,
} from '@tanstack/react-query';

import { api } from '../../lib/api';
import { type ToolsScope, kt } from './paid-tools-query';

/** i18n prefix of the «VK Реклама» row. */
export const vk = `${kt}.vk`;

const key = ({ projectId, productId }: ToolsScope) => [
  'project',
  projectId,
  'products',
  productId,
  'implementation',
  'vk',
];
const path = ({ projectId, productId }: ToolsScope) => ({
  path: { id: projectId, product_id: productId },
});
const creativePath = (
  { projectId, productId }: ToolsScope,
  creative: string,
) => ({
  path: { id: projectId, product_id: productId, creative },
});
const base =
  '/api/projects/{id}/products/{product_id}/implementation/vk' as const;

export const vkQuery = (scope: ToolsScope) =>
  queryOptions({
    queryKey: key(scope),
    queryFn: () => unwrap(api.GET(base, { params: path(scope) })),
  });

/** Every write returns the whole row; the cache takes it as is. */
export function useVkMutations(scope: ToolsScope) {
  const client = useQueryClient();
  const done = (data: VkAds) => client.setQueryData(key(scope), data);
  const field = useMutation({
    mutationFn: (body: { field: VkAdsField; value: string }) =>
      unwrap(api.PUT(`${base}/field`, { params: path(scope), body })),
    onSuccess: done,
  });
  const stageStatus = useMutation({
    mutationFn: (body: { stage: VkAdsStage; value: VkAdsOverride }) =>
      unwrap(api.PUT(`${base}/stage-status`, { params: path(scope), body })),
    onSuccess: done,
  });
  const plan = useMutation({
    mutationFn: (body: { format: string; plan: number }) =>
      unwrap(api.PUT(`${base}/plan`, { params: path(scope), body })),
    onSuccess: done,
  });
  const launch = useMutation({
    mutationFn: (launched: boolean) =>
      unwrap(
        api.PUT(`${base}/launch`, { params: path(scope), body: { launched } }),
      ),
    onSuccess: done,
  });
  const addCreative = useMutation({
    mutationFn: (idea: string | null) =>
      unwrap(
        api.POST(`${base}/creatives`, { params: path(scope), body: { idea } }),
      ),
    onSuccess: done,
  });
  const editCreative = useMutation({
    mutationFn: ({
      id,
      field,
      value,
    }: {
      id: string;
      field: VkAdsCreativeField;
      value: string;
    }) =>
      unwrap(
        api.PUT(`${base}/creatives/{creative}`, {
          params: creativePath(scope, id),
          body: { field, value },
        }),
      ),
    onSuccess: done,
  });
  const removeCreative = useMutation({
    mutationFn: (id: string) =>
      unwrap(
        api.DELETE(`${base}/creatives/{creative}`, {
          params: creativePath(scope, id),
        }),
      ),
    onSuccess: done,
  });
  const targetField = useMutation({
    mutationFn: (body: { field: VkAdsTargetField; value: string }) =>
      unwrap(api.PUT(`${base}/target/field`, { params: path(scope), body })),
    onSuccess: done,
  });
  const targetSegment = useMutation({
    mutationFn: (segment_id: string | null) =>
      unwrap(
        api.PUT(`${base}/target/segment`, {
          params: path(scope),
          body: { segment_id },
        }),
      ),
    onSuccess: done,
  });
  return {
    field,
    stageStatus,
    plan,
    launch,
    addCreative,
    editCreative,
    removeCreative,
    targetField,
    targetSegment,
  };
}

export type VkMutations = ReturnType<typeof useVkMutations>;

/** The first error of the row's writes. */
export const vkError = (m: VkMutations) =>
  Object.values(m).find((x) => x.error)?.error;
