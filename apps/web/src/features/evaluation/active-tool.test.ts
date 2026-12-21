import type { EvaluationCatalog, EvaluationTool } from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import {
  type ActiveView,
  catalogTools,
  resolveActive,
  recommendationIterationHash,
  recommendationIterationId,
  reportFactView,
} from './active-tool';

const tool = (t: EvaluationTool) => ({ tool: t, status: null });

function catalog(
  direct: EvaluationTool[],
  tools: EvaluationTool[],
  first: EvaluationTool | null,
): EvaluationCatalog {
  return {
    groups: [
      {
        platform: 'yandex',
        categories: [
          { category: 'ads', direct: direct.map(tool), tools: tools.map(tool) },
        ],
      },
    ],
    separate: [tool('yandex_metrika')],
    first_tool: first,
    blocks: [],
    finance_checks: [],
    gate3_sources: [],
  };
}

const full = catalog(
  ['yandex_search', 'yandex_rsya'],
  ['google_analytics'],
  'yandex_metrika',
);
const noDirect = catalog([], ['google_analytics'], 'yandex_metrika');

describe('Active tool', () => {
  it.each([
    { productId: 'goat', tool: 'yandex_search', scope: 'product' },
    { productId: null, tool: 'yandex_rsya', scope: 'company' },
  ] as const)(
    'reveals a linked change in its $scope placement',
    ({ productId, tool, scope }) => {
      const hash = recommendationIterationHash(tool, productId, 'iteration');
      expect(recommendationIterationId(hash)).toBe('iteration');
      expect(reportFactView(hash)).toEqual({
        scope,
        tool,
        productId: productId ?? '',
      });
    },
  );

  it('lists every tool of a scope', () => {
    expect(catalogTools(full)).toEqual([
      'yandex_search',
      'yandex_rsya',
      'google_analytics',
      'yandex_metrika',
    ]);
  });

  it('defaults to «Яндекс Директ → Поиск» of the selected product, else of the company', () => {
    expect(resolveActive(null, 'p1', full, full)).toEqual({
      scope: 'product',
      productId: 'p1',
      tool: 'yandex_search',
    });
    expect(resolveActive(null, null, full, full)).toEqual({
      scope: 'company',
      productId: '',
      tool: 'yandex_search',
    });
  });

  it('keeps the saved choice while its scope and tool are still there', () => {
    const company: ActiveView = {
      scope: 'company',
      productId: '',
      tool: 'google_analytics',
    };
    expect(resolveActive(company, 'p1', full, full)).toEqual(company);
    const product: ActiveView = {
      scope: 'product',
      productId: 'p1',
      tool: 'yandex_rsya',
    };
    expect(resolveActive(product, 'p1', full, full)).toEqual(product);
    // Another product is selected now, or the tool was switched off in Gate 0.
    expect(resolveActive(product, 'p2', full, full)?.productId).toBe('p2');
    expect(resolveActive(product, 'p1', full, noDirect)).toEqual({
      scope: 'company',
      productId: '',
      tool: 'yandex_search',
    });
  });

  it('falls back to the first tool of the product, then of the company, without «Поиск»', () => {
    expect(resolveActive(null, 'p1', noDirect, noDirect)).toEqual({
      scope: 'product',
      productId: 'p1',
      tool: 'yandex_metrika',
    });
    expect(resolveActive(null, null, noDirect, noDirect)).toEqual({
      scope: 'company',
      productId: '',
      tool: 'yandex_metrika',
    });
    expect(
      resolveActive(null, null, catalog([], [], null), noDirect),
    ).toBeNull();
  });
});
