import type {
  GateSlug,
  NavigatorPath,
  NavigatorRoute,
  NavigatorRouteStep,
} from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import { navTarget } from './navigator-anchors';
import { quickIndex } from './navigator-quick-model';
import { listLabel, viewedIndex } from './navigator-route-model';
import {
  canOpen,
  editForm,
  emptyForm,
  quickKey,
  routeKey,
} from './navigator-store';

/** The block keys the catalog names (crates/domain navigator tests `BLOCKS` + `TOOL_BLOCKS`), by gate. */
const BLOCKS: [GateSlug, string][] = [
  ['starting-point', 'passport-metrics'],
  ['starting-point', 'product-catalog'],
  ['starting-point', 'product-goal'],
  ['starting-point', 'product-foundation'],
  ['traffic-readiness', 'company-gsc'],
  ['traffic-readiness', 'company-yandex-business'],
  ...[
    'plan',
    'plan:paid_search',
    'plan:paid_reach',
    'plan:long_video',
    'plan:short_video',
    'plan:case',
  ].map((k) => ['implementation', k] as [GateSlug, string]),
  ...[
    'plan:article',
    'plan:pr',
    'plan:email',
    'plan:loyalty',
    'plan:retarget',
    'visualization',
    'blog',
    'tools',
    'calendar',
  ].map((k) => ['implementation', k] as [GateSlug, string]),
  ['forecasting', 'recommendations'],
  ['forecasting', 'forecast'],
  ['evaluation', 'evaluation'],
  ...['report:journal', 'report:efficiency', 'report:comparison'].map(
    (k) => ['reports', k] as [GateSlug, string],
  ),
  ...[
    'yandex_search',
    'email',
    'yandex_organic',
    'google_organic',
    'yandex_rsya',
    'google_search',
    'google_display',
    'youtube_video',
    'vk_ads',
    'telegram_ads',
    'telegram_seeding',
    'meta_ads',
    'facebook_content',
  ].map((k) => ['evaluation', `tool:${k}`] as [GateSlug, string]),
];

describe('05 «UI state»: the route form', () => {
  it('clears goal, level and product on a new direction; level and product on a new goal', () => {
    const full = {
      direction: 'practice',
      goal: 'direct',
      level: 'product' as const,
      productId: 'p1',
    };
    expect(editForm(full, { direction: 'foundation' })).toEqual({
      ...emptyForm,
      direction: 'foundation',
    });
    expect(editForm(full, { goal: 'rsya' })).toEqual({
      direction: 'practice',
      goal: 'rsya',
      level: null,
      productId: null,
    });
    expect(editForm(full, { level: 'company' })).toEqual({
      ...full,
      level: 'company',
      productId: null,
    });
    expect(editForm(full, { direction: 'practice' })).toEqual(full);
  });

  it('opens only with the applicable fields filled and a product from the catalog', () => {
    expect(
      canOpen(
        {
          direction: 'foundation',
          goal: 'business',
          level: 'company',
          productId: null,
        },
        [],
      ),
    ).toBe(true);
    expect(
      canOpen(
        {
          direction: 'foundation',
          goal: 'business',
          level: 'product',
          productId: null,
        },
        ['p1'],
      ),
    ).toBe(false);
    expect(
      canOpen(
        {
          direction: 'foundation',
          goal: 'business',
          level: 'product',
          productId: 'gone',
        },
        ['p1'],
      ),
    ).toBe(false);
    expect(
      canOpen(
        {
          direction: 'foundation',
          goal: 'business',
          level: 'product',
          productId: 'p1',
        },
        ['p1'],
      ),
    ).toBe(true);
    expect(canOpen({ ...emptyForm, direction: 'foundation' }, [])).toBe(false);
  });

  it('keeps progress contexts per goal, level and product', () => {
    expect(
      routeKey({ goal: 'direct', level: 'company', productId: 'p1' }),
    ).toBe('direct:company');
    expect(
      routeKey({ goal: 'direct', level: 'product', productId: 'p1' }),
    ).toBe('direct:product:p1');
    expect(quickKey('product', 'p2')).toBe('product:p2');
  });
});

