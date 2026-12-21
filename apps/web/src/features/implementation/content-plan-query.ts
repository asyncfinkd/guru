import {
  type ImplementationToolGroup,
  type PlanBaseAd,
  type PlanBaseFormat,
  type PlanPeriodUnit,
  type PlanPriority,
  type PlanRow,
  type PlanTopic,
  unwrap,
} from '@guru/api-client';
import {
  keepPreviousData,
  queryOptions,
  useMutation,
  useQueryClient,
} from '@tanstack/react-query';

import { api } from '../../lib/api';

export const kp = 'implementation.plan';
export const kv = 'implementation.viz';

/** Whose plan: the company's (`productId` absent) or one catalog product's («Контент-план · Продукт/Услуга»). */
export type PlanScope = { projectId: string; productId?: string };

/** The query key prefix of a plan and its visualization (every change reads all of them again). */
export const planKey = ({ projectId, productId }: PlanScope) =>
  productId
    ? ['project', projectId, 'products', productId, 'implementation', 'plan']
    : ['project', projectId, 'implementation', 'plan'];

/** The DOM id prefix of a plan's blocks; the matching message stages are `<prefix>-message-<stage>`. */
export const planAnchor = ({ productId }: PlanScope) =>
  productId ? 'g4-product' : 'g4-company';

export const contentPlanQuery = (scope: PlanScope, priority: PlanPriority) =>
  queryOptions({
    queryKey: [...planKey(scope), priority],
    queryFn: () =>
      unwrap(
        scope.productId
          ? api.GET(
              '/api/projects/{id}/products/{product_id}/implementation/plan',
              {
                params: {
                  path: { id: scope.projectId, product_id: scope.productId },
                  query: { priority },
                },
              },
            )
          : api.GET('/api/projects/{id}/implementation/plan', {
              params: { path: { id: scope.projectId }, query: { priority } },
            }),
      ),
    placeholderData: keepPreviousData,
  });

/** Every change of the plan answers 204; the plan (all priorities) is read again. Tool docking is the company's. */
export function usePlanMutations(scope: PlanScope) {
  const qc = useQueryClient();
  const { projectId, productId } = scope;
  const path = { params: { path: { id: projectId } } };
  const productPath = {
    params: { path: { id: projectId, product_id: productId ?? '' } },
  };
  const onSuccess = () =>
    Promise.all([
      qc.invalidateQueries({ queryKey: planKey(scope) }),
      qc.invalidateQueries({ queryKey: ['project', projectId, 'calendar'] }),
    ]);
  const period = useMutation({
    scope: { id: JSON.stringify(planKey(scope)) },
    mutationFn: (body: { count: number; unit: PlanPeriodUnit }) =>
      unwrap(
        productId
          ? api.PUT(
              '/api/projects/{id}/products/{product_id}/implementation/plan/period',
              { ...productPath, body },
            )
          : api.PUT('/api/projects/{id}/implementation/plan/period', {
              ...path,
              body,
            }),
      ),
    onSuccess,
  });
  const base = useMutation({
    scope: { id: JSON.stringify([...planKey(scope), 'base']) },
    mutationFn: (body: { format: PlanBaseFormat } | { ad: PlanBaseAd }) =>
      unwrap(
        productId
          ? api.PUT(
              '/api/projects/{id}/products/{product_id}/implementation/plan/base',
              { ...productPath, body },
            )
          : api.PUT('/api/projects/{id}/implementation/plan/base', {
              ...path,
              body,
            }),
      ),
    onSuccess,
  });
  const add = useMutation({
    mutationFn: (body: { row: PlanRow; topic: PlanTopic }) =>
      unwrap(
        productId
          ? api.POST(
              '/api/projects/{id}/products/{product_id}/implementation/plan/activities',
              {
                ...productPath,
                body,
              },
            )
          : api.POST('/api/projects/{id}/implementation/plan/activities', {
              ...path,
              body,
            }),
      ),
    onSuccess,
  });
  const date = useMutation({
    mutationFn: ({
      activity,
      scheduled_date,
    }: {
      activity: string;
      scheduled_date: string | null;
    }) =>
      unwrap(
        productId
          ? api.PATCH(
              '/api/projects/{id}/products/{product_id}/implementation/plan/activities/{activity}',
              {
                params: {
                  path: { id: projectId, product_id: productId, activity },
                },
                body: { scheduled_date },
              },
            )
          : api.PATCH(
              '/api/projects/{id}/implementation/plan/activities/{activity}',
              {
                params: { path: { id: projectId, activity } },
                body: { scheduled_date },
              },
            ),
      ),
    onSuccess,
  });
  const remove = useMutation({
    mutationFn: (activity: string) =>
      unwrap(
        productId
          ? api.DELETE(
              '/api/projects/{id}/products/{product_id}/implementation/plan/activities/{activity}',
              {
                params: {
                  path: { id: projectId, product_id: productId, activity },
                },
              },
            )
          : api.DELETE(
              '/api/projects/{id}/implementation/plan/activities/{activity}',
              {
                params: { path: { id: projectId, activity } },
              },
            ),
      ),
    onSuccess,
  });
  const dock = useMutation({
    mutationFn: (body: {
      group: ImplementationToolGroup;
      activity: string | null;
    }) =>
      unwrap(
        api.PUT('/api/projects/{id}/implementation/plan/tools', {
          ...path,
          body,
        }),
      ),
    onSuccess,
  });
  const bindCreative = useMutation({
    mutationFn: ({
      activity,
      creative_id,
    }: {
      activity: string;
      creative_id: string;
    }) =>
      unwrap(
        productId
          ? api.PUT(
              '/api/projects/{id}/products/{product_id}/implementation/plan/activities/{activity}/creative',
              {
                params: {
                  path: { id: projectId, product_id: productId, activity },
                },
                body: { creative_id },
              },
            )
          : api.PUT(
              '/api/projects/{id}/implementation/plan/activities/{activity}/creative',
              {
                params: { path: { id: projectId, activity } },
                body: { creative_id },
              },
            ),
      ),
    onSuccess,
  });
  return { period, base, add, date, remove, dock, bindCreative };
}

