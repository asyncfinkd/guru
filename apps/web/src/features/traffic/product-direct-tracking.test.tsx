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