describe('05 «Step addresses»: deep links', () => {
  it('maps every catalog block key to an element', () => {
    for (const [gate, key] of BLOCKS)
      expect(
        navTarget(gate, key, 'product', 'p1'),
        `${gate} ${key}`,
      ).not.toBeNull();
  });

  it('opens product blocks with the product selected, company plans for the company level', () => {
    expect(
      navTarget('analytics', 'product-demand', 'product', 'p1'),
    ).toMatchObject({
      selector: '#product-demand-block',
      productId: 'p1',
    });
    expect(
      navTarget('implementation', 'plan:paid_search', 'company', null)
        ?.selector,
    ).toBe('#g4-company-plan [data-plan-row="paid_search"]');
    expect(
      navTarget('starting-point', 'product-catalog', 'product', 'p1')?.page,
    ).toEqual({ passport: true });
    expect(
      navTarget('analytics', 'site-audit:home', 'company', null),
    ).toMatchObject({
      selector: '#site-audit-home',
      parent: '#site-audit',
    });
    // Gate 5 product stages open with the product chosen in «Объект анализа».
    expect(navTarget('forecasting', 'aware', 'product', 'p1')).toMatchObject({
      selector: '#stage-aware',
      productId: 'p1',
    });
    expect(
      navTarget('reports', 'report:journal', 'product', 'p1'),
    ).toMatchObject({
      selector: '#report-product-journal',
      productId: 'p1',
    });
  });

  it('opens Gate 3 and Gate 4 units: tool cards, product campaigns, the scope section', () => {
    expect(
      navTarget('implementation', 'tool:pr_publications', 'company', null),
    ).toMatchObject({
      selector: '#g4-tool-pr_publications',
      parent: '#g4-company-plan',
    });
    expect(
      navTarget('implementation', 'direct-rsya', 'product', 'p1'),
    ).toMatchObject({
      selector: '#g4-product-direct-rsya',
      parent: '#g4-product-paid-tools',
      productId: 'p1',
    });
    expect(
      navTarget('implementation', 'message', 'company', null)?.selector,
    ).toBe('#g4-company-message');
    expect(navTarget('evaluation', 'setup', 'product', 'p1')).toMatchObject({
      selector: 'section[data-gate-scope="product"]',
      productId: 'p1',
    });
  });
});

const step = (state: NavigatorRouteStep['state']): NavigatorRouteStep => ({
  title: '',
  gate: 'analytics',
  block: '',
  external: false,
  state,
});

describe('05 «Progress and passing»', () => {
  const route = {
    steps: [step('done'), step('open'), step('open')],
    current: 1,
  } as NavigatorRoute;
  it('never shows a step past the current required one', () => {
    expect(viewedIndex(route, undefined)).toBe(1);
    expect(viewedIndex(route, 2)).toBe(1);
    expect(viewedIndex(route, 0)).toBe(0);
    expect(viewedIndex({ ...route, current: null }, 2)).toBe(2);
  });
  it('labels steps «Выполнено» / «Текущий» / «Осталось»', () => {
    expect(route.steps.map((s, i) => listLabel(s, i, route.current))).toEqual([
      'done',
      'current',
      'left',
    ]);
    expect(listLabel(step('unavailable'), 0, 0)).toBe('unavailable');
  });
});

describe('05 «Quick routes»', () => {
  const path = {
    steps: [
      { gate: 'starting-point', key: 'basic-info', status: 'ready' },
      { gate: 'starting-point', key: 'project-goal', status: 'not_started' },
    ],
    next: 1,
  } as NavigatorPath;
  it('shows the remembered step, else the first not done', () => {
    expect(quickIndex(path, undefined)).toBe(1);
    expect(quickIndex(path, 'starting-point:basic-info')).toBe(0);
    expect(quickIndex(path, 'analytics:gone')).toBe(1);
  });
});
