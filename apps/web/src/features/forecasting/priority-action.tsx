import type { Schemas } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { errorMessage } from '../../lib/api';
import {
  recommendationIterationHash,
  reportFactHash,
} from '../evaluation/active-tool';
import { fmt, fmtDate, fmtDateTime } from '../evaluation/import-api';
import {
  aladdinQuery,
  confirmOrReset,
  funnelQuery,
  type ForecastScope,
} from './scope';
import { TargetLink } from './target-link';
import { goalTarget, SOURCE_TARGET, type Target } from './targets';

const k = 'forecasting.priority';

export function priorityTarget(
  kind: Schemas['ActionKind'],
  scope: ForecastScope,
  current?: Schemas['CurrentForecast'] | null,
): Target {
  const product = !!scope.product;
  const facts = current
    ? reportFactHash(current.tool, scope.product?.id, current.page_key)
    : undefined;
  switch (kind) {
    case 'set_goal':
      return goalTarget(product);
    case 'set_period':
    case 'select_plan':
      return { gateSlug: 'forecasting', hash: 'command-goal' };
    case 'verify_budget':
      return {
        gateSlug: 'implementation',
        hash: product
          ? current?.tool === 'yandex_rsya'
            ? 'g4-product-direct-rsya'
            : 'g4-product-direct-search'
          : 'g4-company-tools',
      };
    case 'check_landing':
      return {
        gateSlug: 'traffic-readiness',
        hash: product ? 'g2-product-landing' : 'g2-group-company-site',
      };
    case 'observe':
      return { gateSlug: 'forecasting', hash: 'summary' };
    case 'review_outcome':
    case 'verify_fact':
    case 'review_cost':
    case 'check_exposure':
    case 'check_ad':
    case 'check_sales':
    case 'check_cause':
      return { gateSlug: 'evaluation', hash: facts };
  }
}

export function PriorityActionCard({
  scope,
  priority,
  current,
}: {
  scope: ForecastScope;
  priority: Schemas['PriorityAction'];
  current?: Schemas['CurrentForecast'] | null;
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
  const context = (funnel.data?.stages ?? [])
    .flatMap((stage) => stage.entries)
    .filter(
      (entry) =>
        entry.fact &&
        [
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
        ].includes(entry.source),
    );
  return (
    <section className='flex flex-col gap-3 rounded-lg border border-line p-4 text-sm'>
      <h3 className='font-semibold'>{t(`${k}.title`)}</h3>
      <p className='font-medium'>{t(`${k}.kind.${choice.kind}`)}</p>
      <p className='text-ink-muted'>{t(`${k}.why.${choice.kind}`)}</p>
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
        <TargetLink
          projectId={scope.projectId}
          target={priorityTarget(choice.kind, scope, current)}
          label={t(`${k}.open`)}
        />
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
