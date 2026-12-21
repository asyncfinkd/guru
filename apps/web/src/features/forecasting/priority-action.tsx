import type { Schemas } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { errorMessage } from '../../lib/api';
import { recommendationIterationHash } from '../evaluation/active-tool';
import { fmt, fmtDate, fmtDateTime } from '../evaluation/import-api';
import {
  aladdinQuery,
  confirmOrReset,
  funnelQuery,
  type ForecastScope,
} from './scope';
import { TargetLink } from './target-link';
import { SOURCE_TARGET } from './targets';
import { priorityTarget } from './priority-target';
import { SearchDemandContext } from './search-demand-context';

const k = 'forecasting.priority';

const contextSources = new Set([
  'segmentation',
  'offer',
  'positioning',
  'product_segment',
  'product_jtbd',
  'product_offer',
  'product_usp',
  'product_demand',
  'product_comparison',
  'product_landing',
]);
function LifecycleAdviceLine({
  advice,
}: {
  advice?: Schemas['LifecycleAdvice'] | null;
}) {
  const { t } = useTranslation();
  if (!advice) return null;
  return (
    <p className='text-xs text-ink-muted'>
      {t(`lifecycle.advice_${advice.kind}`)} · N={advice.sample_size} ·{' '}
      {advice.source} · {fmtDate(advice.review_on)}
      {advice.followup &&
        ` · ${advice.followup.offer} · ${advice.followup.channel} · ${advice.followup.restriction}`}
    </p>
  );
}

