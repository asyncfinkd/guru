import type { Schemas } from '@guru/api-client';
import { businessFactHash, reportFactHash } from '../evaluation/active-tool';
import type { ForecastScope } from './scope';
import { goalTarget, type Target } from './targets';

export function priorityTarget(
  kind: Schemas['ActionKind'],
  scope: ForecastScope,
  current?: Schemas['CurrentForecast'] | null,
  evidence?: Schemas['ActionEvidence'] | null,
): Target {
  const product = !!scope.product;
  const facts = current
    ? businessFactHash(
        current.tool,
        scope.product?.id,
        current.campaign.id,
        current.page_key,
        current.report_ids[0],
      )
    : undefined;
  switch (kind) {
    case 'set_goal':
      return goalTarget(product);
    case 'set_period':
    case 'select_plan':
      return { gateSlug: 'forecasting', hash: 'command-goal' };
    case 'verify_budget':
      return {
        gateSlug: 'implementation',
        hash: `g4-${product ? 'product' : 'company'}-direct-${current?.tool === 'yandex_rsya' ? 'rsya' : 'search'}`,
      };
    case 'review_market':
      return {
        gateSlug: 'analytics',
        hash: `market-assessment-${scope.product?.id ?? 'company'}`,
      };
    case 'review_page_price':
    case 'review_delivery':
    case 'review_checkout':
    case 'review_page_content':
      return evidence
        ? contextualTarget(evidence, scope)
        : {
            gateSlug: 'analytics',
            hash: product ? 'product-card-block' : 'site-audit-catalog-hub',
          };
    case 'review_search_group':
      return {
        gateSlug: 'implementation',
        hash: evidence?.group_id
          ? `${product ? 'product' : 'company'}-search-group-${evidence.group_id}`
          : product
            ? 'g4-product-direct-search'
            : 'g4-company-direct-search',
      };
    case 'review_search_demand':
      return {
        gateSlug: 'analytics',
        hash: product ? 'product-demand-block' : 'analytics-company-demand',
      };
    case 'review_offer':
      return {
        gateSlug: 'starting-point',
        hash: product ? 'gate0-product-foundation' : 'gate0-block-offer',
      };
    case 'review_jtbd':
      return { gateSlug: 'starting-point', hash: 'gate0-block-product' };
    case 'review_tool':
      return {
        gateSlug: 'starting-point',
        hash: 'gate0-block-marketing-system',
      };
    case 'prepare_carousel':
    case 'prepare_article':
    case 'prepare_video':
      if (evidence?.source === 'material')
        return contextualTarget(evidence, scope);
      return {
        gateSlug: 'implementation',
        hash: product ? 'g4-product-materials' : 'g4-company-materials',
      };
    case 'compare_formats':
      return {
        gateSlug: 'implementation',
        hash: product ? 'g4-product-materials' : 'g4-company-materials',
      };
    case 'check_landing': {
      if (product)
        return { gateSlug: 'traffic-readiness', hash: 'g2-product-landing' };
      const page = current?.page_key;
      const hash =
        page === 'fixed:home'
          ? 'site-audit-home'
          : page === 'fixed:catalog'
            ? 'site-audit-catalog-hub'
            : page === 'fixed:contacts'
              ? 'site-audit-contacts'
              : page?.startsWith('category:')
                ? 'site-audit-categories'
                : 'site-audit';
      return { gateSlug: 'analytics', hash };
    }
    case 'review_lifecycle':
      return {
        gateSlug: 'analytics',
        hash: product
          ? 'product-customer-lifecycle'
          : 'company-customer-lifecycle',
      };
    case 'observe':
      return { gateSlug: 'forecasting', hash: 'forecast-evidence' };
    case 'check_exposure':
    case 'check_ad':
      return {
        gateSlug: 'evaluation',
        hash: current
          ? reportFactHash(current.tool, scope.product?.id)
          : undefined,
      };
    case 'review_outcome':
    case 'verify_fact':
      if (evidence) return contextualTarget(evidence, scope);
      return { gateSlug: 'evaluation', hash: facts };
    case 'review_cost':
    case 'check_sales':
    case 'check_cause':
      return { gateSlug: 'evaluation', hash: facts };
  }
}

