import {
  type MasterCampaignField,
  type ProductPaidTools,
  type RsyaAdIssue,
  type RsyaField,
  type RsyaGroupEdit,
  type RsyaImage,
  type RsyaPlacementField,
  type RsyaTextIssue,
  type Schemas,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import type { TFunction } from 'i18next';

import { api, uploadOriginalImage } from '../../lib/api';
import { visualizationKey } from './content-plan-query';
import { type ToolsScope, kt } from './paid-tools-query';

/** i18n prefix of the РСЯ card. */
export const rk = `${kt}.rsya`;

const key = ({ projectId, productId }: ToolsScope) => [
  'project',
  projectId,
  'products',
  productId,
  'implementation',
  'paid-tools',
];
const path = ({ projectId, productId }: ToolsScope) => ({
  path: { id: projectId, product_id: productId },
});
const groupPath = ({ projectId, productId }: ToolsScope, group: string) => ({
  path: { id: projectId, product_id: productId, group },
});
const placementPath = (
  { projectId, productId }: ToolsScope,
  placement: string,
) => ({
  path: { id: projectId, product_id: productId, placement },
});

/** «Яндекс Директ / РСЯ»: every write returns the whole block. */
export function useRsyaMutations(scope: ToolsScope) {
  const client = useQueryClient();
  const done = (data: ProductPaidTools) => {
    client.setQueryData(key(scope), data);
    void client.invalidateQueries({ queryKey: visualizationKey(scope) });
  };
  const base =
    '/api/projects/{id}/products/{product_id}/implementation/rsya' as const;
  const field = useMutation({
    mutationFn: (body: { field: RsyaField; value: string }) =>
      unwrap(api.PUT(`${base}/field`, { params: path(scope), body })),
    onSuccess: done,
  });
  const check = useMutation({
    mutationFn: (body: { key: string; checked: boolean }) =>
      unwrap(api.PUT(`${base}/checks`, { params: path(scope), body })),
    onSuccess: done,
  });
  const addPlacement = useMutation({
    mutationFn: () =>
      unwrap(api.POST(`${base}/placements`, { params: path(scope) })),
    onSuccess: done,
  });
  const editPlacement = useMutation({
    mutationFn: ({
      id,
      field,
      value,
    }: {
      id: string;
      field: RsyaPlacementField;
      value: string;
    }) =>
      unwrap(
        api.PUT(`${base}/placements/{placement}`, {
          params: placementPath(scope, id),
          body: { field, value },
        }),
      ),
    onSuccess: done,
  });
  const removePlacement = useMutation({
    mutationFn: (id: string) =>
      unwrap(
        api.DELETE(`${base}/placements/{placement}`, {
          params: placementPath(scope, id),
        }),
      ),
    onSuccess: done,
  });
  const addGroup = useMutation({
    mutationFn: (jtbd: string) =>
      unwrap(
        api.POST(`${base}/groups`, { params: path(scope), body: { jtbd } }),
      ),
    onSuccess: done,
  });
  const edit = useMutation({
    mutationFn: ({ group, edit }: { group: string; edit: RsyaGroupEdit }) =>
      unwrap(
        api.PUT(`${base}/groups/{group}`, {
          params: groupPath(scope, group),
          body: edit,
        }),
      ),
    onSuccess: done,
  });
  const fixed = useMutation({
    mutationFn: ({ group, fixed }: { group: string; fixed: boolean }) =>
      unwrap(
        api.PUT(`${base}/groups/{group}/fixed`, {
          params: groupPath(scope, group),
          body: { fixed },
        }),
      ),
    onSuccess: done,
  });
  const duplicate = useMutation({
    mutationFn: (group: string) =>
      unwrap(
        api.POST(`${base}/groups/{group}/duplicate`, {
          params: groupPath(scope, group),
        }),
      ),
    onSuccess: done,
  });
  const remove = useMutation({
    mutationFn: (group: string) =>
      unwrap(
        api.DELETE(`${base}/groups/{group}`, {
          params: groupPath(scope, group),
        }),
      ),
    onSuccess: done,
  });
  const approvePlan = useMutation({
    mutationFn: (body: Schemas['RsyaPlanApprovalInput']) =>
      unwrap(api.POST(`${base}/plan-versions`, { params: path(scope), body })),
    onSuccess: done,
    onError: () => client.invalidateQueries({ queryKey: key(scope) }),
  });
  return {
    field,
    check,
    addPlacement,
    editPlacement,
    removePlacement,
    addGroup,
    edit,
    fixed,
    duplicate,
    remove,
    approvePlan,
  };
}

export type RsyaMutations = ReturnType<typeof useRsyaMutations>;

/** «Яндекс Директ / Мастер кампаний»: the card's values and its segment. */
export function useMasterMutations(scope: ToolsScope) {
  const client = useQueryClient();
  const done = (data: ProductPaidTools) =>
    client.setQueryData(key(scope), data);
  const field = useMutation({
    mutationFn: (body: { field: MasterCampaignField; value: string }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/master/field',
          { params: path(scope), body },
        ),
      ),
    onSuccess: done,
  });
  const segment = useMutation({
    mutationFn: (segmentId: string | null) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/master/segment',
          {
            params: path(scope),
            body: { segment_id: segmentId },
          },
        ),
      ),
    onSuccess: done,
  });
  return { field, segment };
}

/** The API keeps uploads up to 900 KB; a bigger file goes by a direct link. */
const UPLOAD_LIMIT = 900 * 1024;
const FORMATS = /^image\/(?:png|jpeg|gif)$/i;

/** Uploads an ad image as it is and measures it for the Direct checks. */
export async function uploadAdImage(
  projectId: string,
  file: File,
): Promise<Omit<RsyaImage, 'id'>> {
  if (!FORMATS.test(file.type)) throw new Error('format');
  if (file.size > UPLOAD_LIMIT) throw new Error('size');
  const bitmap = await createImageBitmap(file);
  const { width, height } = bitmap;
  bitmap.close();
  const url = await uploadOriginalImage(projectId, file);
  return {
    url,
    name: file.name,
    mime: file.type.toLowerCase(),
    size: file.size,
    width,
    height,
    link: false,
  };
}

/** The pixel size of a linked image (0 × 0 when it does not load). */
export const measureLink = (
  url: string,
): Promise<{ width: number; height: number }> =>
  new Promise((resolve) => {
    const img = new Image();
    img.onload = () =>
      resolve({ width: img.naturalWidth, height: img.naturalHeight });
    img.onerror = () => resolve({ width: 0, height: 0 });
    img.src = url;
  });

/** The text of a Direct limit issue. */
const textIssue = (t: TFunction, issue: RsyaTextIssue) =>
  t(`${rk}.text.${issue.kind}`, { ...issue });

/** The text of an ad issue. */
export function adIssue(t: TFunction, issue: RsyaAdIssue): string {
  const k = `${rk}.adIssue`;
  switch (issue.at) {
    case 'heading':
    case 'text':
    case 'callout':
    case 'sitelink':
      return t(`${k}.${issue.at}`, {
        number: issue.index,
        issue: textIssue(t, issue.issue),
      });
    case 'landing':
      return t(`${k}.landing`, { issue: textIssue(t, issue.issue) });
    case 'image':
      return t(`${k}.image`, {
        number: issue.index,
        issue: t(`${rk}.image.${issue.issue}`),
      });
    case 'too_many':
      return t(`${k}.too_many.${issue.what}`);
    default:
      return t(`${k}.${issue.at}`);
  }
}
