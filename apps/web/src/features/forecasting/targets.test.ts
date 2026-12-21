import type { CompanyAladdin, FunnelStage } from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import { forecastSources, recNameKey } from './targets';

const stage = (
  key: FunnelStage['stage'],
  sources: FunnelStage['entries'][number]['source'][],
): FunnelStage => ({
  stage: key,
  complete: false,
  entries: sources.map((source) => ({ source, ready: false, fact: null })),
  metrics: [],
});

const aladdin: CompanyAladdin = {
  forecast: {
    metric: null,
    missing: { kind: 'period', why: 'days' },
    priority: {
      id: 'priority',
      choice: {
        kind: 'set_goal',
        stage: 'act',
        review_on: '2026-12-10',
        alternatives: [],
      },
      can_confirm: false,
      accepted: false,
      history: [],
    },

    next: 'set-period',
  },
  command: ['set-period', 'set-goal'],
  after: {
    status: 'no_data',
    value: null,
    unit: 'count',
    change: { kind: 'unknown' },
    budget: null,
    stages: [],
  },
  recommendations: [
    {
      id: 'set-period',
      stage: 'aware',
      kind: { kind: 'set_period', why: 'days' },
      confirmed: false,
      can_confirm: false,
    },
    {
      id: 'set-goal',
      stage: 'aware',
      kind: { kind: 'set_goal', missing: ['metric', 'target'], deadline: null },
      confirmed: false,
      can_confirm: false,
    },
  ],
};

describe('forecastSources', () => {
  /** docs/domain/02-gates-3-5.md «Источники»: command links, goal, recommendations, then per stage; deduplicated. */
  it('lists the company links in render order without duplicates', () => {
    const rows = forecastSources(
      false,
      false,
      [stage('aware', ['brand_purpose', 'segmentation'])],
      aladdin,
    );
    expect(rows.map((r) => [r.label, r.gate])).toEqual([
      ['inputs.passportLink', null],
      ['inputs.campaignsLink', 3],
      ['inputs.calendarLink', 3],
      ['goal.open', 0],
      ['aladdin.rec.set_period.name', 5],
      ['funnel.sourceLink', 0],
      ['funnel.sourceLink', 0],
    ]);
    // «Уточнить бизнес-цель» leads where «Открыть цель» does; the rail is the passport.
    expect(rows.filter((r) => r.target === 'passport')).toHaveLength(1);
  });

  /** «Источники» of a product: Юнит-экономика once the period is set (CPC opens Gate 3 like «Кампании»); the
   * product goal. */
  it('adds the product links', () => {
    const rows = forecastSources(true, true, [], undefined);
    expect(rows.map((r) => r.label)).toEqual([
      'inputs.passportLink',
      'inputs.campaignsLink',
      'inputs.calendarLink',
      'inputs.unitLink',
      'goal.open',
    ]);
    expect(rows[4]?.target).toEqual({
      gateSlug: 'starting-point',
      hash: 'gate0-block-product-goal',
    });
  });

  it('names «Уточнить …» by its field', () => {
    expect(recNameKey({ kind: 'foundation', field: 'usp' })).toBe(
      'aladdin.rec.foundation.usp.name',
    );
    expect(
      recNameKey({ kind: 'set_budget', after: { start: '', end: '' } }),
    ).toBe('aladdin.rec.set_budget.name');
  });
});
