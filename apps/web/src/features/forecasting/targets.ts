import type {
  AladdinRecommendationKind,
  CompanyAladdin,
  FunnelSource,
  FunnelStage,
  FunnelStageKey,
} from '@guru/api-client';

import { CALENDAR_ANCHOR } from '../implementation/marketing-calendar-query';
import { blockAnchor } from '../starting-point/company-foundation-model';

/** Where a Gate 5 link leads: a gate page and anchor, or the project passport. */
export type Target = { gateSlug: string; hash?: string } | 'passport';

/** The displayed gate numbers (docs/domain/00-gates-overview.md «The numbering trap»). */
const GATE_NUMBER: Record<string, number> = {
  'starting-point': 0,
  analytics: 1,
  'traffic-readiness': 2,
  implementation: 3,
  evaluation: 4,
  forecasting: 5,
};

const gate = (gateSlug: string, hash?: string): Target =>
  hash ? { gateSlug, hash } : { gateSlug };

/** «Источник» of a checklist item: the source block's page and anchor. */
export const SOURCE_TARGET: Record<FunnelSource, Target> = {
  brand_purpose: gate('starting-point', blockAnchor('brand-purpose')),
  segmentation: gate('starting-point', blockAnchor('segmentation')),
  smm_strategy: gate('implementation'),
  channels: gate('implementation', 'g4-company-tools'),
  positioning: gate('starting-point', blockAnchor('positioning')),
  offer: gate('starting-point', blockAnchor('offer')),
  site_pages: gate('starting-point', blockAnchor('marketing-system')),
  project_comparison: gate('analytics', 'analytics-company-comparison'),
  trust_block: gate('starting-point', blockAnchor('marketing-system')),
  keyword_foundation: gate('starting-point', blockAnchor('keyword-foundation')),
  metrika: gate('traffic-readiness', 'g2-company-yandex-metrika'),
  legal_pages: gate('starting-point', blockAnchor('marketing-system')),
  // The product's own blocks (legacy `productStages` targets; the product is the shared selection).
  product_segment: gate('starting-point'),
  product_jtbd: gate('starting-point'),
  product_channels: gate('implementation'),
  product_media: gate('implementation'),
  product_paid_social: gate('implementation'),
  product_positioning: gate('starting-point'),
  product_usp: gate('starting-point'),
  product_offer: gate('starting-point'),
  product_serp: gate('analytics', 'product-comparison-block'),
  product_comparison: gate('analytics', 'product-comparison-block'),
  product_demand: gate('analytics', 'product-demand-block'),
  product_landing: gate('traffic-readiness', 'g2-product-landing'),
  product_delivery: gate('analytics', 'product-card-block'),
  product_metrika: gate('traffic-readiness', 'g2-product-yandex-metrika'),
  product_campaigns: gate('implementation'),
};

/** «Открыть источник» of the «Показатели» rail: the measurement source of the stage. */
export function metricTarget(stage: FunnelStageKey, product: boolean): Target {
  switch (stage) {
    case 'aware':
    case 'appeal':
      return 'passport';
    case 'ask':
    case 'act':
      return gate('evaluation');
    case 'advocate':
      return product
        ? gate('implementation')
        : gate('implementation', 'g4-company-tools');
  }
}

/** The goal of the scope: Gate 0 «Цель проекта» or «Бизнес-цель · Продукт/Услуга». */
export const goalTarget = (product: boolean): Target =>
  gate(
    'starting-point',
    blockAnchor(product ? 'product-goal' : 'project-goal'),
  );

/** Where a recommendation is fixed (legacy `gsfV14Target`). */
export function recTarget(
  kind: AladdinRecommendationKind,
  product: boolean,
): Target {
  switch (kind.kind) {
    case 'set_period':
      return gate('forecasting', 'command-goal');
    case 'set_goal':
    case 'set_budget':
      return goalTarget(product);
    case 'load_measurements':
      return 'passport';
    case 'measure_outcome':
      return gate('evaluation');
    case 'article_date':
      return gate('implementation', 'g4-company-blog');
    case 'foundation':
      return gate('starting-point');
  }
}

/** The command panel's own links: Паспорт проекта · Кампании · Календарь, for a product with a period also CPC
 * and Юнит-экономика (legacy `gsfV14Command`). */
export function commandLinks(
  product: boolean,
  planned: boolean,
): { label: string; target: Target }[] {
  const links: { label: string; target: Target }[] = [
    { label: 'passport', target: 'passport' },
    { label: 'campaigns', target: gate('implementation') },
    { label: 'calendar', target: gate('implementation', CALENDAR_ANCHOR) },
  ];
  if (product && planned) {
    links.push({ label: 'cpc', target: gate('implementation') });
    links.push({
      label: 'unit',
      target: gate('analytics', 'unit-economics-block'),
    });
  }
  return links;
}

/** One «Источники» row. `label` is an i18n key under `forecasting`; `gate` is `null` for the passport. */
export type SourceRow = { label: string; gate: number | null; target: Target };

/** «Источники» (legacy `gsfV14Render` sources): every link of the page in render order — the command links, «Открыть
 * цель», the forecast note's link and the command recommendations, then per stage the checklist sources, the rail,
 * the recommendations and the after-rail — deduplicated by target (the first label wins). */
export function forecastSources(
  product: boolean,
  planned: boolean,
  stages: FunnelStage[],
  aladdin: CompanyAladdin | undefined,
): SourceRow[] {
  const rows: SourceRow[] = [];
  const seen = new Set<string>();
  const add = (label: string, target: Target) => {
    const key = JSON.stringify(target);
    if (seen.has(key)) return;
    seen.add(key);
    rows.push({
      label,
      gate:
        target === 'passport' ? null : (GATE_NUMBER[target.gateSlug] ?? null),
      target,
    });
  };
  for (const link of commandLinks(product, planned))
    add(`inputs.${link.label}Link`, link.target);
  add('goal.open', goalTarget(product));
  const recs = aladdin?.recommendations ?? [];
  const named = (id: string | null | undefined) =>
    recs.find((r) => r.id === id);
  const next = named(aladdin?.forecast.next);
  if (next) add(recNameKey(next.kind), recTarget(next.kind, product));
  for (const id of aladdin?.command ?? []) {
    const r = named(id);
    if (r) add(recNameKey(r.kind), recTarget(r.kind, product));
  }
  for (const stage of stages) {
    for (const entry of stage.entries)
      add('funnel.sourceLink', SOURCE_TARGET[entry.source]);
    add('funnel.openSource', metricTarget(stage.stage, product));
    for (const r of recs.filter((x) => x.stage === stage.stage))
      add('aladdin.openSource', recTarget(r.kind, product));
    add('funnel.openSource', metricTarget(stage.stage, product));
  }
  return rows;
}

/** The i18n key (under `forecasting`) of a recommendation's name; «Уточнить …» is named by its field. */
export function recNameKey(kind: AladdinRecommendationKind): string {
  return kind.kind === 'foundation'
    ? `aladdin.rec.foundation.${kind.field}.name`
    : `aladdin.rec.${kind.kind}.name`;
}
