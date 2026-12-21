import type {
  CompanyAladdin,
  CompanyForecast,
  Schemas,
} from '@guru/api-client';

/** A recommendation is displayed only with the same current plan, goal and fact it evaluated. */
export function matchingPriority(
  current: Schemas['CurrentForecast'] | null | undefined,
  forecast: CompanyAladdin['forecast'],
) {
  const other = forecast.current;
  if (!current && !other) return forecast.priority;
  if (!current || !other) return undefined;
  const reportIds = new Set(other.report_ids);
  return current.plan_version === other.plan_version &&
    current.company_goal_id === other.company_goal_id &&
    current.campaign.external_id === other.campaign.external_id &&
    current.page_key === other.page_key &&
    current.tool === other.tool &&
    current.schedule.version === other.schedule.version &&
    current.schedule.metric === other.schedule.metric &&
    current.schedule.total === other.schedule.total &&
    current.schedule.period.start === other.schedule.period.start &&
    current.schedule.period.end === other.schedule.period.end &&
    current.checked_at === other.checked_at &&
    current.estimate.actual === other.estimate.actual &&
    current.estimate.complete_through === other.estimate.complete_through &&
    current.estimate.days_left === other.estimate.days_left &&
    current.estimate.projected === other.estimate.projected &&
    current.estimate.gap === other.estimate.gap &&
    current.estimate.bottleneck === other.estimate.bottleneck &&
    current.missed_intervals === other.missed_intervals &&
    current.budget_limit === other.budget_limit &&
    current.budget_projection === other.budget_projection &&
    current.market_conflict === other.market_conflict &&
    JSON.stringify(current.economics) === JSON.stringify(other.economics) &&
    JSON.stringify(current.funnel_measurements) ===
      JSON.stringify(other.funnel_measurements) &&
    current.report_ids.length === other.report_ids.length &&
    current.report_ids.every((id) => reportIds.has(id))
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
  review_market: 'openMarket',
  observe: 'openEvidence',
};

export function overviewMessages(
  data: CompanyForecast,
  priority?: Schemas['PriorityAction'],
) {
  if (!data.goal.valid)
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
