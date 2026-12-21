import type { EvaluationBlock, EvaluationTool } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render, screen, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ActiveCard } from './active-card';
import { reportFactHash } from './active-tool';
import type { GuideScope } from './export-guide';

vi.mock('@tanstack/react-router', () => ({ Link: () => null }));

const company = { kind: 'company', name: 'Коричное яблоко' } as const;
const product = { kind: 'product', name: 'Коза', id: 'goat' } as const;
const blocks: EvaluationBlock[] = [
  'registry',
  'setup',
  'input',
  'ad',
  'bridge',
  'finance',
  'journal',
  'compare',
  'decision',
];

function renderCard(tool: EvaluationTool, scope: GuideScope) {
  const client = new QueryClient({
    defaultOptions: { queries: { enabled: false } },
  });
  render(
    <QueryClientProvider client={client}>
      <ActiveCard
        projectId='project'
        tool={tool}
        place={{ platform: 'yandex', category: null }}
        scope={scope}
        data={{
          blocks: blocks.map((block) => ({
            block,
            counted: false,
            status: 'not_started',
          })),
          finance_checks: [],
          gate3_sources: [],
        }}
      />
    </QueryClientProvider>,
  );
}

it.each([
  ['yandex_metrika', company, 'Компания'],
  ['yandex_organic', company, 'Компания'],
  ['review_collection', company, 'Компания'],
  ['yandex_metrika', product, 'Продукт/Услуга'],
  ['yandex_organic', product, 'Продукт/Услуга'],
] as const)('labels the %s analysis in the %j scope', (tool, scope, label) => {
  renderCard(tool, scope);

  const name = `Общие разделы рекламных кампаний · ${label}`;
  const group = screen.getByRole('group', { name });
  expect(group.firstElementChild).toBe(screen.getByRole('heading', { name }));
  expect(group.querySelectorAll('details[data-evaluation-block]')).toHaveLength(
    9,
  );
  expect(
    within(group).getByText(`0. Реестр кампаний · ${label}`),
  ).toBeVisible();
  expect(
    within(group).getByText(`8. Финальное решение · ${label}`),
  ).toBeVisible();
  expect(group).not.toContainElement(
    screen.getByRole('heading', { name: 'Фактические результаты' }),
  );
});

it('keeps the existing analysis label on a Direct card', () => {
  renderCard('yandex_rsya', company);

  expect(
    screen.getByRole('group', { name: 'Аналитические разделы' }),
  ).toBeVisible();
  expect(
    screen.queryByRole('heading', { name: /Общие разделы рекламных кампаний/ }),
  ).toBeNull();
});

it.each([company, product])(
  'addresses the RSYA finance panel in the original %j scope',
  (scope) => {
    renderCard('yandex_rsya', scope);
    const productId = scope.kind === 'product' ? scope.id : null;
    const target = document.getElementById(
      reportFactHash('yandex_rsya', productId, 'finance'),
    );
    expect(target).toHaveAttribute('data-evaluation-block', 'finance');
    expect(target?.tagName).toBe('DETAILS');
  },
);
