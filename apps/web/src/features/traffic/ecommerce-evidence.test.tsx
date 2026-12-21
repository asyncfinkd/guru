import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import type { MouseEventHandler, ReactNode } from 'react';
import { expect, it, vi } from 'vitest';

import {
  EcommerceEvidence,
  EcommerceItemConfirmation,
} from './ecommerce-evidence';

const { openTarget, post, put } = vi.hoisted(() => ({
  openTarget: vi.fn(),
  post: vi.fn(),
  put: vi.fn(),
}));
vi.mock('../../lib/api', async (original) => ({
  ...(await original<typeof import('../../lib/api')>()),
  api: { GET: vi.fn(), POST: post, PUT: put },
}));
vi.mock('../navigator/use-open-target', () => ({
  useOpenTarget: () => openTarget,
}));
vi.mock('@tanstack/react-router', () => ({
  Link: ({
    children,
    onClick,
    hash,
  }: {
    children: ReactNode;
    onClick: MouseEventHandler;
    hash: string;
  }) => (
    <a href={`#${hash}`} onClick={onClick}>
      {children}
    </a>
  ),
}));

it('opens the conversion step for the product selected in the source gate', () => {
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  for (const productId of ['goat', 'hat']) {
    client.setQueryData(['project', 'project', 'ecommerce-item', productId], {
      counter_id: '123',
      item_id: null,
    });
  }
  const view = (productId: string) => (
    <QueryClientProvider client={client}>
      <EcommerceEvidence scope={{ projectId: 'project', productId }} />
    </QueryClientProvider>
  );
  const { rerender } = render(view('goat'));
  const click = () => {
    const link = screen.getByRole('link', {
      name: 'Сверить ID товара в Gate 2 →',
    });
    expect(link).toHaveAttribute(
      'href',
      '#g2-product-yandex-metrika-conversion',
    );
    fireEvent.click(link);
  };
  click();
  rerender(view('hat'));
  click();
  expect(openTarget.mock.calls).toEqual(
    ['goat', 'hat'].map((productId) => [
      {
        page: { gate: 'traffic-readiness' },
        selector: '#g2-product-yandex-metrika-conversion',
        hash: 'g2-product-yandex-metrika-conversion',
        productId,
      },
    ]),
  );
});

it('confirms only the selected source-backed aliases of the current product', async () => {
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  const scope = { projectId: 'project', productId: 'goat' };
  const key = ['project', 'project', 'ecommerce-item', 'goat'];
  client.setQueryData(key, {
    counter_id: '123',
    item_id: null,
    confirmed_at: null,
    items: [],
  });
  post.mockResolvedValue({
    response: new Response(),
    data: {
      counter_id: '123',
      host: 'shop.example',
      start: '2026-09-22',
      end: '2026-12-21',
      candidates: [
        { item_id: '101', observed: true, names: ['Коза'] },
        { item_id: 'Коза «тест»', observed: true, names: ['Коза вариант'] },
        { item_id: 'not-observed', observed: false, names: [] },
      ],
    },
  });
  put.mockResolvedValue({
    response: new Response(),
    data: {
      counter_id: '123',
      item_id: '101',
      confirmed_at: '2026-12-21T00:00:00Z',
      items: [
        {
          item_id: '101',
          confirmed_at: '2026-12-21T00:00:00Z',
          source_start: '2026-09-22',
          source_end: '2026-12-21',
          source_host: 'shop.example',
          observed_names: ['Коза'],
          current: true,
        },
      ],
    },
  });
  render(
    <QueryClientProvider client={client}>
      <EcommerceItemConfirmation scope={scope} disabled={false} />
    </QueryClientProvider>,
  );
  fireEvent.change(screen.getByLabelText(/ID из Ecommerce/), {
    target: { value: '101\nКоза «тест»\nnot-observed' },
  });
  fireEvent.change(screen.getByLabelText('Период источника с'), {
    target: { value: '2026-09-22' },
  });
  fireEvent.change(screen.getByLabelText('Период источника по'), {
    target: { value: '2026-12-21' },
  });
  fireEvent.click(
    screen.getByRole('button', { name: 'Проверить ID по данным Метрики' }),
  );
  expect(
    await screen.findByRole('checkbox', { name: /not-observed/ }),
  ).toBeDisabled();
  expect(
    screen.getByRole('checkbox', { name: /Коза «тест»/ }),
  ).not.toBeChecked();
  fireEvent.click(screen.getByRole('checkbox', { name: /101/ }));
  fireEvent.click(
    screen.getByRole('button', { name: 'Подтвердить выбранные привязки' }),
  );
  await waitFor(() =>
    expect(put).toHaveBeenCalledExactlyOnceWith(
      '/api/projects/{id}/products/{product_id}/metrika/ecommerce-item',
      {
        params: { path: { id: 'project', product_id: 'goat' } },
        body: {
          counter_id: '123',
          expected_host: 'shop.example',
          confirm_items: {
            item_ids: ['101'],
            start: '2026-09-22',
            end: '2026-12-21',
          },
        },
      },
    ),
  );
  expect(
    await screen.findByText(/Названия в отчёте: Коза/),
  ).toBeInTheDocument();
});
