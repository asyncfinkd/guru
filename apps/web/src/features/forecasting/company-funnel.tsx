import type { FunnelEntry, FunnelStage, Schemas } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { Disclosure } from '../../components/disclosure';
import { ConfirmedBusiness } from '../evaluation/confirmed-business';
import { Alert, Card, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { fmtDate, fmtDateTime } from '../evaluation/import-api';
import { businessFactHash, reportFactHash } from '../evaluation/active-tool';
import { formatChange, formatValue } from './adjusted-format';
import { StatusPill } from '../starting-point/status-pill';
import { StageAladdin } from './company-aladdin';
import { LifecycleSummary } from '../analytics/customer-lifecycle';
import { EcommerceEvidence } from '../traffic/ecommerce-evidence';
import { type ForecastScope, forecastQuery, funnelQuery } from './scope';
import { TargetLink } from './target-link';
import { metricTarget, SOURCE_TARGET } from './targets';

const k = 'forecasting.funnel';

/** Gate 5 «Маркетинговая воронка 5A» of the company or a product (docs/domain/02-gates-3-5.md «Маркетинговая
 * воронка 5A · Компания», «Прогноз · Продукт/Услуга»): per stage the «Текущий прогноз» checklist and the «Показатели»
 * rail, then the stage's «Рекомендации Aladdin» and «После корректировок», all read from the server. */
export function CompanyFunnel({ scope }: { scope: ForecastScope }) {
  const { t } = useTranslation();
  const query = useQuery(funnelQuery(scope));
  const forecast = useQuery(forecastQuery(scope));
  const current = forecast.data?.plan_context.current;
  const evidencePeriod = current?.estimate.complete_through
    ? {
        start: current.schedule.period.start,
        end: current.estimate.complete_through,
      }
    : forecast.data?.inputs.baseline?.period;

  return (
    <section
      aria-labelledby='forecast-funnel-title'
      className='mt-6 flex flex-col gap-3'
    >
      <h2 id='forecast-funnel-title' className='text-lg font-semibold'>
        {t(`${k}.title`)}
      </h2>
      <p className='text-sm text-ink-muted'>{t(`${k}.note`)}</p>
      {scope.product && (
        <EcommerceEvidence
          scope={{ projectId: scope.projectId, productId: scope.product.id }}
          period={evidencePeriod}
        />
      )}
      {query.isPending ? (
        <Skeleton className='h-64' />
      ) : query.isError ? (
        <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
      ) : (
        query.data.stages.map((stage, index) => (
          <StageCard
            key={stage.stage}
            scope={scope}
            stage={stage}
            index={index}
            current={current}
          />
        ))
      )}
    </section>
  );
}

function StageCard({
  scope,
  stage,
  index,
  current,
}: {
  scope: ForecastScope;
  stage: FunnelStage;
  index: number;
  current?: Schemas['CurrentForecast'] | null;
}) {
  const { t } = useTranslation();
  const { projectId } = scope;
  const rail = metricTarget(stage.stage, !!scope.product);
  const title = t(
    `${k}.${scope.product ? 'productStage' : 'stage'}.${stage.stage}`,
  );
  const titleId = `stage-${stage.stage}-title`;
  return (
    <Card id={`stage-${stage.stage}`} className='flex flex-col gap-4 p-6'>
      <div className='flex flex-wrap items-center gap-3'>
        <span className='rounded-md bg-canvas px-2 py-0.5 text-sm font-semibold'>
          {t(`${k}.num`, { n: index + 1 })}
        </span>
        <h3 id={titleId} className='text-base font-semibold'>
          {title}
        </h3>
        <StatusPill
          status={stage.complete ? 'ready' : 'in_progress'}
          label={t(`${k}.${stage.complete ? 'complete' : 'open'}`)}
        />
      </div>
      <div className='flex flex-col gap-2'>
        <h4 className='text-sm font-semibold'>{t(`${k}.current`)}</h4>
        <div className='grid gap-6 md:grid-cols-[minmax(0,1fr)_minmax(0,18rem)]'>
          <ul aria-labelledby={titleId} className='flex flex-col gap-3'>
            {stage.entries.length === 0 ? (
              <li className='text-sm text-ink-muted'>{t(`${k}.none`)}</li>
            ) : (
              stage.entries.map((entry) => (
                <EntryLine
                  key={entry.source}
                  projectId={projectId}
                  entry={entry}
                />
              ))
            )}
          </ul>
          <div className='flex flex-col gap-2 rounded-lg border border-line p-3'>
            <span className='text-xs font-medium text-ink-muted'>
              {t(`${k}.metrics`)}
            </span>
            <dl className='flex flex-col gap-1 text-sm'>
              {stage.metrics.map((metric) => {
                const fact = current?.funnel_measurements.find(
                  (row) => row.metric === metric,
                );
                return (
                  <div
                    key={metric}
                    className='grid grid-cols-[minmax(0,1fr)_auto] gap-1 border-b border-line pb-1'
                  >
                    <dt>{t(`${k}.metric.${metric}`)}</dt>
                    <dd className='text-ink-muted'>
                      {fact
                        ? formatValue(
                            Number(fact.value),
                            fact.unit,
                            t(`${k}.missing`),
                          )
                        : t(`${k}.missing`)}
                    </dd>
                    {fact && current && (
                      <dd className='col-span-2 text-xs text-ink-muted'>
                        {fmtDate(fact.period.start)} —{' '}
                        {fmtDate(fact.period.end)} ·{' '}
                        {fmtDateTime(fact.checked_at)}
                        {fact.indirect && ` · ${t(`${k}.indirect`)}`}
                        {fact.previous != null && fact.previous_period && (
                          <p>
                            {t(`${k}.previousFact`, {
                              date: `${fmtDate(fact.previous_period.start)} — ${fmtDate(fact.previous_period.end)}`,
                              value: formatValue(
                                Number(fact.previous),
                                fact.unit,
                                t(`${k}.missing`),
                              ),
                              change: formatChange(
                                {
                                  kind: 'delta',
                                  value:
                                    Number(fact.value) - Number(fact.previous),
                                },
                                fact.unit,
                                {
                                  unknown: t('forecasting.aladdin.noChange'),
                                  same: t('forecasting.aladdin.same'),
                                  points: t('forecasting.aladdin.points'),
                                },
                              ),
                            })}
                          </p>
                        )}
                        <TargetLink
                          projectId={projectId}
                          target={{
                            gateSlug: 'evaluation',
                            hash:
                              stage.stage === 'aware' ||
                              stage.stage === 'appeal'
                                ? reportFactHash(
                                    current.tool,
                                    scope.product?.id,
                                  )
                                : businessFactHash(
                                    current.tool,
                                    scope.product?.id,
                                    current.campaign.id,
                                    current.page_key,
                                    current.report_ids[0],
                                  ),
                          }}
                          label={t('forecasting.planContext.sourceFacts')}
                        />
                      </dd>
                    )}
                  </div>
                );
              })}
            </dl>
            <p className='text-xs text-ink-muted'>
              {t(`${k}.need.${stage.stage}`)}{' '}
              <TargetLink
                projectId={projectId}
                target={rail}
                label={t(`${k}.openSource`)}
              />
            </p>
          </div>
        </div>
      </div>
      <ActBusinessEvidence scope={scope} stage={stage.stage} />
      {(stage.stage === 'ask' ||
        stage.stage === 'act' ||
        stage.stage === 'advocate') && (
        <LifecycleSummary
          stage={stage.stage}
          projectId={projectId}
          productId={scope.product?.id}
        />
      )}
      <StageAladdin
        scope={scope}
        stage={stage.stage}
        metrics={stage.metrics}
        source={
          <TargetLink
            projectId={projectId}
            target={rail}
            label={t(`${k}.openSource`)}
          />
        }
      />
    </Card>
  );
}

function ActBusinessEvidence({
  scope,
  stage,
}: {
  scope: ForecastScope;
  stage: FunnelStage['stage'];
}) {
  const { t } = useTranslation();
  if (stage !== 'act') return null;
  return (
    <Disclosure preference='forecast-act-business'>
      <summary className='cursor-pointer font-medium text-accent'>
        {t('evaluation.business.eventHistory')}
      </summary>
      <ConfirmedBusiness
        projectId={scope.projectId}
        productId={scope.product?.id ?? null}
      />
    </Disclosure>
  );
}

function EntryLine({
  projectId,
  entry,
}: {
  projectId: string;
  entry: FunnelEntry;
}) {
  const { t } = useTranslation();
  const s = `${k}.source.${entry.source}`;
  // The fact, else the gap of an open item, else where the item comes from (legacy `gsfV14Stages`).
  const detail = entry.fact
    ? [
        t(`${k}.certainty.${entry.fact.certainty}`),
        entry.fact.items.join(' · '),
      ].join(' · ')
    : t(`${s}.${entry.ready ? 'origin' : 'gap'}`);
  return (
    <li className='flex flex-col gap-0.5 text-sm'>
      <span className='flex flex-wrap items-baseline gap-2'>
        <span className='font-medium'>{t(`${s}.label`)}</span>
        <span
          className={`text-xs ${entry.ready ? 'text-status-ready' : 'text-status-work'}`}
        >
          {t(`${k}.${entry.ready ? 'complete' : 'open'}`)}
        </span>
      </span>
      <span className='text-ink-muted'>
        {detail}{' '}
        <TargetLink
          projectId={projectId}
          target={SOURCE_TARGET[entry.source]}
          label={t(`${k}.sourceLink`)}
        />
      </span>
    </li>
  );
}
