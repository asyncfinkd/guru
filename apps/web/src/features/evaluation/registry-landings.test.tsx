import type { EvalRegistryRow, Schemas } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

import { businessPath } from './business-api';
import { businessFactHash } from './active-tool';
import { ConfirmedBusiness } from './confirmed-business';
import { RegistryLandings } from './registry-landings';

const { get, put } = vi.hoisted(() => ({ get: vi.fn(), put: vi.fn() }));

vi.mock('../../lib/api', () => ({
  api: { GET: get, PUT: put },
  catalogQuery: () => ({
    queryKey: ['catalog'],
    queryFn: async () => ({ products: [] }),
  }),
  errorMessage: () => 'Ошибка запроса',
}));

const campaign: EvalRegistryRow = {
  id: 'campaign',
  account_id: 'test-account',
  external_id: '78',
  name: 'Подарки',
  campaign_type: 'unified',
  conversion_definition: '',
  direct_placements: ['yandex_search'],
  ads: 1,
  groups: 1,
  landings: 0,
  phrases: 0,
  regions: [],
  source: 'Детальный отчёт',
};

const ok = (data: unknown) => ({
  response: new Response(null, { status: 200 }),
  data,
});

beforeEach(() => {
  get.mockReset();
  put.mockReset();
});
afterEach(() =>
  window.history.replaceState(null, '', window.location.pathname),
);

it.each([
  { productId: null, key: 'fixed:catalog', path: 'collections' },
  { productId: 'goat', key: 'product:goat', path: 'goat' },
])(
  'refreshes the business editor when landing $key is confirmed',
  async ({ productId, key, path }) => {
    const url = `https://shop.example/${path}`;
    const landing: Schemas['EvalCampaignLandings'] = {
      account_id: campaign.account_id,
      external_id: campaign.external_id,
      placement: 'yandex_search',
      pages: [{ key, url, product_id: productId, name: 'Страница кампании' }],
      results: [],
      targets: [
        {
          id: '52',
          group_id: '52',
          level: 'group',
          source_urls: [url],
          suggested_page: key,
        },
      ],
    };
    const period: Schemas['BusinessPeriod'] = {
      accepts_new: true,
      context: {
        account_id: campaign.account_id,
        attribution: 'last-significant',
        campaign: campaign.name,
        coverage: 'detailed',
        currency: 'RUB',
        external_campaign_id: campaign.external_id,
        page_url: url,
        period_end: '2026-12-13',
        period_start: '2026-12-07',
        product_id: productId,
        target: {
          campaign_id: 'campaign',
          page_key: key,
          placement: 'yandex_search',
          report_id: 'report',
        },
        time_zone: 'Europe/Moscow',
        vat: 'excluded',
      },
      metrics: { excluded_leads: 0, unverified_leads: 0 },
      sold_products: {},
      records: [],
    };
    const other: Schemas['BusinessPeriod'] = {
      ...period,
      context: {
        ...period.context,
        period_start: '2026-11-01',
        period_end: '2026-11-07',
        target: { ...period.context.target, report_id: 'other' },
      },
    };
    window.history.replaceState(
      null,
      '',
      `#${businessFactHash('yandex_search', productId, 'campaign', key, 'report')}`,
    );
    let confirmed = false;
    get.mockImplementation(async (endpoint: string) =>
      ok(
        endpoint === businessPath
          ? confirmed
            ? [other, period]
            : []
          : landing,
      ),
    );
    put.mockImplementation(async () => {
      confirmed = true;
      return ok(landing);
    });
    const client = new QueryClient({
      defaultOptions: { queries: { retry: false, staleTime: Infinity } },
    });
    render(
      <QueryClientProvider client={client}>
        <ConfirmedBusiness
          projectId='project'
          productId={productId}
          placement='yandex_search'
          editable
        />
        <RegistryLandings projectId='project' campaign={campaign} />
      </QueryClientProvider>,
    );

    expect(
      await screen.findByText(/Чтобы связать заявки, подтвердите/),
    ).toBeVisible();
    fireEvent.click(screen.getByText('Посадочные страницы'));
    fireEvent.click(
      await screen.findByRole('checkbox', {
        name: 'Все объявления объекта ведут на эту страницу',
      }),
    );
    fireEvent.click(
      screen.getByRole('button', { name: 'Подтвердить страницу' }),
    );

    expect(
      await screen.findByRole('combobox', {
        name: 'Кампания, посадочная страница и период заявок',
      }),
    ).toHaveTextContent(`${url} · 2026-12-07 — 2026-12-13`);
    expect(
      screen.getByRole('combobox', {
        name: 'Кампания, посадочная страница и период заявок',
      }),
    ).toHaveValue(['campaign', 'yandex_search', 'report', key].join(':'));

    expect(screen.queryByText(/Чтобы связать заявки, подтвердите/)).toBeNull();
    fireEvent.click(screen.getByText('Подтвердить заявку или операцию'));
    expect(
      screen.getByRole('textbox', { name: 'ID в источнике' }),
    ).toBeVisible();
  },
);
