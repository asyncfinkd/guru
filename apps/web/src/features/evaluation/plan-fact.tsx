import { DirectGoalFacts } from './direct-goal-facts';
import type {
  EvalObservationView,
  EvalPlanLine,
  EvalToolData,
  EvaluationDataView,
  EvaluationTool,
} from '@guru/api-client';
import { useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { errorMessage } from '../../lib/api';
import { evaluationKey, fmt, fmtDate } from './import-api';
import { percent, setPlanLink } from './plan-api';
import { ApprovedComparisons } from './approved-comparison';

const a = 'evaluation.active';
const p = `${a}.plan`;
const c = `${a}.compare`;
const note = 'text-xs text-ink-muted';
const cell = 'px-2 py-1.5';
const card =
  'flex flex-col gap-2 rounded-md border border-line px-3 py-2 text-xs';
const disclosure = 'rounded-md border border-line';
const summary = 'cursor-pointer px-3 py-2 text-xs font-medium';
const SOURCES = [
  'starting-point',
  'analytics',
  'traffic-readiness',
  'implementation',
  'forecasting',
] as const;
const MONEY = new Set(['spend', 'actual_revenue']);

/** A value with its unit, «Нет данных» when unknown (legacy `g5EvalFormat`). */
function useFormat() {
  const { t } = useTranslation();
  return (value: string | null | undefined, unit = '') =>
    value === null || value === undefined
      ? t(`${c}.noData`)
      : `${fmt(value)}${unit ? ` ${unit}` : ''}`;
}

/** A plan line «<кампания> · <статус> · бюджет <…> · ID <…>». */
function lineText(
  t: (k: string, o?: Record<string, unknown>) => string,
  l: EvalPlanLine,
): string {
  return t(`${p}.line`, {
    name: l.campaign_name || l.key,
    status: l.launch_status
      ? t(`${p}.launchStatuses.${l.launch_status}`)
      : t(`${p}.noStatus`),
    budget: l.budget || t(`${p}.noBudget`),
    key: l.key,
  });
}

/**
 * «План и прогноз» (docs/domain/02-gates-3-5.md «Plan, fact and deviation»): per observation the plan check with
 * «Подтверждённая связь с кампанией Gate3», the forecast line and the source gates; then the tool's Gate 3 plan
 * lines and «Открыть связанные инструменты Gate3».
 */
export function PlanSection({
  projectId,
  tool,
  view,
  productId,
}: {
  projectId: string;
  productId: string | null;
  tool: EvaluationTool;
  view: EvaluationDataView | undefined;
}) {
  const { t } = useTranslation();
  const obs = view?.tools.find((x) => x.tool === tool)?.observations ?? [];
  const lines = (view?.plans ?? []).filter((l) => l.tool === tool);
  return (
    <>
      {tool === 'yandex_rsya' && (
        <ApprovedComparisons
          projectId={projectId}
          productId={productId}
          placement={tool}
          mode='link'
        />
      )}
      {obs
        .filter(
          (o) =>
            tool !== 'yandex_rsya' ||
            o.plan_key ||
            lines.some((line) => line.product_id === o.product_id),
        )
        .map((o, n) => (
          <PlanDetails
            key={n}
            projectId={projectId}
            tool={tool}
            o={o}
            plans={view?.plans ?? []}
          />
        ))}
      {lines.map((l) => (
        <p key={l.key} className='text-xs' data-evaluation-plan-line={l.key}>
          {lineText(t, l)}
        </p>
      ))}
      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId, gateSlug: 'implementation' }}
        className='self-start text-xs font-medium underline underline-offset-2'
      >
        {t(`${p}.open`)}
      </Link>
    </>
  );
}

