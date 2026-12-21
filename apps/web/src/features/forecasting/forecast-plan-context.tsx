import type { Schemas } from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { reportFactHash } from '../evaluation/active-tool';
import { fmt, fmtDate, fmtDateTime } from '../evaluation/import-api';

type Context = Schemas['ForecastPlanContext'];
type Interval = Schemas['ForecastIntervalProgress'];

const k = 'forecasting.planContext';

function dates(period: Schemas['ReportFactPeriod']) {
  return `${fmtDate(period.start)} — ${fmtDate(period.end)}`;
}

export function ForecastPeriodSource({
  context,
  selected,
  busy,
  onSelect,
}: {
  context: Context;
  selected?: string | null;
  busy: boolean;
  onSelect: (id: string) => void;
}) {
  const { t } = useTranslation();
  const active = context.plans.find(
    (plan) => plan.version === context.active_plan_version,
  );
  return (
    <section className='flex flex-col gap-2 text-xs'>
      <p className='font-medium'>{t(`${k}.source.${context.period_source}`)}</p>
      {(context.plans.length > 0 || context.selection_unavailable) && (
        <label className='flex flex-col gap-1 self-start'>
          <span>{t(`${k}.choose`)}</span>
          <select
            value={context.selection_unavailable ? '' : (selected ?? '')}
            disabled={busy}
            onChange={(event) => onSelect(event.target.value)}
            className='max-w-full rounded-lg border border-line bg-surface px-2 py-1 text-sm'
          >
            <option value=''>{t(`${k}.automatic`)}</option>
            {context.plans.map((plan) => (
              <option key={plan.version} value={plan.version}>
                {plan.page_name} · {t(`evaluation.tools.${plan.tool}.label`)} ·{' '}
                {dates(plan.period)} · {fmtDateTime(plan.approved_at)}
              </option>
            ))}
          </select>
        </label>
      )}
      {context.selection_unavailable && (
        <p role='status' className='text-status-work'>
          {t(`${k}.unavailable`)}
        </p>
      )}
      {active && (
        <div className='flex flex-col gap-1 text-ink-muted'>
          <p>
            {active.page_name} · {t(`evaluation.tools.${active.tool}.label`)} ·{' '}
            {dates(active.period)}
            {active.campaign && ` · № ${active.campaign.external_id}`}
          </p>
          <p>
            {t(`${k}.approvedAt`, { date: fmtDateTime(active.approved_at) })}
            {' · '}
            {active.budget == null
              ? t(`${k}.amountMissing`)
              : `${fmt(active.budget)} ${active.currency || '—'}`}
            {' · '}
            {active.vat || t(`${k}.vatMissing`)}
          </p>
          {!context.plan_period_matches && <p>{t(`${k}.periodMismatch`)}</p>}
          {context.plan_period_matches &&
            active.budget != null &&
            active.currency.toUpperCase() !== 'RUB' && (
              <p>{t(`${k}.currencyMismatch`)}</p>
            )}
        </div>
      )}
    </section>
  );
}

export function ForecastPlanProgress({
  context,
  projectId,
  productId,
}: {
  context: Context;
  projectId: string;
  productId?: string;
}) {
  const { t } = useTranslation();
  const { goal_schedule: goal, progress } = context;
  const plan = context.plans.find(
    (plan) => plan.version === context.active_plan_version,
  );
  const noPlan = context.progress_issue === 'no_approved_plan';
  const planAnchor = productId ? 'g4-product-paid-tools' : 'g4-company-tools';
  const factsAnchor = plan && reportFactHash(plan.tool, productId);
  if (!goal && !plan) return null;
  return (
    <section className='flex flex-col gap-3 rounded-lg border border-line p-3 text-xs'>
      {goal && (
        <>
          <div className='flex flex-col gap-1'>
            <h3 className='text-sm font-semibold'>{t(`${k}.goalTitle`)}</h3>
            <p>
              {t(`forecasting.goal.metric.${goal.metric}`)} ·{' '}
              {dates(goal.period)}
              {' · '}
              {t(`${k}.goalVersion`, { version: goal.version })}
            </p>
            <p className='text-ink-muted'>
              {goal.interval_days
                ? t(`${k}.weekly`, {
                    value: fmt(goal.minimum),
                    total: fmt(goal.total),
                    intervals: goal.intervals,
                  })
                : t(`${k}.whole`, { value: fmt(goal.total) })}
            </p>
          </div>
          {context.progress_issue && (
            <p className='text-ink-muted'>
              {t(`${k}.issue.${context.progress_issue}`)}
            </p>
          )}
          {progress.length > 0 && (
            <ol className='flex flex-col gap-2'>
              {progress.map((interval) => (
                <ProgressRow key={interval.index} interval={interval} />
              ))}
            </ol>
          )}
        </>
      )}
      <PlanBudgetProgress context={context} />
      {(context.progress_issue || context.plan_period_matches) && (
        <Link
          to='/projects/$projectId/gates/$gateSlug'
          params={{
            projectId,
            gateSlug: noPlan ? 'implementation' : 'evaluation',
          }}
          hash={noPlan ? planAnchor : factsAnchor}
          className='self-start font-medium text-brand underline underline-offset-2'
        >
          {t(`${k}.${noPlan ? 'sourcePlan' : 'sourceFacts'}`)}
        </Link>
      )}
    </section>
  );
}

