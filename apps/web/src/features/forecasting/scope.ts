import {
  type CompanyAladdin,
  type CompanyForecast,
  type ForecastPeriodKey,
  unwrap,
} from '@guru/api-client';
import { queryOptions } from '@tanstack/react-query';

import { api } from '../../lib/api';

/** «Объект анализа»: the company, or one product (its name for the texts). */
export type ForecastScope = {
  projectId: string;
  product: { id: string; name: string } | null;
};

const key = (s: ForecastScope) =>
  s.product
    ? ['project', s.projectId, 'forecast', 'product', s.product.id]
    : ['project', s.projectId, 'forecast', 'company'];

/** «Цель и период» and «Исходные показатели» of the scope. */
export const forecastQuery = (s: ForecastScope) =>
  queryOptions({
    queryKey: key(s),
    queryFn: (): Promise<CompanyForecast> =>
      s.product
        ? unwrap(
            api.GET('/api/projects/{id}/forecast/products/{product_id}', {
              params: { path: { id: s.projectId, product_id: s.product.id } },
            }),
          )
        : unwrap(
            api.GET('/api/projects/{id}/forecast/company', {
              params: { path: { id: s.projectId } },
            }),
          ),
  });

export const campaignForecastKey = (s: ForecastScope) => [
  ...key(s),
  'campaign-locks',
];

export const campaignForecastQuery = (s: ForecastScope, campaignId?: string) =>
  queryOptions({
    queryKey: [...campaignForecastKey(s), campaignId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/forecast/campaign-locks', {
          params: {
            path: { id: s.projectId },
            query: { product_id: s.product?.id, campaign_id: campaignId },
          },
        }),
      ),
  });

export const funnelQuery = (s: ForecastScope) =>
  queryOptions({
    queryKey: [...key(s), 'funnel'],
    queryFn: () =>
      s.product
        ? unwrap(
            api.GET(
              '/api/projects/{id}/forecast/products/{product_id}/funnel',
              {
                params: { path: { id: s.projectId, product_id: s.product.id } },
              },
            ),
          )
        : unwrap(
            api.GET('/api/projects/{id}/forecast/company/funnel', {
              params: { path: { id: s.projectId } },
            }),
          ),
  });

export const aladdinQuery = (s: ForecastScope) =>
  queryOptions({
    queryKey: [...key(s), 'aladdin'],
    queryFn: (): Promise<CompanyAladdin> =>
      s.product
        ? unwrap(
            api.GET(
              '/api/projects/{id}/forecast/products/{product_id}/aladdin',
              {
                params: { path: { id: s.projectId, product_id: s.product.id } },
              },
            ),
          )
        : unwrap(
            api.GET('/api/projects/{id}/forecast/company/aladdin', {
              params: { path: { id: s.projectId } },
            }),
          ),
  });

/** «Цикл обучения» of a product. */
export const learningQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: [
      'project',
      projectId,
      'forecast',
      'product',
      productId,
      'learning',
    ],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/forecast/products/{product_id}/learning', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

export const setPeriod = (
  s: ForecastScope,
  body: { key: ForecastPeriodKey; value: string },
) =>
  s.product
    ? unwrap(
        api.PUT('/api/projects/{id}/forecast/products/{product_id}/period', {
          params: { path: { id: s.projectId, product_id: s.product.id } },
          body,
        }),
      )
    : unwrap(
        api.PUT('/api/projects/{id}/forecast/company/period', {
          params: { path: { id: s.projectId } },
          body,
        }),
      );

/** «Подтвердить» (`body`) or «Сброс подтверждений» (`null`). */
export const confirmOrReset = (
  s: ForecastScope,
  body: { id: string; iteration_id?: string } | null,
) => {
  if (s.product) {
    const path = { id: s.projectId, product_id: s.product.id };
    return unwrap(
      body
        ? api.POST(
            '/api/projects/{id}/forecast/products/{product_id}/aladdin/confirm',
            { params: { path }, body },
          )
        : api.POST(
            '/api/projects/{id}/forecast/products/{product_id}/aladdin/reset',
            { params: { path } },
          ),
    );
  }
  const path = { id: s.projectId };
  return unwrap(
    body
      ? api.POST('/api/projects/{id}/forecast/company/aladdin/confirm', {
          params: { path },
          body,
        })
      : api.POST('/api/projects/{id}/forecast/company/aladdin/reset', {
          params: { path },
        }),
  );
};
