import type { ProductPaidTools as PaidToolsData } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { act, render, waitFor, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { paidToolsQuery } from './paid-tools-query';
import { ProductPaidTools } from './product-paid-tools';

vi.mock('./rsya-groups', () => ({ RsyaGroupsStep: () => null }));
vi.mock('./rsya-launch', () => ({ RsyaLaunchStep: () => null }));
vi.mock('./master-card', () => ({
  MasterCard: () => <div>Мастер кампаний</div>,
}));

it('mirrors the current РСЯ card status only when it is the sole card in the row', async () => {
  const scope = { projectId: 'project', productId: 'product' };
  const query = paidToolsQuery(scope);
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  // The card bodies are stubbed, so the fixture only needs fields read by the row and its headers.
  const data = (status: PaidToolsData['rsya']['status'], showMaster: boolean) =>
    ({
      channels: [
        { key: 'direct-rsya', materials: '' },
        {
          key: 'direct-master',
          materials: '',
          status: showMaster ? null : 'not_needed',
        },
        { key: 'direct-search', materials: '', status: 'not_needed' },
        { key: 'vk-target', materials: '', status: 'not_needed' },
      ],
      rsya: {
        status,
        groups: [],
        ad_count: 0,
        launch: { count: { ready: 0, total: 0 } },
      },
    }) as unknown as PaidToolsData;
  client.setQueryData(query.queryKey, data('in_progress', false));
  const { container } = render(
    <QueryClientProvider client={client}>
      <ProductPaidTools {...scope} />
    </QueryClientProvider>,
  );
  const card = container.querySelector('#g4-product-direct-rsya')!;
  const cardSummary = within(card.querySelector('summary')!);
  const row = card.parentElement!.parentElement!;
  const rowSummary = within(row.querySelector('summary')!);
  expect(rowSummary.getByText('В работе')).toBeInTheDocument();
  expect(cardSummary.getByText('В работе')).toBeInTheDocument();

  act(() => client.setQueryData(query.queryKey, data('ready', false)));
  await waitFor(() =>
    expect(rowSummary.getByText('Готово')).toBeInTheDocument(),
  );
  expect(cardSummary.getByText('Готово')).toBeInTheDocument();

  act(() => client.setQueryData(query.queryKey, data('ready', true)));
  await within(row).findByText('Мастер кампаний');
  expect(
    rowSummary.queryByText(/Готово|В работе|Не начато/),
  ).not.toBeInTheDocument();
  expect(cardSummary.getByText('Готово')).toBeInTheDocument();
});
