import type {
  CompanyAladdin,
  CompanyForecast,
  Schemas,
} from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render, screen, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { expect, it, vi } from 'vitest';

import { evaluationDataQuery } from '../evaluation/import-api';
import { CompanyAladdinParts } from './company-aladdin';
import { ForecastOverviewCard } from './forecast-overview';
import { aladdinQuery, funnelQuery } from './scope';

vi.mock('@tanstack/react-router', () => ({
  Link: ({
    children,
    params,
    hash,
  }: {
    children: ReactNode;
    params: { gateSlug: string };
    hash?: string;
  }) => <a href={`/gates/${params.gateSlug}#${hash ?? ''}`}>{children}</a>,
}));

const scope = {
  projectId: 'project',
  product: { id: 'goat', name: 'Коза' },
};

const current: Schemas['CurrentForecast'] = {
  schedule: {
    version: 3,
    metric: 'leads',
    mode: 'weekly',
    period: { start: '2026-12-01', end: '2026-12-14' },
    minimum: '10',
    total: '20',
    intervals: 2,
    interval_days: 7,
  },
  estimate: {
    actual: '5',
    target: '20',
    remaining: '15',
    projected: '10',
    gap: '10',
    days_left: 7,
    complete_through: '2026-12-07',
    comparable_intervals: 1,
    bottleneck: 'missed_interval',
  },
  plan_version: 'plan',
  campaign: {
    id: 'campaign',
    name: 'Коза',
    account: 'shop',
    external_id: '45',
  },
  tool: 'yandex_search',
  page_key: 'product:goat',
  page_url: 'https://shop.example/koza',
  report_ids: ['report'],
  historical_errors: [],
  funnel_measurements: [],
  missed_intervals: 1,
  market_conflict: false,
  budget_limit: '5000',
  budget_projection: '20',
};

it('shows a conditional result from the chosen placement, and clears the old result when the period changes', () => {
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  const aladdin: CompanyAladdin = {
    forecast: {
      metric: 'leads',
      missing: { kind: 'measurement' },
      current,
      priority: {
        id: 'priority',
        choice: {
          kind: 'check_cause',
          stage: 'act',
          review_on: '2026-12-10',
          alternatives: [],
          evidence: [],
          formats: [],
        },
        can_confirm: true,
        accepted: false,
        history: [],
      },
    },
    recommendations: [],
    command: [],
    after: {
      status: 'no_data',
      unit: 'count',
      change: { kind: 'unknown' },
      stages: [],
    },
  };
  client.setQueryData(aladdinQuery(scope).queryKey, aladdin);
  client.setQueryData(funnelQuery(scope).queryKey, { stages: [] });
  client.setQueryData(
    [...evaluationDataQuery(scope.projectId, scope.product.id).queryKey],
    {
      webmaster_landings: [],
    },
  );
  const view = (value: Schemas['CurrentForecast'] | null) => (
    <QueryClientProvider client={client}>
      <ForecastOverviewCard
        scope={scope}
        data={
          {
            goal: {
              valid: true,
              metric: 'leads',
              target: '20',
              deadline: '2026-12-14',
            },
            plan_context: { current: value },
          } as CompanyForecast
        }
        priority={value ? aladdin.forecast.priority : undefined}
      />
      <CompanyAladdinParts scope={scope} current={value} />
    </QueryClientProvider>
  );
  const { rerender } = render(view(current));
  expect(screen.getByText('Отставание от цели')).toBeVisible();
  expect(screen.getByText(/Факт 5.*осталось 15 за 7 дн/)).toBeVisible();
  expect(
    screen.getByText(
      /обязательный минимум завершённого интервала уже не выполнен/,
    ),
  ).toBeVisible();
  expect(
    screen.getByRole('link', { name: /Открыть фактические данные/ }),
  ).toHaveAttribute(
    'href',
    '/gates/evaluation#g4-report-fact/yandex_search/goat/business/campaign/product%3Agoat/report',
  );
  const summary = document.getElementById('summary')!;
  expect(screen.getByText(/Вероятность достижения цели:/)).toBeVisible();
  expect(within(summary).getByText('10', { exact: true })).toBeVisible();
  rerender(view(null));
  expect(within(summary).queryByText('10', { exact: true })).toBeNull();
  expect(
    screen.getByText(/Нет сопоставимого плана или подтверждённого факта/),
  ).toBeVisible();
  client.clear();
});
