import {
  type EvalIterationInput,
  type EvalIterationView,
  type EvalPlanLinkInput,
  type EvalSearchCurrent,
  unwrap,
} from '@guru/api-client';
import { queryOptions, skipToken } from '@tanstack/react-query';

import { api } from '../../lib/api';
import { evaluationKey } from './import-api';

/** «Подтверждённая связь с кампанией Gate3»: sets or clears a campaign's plan for a tool. */
export const setPlanLink = async (
  projectId: string,
  body: EvalPlanLinkInput,
): Promise<void> => {
  const { error } = await api.PUT('/api/projects/{id}/evaluation/plan-links', {
    params: { path: { id: projectId } },
    body,
  });
  if (error) throw error;
};

export const addIteration = (
  projectId: string,
  body: EvalIterationInput,
): Promise<EvalIterationView> =>
  unwrap(
    api.POST('/api/projects/{id}/evaluation/iterations', {
      params: { path: { id: projectId } },
      body,
    }),
  );

export const updateIteration = (
  projectId: string,
  iterationId: string,
  body: EvalIterationInput,
): Promise<EvalIterationView> =>
  unwrap(
    api.PUT('/api/projects/{id}/evaluation/iterations/{iteration_id}', {
      params: { path: { id: projectId, iteration_id: iterationId } },
      body,
    }),
  );

export const deleteIteration = async (
  projectId: string,
  iterationId: string,
): Promise<void> => {
  const { error } = await api.DELETE(
    '/api/projects/{id}/evaluation/iterations/{iteration_id}',
    {
      params: { path: { id: projectId, iteration_id: iterationId } },
    },
  );
  if (error) throw error;
};

/** A Search report opened from «История загрузок» (an older revision included). */
export const searchReportQuery = (
  projectId: string,
  productId: string | null,
  importId: string,
  campaignId: string | null = null,
) =>
  queryOptions({
    queryKey: [
      ...evaluationKey(projectId),
      'search',
      productId ?? '',
      importId,
      campaignId ?? '',
    ],
    queryFn: (): Promise<EvalSearchCurrent> =>
      unwrap(
        api.GET('/api/projects/{id}/evaluation/search/{import_id}', {
          params: {
            path: { id: projectId, import_id: importId },
            query: {
              product_id: productId ?? undefined,
              campaign_id: campaignId ?? undefined,
            },
          },
        }),
      ),
  });

export const exactDirectReportQuery = (
  projectId: string,
  target: import('./active-tool').ExactDirectReportTarget | null,
) =>
  queryOptions({
    queryKey: ['project', projectId, 'exact-direct-report', target],
    queryFn: target
      ? () =>
          unwrap(
            api.GET('/api/projects/{id}/evaluation/direct-report/{report_id}', {
              params: {
                path: { id: projectId, report_id: target.reportId },
                query: {
                  campaign_id: target.campaignId,
                  product_id: target.productId || undefined,
                  page_key: target.pageKey,
                  placement: target.tool,
                  period_start: target.periodStart,
                  period_end: target.periodEnd,
                },
              },
            }),
          )
      : skipToken,
    retry: false,
    staleTime: 0,
    refetchOnMount: 'always',
    refetchOnWindowFocus: false,
  });

/** A ratio from the API as a percentage for display (0.2 → «20»); unknown stays unknown. */
export const percent = (value: string | null | undefined): string | null =>
  value === null || value === undefined || value === ''
    ? null
    : String(Number(value) * 100);
