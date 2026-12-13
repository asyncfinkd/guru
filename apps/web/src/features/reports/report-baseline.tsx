import {
  type ReportBaseline as Baseline,
  type ReportCheckpoint,
  type ReportGoal,
  type ReportReadiness,
  unwrap,
} from '@guru/api-client';
import type { TFunction } from 'i18next';
import {
  queryOptions,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Button, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { reveal, stepAnchor, stepTitle } from '../gates/sidebar-anchors';
import { CompanyGoalMetricLink } from '../starting-point/company-goal-metric-link';
import { StatusPill } from '../starting-point/status-pill';
import { reportBaselineKey, baselineAnchor } from './report-baseline-model';

const k = 'reports.baseline';
const linkCls =
  'text-sm font-medium text-brand underline-offset-2 hover:underline';

const reportBaselineQuery = (projectId: string, productId?: string) =>
  queryOptions({
    queryKey: reportBaselineKey(projectId, productId),
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/report/baseline', {
          params: { path: { id: projectId }, query: { product: productId } },
        }),
      ),
  });

/** A Gate 2 block of the checkpoint's readiness: a company sidebar step or a product service. */
const readinessTitle = (t: TFunction, key: string) =>
  key.startsWith('product-')
    ? t(`${k}.productReadiness.${key}`)
    : stepTitle(t, 'traffic-readiness', { key });

/** ru-RU, up to two decimals (legacy `g7ReportFormat`). */
const amountFormatter = new Intl.NumberFormat('ru-RU', {
  maximumFractionDigits: 2,
});
const amount = (value: string) => amountFormatter.format(Number(value));

/** ISO calendar date expressed with the report's local date order. */
const day = (iso: string) => iso.split('-').reverse().join('.');
/** `2026-12-06T10:00:00.123Z` → `2026-12-06 10:00:00 UTC` (legacy `g7ReportTime`). */
const stamp = (iso: string) => `${iso.slice(0, 10)} ${iso.slice(11, 19)} UTC`;

/**
 * «Точка отсчёта» of the company or of `productId` (docs/domain/03-calendar-reports-tools.md «Точка отсчёта (live
 * 2.3.526)»): the baseline checkpoint and its versions, «Текущая цель», «Показатели в Паспорте проекта →» and
 * «Зафиксировать точку отсчёта». Everything shown comes from the server.
 */
