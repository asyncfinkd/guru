import type { Schemas } from '@guru/api-client';
import { render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { expect, it, vi } from 'vitest';

import { BaselineFacts } from './baseline-facts';

vi.mock('@tanstack/react-router', () => ({
  Link: ({
    children,
    params,
  }: {
    children: ReactNode;
    params: { gateSlug: string };
  }) => <a href={`/gates/${params.gateSlug}`}>{children}</a>,
}));

const period = { start: '2026-12-01', end: '2026-12-07' };

it.each([
  { tool: 'yandex_search', label: 'Поиск', cpl: '500' },
  { tool: 'yandex_rsya', label: 'РСЯ', cpl: '300' },
] as const)(
  'shows the scoped $label CPL and its source',
  ({ tool, label, cpl }) => {
    const fact: Schemas['ReportPageFact'] = {
      period,
      checked_at: '2026-12-09T14:00:00Z',
      complete_through: period.end,
      source_detail: 'Детальный отчёт',
      metrics: [],
      scope: {
        source: 'direct',
        source_id: 'registry-campaign',
        campaign_id: '45',
        page_key: 'product:goat',
        page_name: 'Коза',
        page_url: 'https://shop.example/simvol-2027-koza',
        product_id: 'goat',
        tool,
      },
    };
    render(
      <BaselineFacts
        projectId='project'
        baseline={{ period, status: 'comparable', cpl, facts: [fact] }}
      />,
    );
    expect(
      screen.getByText(`Исходный CPL · ${cpl} ₽ за подтверждённую заявку`),
    ).toBeVisible();
    expect(screen.getByText(fact.scope.page_url)).toBeVisible();
    expect(screen.getByText(new RegExp(`${label}.*№ 45`))).toBeVisible();
  },
);

it('opens the campaign plans when the scope needs confirmation', () => {
  render(
    <BaselineFacts
      projectId='project'
      baseline={{ period, status: 'paid_scope_unconfirmed', facts: [] }}
    />,
  );
  expect(
    screen.getByRole('link', { name: /Открыть планы кампаний/ }),
  ).toHaveAttribute('href', '/gates/implementation');
  expect(screen.queryByText(/Исходный CPL/)).toBeNull();
});
