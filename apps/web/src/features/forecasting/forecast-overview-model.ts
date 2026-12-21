import type { CompanyAladdin, Schemas } from '@guru/api-client';

/** A recommendation is displayed only with the same current plan, goal and fact it evaluated. */
export function matchingPriority(
  current: Schemas['CurrentForecast'] | null | undefined,
  forecast: CompanyAladdin['forecast'],
) {
  const other = forecast.current;
  if (!current && !other) return forecast.priority;
  if (!current || !other) return undefined;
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
    current.report_ids.length === other.report_ids.length &&
    current.report_ids.every((id) => other.report_ids.includes(id))
    ? forecast.priority
    : undefined;
}
