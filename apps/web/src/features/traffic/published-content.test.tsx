import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { PublishedContent } from './published-content';

const { openTarget, get } = vi.hoisted(() => ({
  openTarget: vi.fn(),
  get: vi.fn(),
}));
vi.mock('../navigator/use-open-target', () => ({
  useOpenTarget: () => openTarget,
}));
vi.mock('../../lib/api', () => ({ api: { GET: get }, errorMessage: () => '' }));

it.each([undefined, 'goat', 'hat'])(
  'opens the exact reference with no confirmed fields (%s)',
  async (productId) => {
    get.mockResolvedValue({
      response: new Response(null, { status: 200 }),
      data: {
        url: 'https://example.test/collections',
        fields: [],
        latest: null,
      },
    });
    const client = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    });
    render(
      <QueryClientProvider client={client}>
        <PublishedContent projectId='project' productId={productId} />
      </QueryClientProvider>,
    );
    fireEvent.click(screen.getByText('Сверка страницы'));
    const button = await screen.findByRole('button', {
      name: 'Открыть источник в Gate 1 →',
    });
    expect(
      screen.getByRole('button', { name: 'Проверить сайт' }),
    ).toBeDisabled();
    fireEvent.click(button);
    await waitFor(() =>
      expect(openTarget).toHaveBeenLastCalledWith({
        page: { gate: 'analytics' },
        selector: productId
          ? '#product-card-block > details'
          : '#site-audit-catalog-hub > details',
        parent: productId ? '#product-card-block' : '#site-audit',
        productId,
      }),
    );
  },
);