export function ReportBaseline({
  projectId,
  productId,
}: {
  projectId: string;
  productId?: string;
}) {
  const { t } = useTranslation();
  const query = useQuery(reportBaselineQuery(projectId, productId));
  const queryClient = useQueryClient();
  const [message, setMessage] = useState('');
  const [failed, setFailed] = useState(false);
  const capture = useMutation({
    mutationFn: () =>
      unwrap(
        api.POST('/api/projects/{id}/report/baseline/checkpoints', {
          params: { path: { id: projectId }, query: { product: productId } },
        }),
      ),
    onMutate: () => setMessage(''),
    onSuccess: (r) => {
      queryClient.setQueryData(
        reportBaselineKey(projectId, productId),
        r.baseline,
      );
      // «История развития» lists the new checkpoint.
      void queryClient.invalidateQueries({
        queryKey: ['project', projectId, 'report', 'sections'],
      });
      setFailed(false);
      setMessage(r.outcome === 'unchanged' ? t(`${k}.unchanged`) : '');
    },
    onError: () => {
      setFailed(true);
      setMessage(t(`${k}.failed`));
    },
  });
  if (query.isPending) return <Skeleton className='h-40' />;
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  const data: Baseline = query.data;
  const [first, ...later] = data.checkpoints;
  const companyMetricMissing = !productId && !data.goal.metric;
  return (
    <RememberedDetails
      id={baselineAnchor(productId)}
      open
      className='rounded-xl border border-line bg-surface'
    >
      <summary className='cursor-pointer px-5 py-4'>
        <span className='inline-flex flex-col gap-0.5 align-top'>
          <span className='flex flex-wrap items-center gap-2'>
            <strong className='text-sm font-semibold'>{t(`${k}.title`)}</strong>
            <StatusPill
              status={first ? 'ready' : 'not_started'}
              label={t(`${k}.status.${first ? 'recorded' : 'none'}`)}
            />
          </span>
          <span className='text-xs text-ink-muted'>{t(`${k}.purpose`)}</span>
        </span>
      </summary>
      <div className='flex flex-col items-start gap-3 border-t border-line px-5 py-4 text-sm'>
        {first ? (
          <Checkpoint
            projectId={projectId}
            productId={productId}
            item={first}
          />
        ) : (
          <p>
            <strong>{t(`${k}.empty.strong`)}</strong> {t(`${k}.empty.rest`)}
          </p>
        )}
        <div className='flex flex-col gap-1'>
          <p>
            {t(`${k}.currentGoal`)}{' '}
            {currentGoalLine(t, data.goal, data.goal_period)}
          </p>
          {companyMetricMissing && (
            <p>
              {t('startingPoint.goal.metricNotSelected')}.{' '}
              <CompanyGoalMetricLink projectId={projectId} />
            </p>
          )}
          <GoalSource
            projectId={projectId}
            productId={productId}
            goal={data.goal}
            mode={t(`${k}.mode.current`)}
          />
        </div>
        <Link
          to='/projects/$projectId/passport'
          params={{ projectId }}
          hash='passport-metrics-title'
          onClick={() => reveal({ id: 'passport-metrics-title' })}
          className='rounded-lg border border-line px-3 py-1.5 text-sm hover:bg-canvas'
        >
          {t(`${k}.passport`)}
        </Link>
        {later.length > 0 && (
          <RememberedDetails
            preference='report-baseline:ReportBaseline:2'
            className='w-full'
          >
            <summary className='cursor-pointer font-medium'>
              {t(`${k}.versions`, { count: later.length })}
            </summary>
            <div className='mt-2 flex flex-col gap-4'>
              {[...later].reverse().map((item) => (
                <Checkpoint
                  key={item.id}
                  projectId={projectId}
                  productId={productId}
                  item={item}
                />
              ))}
            </div>
          </RememberedDetails>
        )}
        <Button
          variant='secondary'
          onClick={() => capture.mutate()}
          disabled={capture.isPending}
        >
          {t(`${k}.capture.${failed ? 'retry' : first ? 'version' : 'first'}`)}
        </Button>
        <p role='status' className='text-ink-muted'>
          {message}
        </p>
      </div>
    </RememberedDetails>
  );
}

/** «<описание> · <цель> <показатель>» (legacy «Текущая цель» / «Цель» line). */
function currentGoalLine(
  t: TFunction,
  goal: ReportGoal,
  period: Baseline['goal_period'],
) {
  const title = goal.description || t(`${k}.noData`);
  const date = period?.start
    ? t(`${k}.goalPeriod.range`, {
        start: day(period.start),
        end: day(period.end),
      })
    : period
      ? t(`${k}.goalPeriod.deadline`, { end: day(period.end) })
      : t(`${k}.goalPeriod.unknown`);
  const target =
    goal.target == null ? null : currentTarget(t, goal.target, goal.metric);
  const weekly =
    period?.weekly_minimum == null
      ? null
      : t(`${k}.goalPeriod.weekly`, { value: amount(period.weekly_minimum) });
  return [title, date, target, weekly].filter(Boolean).join(' · ');
}

function currentTarget(
  t: TFunction,
  raw: string,
  metric: ReportGoal['metric'],
) {
  const value = amount(raw);
  if (metric === 'leads' || metric === 'sales') {
    return t(`${k}.goalPeriod.${metric}`, { count: Number(raw), value });
  }
  return metric
    ? `${value} ${t(`startingPoint.goal.metrics.${metric}`)}`
    : value;
}

function goalLine(t: TFunction, goal: ReportGoal) {
  const text = goal.description || t(`${k}.noData`);
  if (goal.target == null) return text;
  const metric = goal.metric
    ? t(`startingPoint.goal.metrics.${goal.metric}`)
    : t(`${k}.result`);
  return `${text} · ${amount(goal.target)} ${metric}`;
}

