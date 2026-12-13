import type { ProductPaidTools as PaidToolsData } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  act,
  fireEvent,
  render,
  waitFor,
  within,
} from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { paidToolsQuery } from './paid-tools-query';
import { ProductPaidTools } from './product-paid-tools';

vi.mock('./rsya-groups', () => ({ RsyaGroupsStep: () => null }));
vi.mock('./rsya-launch', () => ({ RsyaLaunchStep: () => null }));
vi.mock('./master-card', () => ({
  MasterCard: ({ defaultOpen }: { defaultOpen: boolean }) => (
    <details open={defaultOpen}>
      <summary>Мастер кампаний</summary>
    </details>
  ),
}));
vi.mock('./search-groups', () => ({ SearchGroupsStep: () => null }));
vi.mock('./search-launch', () => ({
  SearchLaunchStep: () => null,
  SearchPlanStep: () => null,
}));
vi.mock('./vk-row', () => ({
  VkRow: () => (
    <details>
      <summary>VK Реклама</summary>
    </details>
  ),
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
        groups: [{ id: 'saved-group' }],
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

  const rowHeader = row.querySelector('summary')!;
  const cardHeader = card.querySelector('summary')!;
  expect(card).not.toHaveAttribute('open');
  fireEvent.click(rowHeader);
  await waitFor(() => expect(card).toHaveAttribute('open'));

  fireEvent.click(cardHeader);
  await waitFor(() => expect(card).not.toHaveAttribute('open'));
  expect(row).toHaveAttribute('open');

  fireEvent.click(rowHeader);
  await waitFor(() => expect(row).not.toHaveAttribute('open'));

  act(() => client.setQueryData(query.queryKey, data('ready', false)));
  await waitFor(() =>
    expect(rowSummary.getByText('Готово')).toBeInTheDocument(),
  );
  expect(cardSummary.getByText('Готово')).toBeInTheDocument();

  act(() => client.setQueryData(query.queryKey, data('ready', true)));
  const master = await within(row).findByText('Мастер кампаний');
  fireEvent.click(rowHeader);
  await waitFor(() => expect(row).toHaveAttribute('open'));
  expect(card).not.toHaveAttribute('open');
  expect(master.parentElement).not.toHaveAttribute('open');
  expect(
    rowSummary.queryByText(/Готово|В работе|Не начато/),
  ).not.toBeInTheDocument();
  expect(cardSummary.getByText('Готово')).toBeInTheDocument();
});

it('puts Search before РСЯ while preserving the VK slot, the card anchors and disclosure state', async () => {
  const scope = { projectId: 'project', productId: 'goat' };
  const other = { ...scope, productId: 'fir' };
  const query = paidToolsQuery(scope);
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  const data = (hide: 'direct-rsya' | 'direct-search' | 'vk-target' | null) =>
    ({
      channels: [
        'direct-rsya',
        'direct-master',
        'vk-target',
        'direct-search',
      ].map((key) => ({
        key,
        materials: key === 'direct-search' ? 'Материалы Поиска' : '',
        status: key === hide || key === 'direct-master' ? 'not_needed' : null,
      })),
      rsya: {
        status: 'in_progress',
        groups: [],
        ad_count: 0,
        launch: { count: { ready: 0, total: 0 } },
      },
      search: {
        status: 'not_started',
        segments: [{ id: 'segment', name: 'Покупатели' }],
        targeting: [],
        jtbd: [],
        launch: { count: { ready: 0, total: 0 } },
        plan: { period: {}, approved: false },
      },
    }) as unknown as PaidToolsData;
  client.setQueryData(query.queryKey, data(null));
  client.setQueryData(paidToolsQuery(other).queryKey, data(null));
  const card = (product: typeof scope) => (
    <QueryClientProvider client={client}>
      <ProductPaidTools {...product} />
    </QueryClientProvider>
  );
  const { container, rerender } = render(card(scope));
  const tools = container.querySelector('#g4-product-paid-tools')!;
  const rowLabels = () =>
    Array.from(
      tools.querySelectorAll(':scope > div > details > summary'),
      (s) => s.textContent,
    );
  const expectedOrder = [
    expect.stringContaining('Поиск'),
    'VK Реклама',
    expect.stringContaining('РСЯ'),
  ];
  expect(rowLabels()).toEqual(expectedOrder);

  const search = tools.querySelector<HTMLDetailsElement>(
    '#g4-product-direct-search',
  )!;
  const rsya = tools.querySelector<HTMLDetailsElement>(
    '#g4-product-direct-rsya',
  )!;
  expect(
    within(search.querySelector('summary')!).getByText('Не начато'),
  ).toBeInTheDocument();
  expect(
    within(search.querySelector('summary')!).getByText(/Материалы Поиска/),
  ).toBeInTheDocument();
  expect(
    within(rsya.querySelector('summary')!).getByText('В работе'),
  ).toBeInTheDocument();
  search.open = true;

  act(() => client.setQueryData(query.queryKey, data('direct-rsya')));
  await waitFor(() =>
    expect(rowLabels()).toEqual(['VK Реклама', expectedOrder[0]]),
  );
  expect(tools.querySelector('#g4-product-direct-search')).toHaveAttribute(
    'open',
  );

  act(() => client.setQueryData(query.queryKey, data(null)));
  await waitFor(() => expect(rowLabels()).toEqual(expectedOrder));
  expect(tools.querySelector('#g4-product-direct-search')).toHaveAttribute(
    'open',
  );

  act(() => client.setQueryData(query.queryKey, data('vk-target')));
  await waitFor(() =>
    expect(rowLabels()).toEqual([expectedOrder[0], expectedOrder[2]]),
  );
  expect(tools.querySelector('#g4-product-vk-retargeting')).toBeNull();

  rerender(card(other));
  expect(rowLabels()).toEqual(expectedOrder);
  expect(tools.querySelectorAll('#g4-product-direct-search')).toHaveLength(1);
  expect(tools.querySelectorAll('#g4-product-direct-rsya')).toHaveLength(1);

  act(() =>
    client.setQueryData(paidToolsQuery(other).queryKey, data('direct-search')),
  );
  await waitFor(() =>
    expect(rowLabels()).toEqual([expectedOrder[2], 'VK Реклама']),
  );
  expect(tools.querySelector('#g4-product-vk-retargeting')).toBeInTheDocument();
});
