import type { Schemas } from '@guru/api-client';
import { useTranslation } from 'react-i18next';
import { fmt, fmtDate } from '../evaluation/import-api';
import type { ForecastScope } from './scope';
import { contextualTarget } from './priority-target';
import { PrioritySourceLink } from './priority-source-link';

const k = 'forecasting.priority';
export function DecisionEvidence({
  scope,
  choice,
  primaryOnly = false,
}: {
  scope: ForecastScope;
  choice: Schemas['ActionChoice'];
  primaryOnly?: boolean;
}) {
  const { t } = useTranslation();
  const decisive =
    choice.decisive == null ? undefined : choice.evidence?.[choice.decisive];
  if (primaryOnly) {
    const selected = choice.formats?.find((format) => format.selected);
    return (
      <>
        {selected && (
          <p className='text-xs text-ink-muted'>
            {t(`${k}.certainty.${selected.certainty}`)} ·{' '}
            {t(`${k}.reason.${selected.reason}`)}
          </p>
        )}
        {decisive && <EvidenceRow scope={scope} item={decisive} primary />}
      </>
    );
  }
  const context = (choice.evidence ?? []).filter(
    (_, index) => index !== choice.decisive,
  );
  return (
    <section className='mt-3 space-y-2'>
      <h4 className='font-medium'>{t(`${k}.context`)}</h4>
      {!context.length && <p>{t(`${k}.contextMissing`)}</p>}
      {context.map((item) => (
        <EvidenceRow
          key={`${item.kind}:${item.group_id ?? ''}:${item.field ?? ''}:${item.section ?? ''}:${item.observation?.phrase_key ?? item.items.join('|')}:${item.checked_on ?? ''}`}
          scope={scope}
          item={item}
        />
      ))}
    </section>
  );
}

function EvidenceRow({
  scope,
  item,
  primary = false,
}: {
  scope: ForecastScope;
  item: Schemas['ActionEvidence'];
  primary?: boolean;
}) {
  const { t } = useTranslation();
  const observation = item.observation;
  return (
    <div
      className={`rounded border border-line p-2 text-xs ${primary ? 'bg-brand-soft' : 'bg-surface'}`}
    >
      <p className='font-medium'>
        {primary && `${t(`${k}.decisionEvidence`)} · `}
        {t(`${k}.evidence.${item.kind}`)}
        {item.kind === 'tool_unavailable' &&
          item.field &&
          ` · ${t(`evaluation.tools.${item.field}.label`)}`}
        {item.kind === 'format_unavailable' &&
          item.field &&
          ` · ${t(`implementation.plan.rows.${item.field}.label`)}`}
      </p>
      <p className='text-ink-muted'>
        {t(`${k}.certainty.${item.certainty}`)}
        {item.checked_on && ` · ${fmtDate(item.checked_on)}`}
      </p>
      {item.scheduled_on && (
        <p>
          {t(`${k}.plannedPublication`, { date: fmtDate(item.scheduled_on) })}
        </p>
      )}
      {item.source === 'published_page' ? (
        <dl className='mt-1 grid gap-1'>
          <div>
            <dt>{t(`${k}.expected`)}</dt>
            <dd className='break-words'>{item.items[0] || '—'}</dd>
          </div>
          <div>
            <dt>{t(`${k}.observed`)}</dt>
            <dd className='break-words'>{item.items[1] || '—'}</dd>
          </div>
        </dl>
      ) : (
        item.items.length > 0 && (
          <p className='break-words'>{item.items.join(' · ')}</p>
        )
      )}
      {observation && (
        <p className='text-ink-muted'>
          {t(`${k}.wordstat`, {
            count: fmt(String(observation.count)),
            region: observation.region,
            start: fmtDate(observation.period_start),
            end: fmtDate(observation.period_end),
            type: observation.query_type,
          })}
        </p>
      )}
      <PrioritySourceLink
        scope={scope}
        target={contextualTarget(item, scope)}
        label={t('forecasting.funnel.sourceLink')}
        className='text-brand underline text-xs'
      />
    </div>
  );
}

export function ActionAlternatives({
  scope,
  choice,
}: {
  scope: ForecastScope;
  choice: Schemas['ActionChoice'];
}) {
  const { t } = useTranslation();
  const known = (value: string | null | undefined) =>
    value == null ? t(`${k}.certainty.unknown`) : fmt(value);
  return (
    <section className='space-y-2'>
      {choice.remaining_budget != null && (
        <p>
          {t(`${k}.remainingBudget`, { budget: fmt(choice.remaining_budget) })}
        </p>
      )}
      <dl className='grid gap-2'>
        {choice.alternatives.map((option) => (
          <div key={option.kind} className='rounded border border-line p-2'>
            <dt className='font-medium'>
              {t(`${k}.option.${option.kind}`)}
              {option.selected && ` · ${t(`${k}.selected`)}`}
            </dt>
            <dd className='text-ink-muted'>
              {t(`${k}.reason.${option.reason}`)}
            </dd>
            <dd>
              {t(`${k}.assessment`, {
                projected: known(option.projected_result),
                spend: known(option.additional_ad_spend),
                profit: known(option.profit_change),
                date: fmtDate(option.review_on),
              })}
            </dd>
          </div>
        ))}
      </dl>
      {choice.formats?.length > 0 && (
        <dl className='grid gap-2'>
          {choice.formats.map((format) => (
            <FormatRow
              key={format.row}
              scope={scope}
              format={format}
              evidence={
                format.evidence == null
                  ? undefined
                  : choice.evidence[format.evidence]
              }
            />
          ))}
        </dl>
      )}
      <p className='text-ink-muted'>{t(`${k}.unknownEffect`)}</p>
    </section>
  );
}

function FormatRow({
  scope,
  format,
  evidence,
}: {
  scope: ForecastScope;
  format: Schemas['FormatAssessment'];
  evidence?: Schemas['ActionEvidence'];
}) {
  const { t } = useTranslation();
  const availability =
    format.available_resource === true
      ? 'available'
      : format.available_resource === false
        ? 'unavailable'
        : 'unknown';
  return (
    <div className='rounded border border-line p-2'>
      <dt className='font-medium'>
        {t(`implementation.plan.rows.${format.row}.label`)}
        {format.selected && ` · ${t(`${k}.selected`)}`}
      </dt>
      <dd>
        {t(`${k}.resource.${availability}`)} ·{' '}
        {t(`${k}.certainty.${format.certainty}`)} ·{' '}
        {t(`${k}.reason.${format.reason}`)}
      </dd>
      {format.scheduled_on && (
        <dd>
          {t(`${k}.plannedPublication`, { date: fmtDate(format.scheduled_on) })}
        </dd>
      )}
      {evidence && (
        <dd>
          <PrioritySourceLink
            scope={scope}
            target={contextualTarget(evidence, scope)}
            label={t('forecasting.funnel.sourceLink')}
          />
        </dd>
      )}
    </div>
  );
}