/** Existing source anchors for the evidence that actually participated in the decision. */
export function contextualTarget(
  evidence: Schemas['ActionEvidence'],
  scope: ForecastScope,
): Target {
  const product = !!scope.product;
  switch (evidence.source) {
    case 'published_page':
      return {
        gateSlug: 'analytics',
        hash: product
          ? evidence.field?.startsWith('condition:')
            ? 'product-card-conditions'
            : evidence.field
              ? `product-card-field-${evidence.field}`
              : 'product-card-block'
          : evidence.field
            ? `catalog-hub-field-${evidence.field}`
            : 'site-audit-catalog-hub',
      };
    case 'wordstat':
      return {
        gateSlug: 'analytics',
        hash: product ? 'product-demand-block' : 'analytics-company-demand',
      };
    case 'search_group':
      return {
        gateSlug: 'implementation',
        hash: evidence.group_id
          ? `${product ? 'product' : 'company'}-search-group-${evidence.group_id}`
          : product
            ? 'g4-product-direct-search'
            : 'g4-company-direct-search',
      };
    case 'comparison':
      return {
        gateSlug: 'analytics',
        hash: product
          ? 'product-comparison-block'
          : 'analytics-company-comparison',
      };
    case 'gate0':
      return {
        gateSlug: 'starting-point',
        hash: product
          ? evidence.kind === 'jtbd' || evidence.kind === 'missing_jtbd'
            ? 'gate0-block-product'
            : 'gate0-product-foundation'
          : evidence.kind === 'audience'
            ? 'gate0-block-segmentation'
            : 'gate0-block-offer',
      };
    case 'traffic':
      return {
        gateSlug: 'traffic-readiness',
        hash: product
          ? evidence.kind === 'missing_tracking'
            ? 'g2-group-yandex'
            : 'g2-product-landing'
          : 'g2-company-domain',
      };
    case 'marketing':
      return {
        gateSlug: 'starting-point',
        hash: 'gate0-block-marketing-system',
      };
    case 'media':
      return {
        gateSlug: 'analytics',
        hash: product ? 'product-card-block' : 'site-audit-catalog-hub',
      };
    case 'material':
      return {
        gateSlug: 'implementation',
        hash: evidence.field
          ? `creative-material-${evidence.field}`
          : product
            ? 'g4-product-materials'
            : 'g4-company-materials',
      };
    case 'creative':
      return {
        gateSlug: 'implementation',
        hash: product ? 'g4-product-message' : 'g4-company-message',
      };
    case 'lifecycle':
      return {
        gateSlug: 'analytics',
        hash: product
          ? 'product-customer-lifecycle'
          : 'company-customer-lifecycle',
      };
    case 'article':
      return {
        gateSlug: 'implementation',
        hash: evidence.field
          ? `blog-article-${evidence.field}`
          : 'g4-company-blog',
      };
  }
}

export function sameCurrentEvidence(
  current?: Schemas['CurrentForecast'] | null,
  other?: Schemas['CurrentForecast'] | null,
) {
  return (
    current?.plan_version === other?.plan_version &&
    current?.company_goal_id === other?.company_goal_id &&
    current?.campaign.id === other?.campaign.id &&
    current?.campaign.external_id === other?.campaign.external_id &&
    current?.campaign.account === other?.campaign.account &&
    current?.page_key === other?.page_key &&
    current?.page_url === other?.page_url &&
    current?.tool === other?.tool &&
    current?.schedule.version === other?.schedule.version &&
    current?.schedule.metric === other?.schedule.metric &&
    current?.schedule.total === other?.schedule.total &&
    current?.schedule.period.start === other?.schedule.period.start &&
    current?.schedule.period.end === other?.schedule.period.end &&
    current?.estimate.actual === other?.estimate.actual &&
    current?.estimate.projected === other?.estimate.projected &&
    current?.estimate.gap === other?.estimate.gap &&
    current?.estimate.complete_through === other?.estimate.complete_through &&
    current?.estimate.days_left === other?.estimate.days_left &&
    current?.estimate.bottleneck === other?.estimate.bottleneck &&
    current?.missed_intervals === other?.missed_intervals &&
    current?.budget_limit === other?.budget_limit &&
    current?.budget_projection === other?.budget_projection &&
    current?.checked_at === other?.checked_at &&
    current?.report_ids.join() === other?.report_ids.join() &&
    current?.market_conflict === other?.market_conflict &&
    current?.market_unit === other?.market_unit &&
    JSON.stringify(current?.financial) === JSON.stringify(other?.financial) &&
    JSON.stringify(current?.market) === JSON.stringify(other?.market) &&
    JSON.stringify(current?.basis) === JSON.stringify(other?.basis) &&
    JSON.stringify(current?.economics) === JSON.stringify(other?.economics) &&
    JSON.stringify(current?.lifecycle_advice) ===
      JSON.stringify(other?.lifecycle_advice) &&
    JSON.stringify(current?.funnel_measurements) ===
      JSON.stringify(other?.funnel_measurements)
  );
}
