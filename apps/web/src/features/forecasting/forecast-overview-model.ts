import type {
  CompanyAladdin,
  CompanyForecast,
  GoalMetric,
  Schemas,
} from '@guru/api-client';

import { sameCurrentEvidence } from './priority-target';

/** A recommendation is displayed only with the same current plan, goal and fact it evaluated. */
export function matchingPriority(
  current: Schemas['CurrentForecast'] | null | undefined,
  forecast: CompanyAladdin['forecast'],
) {
  return sameCurrentEvidence(current, forecast.current)
    ? forecast.priority
    : undefined;
}

/** Presentation status from the server result and its documented limitations. */
export function overviewStatus(data: CompanyForecast) {
  const current = data.plan_context.current;
  const estimate = current?.estimate;
  if (
    !data.goal.valid ||
    current?.market_conflict ||
    estimate?.projected == null ||
    estimate.gap == null ||
    estimate.bottleneck === 'missing_fact' ||
    estimate.bottleneck === 'missing_budget'
  )
    return 'unknown';
  if (Number(estimate.gap) > 0 || (current?.missed_intervals ?? 0) > 0)
    return 'behind';
  return estimate.bottleneck === 'economics' ? 'limited' : 'ready';
}

const actionLinks: Record<string, string> = {
  set_goal: 'openGoal',
  set_period: 'openPeriod',
  select_plan: 'openPeriod',
  verify_budget: 'openPlan',
  check_landing: 'openLanding',
  review_page_price: 'openLanding',
  review_delivery: 'openLanding',
  review_checkout: 'openLanding',
  review_page_content: 'openLanding',
  review_search_group: 'openPlan',
  review_search_demand: 'openContext',
  review_offer: 'openContext',
  review_jtbd: 'openContext',
  review_tool: 'openContext',
  compare_formats: 'openPlan',
  prepare_carousel: 'openPlan',
  prepare_article: 'openPlan',
  prepare_video: 'openPlan',
  review_market: 'openMarket',
  review_lifecycle: 'openContext',
  observe: 'openEvidence',
};

export function overviewMessages(
  data: CompanyForecast,
  priority?: Schemas['PriorityAction'],
) {
  if (!data.goal.valid && priority?.choice.kind !== 'review_tool')
    return {
      action: 'forecasting.overview.setGoal',
      basis: 'forecasting.overview.goalMissing',
      open: 'forecasting.overview.openGoal',
    };
  const current = data.plan_context.current;
  const action = priority
    ? `forecasting.priority.kind.${priority.choice.kind}`
    : 'forecasting.overview.checkSource';
  const basis = current?.market_conflict
    ? 'forecasting.aladdin.current.marketConflict'
    : current
      ? `forecasting.aladdin.current.bottleneck.${current.estimate.bottleneck}`
      : 'forecasting.overview.sourceMissing';
  const open = priority
    ? (actionLinks[priority.choice.kind] ?? 'openEvaluation')
    : 'openPeriod';
  return { action, basis, open: `forecasting.overview.${open}` };
}

/** The goal label supplies count units; money and percentages need their explicit unit. */
export function goalUnit(metric: GoalMetric | null | undefined) {
  if (metric === 'roi') return ' %';
  return metric === 'revenue' ||
    metric === 'profit' ||
    metric === 'cpa' ||
    metric === 'cpl'
    ? ' ₽'
    : '';
}
