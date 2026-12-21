import type {
  CompanyAladdin,
  CompanyForecast,
  Schemas,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { Alert, Card, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { fmt, fmtDate } from '../evaluation/import-api';
import { StatusPill } from '../starting-point/status-pill';
import { priorityTarget } from './priority-target';
import { aladdinQuery, forecastQuery, type ForecastScope } from './scope';
import { TargetLink } from './target-link';
import { goalTarget, type Target } from './targets';

const k = 'forecasting.overview';

/** A recommendation is displayed only with the same current plan, goal and fact it evaluated. */
export function matchingPriority(
  current: Schemas['CurrentForecast'] | null | undefined,
  forecast: CompanyAladdin['forecast'],
) {
  const other = forecast.current;
  if (!current && !other) return forecast.priority;
  if (!current || !other) return undefined;
  return current.plan_version === other.plan_version &&
    current.campaign.external_id === other.campaign.external_id &&
    current.page_key === other.page_key &&
    current.tool === other.tool &&
    current.schedule.version === other.schedule.version &&
    current.schedule.metric === other.schedule.metric &&
    current.schedule.period.start === other.schedule.period.start &&
    current.schedule.period.end === other.schedule.period.end &&
    current.checked_at === other.checked_at &&
    current.estimate.actual === other.estimate.actual &&
    current.estimate.projected === other.estimate.projected &&
    current.estimate.gap === other.estimate.gap &&
    current.estimate.bottleneck === other.estimate.bottleneck &&
    current.report_ids.length === other.report_ids.length &&
    current.report_ids.every((id) => other.report_ids.includes(id))
    ? forecast.priority
    : undefined;
}

export function ForecastOverview({ scope }: { scope: ForecastScope }) {
  const { t } = useTranslation();
  const forecast = useQuery(forecastQuery(scope));
  const aladdin = useQuery(aladdinQuery(scope));
  if (forecast.isPending) return <Skeleton className='h-48' />;
  if (forecast.isError)
    return <Alert>{errorMessage(forecast.error, t('errors.generic'))}</Alert>;
  const data = forecast.data;
  const recommendation = aladdin.data?.forecast;
  const priority =
    recommendation && recommendation.metric === data.goal.metric
      ? matchingPriority(data.plan_context.current, recommendation)
      : undefined;
  return <ForecastOverviewCard scope={scope} data={data} priority={priority} />;
}

export function ForecastOverviewCard({
  scope,
  data,
  priority,
}: {
  scope: ForecastScope;
  data: CompanyForecast;
  priority?: Schemas['PriorityAction'];
}) {
  const { t } = useTranslation();
  const current = data.plan_context.current;
  const estimate = current?.estimate;
  const metric = current?.schedule.metric ?? data.goal.metric;
  const deadline = current?.schedule.period.end ?? data.goal.deadline;
  const missingGoal = !data.goal.valid;
  const status =
    estimate?.projected == null ||
    estimate.gap == null ||
    estimate.bottleneck === 'missing_fact' ||
    estimate.bottleneck === 'missing_budget'
      ? 'unknown'
      : Number(estimate.gap) > 0 || current?.missed_intervals
        ? 'behind'
        : 'ready';
  const choice = priority?.choice;
  const target: Target = missingGoal
    ? goalTarget(!!scope.product)
    : choice
      ? priorityTarget(choice.kind, scope, current)
      : { gateSlug: 'forecasting', hash: 'command-goal' };
  const action = missingGoal
    ? t(`${k}.setGoal`)
    : choice
      ? t(`forecasting.priority.kind.${choice.kind}`)
      : t(`${k}.checkSource`);
  return (
    <Card id='summary' className='flex min-w-0 flex-col gap-3 p-4 sm:p-5'>
      <div aria-live='polite' className='flex min-w-0 flex-col gap-2'>
        <div className='flex flex-wrap items-center gap-2'>
          <h2 className='text-base font-semibold sm:text-lg'>
            {t('forecasting.aladdin.forecastTitle')}
          </h2>
          <StatusPill
            status={
              status === 'ready'
                ? 'ready'
                : status === 'behind'
                  ? 'problem'
                  : 'in_progress'
            }
            label={t(`${k}.${status}`)}
          />
        </div>
        <p className='break-words text-xs text-ink-muted sm:text-sm'>
          {scope.product?.name ?? t('forecasting.company')}
          {current &&
            ` · ${t(`evaluation.tools.${current.tool}.label`)} · ${current.campaign.name}`}{' '}
          ·{' '}
          {deadline
            ? t(`${k}.deadline`, { date: fmtDate(deadline) })
            : t(`${k}.noDeadline`)}
          {metric && ` · ${t(`forecasting.goal.metric.${metric}`)}`}
        </p>
        <dl className='grid min-w-0 grid-cols-3 gap-2 sm:gap-4'>
          <div className='min-w-0'>
            <dt className='text-xs text-ink-muted'>{t(`${k}.goal`)}</dt>
            <dd className='mt-1 break-words text-lg font-semibold sm:text-2xl'>
              {fmt(estimate?.target ?? data.goal.target)}
            </dd>
          </div>
          <div className='min-w-0'>
            <dt className='text-xs text-ink-muted'>{t(`${k}.fact`)}</dt>
            <dd className='mt-1 break-words text-lg font-semibold sm:text-2xl'>
              {fmt(estimate?.actual)}
            </dd>
            {estimate?.complete_through && (
              <small className='text-xs text-ink-muted'>
                {t(`${k}.through`, {
                  date: fmtDate(estimate.complete_through),
                })}
              </small>
            )}
          </div>
          <div className='min-w-0'>
            <dt className='text-xs text-ink-muted'>{t(`${k}.forecast`)}</dt>
            <dd className='mt-1 break-words text-lg font-semibold sm:text-2xl'>
              {fmt(estimate?.projected)}
            </dd>
          </div>
        </dl>
      </div>
      <div className='flex flex-col gap-3 border-t border-line pt-3 sm:flex-row sm:items-center sm:justify-between'>
        <div className='min-w-0'>
          <p className='text-xs text-ink-muted'>{t(`${k}.next`)}</p>
          <p className='mt-0.5 break-words text-sm font-semibold'>{action}</p>
          <p className='mt-1 text-xs text-ink-muted sm:text-sm'>
            {missingGoal
              ? t(`${k}.goalMissing`)
              : estimate
                ? t(
                    `forecasting.aladdin.current.bottleneck.${estimate.bottleneck}`,
                  )
                : t(`${k}.sourceMissing`)}
          </p>
          {choice && (
            <p className='mt-1 text-xs text-ink-muted'>
              {t(`${k}.review`, { date: fmtDate(choice.review_on) })}
            </p>
          )}
        </div>
        <TargetLink
          projectId={scope.projectId}
          target={target}
          label={missingGoal ? t(`${k}.openGoal`) : t(`${k}.openStep`)}
          className='inline-flex min-h-10 shrink-0 items-center justify-center rounded-lg bg-brand px-4 py-2 text-sm font-medium text-on-brand hover:bg-brand-hover'
        />
      </div>
    </Card>
  );
}