export const visualizationKey = (scope: PlanScope) => [
  ...planKey(scope),
  'visualization',
];

export const visualizationQuery = (
  scope: PlanScope,
  priority: PlanPriority,
  week: string | undefined,
) =>
  queryOptions({
    queryKey: [...visualizationKey(scope), priority, week ?? 'current'],
    queryFn: () =>
      unwrap(
        scope.productId
          ? api.GET(
              '/api/projects/{id}/products/{product_id}/implementation/plan/visualization',
              {
                params: {
                  path: { id: scope.projectId, product_id: scope.productId },
                  query: { priority, week },
                },
              },
            )
          : api.GET('/api/projects/{id}/implementation/plan/visualization', {
              params: {
                path: { id: scope.projectId },
                query: { priority, week },
              },
            }),
      ),
    placeholderData: keepPreviousData,
  });

/** «День активности» of a blog article (`null` = «Банк идей»); the plan and the calendar are read again. */
export function useArticleDate(projectId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({
      article,
      scheduled_date,
    }: {
      article: string;
      scheduled_date: string | null;
    }) =>
      unwrap(
        api.PUT('/api/projects/{id}/implementation/plan/articles/{article}', {
          params: { path: { id: projectId, article } },
          body: { scheduled_date },
        }),
      ),
    onSuccess: () => qc.invalidateQueries({ queryKey: planKey({ projectId }) }),
  });
}

const dayMonth = new Intl.DateTimeFormat('ru-RU', {
  day: 'numeric',
  month: 'long',
  timeZone: 'UTC',
});
const utc = (iso: string) => new Date(`${iso}T00:00:00Z`);

/** «30 ноября» (legacy `Intl` `day: numeric, month: long`). */
export const dayLabel = (iso: string) => dayMonth.format(utc(iso));

/** The parts of a week label: «1–7 декабря 2026», «30 ноября – 6 декабря 2026», «28 декабря 2026 – 3 января 2027». */
export function weekParts(start: string, end: string) {
  const a = utc(start);
  const b = utc(end);
  const monthOf = (d: Date) => dayMonth.format(d).replace(/^\d+\s*/, '');
  const key =
    a.getUTCFullYear() !== b.getUTCFullYear()
      ? 'weekYears'
      : a.getUTCMonth() === b.getUTCMonth()
        ? 'weekSame'
        : 'weekLabel';
  return {
    key,
    from: a.getUTCDate(),
    fromMonth: monthOf(a),
    fromYear: a.getUTCFullYear(),
    to: b.getUTCDate(),
    month: monthOf(b),
    year: b.getUTCFullYear(),
  } as const;
}

const month = new Intl.DateTimeFormat('ru-RU', {
  month: 'long',
  timeZone: 'UTC',
});

/** «30 ноябрь – 6 декабрь 2026» / «1–30 ноябрь 2026» (legacy month names in the nominative). */
export function periodParts(start: string, end: string) {
  const a = new Date(`${start}T00:00:00Z`);
  const b = new Date(`${end}T00:00:00Z`);
  return {
    same:
      a.getUTCFullYear() === b.getUTCFullYear() &&
      a.getUTCMonth() === b.getUTCMonth(),
    from: a.getUTCDate(),
    fromMonth: month.format(a),
    to: b.getUTCDate(),
    month: month.format(b),
    year: b.getUTCFullYear(),
  };
}
