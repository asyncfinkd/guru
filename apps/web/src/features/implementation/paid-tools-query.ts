import {
  type ProductPaidTools,
  type Schemas,
  type SearchContentEdit,
  type SearchField,
  unwrap,
} from '@guru/api-client';
import {
  queryOptions,
  useMutation,
  useQueryClient,
} from '@tanstack/react-query';

import { api } from '../../lib/api';
import { visualizationKey } from './content-plan-query';

export const kt = 'implementation.paidTools';

export type ToolsScope = { projectId: string; productId: string };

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

export const paidToolsQuery = (scope: ToolsScope) =>
  queryOptions({
    queryKey: key(scope),
    queryFn: () =>
      unwrap(
        api.GET(
          '/api/projects/{id}/products/{product_id}/implementation/paid-tools',
          { params: path(scope) },
        ),
      ),
  });

/** Every write returns the whole block; the cache takes it as is. */
export function useSearchMutations(scope: ToolsScope) {
  const client = useQueryClient();
  const done = (data: ProductPaidTools) => {
    client.setQueryData(key(scope), data);
    void client.invalidateQueries({ queryKey: visualizationKey(scope) });
  };
  const field = useMutation({
    mutationFn: (body: { field: SearchField; value: string }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/search/field',
          { params: path(scope), body },
        ),
      ),
    onSuccess: done,
  });
  const segment = useMutation({
    mutationFn: (segmentId: string | null) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/search/segment',
          {
            params: path(scope),
            body: { segment_id: segmentId },
          },
        ),
      ),
    onSuccess: done,
  });
  const check = useMutation({
    mutationFn: (body: { key: string; checked: boolean }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/search/checks',
          { params: path(scope), body },
        ),
      ),
    onSuccess: done,
  });
  const planPeriod = useMutation({
    mutationFn: (body: Schemas['SearchPlanPeriod']) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/search/plan-period',
          {
            params: path(scope),
            body,
          },
        ),
      ),
    onSuccess: done,
  });
  const approvePlan = useMutation({
    mutationFn: (body: Schemas['SearchPlanApprovalInput']) =>
      unwrap(
        api.POST(
          '/api/projects/{id}/products/{product_id}/implementation/search/plan-versions',
          {
            params: path(scope),
            body,
          },
        ),
      ),
    onSuccess: done,
    onError: () => client.invalidateQueries({ queryKey: key(scope) }),
  });
  const exclusion = useMutation({
    mutationFn: (body: { key: string; excluded: boolean }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/search/exclusions',
          {
            params: path(scope),
            body,
          },
        ),
      ),
    onSuccess: done,
  });
  const addGroup = useMutation({
    mutationFn: (jtbd: string) =>
      unwrap(
        api.POST(
          '/api/projects/{id}/products/{product_id}/implementation/search/groups',
          {
            params: path(scope),
            body: { jtbd },
          },
        ),
      ),
    onSuccess: done,
  });
  const edit = useMutation({
    mutationFn: ({ group, edit }: { group: string; edit: SearchContentEdit }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}',
          {
            params: groupPath(scope, group),
            body: edit,
          },
        ),
      ),
    onSuccess: done,
  });
  const phrase = useMutation({
    mutationFn: ({
      group,
      key,
      included,
      moveFrom,
    }: {
      group: string;
      key: string;
      included: boolean;
      moveFrom?: string;
    }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}/phrase',
          {
            params: groupPath(scope, group),
            body: {
              key,
              included,
              ...(moveFrom ? { move_from: moveFrom } : {}),
            },
          },
        ),
      ),
    onSuccess: done,
  });
  const fixed = useMutation({
    mutationFn: ({ group, fixed }: { group: string; fixed: boolean }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}/fixed',
          {
            params: groupPath(scope, group),
            body: { fixed },
          },
        ),
      ),
    onSuccess: done,
  });
  const duplicate = useMutation({
    mutationFn: (group: string) =>
      unwrap(
        api.POST(
          '/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}/duplicate',
          {
            params: groupPath(scope, group),
          },
        ),
      ),
    onSuccess: done,
  });
  const remove = useMutation({
    mutationFn: (group: string) =>
      unwrap(
        api.DELETE(
          '/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}',
          {
            params: groupPath(scope, group),
          },
        ),
      ),
    onSuccess: done,
  });
  return {
    field,
    segment,
    check,
    exclusion,
    addGroup,
    edit,
    phrase,
    fixed,
    duplicate,
    remove,
    planPeriod,
    approvePlan,
  };
}

export type SearchMutations = ReturnType<typeof useSearchMutations>;

const number = (digits: number) =>
  new Intl.NumberFormat('ru-RU', { maximumFractionDigits: digits });

/** A number for display: «—» when absent. */
export const num = (v: number | null | undefined, digits = 0) =>
  v == null ? '—' : number(digits).format(v);

/** Money: «1 500 ₽», «—» when absent. */
export const rub = (v: number | null | undefined, digits = 0) =>
  v == null ? '—' : `${number(digits).format(v)} ₽`;

/** «06.12.2026» from an ISO date. */
export const ddmmyyyy = (iso: string) => iso.split('-').reverse().join('.');
