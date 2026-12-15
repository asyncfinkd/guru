import type {
  ContentPlan,
  PlanPriority,
  PlanSummaryRowView,
  PlanVisualization,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { smallBtn } from './blog-parts';
import { Progress } from './content-plan';
import { WeekCalendar } from './content-plan-calendar';
import { PaidPlacements } from './content-plan-paid';
import {
  type PlanScope,
  contentPlanQuery,
  kp,
  kv,
  periodParts,
  planAnchor,
  visualizationQuery,
} from './content-plan-query';
import { focusPlanRow } from './content-plan-reveal';

const cell = 'border-t border-line px-2 py-2 align-top';

/**
 * «Визуализация идей контент-плана · Компания» (docs/domain/02-gates-3-5.md «Визуализация идей контент-плана ·
 * Компания»): «Что нужно сделать» and «Недельный календарь идей» over the content plan (its period, priority,
 * activities) and the «Блог · Компания» articles. With a `productId` it is «Визуализация идей контент-плана ·
 * Продукт/Услуга» over that product's plan (its activities only).
 */
export function VisualizationBlock({
  scope,
  priority,
  onPriority,
}: {
  scope: PlanScope;
  priority: PlanPriority;
  onPriority: (p: PlanPriority) => void;
}) {
  const { t } = useTranslation();
  // The shown week is a view choice (legacy stores it in the workspace); undefined = the current week.
  const [week, setWeek] = useState<string | undefined>();
  const anchor = planAnchor(scope);
  const plan = useQuery(contentPlanQuery(scope, priority));
  const query = useQuery(visualizationQuery(scope, priority, week));
  const viz = query.data;
  const error = plan.error ?? query.error;
  return (
    <RememberedDetails
      id={`${anchor}-visualization`}
      className='rounded-xl border border-line bg-surface'
    >
      <summary className='cursor-pointer px-5 py-4 text-sm font-medium'>
        {t(`${kv}.${scope.productId ? 'titleProduct' : 'title'}`)}
      </summary>
      <div className='flex flex-col gap-5 border-t border-line px-5 py-4 text-sm'>
        {(plan.isPending || query.isPending) && <Skeleton className='h-40' />}
        {error && <Alert>{errorMessage(error, t('errors.generic'))}</Alert>}
        {viz && plan.data && (
          <>
            <div className='flex flex-wrap items-center justify-between gap-2'>
              <p className='text-ink-muted'>{t(`${kv}.lead`)}</p>
              <span>{t(`${kv}.ideas`, { count: viz.ideas })}</span>
            </div>
            <Summary
              anchor={anchor}
              projectId={scope.projectId}
              plan={plan.data}
              viz={viz}
            />
            <WeekCalendar
              scope={scope}
              viz={viz}
              onWeek={setWeek}
              onShowAll={() => onPriority('all')}
            />
          </>
        )}
      </div>
    </RememberedDetails>
  );
}

/** «Что нужно сделать»: the progress, the coverage, «Формат / активность», the quarter goal, the unused lists. */
function Summary({
  anchor,
  projectId,
  plan,
  viz,
}: {
  anchor: string;
  projectId: string;
  plan: ContentPlan;
  viz: PlanVisualization;
}) {
  const { t } = useTranslation();
  const parts = periodParts(plan.period.start, plan.period.end);
  const period = t(
    `${kp}.${parts.same ? 'periodLabelSame' : 'periodLabel'}`,
    parts,
  );
  const { coverage, quarter } = viz;
  const columns = [
    'format',
    'plan',
    'bank',
    'planned',
    'fact',
    'control',
  ] as const;
  return (
    <section className='flex flex-col gap-4' data-viz-summary>
      <div className='flex flex-col'>
        <strong>{t(`${kv}.todo`)}</strong>
        <small className='text-ink-muted'>
          {t(`${kv}.todoMeta`, {
            period,
            priority: t(`${kp}.priority.${viz.priority}`),
          })}
        </small>
      </div>
      <Progress plan={plan} />
      <div className='flex flex-col gap-1'>
        <strong>
          {t(`${kv}.coverage`, {
            covered: coverage.covered,
            total: coverage.total,
          })}
        </strong>
        {coverage.campaign !== 'by_placement' && (
          <small className='text-ink-muted'>
            {t(`${kv}.campaign.${coverage.campaign}`)}
          </small>
        )}
        <progress
          className='w-full'
          value={coverage.covered}
          max={Math.max(1, coverage.total)}
          aria-label={t(`${kv}.coverageLabel`)}
        />
        <small className='text-ink-muted'>{t(`${kv}.coverageNote`)}</small>
      </div>
      {viz.product_paid && (
        <PaidPlacements projectId={projectId} data={viz.product_paid} />
      )}
      <div className='overflow-x-auto'>
        <table className='w-full min-w-[48rem] text-left text-xs'>
          <thead>
            <tr className='text-ink-muted uppercase'>
              {columns.map((c) => (
                <th key={c} className='px-2 py-2 font-medium'>
                  {t(`${kv}.columns.${c}`)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {viz.priority === 'scale' ? (
              <tr>
                <td className={cell} colSpan={6}>
                  {t(`${kv}.scaleRow`)}
                </td>
              </tr>
            ) : (
              viz.summary.map((row) => (
                <SummaryRow
                  key={row.row}
                  anchor={anchor}
                  row={row}
                  direct={
                    row.row === 'paid_search' ? viz.product_paid : undefined
                  }
                />
              ))
            )}
          </tbody>
        </table>
      </div>
      <div className='flex flex-wrap items-end justify-between gap-4'>
        <section className='flex min-w-60 flex-col gap-1'>
          <div className='flex flex-wrap gap-x-3'>
            <strong>
              {t(`${kv}.quarter`, { q: quarter.quarter, year: quarter.year })}
            </strong>
            <span>
              {quarter.published}/{quarter.target}
            </span>
            <small className='text-ink-muted'>
              {t(`${kv}.quarterLeft`, { n: quarter.left })}
            </small>
          </div>
          <progress
            className='w-full'
            value={quarter.published}
            max={Math.max(1, quarter.target)}
            aria-label={t(`${kv}.quarterLabel`)}
          />
        </section>
        <span>
          {t(`${kv}.inBank`)} <strong>{viz.bank_total}</strong>
        </span>
      </div>
      <div className='flex flex-col gap-2'>
        <Unused
          title={t(`${kv}.unusedFormats`)}
          items={viz.unused_pairs.map((p) =>
            t(`${kv}.pair`, {
              format: t(`${kv}.formatNames.${p.row}`),
              platform: t(`${kp}.platforms.${p.platform}`),
            }),
          )}
          none={t(`${kv}.allPairsUsed`)}
        />
        <Unused
          title={t(`${kv}.unusedTopics`)}
          items={viz.stale_topics.map((topic) => t(`${kp}.topics.${topic}`))}
          none={t(`${kv}.allTopicsUsed`)}
        />
      </div>
    </section>
  );
}

type Rule = {
  title: string;
  text: string;
  links: { label: string; url: string }[];
};

function SummaryRow({
  anchor,
  row,
  direct,
}: {
  anchor: string;
  row: PlanSummaryRowView;
  direct?: PlanVisualization['product_paid'];
}) {
  const { t } = useTranslation();
  const rule = t(`${kv}.control.${row.row}`, { returnObjects: true }) as Rule;
  return (
    <tr>
      <td className={cell}>
        <span className='flex flex-col items-start gap-1'>
          <button
            type='button'
            className={smallBtn}
            onClick={() => focusPlanRow(anchor, row.row)}
          >
            {t(`${kp}.rows.${row.row}.label`)}
          </button>
          <small
            className={row.base ? 'font-medium text-brand' : 'text-ink-muted'}
          >
            {t(`${kp}.level.${row.base ? 'base' : 'extra'}`)}
          </small>
        </span>
      </td>
      <td className={cell}>
        {direct
          ? t(`${kv}.paid.volumeLink`)
          : t(`${kp}.volume.${row.plan.text}`, { n: row.plan.n })}
      </td>
      <td className={cell}>{row.bank}</td>
      <td className={cell}>
        {row.days ? t(`${kv}.days`, { n: row.planned }) : row.planned}
      </td>
      <td className={cell}>
        {t(
          direct?.placements.some(
            (placement) => placement.has_fact && !placement.disabled,
          )
            ? `${kv}.paid.factAvailable`
            : `${kv}.noData`,
        )}
      </td>
      <td className={cell}>
        <RememberedDetails preference='content-plan-visualization:SummaryRow'>
          <summary className='cursor-pointer'>{rule.title}</summary>
          <p className='mt-1'>{rule.text}</p>
          <span className='mt-1 flex flex-wrap gap-x-3'>
            {rule.links.map((l) => (
              <a
                key={l.url}
                href={l.url}
                target='_blank'
                rel='noopener noreferrer'
                className='text-brand underline'
              >
                {l.label}
              </a>
            ))}
          </span>
        </RememberedDetails>
      </td>
    </tr>
  );
}

function Unused({
  title,
  items,
  none,
}: {
  title: string;
  items: string[];
  none: string;
}) {
  return (
    <RememberedDetails
      preference='content-plan-visualization:Unused'
      className='rounded-lg border border-line px-3 py-2'
    >
      <summary className='cursor-pointer'>
        {title} <strong>{items.length}</strong> <span aria-hidden>›</span>
      </summary>
      <div className='mt-2 flex flex-wrap gap-1'>
        {(items.length ? items : [none]).map((item) => (
          <span
            key={item}
            className='rounded-full border border-line px-2 py-0.5 text-xs'
          >
            {item}
          </span>
        ))}
      </div>
    </RememberedDetails>
  );
}
