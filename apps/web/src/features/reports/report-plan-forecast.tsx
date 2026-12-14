import type { Schemas } from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { reportFactHash } from '../evaluation/active-tool';
import { fmt, fmtDate, fmtDateTime } from '../evaluation/import-api';
import { useOpenTarget } from '../navigator/use-open-target';

type Comparison = Schemas['CampaignReportComparison'];
type Goal = Schemas['ForecastGoalAssessment'];

const k = 'reports.sections.comparison';
const cell = 'px-2 py-1 text-left align-top';
const number = 'px-2 py-1 text-right align-top tabular-nums';
const links = 'self-start text-brand underline underline-offset-2';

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
            hash={reportFactHash(scope.tool, scope.product_id, scope.page_key)}
            title={row.report_id}
            className={links}
          >
            {row.report_name || t(`${k}.factSource`)}
          </Link>
        )}
      </div>
      <ComparisonMetrics metrics={row.metrics} />
      {row.goal && <GoalIntervals goal={row.goal} />}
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

function GoalIntervals({ goal }: { goal: Goal }) {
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
              ].map((column) => (
                <th scope='col' key={column} className={cell}>
                  {t(`${k}.columns.${column}`)}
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
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}
