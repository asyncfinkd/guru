import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { LifecycleResearchBlock, LifecycleSummary } from './customer-lifecycle';
import { lifecycleQuery } from './customer-lifecycle-query';

const { put } = vi.hoisted(() => ({ put: vi.fn() }));
vi.mock('../../lib/api', () => ({
  api: { PUT: put },
  errorMessage: () => 'Ошибка',
}));
const scope = { projectId: 'company', productId: 'goat' };
const view = {
  entries: [],
  segments: [{ id: 'segment', name: 'Сегмент', behavior: 'Сезонные покупки' }],
  jobs: [],
};
function client() {
  const query = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity, retry: false } },
  });
  query.setQueryData(lifecycleQuery(scope).queryKey, view);
  return query;
}

it('keeps absent linked customer facts unknown', () => {
  render(
    <QueryClientProvider client={client()}>
      <LifecycleSummary {...scope} />
    </QueryClientProvider>,
  );
  expect(screen.getByText('Нет подтверждённых данных')).toBeInTheDocument();
});

it('saves sourced research to the selected scope and does not invent timing', async () => {
  put.mockResolvedValue({
    response: new Response(null, { status: 200 }),
    data: view,
  });
  render(
    <QueryClientProvider client={client()}>
      <LifecycleResearchBlock {...scope} />
    </QueryClientProvider>,
  );
  fireEvent.click(screen.getByText('Добавить исследование'));
  fireEvent.change(screen.getByLabelText('Триггер'), {
    target: { value: 'Праздник' },
  });
  fireEvent.change(screen.getAllByLabelText('Источник')[0]!, {
    target: { value: 'Интервью' },
  });
  fireEvent.change(screen.getAllByLabelText('Дата источника')[0]!, {
    target: { value: '2026-01-01' },
  });
  fireEvent.change(screen.getByLabelText('Начало когорты'), {
    target: { value: '2026-01-01' },
  });
  fireEvent.change(screen.getByLabelText('Конец когорты'), {
    target: { value: '2026-01-10' },
  });
  fireEvent.change(screen.getByLabelText('Горизонт наблюдения, дней'), {
    target: { value: '90' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Сохранить' }));
  await waitFor(() =>
    expect(put).toHaveBeenCalledWith(
      '/api/projects/{id}/customer-lifecycle',
      expect.objectContaining({
        params: {
          path: { id: 'company' },
          query: { product_id: 'goat' },
          header: { 'If-Match': '0' },
        },
        body: expect.objectContaining({
          segment_id: 'segment',
          trigger: 'Праздник',
          source: 'Интервью',
          need_to_purchase: null,
          contact_to_purchase: null,
          forecast: null,
        }),
      }),
    ),
  );
});

it('shows each timing bucket as count and share of the confirmed sample', () => {
  const query = client();
  const empty = {
    p50_days: null,
    p75_days: null,
    sample_size: 0,
    same_day: 0,
    days_1_to_3: 0,
    days_4_to_7: 0,
    days_8_to_30: 0,
    over_30: 0,
  };
  const distribution = {
    p50_days: '3',
    p75_days: null,
    sample_size: 5,
    same_day: 1,
    days_1_to_3: 2,
    days_4_to_7: 1,
    days_8_to_30: 1,
    over_30: 0,
  };
  query.setQueryData(lifecycleQuery(scope).queryKey, {
    ...view,
    entries: [
      {
        research: {
          segment_id: 'segment',
          jtbd_id: null,
          source: 'Confirmed data',
          source_date: '2026-01-01',
          kind: 'order_history',
          confidence: 'high',
          actions: [],
          accelerators: '',
          barriers: '',
          cohort_start: '2026-01-01',
          cohort_end: '2026-01-10',
          horizon_days: 90,
          season_or_deadline: '',
          trigger: 'Holiday',
        },
        version: 1,
        measurements: [
          {
            channel: 'yandex_search',
            cohort_start: '2026-01-01',
            cohort_end: '2026-01-10',
            linked_customers: 5,
            pending_customers: 0,
            incomplete_customers: 0,
            first_contact_to_lead: empty,
            first_contact_to_order: empty,
            first_contact_to_payment: distribution,
            first_to_repeat: empty,
            repeat_customers: 0,
            segment_id: 'segment',
            observed_customers: 5,
            horizon_days: 90,
            source_labels: ['Confirmed data'],
          },
        ],
        forecast: null,
      },
    ],
  });
  render(
    <QueryClientProvider client={query}>
      <LifecycleSummary {...scope} stage='act' />
    </QueryClientProvider>,
  );
  expect(screen.getByText(/P50 3.*N=5/)).toBeInTheDocument();
  expect(
    screen.getByText(/0: 1 \(20\s*%\).*1–3: 2 \(40\s*%\).*31\+: 0 \(0\s*%\)/),
  ).toBeInTheDocument();
  expect(
    screen.getByText(
      /0: Нет подтверждённых данных.*31\+: Нет подтверждённых данных/,
    ),
  ).toBeInTheDocument();
});
