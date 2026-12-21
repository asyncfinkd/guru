import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen } from '@testing-library/react';
import type { MouseEventHandler, ReactNode } from 'react';
import { expect, it, vi } from 'vitest';

import { EcommerceEvidence } from './ecommerce-evidence';

const { openTarget } = vi.hoisted(() => ({ openTarget: vi.fn() }));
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
