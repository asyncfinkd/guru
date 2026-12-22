import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { api, errorMessage } from '../../lib/api';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { directReportHash, reportFactHash } from '../evaluation/active-tool';
import { fmt, fmtDate, fmtDateTime } from '../evaluation/import-api';
import { useOpenTarget } from '../navigator/use-open-target';

type Comparison = Schemas['CampaignReportComparison'];
type Goal = Schemas['ForecastGoalAssessment'];

const k = 'reports.sections.comparison';
const cell = 'px-2 py-1 text-left align-top';
const number = 'px-2 py-1 text-right align-top tabular-nums';
const links = 'self-start text-brand underline underline-offset-2';

function sourceHash(
  scope: Comparison['scope'],
  reportId: string | null | undefined,
  period: Schemas['ReportFactPeriod'],
) {
  return reportId &&
    (scope.tool === 'yandex_search' || scope.tool === 'yandex_rsya')
    ? directReportHash(
        scope.tool,
        scope.product_id,
        scope.source_id,
        scope.page_key,
        reportId,
        period,
      )
    : reportFactHash(scope.tool, scope.product_id, scope.page_key);
}

function range(period: Schemas['ReportFactPeriod']) {
  return `${fmtDate(period.start)} — ${fmtDate(period.end)}`;
}

function delta(value?: string | null, percent?: string | null) {
  if (value == null) return '—';
  const signed = (amount: string) =>
    `${Number(amount) > 0 ? '+' : ''}${fmt(amount)}`;
  return percent == null
    ? signed(value)
    : `${signed(value)} (${signed(percent)} %)`;
}

export function ReportPlanForecast({
  rows,
  projectId,
}: {
  rows: Comparison[];
  projectId: string;
}) {
  const { t } = useTranslation();
  if (rows.length === 0)
    return <p className='text-ink-muted'>{t(`${k}.empty`)}</p>;
  return (
    <div className='flex w-full min-w-0 flex-col gap-3'>
      {rows.map((row) => (
        <CampaignComparison
          key={JSON.stringify([
            row.scope.source_id,
            row.scope.tool,
            row.scope.page_key,
            row.scope.page_url,
            row.period.start,
            row.period.end,
            row.plan_id,
            row.forecast_id,
            row.report_id,
          ])}
          row={row}
          projectId={projectId}
        />
      ))}
    </div>
  );
}

function CampaignComparison({
  row,
  projectId,
}: {
  row: Comparison;
  projectId: string;
}) {
  const { t } = useTranslation();
  const open = useOpenTarget(projectId);
  const scope = row.scope;
  return (
    <article className='flex min-w-0 flex-col gap-2 rounded-lg border border-line p-3 text-xs'>
      <h5 className='text-sm font-semibold'>
        {row.campaign_name} · {t(`evaluation.tools.${scope.tool}.label`)} ·{' '}
        {range(row.period)}
      </h5>
      <p className='break-all text-ink-muted'>
        {scope.page_name === scope.page_url
          ? scope.page_url
          : `${scope.page_name} · ${scope.page_url}`}
      </p>
      <div className='flex flex-wrap gap-x-4 gap-y-1'>
        {row.plan_at && (
          <span title={row.plan_id ?? undefined}>
            {t(`${k}.planAt`, { date: fmtDateTime(row.plan_at) })}
          </span>
        )}
        {row.forecast_at && (
          <button
            type='button'
            className={links}
            title={row.forecast_plan_id ?? undefined}
            onClick={() =>
              void open({
                page: { gate: 'forecasting' },
                selector: `#campaign-forecast-${row.forecast_id}`,
                productId: scope.product_id ?? undefined,
              })
            }
          >
            {t(`${k}.forecastAt`, { date: fmtDateTime(row.forecast_at) })}
          </button>
        )}
        {row.report_id && (
          <Link
            to='/projects/$projectId/gates/$gateSlug'
            params={{ projectId, gateSlug: 'evaluation' }}
            hash={sourceHash(scope, row.report_id, row.period)}
            title={row.report_id}
            className={links}
          >
            {row.report_name || t(`${k}.factSource`)}
          </Link>
        )}
      </div>
      <ComparisonMetrics metrics={row.metrics} />
      <GoalSummary row={row} />
      {row.goal && (
        <GoalIntervals
          goal={row.goal}
          sources={row.goal_sources}
          projectId={projectId}
          scope={row.scope}
        />
      )}
      {!!row.changes.length && (
        <DecisionHistory row={row} projectId={projectId} />
      )}
    </article>
  );
}

