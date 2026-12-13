import type { CompanyComparison } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { act, fireEvent, render, screen, within } from '@testing-library/react';
import { expect, it } from 'vitest';

import { CompanyComparisonBlock } from './company-comparison';
import { companyComparisonQuery } from './company-comparison-model';

it('keeps competitor readiness separate and updates the same query progress inside and outside the block', async () => {
  const projectId = 'progress-project';
  const { queryKey } = companyComparisonQuery(projectId);
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  const data = (processed: number): CompanyComparison => ({
    own: {
      name: 'Коричное яблоко',
      geography: '',
      landing: '',
      positioning: '',
    },
    competitors: [],
    filled: 4,
    total: 4,
    status: 'ready',
    phrases: Array.from({ length: 15 }, (_, index) => ({
      key: `query-${index}`,
      value: `Запрос ${index}`,
      counts: { total: 0, close: 0, far: 0, neighbor: 0, unclassified: 0 },
      finished: index < processed,
      processed: index < processed,
      relevance: index < processed ? 'high' : null,
      selected: false,
    })),
  });
  client.setQueryData(queryKey, data(2));

  render(
    <QueryClientProvider client={client}>
      <CompanyComparisonBlock projectId={projectId} />
    </QueryClientProvider>,
  );
  const summary = screen
    .getByText('Сравнение проектов · Компания')
    .closest('summary')!;
  const header = within(summary);
  expect(summary.parentElement).not.toHaveAttribute('open');
  const competitorRow = header.getByText('Сравнение конкурентов');
  const queryRow = header.getByText('Поисковые запросы · Обработано 2 из 15');
  expect(competitorRow).toHaveTextContent('4 из 4 ответов');
  expect(competitorRow).toHaveTextContent('Готово');
  expect(queryRow).not.toHaveTextContent('Готово');

  fireEvent.click(summary);
  expect(
    await screen.findByRole('button', { name: /Обработано 2 из 15/ }),
  ).toBeVisible();
  act(() => client.setQueryData(queryKey, data(3)));
  expect(
    await header.findByText('Поисковые запросы · Обработано 3 из 15'),
  ).toBeVisible();
  expect(
    screen.getByRole('button', { name: /Обработано 3 из 15/ }),
  ).toBeVisible();
  expect(competitorRow).toHaveTextContent('4 из 4 ответов');
  expect(competitorRow).toHaveTextContent('Готово');
});