function PlanDetails({
  projectId,
  tool,
  o,
  plans,
}: {
  projectId: string;
  tool: EvaluationTool;
  o: EvalObservationView;
  plans: EvalPlanLine[];
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const options = plans.filter(
    (l) => o.product_id && l.product_id === o.product_id,
  );
  const change = async (key: string) => {
    setBusy(true);
    setError(null);
    try {
      await setPlanLink(projectId, {
        campaign_id: o.campaign_id,
        tool,
        plan_key: key || null,
      });
      await qc.invalidateQueries({ queryKey: evaluationKey(projectId) });
    } catch (e) {
      setError(errorMessage(e, t('errors.generic')));
    } finally {
      setBusy(false);
    }
  };
  return (
    <RememberedDetails
      preference={`plan:${o.campaign_id}:${o.period_start}:${o.period_end}`}
      className={disclosure}
      data-evaluation-plan={o.campaign_id}
    >
      <summary className={summary}>{t(`${p}.details`)}</summary>
      <div className='flex flex-col gap-2 border-t border-line px-3 py-2 text-xs'>
        <p>
          {o.plan_reason
            ? t(`${p}.reasons.${o.plan_reason}`)
            : t(`${p}.confirmed`)}
        </p>
        {options.length > 0 && (
          <label className='flex flex-col gap-1 font-medium'>
            {t(`${p}.link`)}
            <select
              className='rounded-md border border-line bg-surface px-2 py-1.5 text-sm'
              value={o.plan_key ?? ''}
              disabled={busy}
              onChange={(e) => void change(e.target.value)}
            >
              <option value=''>{t(`${p}.noLink`)}</option>
              {options.map((l) => (
                <option key={l.key} value={l.key}>
                  {t(`${p}.option`, {
                    name: l.campaign_name || l.key,
                    key: l.key,
                  })}
                </option>
              ))}
            </select>
          </label>
        )}
        {busy && <p className={note}>{t(`${p}.saving`)}</p>}
        {error && (
          <p role='alert' className='text-xs text-danger'>
            {error}
          </p>
        )}
        <p>{t(`${p}.forecastNone`)}</p>
        <p>{t(`${p}.notHistorical`)}</p>
        <p className='flex flex-wrap gap-2'>
          {SOURCES.map((g) => (
            <Link
              key={g}
              to='/projects/$projectId/gates/$gateSlug'
              params={{ projectId, gateSlug: g }}
              className='rounded-lg border border-line px-2 py-1'
            >
              {t(`${p}.sources.${g}`)}
            </Link>
          ))}
        </p>
      </div>
    </RememberedDetails>
  );
}

/**
 * «План, факт и отклонение»: «Совокупно · <инструмент>» per compatible slice group, then per observation its card
 * with «Показатель / единица · План · Факт · Отклонение», «Динамика сопоставимого периода» and «Финансовая оценка»;
 * the closing line live shows.
 */
export function CompareSection({ state }: { state: EvalToolData | undefined }) {
  const { t } = useTranslation();
  const f = useFormat();
  const tool = state?.tool;
  return (
    <>
      {(state?.totals ?? []).map((g, n) => (
        <p key={n} className='text-xs' data-evaluation-total>
          <strong>
            {t(`${c}.total`, { tool: t(`evaluation.tools.${tool}.name`) })}
          </strong>{' '}
          {t(`${c}.totalLine`, {
            start: fmtDate(g.period_start),
            end: fmtDate(g.period_end),
            metrics: g.metrics
              .map(
                (m) =>
                  `${t(`${a}.metrics.${m.metric}`)}: ${f(m.value, m.metric === 'spend' ? g.currency : t(`${c}.units.other`))}`,
              )
              .join('; '),
            revenue: f(g.revenue, g.currency),
            profit: f(g.profit, g.currency),
            romi: f(percent(g.romi), '%'),
          })}
        </p>
      ))}
      {(state?.observations ?? []).map((o, n) => (
        <CompareCard key={n} o={o} />
      ))}
      <p className={note}>{t(`${c}.empty`)}</p>
    </>
  );
}

/** The unit of a metric row: the currency for money, else «показов», «кликов» … «шт.». */
function useUnit() {
  const { t } = useTranslation();
  return (o: EvalObservationView, metric: string) =>
    MONEY.has(metric)
      ? o.currency || t(`${p}.noCurrency`)
      : t(`${c}.units.${metric}`, { defaultValue: t(`${c}.units.other`) });
}

function MetricTable({ o, plan }: { o: EvalObservationView; plan: boolean }) {
  const { t } = useTranslation();
  const f = useFormat();
  const unit = useUnit();
  const heads = t(`${c}.columns`, { returnObjects: true }) as string[];
  const shown = plan ? heads : [heads[0], heads[2]];
  return (
    <div className='overflow-x-auto'>
      <table className='w-full text-left text-xs'>
        <thead>
          <tr className='border-b border-line text-ink-muted uppercase'>
            {shown.map((h) => (
              <th key={h} scope='col' className={`${cell} font-medium`}>
                {h}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {o.rows.map((r) => (
            <tr key={r.metric} className='border-b border-line last:border-0'>
              <th scope='row' className={`${cell} font-normal`}>
                {t(`${a}.metrics.${r.metric}`)}{' '}
                <small className='text-ink-muted'>{unit(o, r.metric)}</small>
              </th>
              {plan && <td className={cell}>{f(r.plan)}</td>}
              <td className={cell}>{f(r.fact)}</td>
              {plan && (
                <td className={cell}>
                  {f(r.absolute)}
                  {r.relative !== null &&
                    r.relative !== undefined &&
                    ` (${f(percent(r.relative), '%')})`}
                </td>
              )}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/**
 * An observation in «Фактические результаты» (legacy `g5EvalCard`, facts part): the tool and campaign, period,
 * currency, time zone, kind and product, the source line and «Показатель / единица · Факт».
 */
export function FactCard({
  o,
  tool,
}: {
  o: EvalObservationView;
  tool: EvaluationTool;
}) {
  const { t } = useTranslation();
  return (
    <article className={card} data-evaluation-fact={o.campaign_id}>
      <h5 className='text-sm font-medium'>
        {t(`${p}.cardTitle`, {
          tool: t(`evaluation.tools.${tool}.name`),
          campaign: o.campaign,
        })}
      </h5>
      <p className={note}>
        {t(`${p}.cardMeta`, {
          start: fmtDate(o.period_start),
          end: fmtDate(o.period_end),
          currency: o.currency || t(`${p}.noCurrency`),
          zone: o.time_zone || t(`${p}.noZone`),
          kind: t(`${p}.kinds.${o.kind}`),
          product: o.product_id ?? t(`${p}.unattributed`),
        })}
      </p>
      <p className={note}>
        {t(`${p}.cardSource`, {
          source: o.source || t(`${p}.noSource`),
          id: o.external_id || '—',
          definition: o.conversion_definition || t(`${p}.noDefinition`),
        })}
      </p>
      <PartialPeriod observation={o} />
      <MetricTable o={o} plan={false} />
      {o.direct_api && <DirectGoalFacts observation={o} />}
    </article>
  );
}

function PartialPeriod({ observation }: { observation: EvalObservationView }) {
  const { t } = useTranslation();
  if (!observation.requested_period_end) return null;
  return (
    <p className={note}>
      {t('evaluation.partialDirectPeriod', {
        through: fmtDate(observation.period_end),
        end: fmtDate(observation.requested_period_end),
      })}
    </p>
  );
}

/** An observation in «План, факт и отклонение»: the full table, the comparable period and the finance. */
function CompareCard({ o }: { o: EvalObservationView }) {
  const { t } = useTranslation();
  const f = useFormat();
  const fin = o.finance;
  return (
    <div className={card} data-evaluation-observation={o.campaign_id}>
      <PartialPeriod observation={o} />
      <MetricTable o={o} plan />
      {o.selected_goal && <DirectGoalFacts observation={o} />}
      <RememberedDetails
        preference={`plan-fact:${o.campaign_id}:${o.period_start}:${o.period_end}`}
        className={disclosure}
      >
        <summary className={summary}>{t(`${c}.dynamics`)}</summary>
        <div className='flex flex-col gap-1 border-t border-line px-3 py-2'>
          {o.dynamics ? (
            <>
              <p>
                {fmtDate(o.dynamics.period_start)} —{' '}
                {fmtDate(o.dynamics.period_end)}
              </p>
              {o.dynamics.metrics.map((m) => (
                <p key={m.metric}>
                  {t(`${c}.dynamicsLine`, {
                    metric: t(`${a}.metrics.${m.metric}`),
                    absolute: f(m.absolute),
                    relative: f(percent(m.relative), '%'),
                  })}
                </p>
              ))}
            </>
          ) : (
            <p>{t(`${c}.dynamicsNone`)}</p>
          )}
        </div>
      </RememberedDetails>
      <RememberedDetails
        preference={`finance:${o.campaign_id}:${o.period_start}:${o.period_end}`}
        className={disclosure}
      >
        <summary className={summary}>{t(`${c}.finance`)}</summary>
        <div className='flex flex-col gap-1 border-t border-line px-3 py-2'>
          <p>
            {t(`${c}.financeLine1`, {
              revenue: f(fin.revenue, o.currency),
              orders: f(fin.orders, t(`${c}.units.other`)),
              gross: f(fin.gross, o.currency),
              profit: f(fin.profit, o.currency),
            })}
          </p>
          <p>
            {t(`${c}.financeLine2`, {
              cpa: f(fin.cpa, o.currency),
              cac: f(fin.cac, o.currency),
              roas: f(fin.roas, t(`${c}.units.times`)),
              drr: f(percent(fin.drr), '%'),
              romi: f(percent(fin.romi), '%'),
            })}
          </p>
          <p className={note}>{t(`${c}.financeNote`)}</p>
        </div>
      </RememberedDetails>
    </div>
  );
}

/**
 * «ИИ · Анализ и оптимизация»: on the live site it sends the facts, plan and forecast to an external AI service. GURU
 * has no AI features (docs/TECH.md), so the button stays disabled with the reason.
 */
export function AiButton() {
  const { t } = useTranslation();
  return (
    <span className='flex flex-col gap-1' data-evaluation-ai>
      <button
        type='button'
        disabled
        aria-describedby={undefined}
        title={t('evaluation.ai.disabled')}
        className='self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50'
      >
        {t('evaluation.ai.button')}
      </button>
      <small className={note}>{t('evaluation.ai.disabled')}</small>
    </span>
  );
}
