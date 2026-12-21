import type { Schemas } from '@guru/api-client';
import { reportFactHash } from '../evaluation/active-tool';
import type { ForecastScope } from './scope';
import { goalTarget, type Target } from './targets';

export function priorityTarget(
  kind: Schemas['ActionKind'],
  scope: ForecastScope,
  current?: Schemas['CurrentForecast'] | null,
): Target {
  const product = !!scope.product;
  const facts = current
    ? reportFactHash(current.tool, scope.product?.id, current.page_key)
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
        hash: product
          ? current?.tool === 'yandex_rsya'
            ? 'g4-product-direct-rsya'
            : 'g4-product-direct-search'
          : 'g4-company-tools',
      };
    case 'review_market':
      return {
        gateSlug: 'analytics',
        hash: `market-assessment-${scope.product?.id ?? 'company'}`,
      };
    case 'check_landing':
      return {
        gateSlug: 'traffic-readiness',
        hash: product ? 'g2-product-landing' : 'g2-group-company-site',
      };
    case 'observe':
      return { gateSlug: 'forecasting', hash: 'summary' };
    case 'review_outcome':
    case 'verify_fact':
    case 'review_cost':
    case 'check_exposure':
    case 'check_ad':
    case 'check_sales':
    case 'check_cause':
      return { gateSlug: 'evaluation', hash: facts };
  }
}
