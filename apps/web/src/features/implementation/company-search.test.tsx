import type { Schemas } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from '@testing-library/react';
import type { ReactNode } from 'react';
import { expect, it, vi } from 'vitest';

import { CompanyPaidTools } from './company-search';
import { companySearchQuery } from './company-search-model';

const { get, post } = vi.hoisted(() => ({ get: vi.fn(), post: vi.fn() }));
vi.mock('../../lib/api', async (original) => ({
  ...(await original<typeof import('../../lib/api')>()),
  api: { GET: get, POST: post },
}));
vi.mock('@tanstack/react-router', () => ({
  Link: ({ hash, children }: { hash: string; children: ReactNode }) => (
    <a href={`#${hash}`}>{children}</a>
  ),
}));

it('offers the relevance source and saves only the phrases checked in the company draft', async () => {
  get.mockImplementation(async (endpoint: string) => ({
    data: endpoint.includes('/company-launch/')
      ? { issues: ['headline_missing'], final_url: null }
      : {
          groups: [],
          segments: [],
          pages: [],
          offers: [],
          competitor_domains: [],
        },
    response: new Response(),
  }));
  const projectId = 'project';
  const key = companySearchQuery(projectId).queryKey;
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  const unavailable: Schemas['CompanySearchIntent'] = {
    intent: 'transactional',
    candidates: [],
    groups: [],
    unavailable: 'needs_relevance',
  };
  client.setQueryData(key, { intents: [unavailable] });
  render(
    <QueryClientProvider client={client}>
      <CompanyPaidTools projectId={projectId} />
    </QueryClientProvider>,
  );
  fireEvent.click(screen.getByText('Яндекс Директ / Поиск · Компания'));
  fireEvent.click(screen.getByText('Транзакционное'));
  const create = screen.getByRole('button', {
    name: /Создать группу объявлений/,
  });
  expect(create).toBeDisabled();
  expect(
    screen.getByRole('link', { name: 'Открыть релевантность в Gate 1' }),
  ).toHaveAttribute('href', '#analytics-company-comparison');

  const phrases: Schemas['CompanySearchPhrase'][] = [
    { key: 'first', text: 'авторские подарки на заказ', relevance: 'high' },
    {
      key: 'second',
      text: 'подарки ручной работы на заказ',
      relevance: 'high',
    },
    {
      key: 'third',
      text: 'изделия ручной работы на заказ',
      relevance: 'medium',
    },
  ];
  const ready: Schemas['CompanySearchIntent'] = {
    ...unavailable,
    candidates: phrases,
    unavailable: null,
  };
  act(() => client.setQueryData(key, { intents: [ready] }));
  await waitFor(() => expect(create).toBeEnabled());
  fireEvent.click(create);
  const third = screen.getByRole('checkbox', { name: phrases[2]!.text });
  expect(third).toBeChecked();
  fireEvent.click(third);
  post.mockResolvedValue({
    data: {
      intents: [
        {
          ...ready,
          candidates: [phrases[2]],
          groups: [{ id: 'group', version: 1, phrases: phrases.slice(0, 2) }],
        },
      ],
    },
    response: new Response(),
  });
  fireEvent.click(screen.getByRole('button', { name: 'Сохранить группу' }));
  await waitFor(() =>
    expect(post).toHaveBeenCalledExactlyOnceWith(
      '/api/projects/{id}/implementation/company-search/groups',
      {
        params: { path: { id: projectId } },
        body: { intent: 'transactional', phrase_keys: ['first', 'second'] },
      },
    ),
  );
  fireEvent.click(await screen.findByRole('button', { name: 'Редактировать' }));
  expect(
    screen.getByRole('checkbox', { name: phrases[0]!.text }),
  ).toBeChecked();
  expect(
    screen.getByRole('checkbox', { name: phrases[2]!.text }),
  ).not.toBeChecked();
});

it('filters confirmed frequency and transfers selected phrases from an existing draft', async () => {
  post.mockClear();
  get.mockImplementation(async (endpoint: string) => ({
    data: endpoint.includes('/company-launch/')
      ? { issues: ['headline_missing'], final_url: null }
      : {
          groups: [],
          segments: [],
          pages: [],
          offers: [],
          competitor_domains: [],
        },
    response: new Response(),
  }));
  const projectId = 'wordstat-project';
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  const phrase = (
    key: string,
    count: number,
    band: 'low' | 'high',
  ): Schemas['CompanySearchPhrase'] => ({
    key,
    text: key,
    relevance: 'high',
    frequency: {
      observation: {
        source: 'wordstat',
        phrase_key: key,
        count,
        region: 'Москва',
        period_start: '2026-11-01',
        period_end: '2026-11-30',
        query_type: 'точный',
        received_on: '2026-12-01',
      },
      band,
      low_threshold: 10,
      high_threshold: 100,
      comparable_phrases: 2,
    },
  });
  const intent: Schemas['CompanySearchIntent'] = {
    intent: 'transactional',
    candidates: [],
    unavailable: 'already_assigned',
    groups: [
      {
        id: 'old',
        version: 3,
        phrases: [
          phrase('купить козу', 10, 'low'),
          phrase('купить подарок', 100, 'high'),
        ],
      },
    ],
  };
  client.setQueryData(companySearchQuery(projectId).queryKey, {
    intents: [intent],
  });
  render(
    <QueryClientProvider client={client}>
      <CompanyPaidTools projectId={projectId} />
    </QueryClientProvider>,
  );
  fireEvent.click(screen.getByText('Яндекс Директ / Поиск · Компания'));
  fireEvent.click(screen.getByText('Транзакционное'));
  fireEvent.click(
    screen.getByRole('button', { name: /Создать группу объявлений/ }),
  );
  fireEvent.change(screen.getByLabelText('Частота'), {
    target: { value: 'high' },
  });
  expect(screen.queryByRole('checkbox', { name: 'купить козу' })).toBeNull();
  fireEvent.click(
    screen.getByRole('button', { name: 'Выбрать только показанные фразы' }),
  );
  expect(
    screen.getByRole('checkbox', { name: 'купить подарок' }),
  ).toBeChecked();
  post.mockResolvedValue({
    data: { intents: [intent] },
    response: new Response(),
  });
  fireEvent.click(screen.getByRole('button', { name: 'Сохранить группу' }));
  await waitFor(() =>
    expect(post).toHaveBeenCalledExactlyOnceWith(
      '/api/projects/{id}/implementation/company-search/groups',
      {
        params: { path: { id: projectId } },
        body: {
          intent: 'transactional',
          phrase_keys: ['купить подарок'],
          moves: [
            { group: 'old', version: 3, phrase_keys: ['купить подарок'] },
          ],
        },
      },
    ),
  );
});
