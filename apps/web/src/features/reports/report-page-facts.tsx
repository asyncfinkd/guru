import type { Schemas } from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { reportFactHash } from '../evaluation/active-tool';
import { fmt, fmtDate, fmtDateTime } from '../evaluation/import-api';

type PageFact = Schemas['ReportPageFact'];

const k = 'reports.sections.dynamics';

export function ReportPageFacts({
  projectId,
  facts,
  showPrevious = true,
}: {
  projectId: string;
  facts: PageFact[];
  showPrevious?: boolean;
}) {
  return (
    <div className='flex flex-col gap-3'>
      {facts.map((fact) => (
        <PageResult
          key={[
            fact.scope.page_key,
            fact.scope.source,
            fact.scope.tool,
            fact.scope.source_id,
          ].join('/')}
          projectId={projectId}
          fact={fact}
          showPrevious={showPrevious}
        />
      ))}
    </div>
  );
}

function PageResult({
  projectId,
  fact,
  showPrevious,
}: {
  projectId: string;
  fact: PageFact;
  showPrevious: boolean;
}) {
  const { t } = useTranslation();
  const { scope } = fact;
  const landingSource =
    scope.source === 'metrika' || scope.source === 'webmaster';
  return (
    <article className='flex flex-col gap-2 rounded-lg border border-line p-3 text-xs'>
      <h5 className='text-sm font-semibold'>
        {scope.page_name} ·{' '}
        {t(`${k}.${scope.product_id ? 'product' : 'company'}`)}
      </h5>
      <p className='break-all text-ink-muted'>{scope.page_url}</p>
      <div className='flex flex-wrap gap-x-3 gap-y-1 text-ink-muted'>
        <span>
          {t(`${k}.source.${scope.source}`)}
          {!landingSource && ` · ${t(`evaluation.tools.${scope.tool}.label`)}`}
          {scope.campaign_id && ` · № ${scope.campaign_id}`}
        </span>
        <span>
          {fact.source_detail}
          {scope.account && ` · ${scope.account}`}
        </span>
        <span>
          {fmtDate(fact.period.start)} — {fmtDate(fact.period.end)}
        </span>
        <span>
          {t(`${k}.through`, { date: fmtDate(fact.complete_through) })}
        </span>
        <span>{t(`${k}.checked`, { date: fmtDateTime(fact.checked_at) })}</span>
      </div>
      <dl className='grid gap-y-2 sm:grid-cols-[minmax(12rem,auto)_1fr] sm:gap-x-5'>
        {fact.metrics.map((row) => (
          <MetricRow key={row.metric} row={row} showPrevious={showPrevious} />
        ))}
      </dl>
      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId, gateSlug: 'evaluation' }}
        hash={reportFactHash(
          scope.tool,
          scope.product_id,
          landingSource ? scope.page_key : undefined,
        )}
        className='self-start font-medium text-brand underline underline-offset-2'
      >
        {t(`${k}.openSource`)}
      </Link>
    </article>
  );
}

function MetricRow({
  row,
  showPrevious,
}: {
  row: Schemas['ReportMetricValue'];
  showPrevious: boolean;
}) {
  const { t } = useTranslation();
  const previous = row.previous;
  const digits = row.metric === 'ad_spend' ? 2 : 0;
  return (
    <>
      <dt>{t(`${k}.metric.${row.metric}`)}</dt>
      <dd className='flex flex-wrap items-baseline gap-x-3 gap-y-1 tabular-nums'>
        <span className='font-medium'>
          {fmt(row.value, digits)} · {row.unit}
        </span>
        {showPrevious &&
          (previous ? (
            <span className='text-ink-muted'>
              {t(`${k}.previous`, {
                value: fmt(previous.value, digits),
                unit: row.unit,
                start: fmtDate(previous.period.start),
                end: fmtDate(previous.period.end),
              })}
              {' · '}
              {previous.percent == null
                ? t(`${k}.percentUnknown`)
                : `${Number(previous.percent) > 0 ? '+' : ''}${fmt(previous.percent)}%`}
            </span>
          ) : (
            <span className='text-ink-muted'>{t(`${k}.noPrevious`)}</span>
          ))}
      </dd>
    </>
  );
}
