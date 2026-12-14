import type { ProductPaidTools, Schemas } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { act, render, screen, within } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';

import type { DirectLaunchScope } from './direct-launch-status-model';
import { DirectStrategySummary } from './direct-strategy-summary';
import type { SearchMutations } from './paid-tools-query';
import { SearchLaunchStep } from './search-launch';

const { get } = vi.hoisted(() => ({ get: vi.fn() }));

vi.mock('../../lib/api', () => ({
  api: { GET: get },
  errorMessage: () => 'Ошибка запроса',
}));
vi.mock('./direct-product-gallery', () => ({
  DirectGalleryPlacements: () => null,
}));

const current: Schemas['DirectLaunchView'] = {
  status: 'available',
  campaigns: [
    {
      id: '18',
      name: 'Подарки',
      state: 'on',
      stale: false,
      checked_at: '2026-12-13T10:00:00Z',
      budget_comparison: { status: 'matches' },
    },
  ],
};

beforeEach(() => {
  get.mockReset();
  get.mockResolvedValue({ response: new Response(), data: current });
});

it.each<DirectLaunchScope>([
  { projectId: 'company', group: 'group', placement: 'search' },
  { projectId: 'company', group: 'group', placement: 'rsya' },
  { projectId: 'product', productId: 'goat', placement: 'search' },
  { projectId: 'product', productId: 'goat', placement: 'rsya' },
])(
  'marks the $projectId $placement comparison stale until a successful check',
  async (scope) => {
    const client = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    });
    render(
      <QueryClientProvider client={client}>
        <DirectStrategySummary scope={scope} />
      </QueryClientProvider>,
    );

    const matched = 'Лимит совпадает с утверждённым бюджетом.';
    const checkDate = /Яндекс Директ · Проверено/;
    expect(await screen.findByText(matched)).toBeVisible();
    const savedDate = screen.getByText(checkDate).textContent;

    get.mockRejectedValueOnce(new TypeError('Network request failed'));
    await act(() => client.refetchQueries());

    expect(await screen.findByText('Ошибка запроса')).toBeVisible();
    expect(screen.getByText(checkDate)).toHaveTextContent(savedDate!);
    expect(screen.getByText(checkDate)).toHaveTextContent(
      'Последнее обновление не подтвердило актуальность настроек.',
    );
    expect(
      screen.getByText('Обновите Директ, чтобы сверить лимит.'),
    ).toBeVisible();
    expect(screen.queryByText(matched)).toBeNull();

    await act(() => client.refetchQueries());
    expect(await screen.findByText(matched)).toBeVisible();
    expect(screen.getByText(checkDate)).toHaveTextContent(savedDate!);
    expect(
      screen.queryByText('Обновите Директ, чтобы сверить лимит.'),
    ).toBeNull();
  },
);

it('labels the Search recommendation separately from unknown live settings', async () => {
  const client = new QueryClient();
  const data = {
    search: {
      jtbd: [],
      summary: { groups: 0, ads_ready: 0, callouts_ready: 0 },
      metrics: { scenarios: [] },
      launch: {
        checks: [],
        count: { weekly_ready: false },
        target_cpa: {},
        groups: [],
        groups_total: 0,
        groups_fixed: 0,
        groups_editing: 0,
        fixed_duplicates: 0,
        campaign_name: 'Подарки',
        landing_url: 'https://example.com/goat',
        utm_template: '',
        recommended_utm: '',
      },
    },
  } as unknown as ProductPaidTools;

  render(
    <QueryClientProvider client={client}>
      <SearchLaunchStep
        data={data}
        scope={{ projectId: 'product', productId: 'goat' }}
        mutations={{} as SearchMutations}
      />
    </QueryClientProvider>,
  );
  const recommendation = screen.getByRole('heading', {
    name: 'Рекомендация GURU',
  });
  expect(
    within(recommendation.parentElement!).getByText(
      /Стратегия - Максимум конверсий/,
    ),
  ).toBeVisible();
  const live = screen.getByRole('heading', {
    name: 'Действующие настройки Директа',
  });
  expect(
    await within(live.parentElement!).findByText(/Стратегия неизвестна/),
  ).toBeVisible();
});