/** «Исторический снимок»: what was saved, and its sources as they are now. */
function Checkpoint({
  projectId,
  productId,
  item,
}: {
  projectId: string;
  productId?: string;
  item: ReportCheckpoint;
}) {
  const { t } = useTranslation();
  const { goal } = item;
  const sources = 1 + item.readiness.length;
  const mode = t(`${k}.mode.checkpoint`);
  const list = (
    <>
      <GoalSource
        projectId={projectId}
        productId={productId}
        goal={goal}
        mode={mode}
      />
      {item.readiness.map((r) => (
        <ReadinessSource
          key={r.key}
          projectId={projectId}
          row={r}
          mode={mode}
        />
      ))}
    </>
  );
  return (
    <div
      id={`report-checkpoint-${item.id}`}
      className='flex w-full flex-col gap-1'
    >
      <p>
        <strong>{t(`${k}.checkpoint`)}</strong> · {stamp(item.taken_at)} ·{' '}
        {item.name || t(`${k}.project`)}
      </p>
      <p>
        <strong>{t(`${k}.goal`)}</strong> {goalLine(t, goal)}
        {goal.deadline && ` · ${t(`${k}.until`, { date: goal.deadline })}`}
      </p>
      {goal.budget != null && (
        <p>{t(`${k}.budget`, { budget: amount(goal.budget) })}</p>
      )}
      <p>{t(`${k}.composition`)}</p>
      <RememberedDetails preference='report-baseline:Checkpoint'>
        <summary className='cursor-pointer font-medium'>
          {t(`${k}.details`)}
        </summary>
        <div className='mt-2 flex flex-col gap-1'>
          <p className='text-ink-muted'>{t(`${k}.detailsLead`)}</p>
          {sources === 1 ? (
            list
          ) : (
            <RememberedDetails preference='report-baseline:Checkpoint:2'>
              <summary className='cursor-pointer'>
                {t(`${k}.sources`, { count: sources })}
              </summary>
              <div className='mt-1 flex flex-col gap-1'>{list}</div>
            </RememberedDetails>
          )}
          {item.readiness.map((r) => (
            <p key={r.key}>
              {t(`${k}.readinessLine`, {
                title: readinessTitle(t, r.key),
                status: t(`startingPoint.status.${r.status}`),
              })}
            </p>
          ))}
          <p>{t(`${k}.facts`)}</p>
        </div>
      </RememberedDetails>
    </div>
  );
}

/** «<Режим> · Gate 0 · Цель · …» with «Открыть источник →» (the company goal, or the product's «Бизнес-цель»), or
 * why there is no source. */
function GoalSource({
  projectId,
  productId,
  goal,
  mode,
}: {
  projectId: string;
  productId?: string;
  goal: ReportGoal;
  mode: string;
}) {
  const { t } = useTranslation();
  const { state, label } = goal.source;
  const target = productId
    ? 'gate0-block-product-goal'
    : 'gate0-block-project-goal';
  return (
    <div className='flex flex-wrap items-baseline gap-x-3 text-ink-muted'>
      <span>
        {mode} ·{' '}
        {state === 'goal'
          ? t(`${k}.source.goal`, { label })
          : t(`${k}.source.${state}`, { id: label })}
      </span>
      {state === 'goal' && (
        <Link
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId, gateSlug: 'starting-point' }}
          hash={target}
          onClick={() => reveal({ id: target })}
          className={linkCls}
        >
          {t(`${k}.open`)}
        </Link>
      )}
    </div>
  );
}

/** «<Режим> · Gate 2 · Готовность · <блок>» with «Открыть источник →» to the block. */
function ReadinessSource({
  projectId,
  row,
  mode,
}: {
  projectId: string;
  row: ReportReadiness;
  mode: string;
}) {
  const { t } = useTranslation();
  const anchor = stepAnchor('traffic-readiness', row.key);
  return (
    <div className='flex flex-wrap items-baseline gap-x-3 text-ink-muted'>
      <span>
        {mode} ·{' '}
        {t(`${k}.source.readiness`, { title: readinessTitle(t, row.key) })}
      </span>
      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId, gateSlug: 'traffic-readiness' }}
        onClick={() => anchor && reveal(anchor)}
        className={linkCls}
      >
        {t(`${k}.open`)}
      </Link>
    </div>
  );
}
