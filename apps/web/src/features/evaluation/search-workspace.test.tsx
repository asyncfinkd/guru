import type {
  EvalSearchPanel,
  EvaluationDataView,
  Schemas,
} from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { act, fireEvent, render, screen, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { businessQuery } from './business-api';
import { evaluationDataQuery } from './import-api';
import { searchReportQuery } from './plan-api';
import { SearchWorkspace } from './search-workspace';

it('shows partial API facts in Search analysis without asking for an XLSX or showing a deviation', () => {
  const panel = (
    kind: EvalSearchPanel['kind'],
    clicks: string,
  ): EvalSearchPanel => {
    const item = {
      id: kind,
      file_name: 'API Директа',
      created_at: '2026-12-12T10:00:00Z',
      campaign_id: '71',
      campaign_name: 'Коза',
      account_id: 'cabinet',
      registry_campaign_id: 'campaign',
      period_start: '2026-12-08',
      period_end: '2026-12-11',
      requested_period_end: '2026-12-14',
      from_api: true,
      superseded: false,
    };
    return {
      kind,
      imports: [item],
      current: {
        import: item,
        columns: [],
        rows: [],
        rows_without_query: 0,
        levels: [
          {
            group: null,
            total_used: false,
            detail: {},
            delta: {},
            metrics: { clicks },
            trend_reason: 'not_confirmed',
            trend: [],
          },
        ],
      },
    };
  };
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  client.setQueryData(evaluationDataQuery('project', null).queryKey, {
    search: [panel('queries', '50'), panel('search', '80')],
  } as EvaluationDataView);

  const { container } = render(
    <QueryClientProvider client={client}>
      <SearchWorkspace projectId='project' productId={null} />
    </QueryClientProvider>,
  );
  for (const [kind, clicks] of [
    ['queries', '50'],
    ['search', '80'],
  ] as const) {
    const tool = container.querySelector<HTMLElement>(
      `[data-search-panel="${kind}"]`,
    )!;
    const analysis = within(tool)
      .getByText('Результаты анализа')
      .closest('details')!;
    fireEvent.click(within(analysis).getByText('Результаты анализа'));
    expect(within(analysis).getByText(clicks)).toBeInTheDocument();
    expect(
      within(analysis).getByText(/08\.12\.2026 — 11\.12\.2026.*14\.12\.2026/),
    ).toBeInTheDocument();
    expect(analysis.querySelector('[data-approved-comparisons]')).toBeNull();
  }
  expect(screen.queryByText('Отчёт не загружен')).not.toBeInTheDocument();
});

it('distinguishes confirmed zero Product Gallery impressions from missing slot evidence', () => {
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  const observation = {
    campaign_id: 'known',
    campaign: 'Коза',
    external_id: '71',
    currency: 'RUB',
    period_start: '2026-12-08',
    period_end: '2026-12-11',
    metrics: { impressions: '100' },
    conversion_definition: '',
    finance: {},
    kind: 'paid',
    rows: [],
    source: 'Директ',
    time_zone: 'Europe/Moscow',
  };
  const tool = { loaded: true, imports: [], totals: [] };
  const data = {
    tools: [
      {
        ...tool,
        tool: 'yandex_search',
        observations: [
          {
            ...observation,
            direct_gallery: { impressions: 0, clicks: 0, spend: '0' },
          },
          {
            ...observation,
            campaign_id: 'unknown',
            external_id: '73',
            campaign: 'Каталог',
          },
        ],
      },
      {
        ...tool,
        tool: 'yandex_rsya',
        observations: [{ ...observation, campaign: 'Другая площадка' }],
      },
    ],
  } satisfies Pick<EvaluationDataView, 'tools'>;
  client.setQueryData(
    evaluationDataQuery('project', null).queryKey,
    data as unknown as EvaluationDataView,
  );

  render(
    <QueryClientProvider client={client}>
      <SearchWorkspace projectId='project' productId={null} />
    </QueryClientProvider>,
  );
  const summary = screen.getByText('Фактические результаты · Товарная галерея');
  fireEvent.click(summary);
  const details = within(summary.closest('details')!);
  expect(details.getByText(/Показы 0 · клики 0/)).toBeVisible();
  expect(details.getByText(/Статистика галереи недоступна/)).toBeVisible();
  expect(details.queryByText(/Другая площадка/)).not.toBeInTheDocument();
});

it('keeps Search business and finance on the selected registry campaign, protecting unsaved edits', async () => {
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity, retry: false } },
  });
  const panel = (kind: EvalSearchPanel['kind']): EvalSearchPanel => {
    const item = (campaign: string) => ({
      id: `${kind}-${campaign}`,
      file_name: 'API Директа',
      created_at: '2026-12-12T10:00:00Z',
      campaign_id: '71',
      campaign_name: 'Коза',
      account_id: `cabinet-${campaign}`,
      registry_campaign_id: campaign,
      period_start: '2026-12-08',
      period_end: '2026-12-11',
      from_api: true,
      superseded: false,
    });
    const current = (campaign: string) => ({
      import: item(campaign),
      columns: [],
      rows: [],
      rows_without_query: 0,
      levels: [],
    });
    for (const campaign of ['a', 'b', 'missing']) {
      client.setQueryData(
        searchReportQuery('project', 'service', item(campaign).id, campaign)
          .queryKey,
        current(campaign),
      );
    }
    return {
      kind,
      imports: ['a', 'b', 'missing'].map(item),
      current: current('a'),
    };
  };
  client.setQueryData(evaluationDataQuery('project', 'service').queryKey, {
    search: [panel('queries'), panel('search')],
  } as EvaluationDataView);
  const period = (
    campaign: string,
    spend: string,
    qualified: number,
  ): Schemas['BusinessPeriod'] => ({
    accepts_new: true,
    context: {
      account_id: `cabinet-${campaign}`,
      campaign: 'Коза',
      attribution: 'last-significant',
      coverage: 'detailed',
      currency: 'RUB',
      external_campaign_id: '71',
      page_url: 'https://shop.example/service',
      period_start: '2026-12-08',
      period_end: '2026-12-11',
      product_id: 'service',
      time_zone: 'Europe/Moscow',
      vat: 'excluded',
      target: {
        campaign_id: campaign,
        placement: 'yandex_search',
        page_key: 'product:service',
        report_id: `business-${campaign}`,
      },
    },
    metrics: {
      excluded_leads: 0,
      unverified_leads: 0,
      qualified_leads: qualified,
    },
    spend,
    sold_products: {},
    records: [],
  });
  const periods = [period('a', '125', 1), period('b', '375', 3)];
  const query = businessQuery('project', 'service', true);
  client.setQueryData(query.queryKey, periods);
  render(
    <QueryClientProvider client={client}>
      <SearchWorkspace projectId='project' productId='service' />
    </QueryClientProvider>,
  );
  const campaign = screen.getByRole('combobox', {
    name: 'Кампания из API Директа',
  });
  const business = screen.getByText('Связка с бизнесом').closest('details')!;
  const finance = screen.getByText('Финансовая оценка').closest('details')!;
  fireEvent.click(within(business).getByText('Связка с бизнесом'));
  fireEvent.click(within(finance).getByText('Финансовая оценка'));
  const selectedReport = (section: HTMLElement) =>
    section
      .querySelector('[data-business-report-id]')
      ?.getAttribute('data-business-report-id');
  expect(selectedReport(business)).toBe('business-a');
  expect(selectedReport(finance)).toBe('business-a');
  expect(within(finance).getByText(/125.*RUB/)).toBeVisible();
  expect(within(finance).queryByRole('combobox')).toBeNull();

  fireEvent.click(
    within(business).getByText('Подтвердить заявку или операцию'),
  );
  const draft = within(business).getByRole('textbox', {
    name: 'ID в источнике',
  });
  fireEvent.change(draft, { target: { value: 'draft-1' } });
  const confirm = vi.spyOn(window, 'confirm').mockReturnValue(false);
  try {
    fireEvent.change(campaign, { target: { value: 'b' } });
    expect(confirm).toHaveBeenCalled();
    expect(campaign).toHaveValue('a');
    expect(draft).toHaveValue('draft-1');
    confirm.mockReturnValue(true);
    fireEvent.change(campaign, { target: { value: 'b' } });
    expect(selectedReport(business)).toBe('business-b');
    expect(selectedReport(finance)).toBe('business-b');
    expect(within(finance).getByText(/375.*RUB/)).toBeVisible();
    expect(within(finance).queryByText(/125.*RUB/)).toBeNull();
    // A refetch of the full business list must not switch the selected campaign.
    act(() =>
      client.setQueryData(query.queryKey, [
        period('a', '999', 9),
        period('b', '375', 3),
      ]),
    );
    expect(selectedReport(business)).toBe('business-b');
    expect(selectedReport(finance)).toBe('business-b');
    expect(within(finance).queryByText(/999.*RUB/)).toBeNull();
    fireEvent.change(campaign, { target: { value: 'missing' } });
    expect(selectedReport(business)).toBeUndefined();
    expect(selectedReport(finance)).toBeUndefined();
    expect(within(finance).queryByText(/375.*RUB/)).toBeNull();
    expect(
      within(business).queryByRole('textbox', { name: 'ID в источнике' }),
    ).toBeNull();
  } finally {
    confirm.mockRestore();
  }
});