function PlanBudgetProgress({ context }: { context: Context }) {
  const { t } = useTranslation();
  const funds = context.budget_pace;
  if (!funds) {
    return context.plan_period_matches ? (
      <p className='text-ink-muted'>{t(`${k}.spendUnknown`)}</p>
    ) : null;
  }

  return (
    <dl className='grid gap-y-1 sm:grid-cols-[minmax(12rem,auto)_1fr] sm:gap-x-5'>
      <dt>{t(`${k}.spent`)}</dt>
      <dd>
        {fmt(funds.spent)} ₽ ·{' '}
        {t(`${k}.through`, {
          date: fmtDate(context.spend_complete_through),
        })}
      </dd>
      <dt>
        {t(`${k}.${Number(funds.remaining) < 0 ? 'overspent' : 'budgetLeft'}`)}
      </dt>
      <dd>{fmt(String(Math.abs(Number(funds.remaining))))} ₽</dd>
      {funds.per_remaining_result != null && (
        <>
          <dt>{t(`${k}.perRemaining`)}</dt>
          <dd>{fmt(funds.per_remaining_result)} ₽</dd>
        </>
      )}
      {funds.projected_shortfall != null && (
        <>
          <dt>{t(`${k}.shortfall`)}</dt>
          <dd>
            {t(`${k}.shortfallAtCost`, {
              extra: fmt(funds.projected_shortfall),
              cost: fmt(funds.measured_cost),
            })}
          </dd>
        </>
      )}
      {context.projected_result != null && (
        <>
          <dt>{t(`${k}.projection`)}</dt>
          <dd>
            {t(`${k}.projectedAtCost`, {
              count: fmt(context.projected_result),
              cost: fmt(funds.measured_cost),
            })}
          </dd>
        </>
      )}
    </dl>
  );
}

function ProgressRow({ interval }: { interval: Interval }) {
  const { t } = useTranslation();
  return (
    <li className='rounded-md border border-line p-2'>
      <p className='font-medium'>
        {dates(interval.period)} · {t(`${k}.status.${interval.status}`)}
      </p>
      <p className='mt-1 flex flex-wrap gap-x-3 gap-y-1 tabular-nums'>
        <span>{t(`${k}.minimum`, { value: fmt(interval.minimum) })}</span>
        <span>{t(`${k}.observed`, { value: fmt(interval.actual) })}</span>
        <span>{t(`${k}.remaining`, { value: fmt(interval.remaining) })}</span>
        <span>{t(`${k}.daysLeft`, { count: interval.days_left })}</span>
      </p>
      {interval.complete_through && (
        <p className='mt-1 text-ink-muted'>
          {t(`${k}.through`, { date: fmtDate(interval.complete_through) })}
          {' · '}
          {interval.current_daily != null &&
            t(`${k}.currentDaily`, { value: fmt(interval.current_daily) })}
          {interval.required_daily != null &&
            ` · ${t(`${k}.requiredDaily`, { value: fmt(interval.required_daily) })}`}
        </p>
      )}
    </li>
  );
}
