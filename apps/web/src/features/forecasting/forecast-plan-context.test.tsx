import type { Schemas } from '@guru/api-client';
import { render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { expect, it, vi } from 'vitest';

import {
  ForecastPeriodSource,
  ForecastPlanProgress,
} from './forecast-plan-context';

vi.mock('@tanstack/react-router', () => ({
  Link: ({
    children,
    params,
    hash,
  }: {
    children: ReactNode;
    params: { gateSlug: string };
    hash?: string;
  }) => (
    <a href={`/gates/${params.gateSlug}${hash ? `#${hash}` : ''}`}>
      {children}
    </a>
  ),
}));

const context: Schemas['ForecastPlanContext'] = {
  period_source: 'product_goal',
  plans: [],
  plan_period_matches: false,
  plan_budget_vat_mismatch: false,
  selection_unavailable: false,
  progress: [],
  goal_schedule: {
    metric: 'leads',
    mode: 'weekly',
    period: { start: '2026-12-01', end: '2026-12-14' },
    minimum: '10',
    total: '20',
    version: 1,
    interval_days: 7,
    intervals: 2,
  },
};

it('explains a missing campaign plan and links to the product planning step', () => {
  const missing = { ...context, progress_issue: 'no_approved_plan' } as const;
  render(
    <>
      <ForecastPeriodSource context={missing} busy={false} onSelect={vi.fn()} />
      <ForecastPlanProgress
        context={missing}
        projectId='project'
        productId='goat'
      />
    </>,
  );
  expect(
    screen.getByText(
      'На период цели нет подходящего утверждённого плана кампании.',
    ),
  ).toBeVisible();
  expect(screen.queryByRole('combobox')).toBeNull();
  expect(
    screen.getByRole('link', { name: /Открыть планы кампаний/ }),
  ).toHaveAttribute('href', '/gates/implementation#g4-product-paid-tools');
});

it('shows the remaining budget and estimated shortfall from the confirmed cost', () => {
  render(
    <ForecastPlanProgress
      projectId='project'
      productId='goat'
      context={{
        ...context,
        budget_pace: {
          spent: '2800',
          remaining: '900',
          measured_cost: '200',
          projected_shortfall: '300',
        },
        spend_complete_through: '2026-12-10',
      }}
    />,
  );

  expect(screen.getByText('Расчётная нехватка бюджета')).toBeVisible();
  expect(screen.getByText('900 ₽')).toBeVisible();
  expect(
    screen.getByText('300 ₽ при подтверждённой стоимости 200 ₽ за результат'),
  ).toBeVisible();
});
