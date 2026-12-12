import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render, screen, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ApprovedComparisons } from './approved-comparison';

const { get } = vi.hoisted(() => ({ get: vi.fn() }));

vi.mock('../../lib/api', () => ({
  api: { GET: get },
  errorMessage: () => 'Ошибка',
}));

it("shows the linked page's click deviation and the reason conversion data cannot be compared", async () => {
  get.mockResolvedValue({
    response: new Response(null, { status: 200 }),
    data: [
      {
        campaign_id: 'campaign',
        campaign_name: 'Коза',
        account_id: 'test',
        external_id: '71',
        product_id: 'product',
        landing_url: 'https://shop.example/koza',
        period_start: '2026-11-01',
        period_end: '2026-11-07',
        currency: 'RUB',
        linked_version_id: 'version',
        versions: [{ id: 'version', approved_at: '2026-10-30T12:00:00Z' }],
        metrics: [
          {
            metric: 'clicks',
            plan: '100',
            fact: '80',
            absolute: '-20',
            relative: '-0.2',
          },
          { metric: 'conversions', plan: '5', fact: '3', reason: 'goal' },
        ],
      },
    ],
  });
  const client = new QueryClient();
  render(
    <QueryClientProvider client={client}>
      <ApprovedComparisons
        projectId='project'
        productId='product'
        placement='yandex_search'
        reportId='report'
      />
    </QueryClientProvider>,
  );

  const clicks = await screen.findByRole('row', { name: /Клики/ });
  expect(
    within(clicks)
      .getAllByRole('cell')
      .map((cell) => cell.textContent),
  ).toEqual(['100', '80', '-20 (-20 %)']);
  expect(
    screen.getByText('Отчёт не подтверждает выбранную цель Метрики'),
  ).toBeVisible();
  expect(
    screen.getByRole('combobox', { name: 'Утверждённая версия Gate 3' }),
  ).toHaveValue('version');
});
