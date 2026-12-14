import type { Schemas } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { fmt, fmtDate } from './import-api';

const k = 'evaluation.blocks.compare.iterations';
type Comparison = Schemas['EvalIteratedComparison'];
type Window = NonNullable<Comparison['before']>;

function range(window: Window) {
  return `${fmtDate(window.start)} — ${fmtDate(window.end)}`;
}

function unit(row: Comparison) {
  switch (row.metric) {
    case 'cpa':
    case 'cpl':
    case 'spend':
      return row.evidence?.currency ? ` ${row.evidence.currency}` : '';
    case 'ctr':
    case 'cr':
      return '%';
    default:
      return '';
  }
}

export function IterationComparisons({ rows }: { rows: Comparison[] }) {
  const { t } = useTranslation();
  if (rows.length === 0) return null;
  return (
    <section className='flex flex-col gap-2'>
      <h5 className='font-semibold'>{t(`${k}.title`)}</h5>
      {rows.map((row) => (
        <IterationComparison key={row.iteration_id} row={row} />
      ))}
    </section>
  );
}

function IterationComparison({ row }: { row: Comparison }) {
  const { t } = useTranslation();
  const { evidence, delta } = row;
  return (
    <article className='flex flex-col gap-1 rounded border border-line p-3 text-xs'>
      <a
        href={`#evaluation-iteration-${row.iteration_id}`}
        className='font-medium text-accent underline-offset-2 hover:underline'
      >
        {row.campaign || t(`${k}.withoutCampaign`)} · {fmtDate(row.change_date)}
        {row.metric &&
          ` · ${t(`evaluation.blocks.journal.targetMetrics.${row.metric}`)}`}
      </a>
      {evidence && (
        <span className='break-words text-ink-muted'>
          {evidence.page_url}
          {evidence.goal && ` · ${evidence.goal}`}
        </span>
      )}
      <PeriodReadout row={row} />
      {delta && (
        <p>
          {t(`${k}.change`)} {fmt(delta.absolute)}
          {unit(row)}
          {delta.relative_percent != null &&
            ` (${fmt(delta.relative_percent)}%)`}
        </p>
      )}
      {evidence?.business_records && (
        <p className='text-ink-muted'>{t(`${k}.business`)}</p>
      )}
      {row.reason && (
        <p className='text-ink-muted'>{t(`${k}.reasons.${row.reason}`)}</p>
      )}
      {row.overlapping_changes.length > 0 && (
        <p className='text-ink-muted'>
          {t(`${k}.overlap`, { count: row.overlapping_changes.length })}
        </p>
      )}
    </article>
  );
}

function PeriodReadout({ row }: { row: Comparison }) {
  const { t } = useTranslation();
  const { before, after, delta, evidence } = row;
  if (!before || !after) return null;
  const suffix = unit(row);
  return (
    <dl className='grid gap-2 sm:grid-cols-2'>
      <div>
        <dt className='text-ink-muted'>
          {t(`${k}.before`)} · {range(before)}
        </dt>
        {delta && (
          <dd>
            {fmt(delta.before)}
            {suffix}
          </dd>
        )}
        {evidence && (
          <dd className='text-ink-muted'>{evidence.before_source}</dd>
        )}
      </div>
      <div>
        <dt className='text-ink-muted'>
          {t(`${k}.after`)} · {range(after)}
        </dt>
        {delta && (
          <dd>
            {fmt(delta.after)}
            {suffix}
          </dd>
        )}
        {evidence && (
          <dd className='text-ink-muted'>{evidence.after_source}</dd>
        )}
      </div>
    </dl>
  );
}
