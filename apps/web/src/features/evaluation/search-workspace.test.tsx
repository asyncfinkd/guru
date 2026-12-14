import type { EvalSearchPanel, EvaluationDataView } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen, within } from '@testing-library/react';
import { expect, it } from 'vitest';

import { evaluationDataQuery } from './import-api';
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