export function PriorityActionCard({
  scope,
  priority,
  current,
  detailsOnly = false,
}: {
  scope: ForecastScope;
  priority: Schemas['PriorityAction'];
  current?: Schemas['CurrentForecast'] | null;
  detailsOnly?: boolean;
}) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const action = useMutation({
    mutationFn: (body: { id: string; iteration_id?: string }) =>
      confirmOrReset(scope, body),
    onSuccess: (next) =>
      client.setQueryData(aladdinQuery(scope).queryKey, next),
  });
  const { choice } = priority;
  const funnel = useQuery(funnelQuery(scope));
  const context = [
    ...new Map(
      (funnel.data?.stages ?? [])
        .flatMap((stage) => stage.entries)
        .filter((entry) => entry.fact && contextSources.has(entry.source))
        .map((entry) => [entry.source, entry]),
    ).values(),
  ];
  return (
    <section className='flex flex-col gap-3 rounded-lg border border-line p-4 text-sm'>
      <h3 className='font-semibold'>{t(`${k}.title`)}</h3>
      {!detailsOnly && (
        <p className='font-medium'>{t(`${k}.kind.${choice.kind}`)}</p>
      )}
      <p className='text-ink-muted'>{t(`${k}.why.${choice.kind}`)}</p>
      <LifecycleAdviceLine advice={current?.lifecycle_advice} />
      <p className='text-xs text-ink-muted'>
        {t(
          `forecasting.funnel.${scope.product ? 'productStage' : 'stage'}.${choice.stage}`,
        )}
      </p>

      <p>
        {scope.product?.name ?? t('forecasting.aladdin.companyScope')}
        {current &&
          ` · ${t(`evaluation.tools.${current.tool}.label`)} · ${current.campaign.name}`}
      </p>
      <p>
        {t(`${k}.review`, {
          date: fmtDate(choice.review_on),
          metric: choice.metric
            ? t(`forecasting.funnel.metric.${choice.metric}`)
            : t(`${k}.goalMetric`),
        })}
      </p>
      <div className='flex flex-wrap items-center gap-3'>
        {!detailsOnly && (
          <TargetLink
            projectId={scope.projectId}
            target={priorityTarget(choice.kind, scope, current)}
            label={t(`${k}.open`)}
          />
        )}
        {priority.can_confirm && (
          <button
            type='button'
            disabled={action.isPending}
            onClick={() => action.mutate({ id: priority.id })}
            className='rounded-lg border border-line px-3 py-1.5'
          >
            {t(`${k}.accept`)}
          </button>
        )}
        {priority.accepted && (
          <span className='text-status-ready'>{t(`${k}.accepted`)}</span>
        )}
      </div>
      {action.isError && (
        <p role='alert' className='text-status-problem'>
          {errorMessage(action.error, t('errors.generic'))}
        </p>
      )}
      <details className='text-xs'>
        <summary className='cursor-pointer'>{t(`${k}.alternatives`)}</summary>
        <dl className='mt-2 grid gap-2'>
          {choice.alternatives.map((option) => (
            <div key={option.kind}>
              <dt className='font-medium'>{t(`${k}.option.${option.kind}`)}</dt>
              <dd className='text-ink-muted'>
                {t(`${k}.reason.${option.reason}`)}
              </dd>
            </div>
          ))}
        </dl>
        <p className='mt-2 text-ink-muted'>{t(`${k}.unknownEffect`)}</p>
        <h4 className='mt-2 font-medium'>{t(`${k}.context`)}</h4>
        {context.length === 0 && <p>{t(`${k}.contextMissing`)}</p>}
        {context.map((entry) => (
          <p key={entry.source} className='mt-1'>
            {t(`forecasting.funnel.source.${entry.source}.label`)} ·{' '}
            {entry.fact &&
              t(`forecasting.funnel.certainty.${entry.fact.certainty}`)}{' '}
            · {entry.fact?.items.join(' · ')}{' '}
            <TargetLink
              projectId={scope.projectId}
              target={SOURCE_TARGET[entry.source]}
              label={t('forecasting.funnel.sourceLink')}
            />
          </p>
        ))}
        {current?.tool === 'yandex_search' && (
          <SearchDemandContext scope={scope} />
        )}
      </details>
      {priority.history.length > 0 && (
        <details className='text-xs'>
          <summary className='cursor-pointer'>{t(`${k}.history`)}</summary>
          {priority.history.map((record) => (
            <section
              key={`${record.id}:${record.accepted_at}`}
              className='mt-2 flex flex-col gap-2 rounded border border-line p-3'
            >
              <p>
                {fmtDateTime(record.accepted_at)} ·{' '}
                {t(`${k}.kind.${record.kind}`)}
                {record.withdrawn_at && ` · ${t(`${k}.withdrawn`)}`}
              </p>
              <p className='text-ink-muted'>
                {t(`evaluation.tools.${record.tool}.label`)} ·{' '}
                {fmtDate(record.period.start)} — {fmtDate(record.period.end)} ·{' '}
                {t('forecasting.planContext.goalVersion', {
                  version: record.goal_version,
                })}
              </p>
              <p>
                {t(`${k}.previous`, {
                  fact: fmt(record.previous_actual),
                  gap: fmt(record.previous_gap),
                })}
              </p>
              {record.iteration ? (
                <>
                  <TargetLink
                    projectId={scope.projectId}
                    target={{
                      gateSlug: 'evaluation',
                      hash: recommendationIterationHash(
                        record.tool,
                        scope.product?.id,
                        record.iteration.id,
                      ),
                    }}
                    label={record.iteration.after}
                  />
                  <p>
                    {t(
                      `evaluation.blocks.journal.iterationStatuses.${record.iteration.status}`,
                    )}{' '}
                    · {record.iteration.outcome || t(`${k}.noOutcome`)}
                  </p>
                  <p className='text-ink-muted'>{t(`${k}.journalEvidence`)}</p>
                </>
              ) : (
                <>
                  <p>
                    {t(
                      record.invalid_iteration
                        ? `${k}.invalidLink`
                        : `${k}.notLinked`,
                    )}
                  </p>
                  {record.available_iterations.length > 0 && (
                    <form
                      onSubmit={(event) => {
                        event.preventDefault();
                        const iteration = new FormData(event.currentTarget).get(
                          'iteration',
                        );
                        if (typeof iteration === 'string' && iteration)
                          action.mutate({
                            id: record.id,
                            iteration_id: iteration,
                          });
                      }}
                      className='flex flex-wrap gap-2'
                    >
                      <select
                        name='iteration'
                        aria-label={t(`${k}.chooseChange`)}
                        required
                        className='max-w-full rounded border border-line bg-surface p-1'
                      >
                        <option value=''>{t(`${k}.chooseChange`)}</option>
                        {record.available_iterations.map((iteration) => (
                          <option key={iteration.id} value={iteration.id}>
                            {fmtDate(iteration.change_date)} · {iteration.after}
                          </option>
                        ))}
                      </select>
                      <button
                        type='submit'
                        disabled={action.isPending}
                        className='rounded border border-line px-2 py-1'
                      >
                        {t(`${k}.linkChange`)}
                      </button>
                    </form>
                  )}
                </>
              )}
            </section>
          ))}
        </details>
      )}
    </section>
  );
}
