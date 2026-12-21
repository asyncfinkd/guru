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
