import type { CompanyForecast, Schemas } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { Alert, Card, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { fmt, fmtDate } from '../evaluation/import-api';
import { StatusPill } from '../starting-point/status-pill';
import { priorityTarget } from './priority-target';
import {
  matchingPriority,
  overviewStatus,
  overviewMessages,
  goalUnit,
} from './forecast-overview-model';
import { aladdinQuery, forecastQuery, type ForecastScope } from './scope';
import { PrioritySourceLink } from './priority-source-link';
import { goalTarget, type Target } from './targets';

const k = 'forecasting.overview';
const pillStatus = {
  ready: 'ready',
  behind: 'problem',
  unknown: 'in_progress',
  limited: 'in_progress',
} as const;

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
    recommendation &&
    (recommendation.metric === data.goal.metric ||
      recommendation.priority?.choice.kind === 'review_tool')
      ? matchingPriority(data.plan_context.current, recommendation)
      : undefined;
  return <ForecastOverviewCard scope={scope} data={data} priority={priority} />;
}

function overviewTarget(
  scope: ForecastScope,
  data: CompanyForecast,
  choice?: Schemas['ActionChoice'],
): Target {
  if (!data.goal.valid && choice?.kind !== 'review_tool')
    return goalTarget(!!scope.product);
  if (!choice) return { gateSlug: 'forecasting', hash: 'command-goal' };
  return priorityTarget(
    choice.kind,
    scope,
    data.plan_context.current,
    decisiveEvidence(choice),
  );
}

function decisiveEvidence(choice?: Schemas['ActionChoice']) {
  return choice?.decisive == null
    ? undefined
    : choice.evidence?.[choice.decisive];
}

function overviewBasis(
  choice: Schemas['ActionChoice'] | undefined,
  fallback: string,
): string[] {
  const selected = choice?.formats?.find((format) => format.selected);
  if (selected)
    return [
      `forecasting.priority.certainty.${selected.certainty}`,
      `forecasting.priority.reason.${selected.reason}`,
    ];
  const decisive = decisiveEvidence(choice);
  return [
    decisive ? `forecasting.priority.evidence.${decisive.kind}` : fallback,
  ];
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
  const unit = goalUnit(metric);
  const status = overviewStatus(data);
  const messages = overviewMessages(data, priority);
  const choice = priority?.choice;
  const basis = overviewBasis(choice, messages.basis);
  const target = overviewTarget(scope, data, choice);
  return (
    <Card id='summary' className='flex min-w-0 flex-col gap-3 p-4 sm:p-5'>
      <div aria-live='polite' className='flex min-w-0 flex-col gap-2'>
        <div className='flex flex-wrap items-center gap-2'>
          <h2 className='text-base font-semibold sm:text-lg'>
            {t('forecasting.aladdin.forecastTitle')}
          </h2>
          <StatusPill status={pillStatus[status]} label={t(`${k}.${status}`)} />
        </div>
        <p className='break-words text-xs text-ink-muted sm:text-sm'>
          {scope.product?.name ?? t('forecasting.company')}
          {current &&
            ` · ${t(`evaluation.tools.${current.tool}.label`)} · ${current.campaign.name}`}{' '}
          ·{' '}
          {deadline
            ? t(`${k}.deadline`, { date: fmtDate(deadline) })
            : t(`${k}.noDeadline`)}
          {metric && ` · ${t(`forecasting.goal.metric.${metric}`)}${unit}`}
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
              {estimate?.complete_through && (
                <span className='block text-xs font-normal text-ink-muted'>
                  {t(`${k}.through`, {
                    date: fmtDate(estimate.complete_through),
                  })}
                </span>
              )}
            </dd>
          </div>
          <div className='min-w-0'>
            <dt className='text-xs text-ink-muted'>{t(`${k}.forecast`)}</dt>
            <dd className='mt-1 break-words text-lg font-semibold sm:text-2xl'>
              {fmt(estimate?.projected)}
            </dd>
          </div>
        </dl>
      </div>
      <div
        aria-live='polite'
        className='flex flex-col gap-3 border-t border-line pt-3 sm:flex-row sm:items-center sm:justify-between'
      >
        <div className='min-w-0'>
          <p className='text-xs text-ink-muted'>{t(`${k}.next`)}</p>
          <p className='mt-0.5 break-words text-sm font-semibold'>
            {t(messages.action)}
          </p>
          <p className='mt-1 text-xs text-ink-muted sm:text-sm'>
            {basis.map((key) => t(key)).join(' · ')}
          </p>
          {choice && (
            <p className='mt-1 text-xs text-ink-muted'>
              {t(`${k}.review`, { date: fmtDate(choice.review_on) })}
            </p>
          )}
        </div>
        <PrioritySourceLink
          scope={scope}
          target={target}
          label={t(messages.open)}
          className='inline-flex min-h-10 shrink-0 items-center justify-center rounded-lg bg-brand px-4 py-2 text-sm font-medium text-on-brand hover:bg-brand-hover'
        />
      </div>
    </Card>
  );
}