function formatMetric(value: string | null | undefined, unit?: string | null) {
  if (value == null || !unit) return fmt(value);
  return `${fmt(value)} ${unit === 'RUB' ? '₽' : unit}`;
}

function ComparisonMetrics({ metrics }: { metrics: Comparison['metrics'] }) {
  const { t } = useTranslation();
  return (
    <div className='overflow-x-auto'>
      <table className='w-full'>
        <thead>
          <tr>
            {[
              'metric',
              'plan',
              'forecast',
              'fact',
              'planChange',
              'forecastChange',
            ].map((column) => (
              <th
                key={column}
                scope='col'
                className={column === 'metric' ? cell : number}
              >
                {t(`${k}.columns.${column}`)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {metrics.map((row) => (
            <tr key={row.metric} className='border-t border-line'>
              <th scope='row' className={`${cell} font-normal`}>
                {t(`reports.sections.dynamics.metric.${row.metric}`)}
              </th>
              <td className={number}>
                {formatMetric(
                  row.plan,
                  row.metric === 'ad_spend' ? row.plan_unit : null,
                )}
              </td>
              <td className={number}>
                {formatMetric(
                  row.forecast,
                  row.metric === 'ad_spend' ? row.forecast_unit : null,
                )}
              </td>
              <td className={number}>
                {formatMetric(
                  row.fact,
                  row.metric === 'ad_spend' ? row.unit : null,
                )}
              </td>
              <td className={number}>
                {row.plan_reason
                  ? t(`evaluation.approved.reasons.${row.plan_reason}`)
                  : delta(row.plan_difference, row.plan_percent)}
              </td>
              <td className={number}>
                {row.forecast_reason
                  ? t(`${k}.reason.${row.forecast_reason}`)
                  : delta(row.forecast_difference, row.forecast_percent)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function GoalSummary({ row }: { row: Comparison }) {
  const { t } = useTranslation();
  const binding = row.goal_binding;
  if (!binding)
    return row.goal ? null : (
      <p className='text-ink-muted'>{t('evaluation.directGoal.noSelection')}</p>
    );
  const { snapshot, selected_at } = binding;
  const saved = snapshot.goal;
  return (
    <section className='border-t border-line pt-2'>
      <p>
        {t(`${k}.goalVersion`, {
          metric: t(`forecasting.goal.metric.${saved.metric}`),
          version: saved.version,
        })}{' '}
        · <time dateTime={selected_at}>{fmtDateTime(selected_at)}</time>
      </p>
      {snapshot.description && <p>{snapshot.description}</p>}
      {(
        [
          ['budget', snapshot.budget],
          ['allowedCost', snapshot.allowed_cost],
          ['plannedSales', snapshot.planned_sales],
        ] as const
      )
        .filter(([, value]) => value != null)
        .map(([field, value]) => (
          <p key={field}>
            {t(`startingPoint.productGoal.fields.${field}`)}: {fmt(value)}
          </p>
        ))}
      {!row.goal && (
        <p>
          {t(`${k}.whole`, {
            plan: fmt(saved.target),
            fact: '—',
            result: t(`${k}.reason.no_fact`),
          })}
        </p>
      )}
    </section>
  );
}

function GoalIntervals({
  goal,
  sources,
  projectId,
  scope,
}: {
  goal: Goal;
  sources: Comparison['goal_sources'];
  projectId: string;
  scope: Comparison['scope'];
}) {
  const { t } = useTranslation();
  return (
    <section className='flex min-w-0 flex-col gap-1 border-t border-line pt-2'>
      <h6 className='font-semibold'>
        {t(`${k}.goalVersion`, {
          metric: t(`forecasting.goal.metric.${goal.schedule.metric}`),
          version: goal.schedule.version,
        })}
      </h6>
      <p>
        {t(`${k}.whole`, {
          plan: fmt(goal.schedule.total),
          fact: fmt(goal.total_actual),
          result: t(`${k}.result.${goal.total_result}`),
        })}
      </p>
      {goal.schedule.interval_days != null && (
        <p>
          {t(`${k}.intervalResult`, {
            result: t(`${k}.result.${goal.interval_result}`),
          })}
        </p>
      )}
      <div className='overflow-x-auto'>
        <table className='w-full'>
          <thead>
            <tr>
              {[
                'period',
                'minimum',
                'fact',
                'change',
                'complete',
                'status',
                'source',
              ].map((column) => (
                <th scope='col' key={column} className={cell}>
                  {column === 'source'
                    ? t(`${k}.factSource`)
                    : t(`${k}.columns.${column}`)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {goal.intervals.map((row) => (
              <tr className='border-t border-line' key={row.index}>
                <th scope='row' className={`${cell} font-normal`}>
                  {range(row.period)}
                </th>
                <td className={cell}>{fmt(row.minimum)}</td>
                <td className={cell}>{fmt(row.actual)}</td>
                <td className={cell}>{delta(row.difference)}</td>
                <td className={cell}>{fmtDate(row.complete_through) || '—'}</td>
                <td className={cell}>
                  {t(`forecasting.planContext.status.${row.status}`)}
                </td>
                <td className={cell}>
                  <IntervalEvidence
                    projectId={projectId}
                    scope={scope}
                    source={sources.find(
                      (source) =>
                        source.period.start === row.period.start &&
                        source.period.end === row.complete_through,
                    )}
                  />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}

function IntervalEvidence({
  source,
  projectId,
  scope,
}: {
  source?: Comparison['goal_sources'][number];
  projectId: string;
  scope: Comparison['scope'];
}) {
  if (!source) return '—';
  return (
    <div title={source.report_id}>
      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId, gateSlug: 'evaluation' }}
        hash={sourceHash(scope, source.report_id, source.period)}
        className={links}
      >
        {source.source}
      </Link>
      <div>{source.basis.coverage}</div>
      <div>{fmtDateTime(source.checked_at)}</div>
    </div>
  );
}

function DecisionHistory({
  row,
  projectId,
}: {
  row: Comparison;
  projectId: string;
}) {
  const { t } = useTranslation();
  const open = useOpenTarget(projectId);
  const client = useQueryClient();
  const [picked, setPicked] = useState('');
  const key = 'evaluation.blocks.journal';
  const link = useMutation({
    mutationFn: (id: string) =>
      unwrap(
        api.POST('/api/projects/{id}/report/forecast-changes', {
          params: { path: { id: projectId } },
          body: {
            forecast_id: row.forecast_id!,
            iteration_id: id,
            product_id: row.scope.product_id,
          },
        }),
      ),
    onSuccess: () => {
      setPicked('');
      return client.invalidateQueries({
        queryKey: ['project', projectId, 'report', 'sections'],
      });
    },
  });
  const linked = row.changes.filter((change) => change.linked);
  const available = row.changes.filter((change) => !change.linked);
  return (
    <section className='border-t border-line pt-2 flex flex-col gap-2'>
      <h6 className='font-semibold'>{t(`${key}.title`)}</h6>
      {linked.map((change) => (
        <div key={change.id} className='flex flex-col gap-1'>
          <button
            type='button'
            className={links}
            onClick={() =>
              void open({
                page: { gate: 'evaluation' },
                selector: `#evaluation-iteration-${change.id}`,
                parent: `section[data-gate-scope="${row.scope.product_id ? 'product' : 'company'}"] [data-evaluation-block="journal"]`,
                productId: row.scope.product_id ?? undefined,
              })
            }
          >
            {fmtDate(change.change_date)} · {change.after}
          </button>
          <p>
            {t(`${key}.targetMetrics.${change.metric}`)} ·{' '}
            {t(`${key}.iterationStatuses.${change.status}`)} ·{' '}
            {change.check_date ? fmtDate(change.check_date) : '—'}
          </p>
          {change.outcome && <p>{change.outcome}</p>}
        </div>
      ))}
      {available.length > 0 && (
        <div className='flex flex-wrap gap-2'>
          <select
            aria-label={t(`${key}.form.title`)}
            className='min-w-0 max-w-full rounded border border-line bg-surface p-1'
            value={picked}
            onChange={(e) => setPicked(e.target.value)}
          >
            <option value=''>{t('evaluation.approved.unlinked')}</option>
            {available.map((change) => (
              <option key={change.id} value={change.id}>
                {fmtDate(change.change_date)} · {change.after.slice(0, 120)}
              </option>
            ))}
          </select>
          <button
            className='text-brand underline'
            type='button'
            disabled={!picked || link.isPending}
            onClick={() => link.mutate(picked)}
          >
            {t(`${key}.form.save`)}
          </button>
        </div>
      )}
      {link.isError && (
        <p className='text-status-problem'>
          {errorMessage(link.error, t('errors.generic'))}
        </p>
      )}
    </section>
  );
}
