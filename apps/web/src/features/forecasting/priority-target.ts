import type { Schemas } from '@guru/api-client';
import { businessFactHash, reportFactHash } from '../evaluation/active-tool';
import type { ForecastScope } from './scope';
import { goalTarget, type Target } from './targets';

export function priorityTarget(
  kind: Schemas['ActionKind'],
  scope: ForecastScope,
  current?: Schemas['CurrentForecast'] | null,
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
    case 'observe':
      return { gateSlug: 'forecasting', hash: 'summary' };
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
    case 'review_cost':
    case 'check_sales':
    case 'check_cause':
      return { gateSlug: 'evaluation', hash: facts };
  }
}
