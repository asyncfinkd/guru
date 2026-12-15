import type { ProductSelection } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { productSelectionQuery } from './api';
import {
  useSaveProductSelection,
  useSelectedProduct,
} from './product-selection';

const { put } = vi.hoisted(() => ({ put: vi.fn() }));

vi.mock('./api', async (importOriginal) => {
  const original = await importOriginal<typeof import('./api')>();
  return { ...original, api: { PUT: put } };
});

const projectId = 'project';

function Picker({ choice }: { choice: string }) {
  const selection = useSelectedProduct(projectId);
  const save = useSaveProductSelection(projectId);
  return (
    <>
      <output>{selection.data?.product_id}</output>
      <button onClick={() => save.mutate({ product_id: choice })}>
        Select {choice}
      </button>
    </>
  );
}

function pendingResponse(productId: string) {
  let finish!: () => void;
  const promise = new Promise<{ data: ProductSelection; response: Response }>(
    (resolve) => {
      finish = () =>
        resolve({ data: { product_id: productId }, response: new Response() });
    },
  );
  return { promise, finish };
}

it('keeps the latest choice visible while an earlier save from another picker finishes', async () => {
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  const { queryKey } = productSelectionQuery(projectId);
  client.setQueryData(queryKey, { product_id: 'A' });
  const first = pendingResponse('B');
  const second = pendingResponse('C');
  put.mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise);

  const picker = (choice: string) => (
    <QueryClientProvider client={client}>
      <Picker key={choice} choice={choice} />
    </QueryClientProvider>
  );

  const { rerender } = render(picker('B'));
  expect(screen.getByRole('status')).toHaveTextContent('A');
  fireEvent.click(screen.getByRole('button', { name: 'Select B' }));
  await waitFor(() => expect(put).toHaveBeenCalledTimes(1));

  rerender(picker('C'));
  expect(screen.getByRole('status')).toHaveTextContent('B');
  fireEvent.click(screen.getByRole('button', { name: 'Select C' }));
  await waitFor(() =>
    expect(screen.getByRole('status')).toHaveTextContent('C'),
  );
  expect(put).toHaveBeenCalledTimes(1);

  first.finish();
  await waitFor(() => expect(put).toHaveBeenCalledTimes(2));
  expect(put.mock.calls.map(([, options]) => options.body.product_id)).toEqual([
    'B',
    'C',
  ]);
  expect(client.getQueryData(queryKey)).toEqual({ product_id: 'B' });
  expect(screen.getByRole('status')).toHaveTextContent('C');

  second.finish();
  await waitFor(() =>
    expect(client.getQueryData(queryKey)).toEqual({ product_id: 'C' }),
  );
  expect(screen.getByRole('status')).toHaveTextContent('C');
});
