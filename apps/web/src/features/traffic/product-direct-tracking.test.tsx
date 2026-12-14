import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ProductDirectTracking } from './product-direct-tracking';

const { get } = vi.hoisted(() => ({ get: vi.fn() }));
vi.mock('../../lib/api', () => ({
  api: { GET: get },
  errorMessage: () => 'Ошибка',
}));

it('shows verified values independently and suggests manual verification for an unreadable goal', async () => {
  get.mockResolvedValue({
    response: new Response(null, { status: 200 }),
    data: {
      state: 'checked',
      campaigns: [
        {
          campaign_id: '72',
          counter: { state: 'match', expected: '125', actual: ['125'] },
          goal: { state: 'manual', expected: '10', actual: null },
        },
      ],
      skipped: 1,
      omissions: [{ campaign_id: '73', reason: 'missing_from_passport' }],
    },
  });
  render(
    <QueryClientProvider client={new QueryClient()}>
      <ProductDirectTracking
        projectId='project'
        productId='product'
        contextKey='example'
        disabled={false}
      />
    </QueryClientProvider>,
  );
  fireEvent.click(screen.getByRole('button', { name: /Сверить счётчик/ }));
  expect(await screen.findByText('Кампания № 72')).toBeVisible();
  expect(screen.getByText(/Кампания № 73.*отсутствует/)).toBeVisible();
  expect(screen.getByRole('link', { name: /Найти кампании/ })).toHaveAttribute(
    'href',
    '/projects/project/passport',
  );
  expect(screen.getByText('Совпадает').parentElement).toHaveTextContent(
    'В GURU: 125 · В Директе: 125',
  );
  expect(screen.getByText('Сверьте вручную').parentElement).toHaveTextContent(
    'В GURU: 10 · В Директе: нет однозначного значения',
  );
});

it('restores a company campaign comparison in a fresh launch tab without a manual check', async () => {
  get.mockReset();
  get.mockResolvedValue({
    response: new Response(null, { status: 200 }),
    data: {
      state: 'checked',
      campaigns: [
        {
          campaign_id: '71',
          counter: { state: 'match', expected: '125', actual: ['125'] },
          goal: { state: 'match', expected: '10', actual: ['10'] },
        },
        {
          campaign_id: '72',
          counter: { state: 'match', expected: '125', actual: ['125'] },
          goal: { state: 'mismatch', expected: '10', actual: ['11'] },
        },
      ],
      skipped: 0,
      omissions: [],
    },
  });
  const client = new QueryClient();
  const launch = () => (
    <QueryClientProvider client={client}>
      <ProductDirectTracking
        projectId='project'
        companyPageKey='fixed:catalog'
        contextKey='catalog-counter-goal'
        disabled
        readOnly
      />
    </QueryClientProvider>
  );

  const first = render(launch());
  expect(await screen.findByText('Кампания № 71')).toBeVisible();
  expect(screen.getByText('Кампания № 72')).toBeVisible();
  expect(
    screen.queryByRole('button', { name: /Сверить счётчик/ }),
  ).not.toBeInTheDocument();
  expect(get).toHaveBeenCalledExactlyOnceWith(
    '/api/projects/{id}/traffic-readiness/company-direct-pages/tracking',
    expect.objectContaining({
      params: { path: { id: 'project' }, query: { page_key: 'fixed:catalog' } },
    }),
  );
  first.unmount();

  get.mockResolvedValueOnce({
    response: new Response(null, { status: 200 }),
    data: { state: 'no_campaign', campaigns: [], skipped: 0, omissions: [] },
  });
  render(launch());
  expect(screen.queryByText('Кампания № 71')).not.toBeInTheDocument();
  expect(await screen.findByRole('status')).toBeVisible();
  expect(get).toHaveBeenCalledTimes(2);
});
