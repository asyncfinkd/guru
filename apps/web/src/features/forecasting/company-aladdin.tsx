import type {
  AdjustedRow,
  AladdinFoundationField,
  AladdinItem,
  AladdinMissing,
  AladdinRecommendationKind,
  CompanyAladdin,
  Schemas,
  FunnelMetric,
  FunnelSource,
  FunnelStageKey,
  GoalMetric,
  PassportRange,
} from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { TFunction } from 'i18next';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import {
  businessFactHash,
  webmasterQueryHash,
} from '../evaluation/active-tool';
import {
  evaluationDataQuery,
  fmt,
  fmtDate,
  fmtDateTime,
} from '../evaluation/import-api';
import { StatusPill } from '../starting-point/status-pill';
import { formatChange, formatValue } from './adjusted-format';
import { aladdinQuery, confirmOrReset, type ForecastScope } from './scope';
import { TargetLink } from './target-link';
import { PriorityActionCard } from './priority-action';
import { goalTarget, recNameKey, recTarget } from './targets';

const k = 'forecasting.aladdin';

/** The product checklist item a «Уточнить …» recommendation reads (its label and gap). */
const FOUNDATION_SOURCE: Record<AladdinFoundationField, FunnelSource> = {
  segments: 'product_segment',
  jtbd: 'product_jtbd',
  positioning: 'product_positioning',
  usp: 'product_usp',
  offers: 'product_offer',
};

/** `YYYY-MM-DD` → `DD.MM.YYYY` (legacy `gsfV14Date`). */
function day(value: string | null | undefined) {
  return value && /^\d{4}-\d{2}-\d{2}$/.test(value)
    ? value.split('-').reverse().join('.')
    : '';
}

const range = (r: PassportRange) => `${day(r.start)} – ${day(r.end)}`;

/** The texts of a recommendation (legacy `gsfV14Guidance` / `gsfV14ContentDecisions`); `scope` is «компании» or the
 * product's name. */
function texts(t: TFunction, kind: AladdinRecommendationKind, scope: string) {
  const r = `${k}.rec.${kind.kind}`;
  const guidance = t(`${k}.guidanceEffect`);
  switch (kind.kind) {
    case 'set_period':
      return {
        action: t(`${r}.action`),
        basis: t(`passportMetrics.why.${kind.why}`),
        effect: guidance,
      };
    case 'set_goal': {
      const fields = kind.missing.map((gap) =>
        t(`forecasting.goal.gap.${gap}`, { date: day(kind.deadline) }),
      );
      return {
        action: t(`${r}.action`, {
          scope,
          deadline: kind.deadline ? ` ${day(kind.deadline)}` : '',
        }),
        basis: t(`${r}.basis`, {
          fields: fields.join(', ') || t('forecasting.goal.needDates'),
        }),
        effect: guidance,
      };
    }
    case 'load_measurements':
      return {
        action: t(`${r}.action`, {
          scope,
          days: kind.days,
          change: day(kind.change),
        }),
        basis: t(`${r}.basis`, {
          before: range(kind.before),
          elapsed: kind.elapsed
            ? t(`${r}.elapsed`, { range: range(kind.elapsed) })
            : '',
        }),
        effect: guidance,
      };
    case 'measure_outcome':
      return {
        action: t(`${r}.action`, {
          scope,
          fields: t(`${r}.${kind.leads ? 'leads' : 'sales'}`),
          before: range(kind.before),
        }),
        basis: t(`${r}.basis`, {
          label: t(`forecasting.goal.metric.${kind.metric}`),
        }),
        effect: guidance,
      };
    case 'article_date':
      return {
        action: t(`${r}.action`),
        basis: t(`${r}.basis`, { title: kind.title }),
        effect: t(`${r}.effect`),
      };
    case 'set_budget':
      return {
        action: t(`${r}.action`, { range: range(kind.after) }),
        basis: t(`${r}.basis`),
        effect: guidance,
      };
    case 'foundation': {
      const source = `forecasting.funnel.source.${FOUNDATION_SOURCE[kind.field]}`;
      return {
        action: t(`${r}.action`, {
          label: t(`${source}.label`),
          what: t(`${r}.${kind.field}.what`),
        }),
        basis: t(`${source}.gap`),
        effect: t(`${r}.effect`),
      };
    }
  }
}

/** «Открыть источник» / the link of a recommendation: where it is fixed. */
function RecLink({
  scope,
  kind,
  label,
}: {
  scope: ForecastScope;
  kind: AladdinRecommendationKind;
  label: string;
}) {
  return (
    <TargetLink
      projectId={scope.projectId}
      target={recTarget(kind, !!scope.product)}
      label={label}
    />
  );
}

function missingText(t: TFunction, missing: AladdinMissing) {
  switch (missing.kind) {
    case 'period':
      return t(`passportMetrics.why.${missing.why}`);
    case 'product':
      return t(`${k}.missing.product`, {
        name: missing.name,
        gap: t(`${k}.missing.gap.${missing.gap}`),
      });
    case 'gap':
      return t(`${k}.missing.gap.${missing.gap}`);
    case 'measurement':
      return t(`${k}.missing.measurement`);
  }
}

const scopeName = (t: TFunction, scope: ForecastScope) =>
  scope.product?.name ?? t(`${k}.companyScope`);

/** Current conditional result; probability is unavailable until comparable historical evidence supports it. */
function ForecastBody({
  scope,
  data,
  note,
  current,
}: {
  scope: ForecastScope;
  data: CompanyAladdin;
  note: string;
  current?: Schemas['CurrentForecast'] | null;
}) {
  const { t } = useTranslation();
  const metric: GoalMetric | null | undefined =
    current?.schedule.metric ?? data.forecast.metric;
  const next = data.recommendations.find((r) => r.id === data.forecast.next);
  return (
    <div aria-live='polite' className='flex flex-col gap-3'>
      <div>
        <StatusPill
          status='in_progress'
          label={t(
            current?.estimate.projected != null
              ? `${k}.current.condition`
              : `${k}.status`,
          )}
        />
      </div>
      <div className='flex flex-wrap gap-8 text-sm'>
        <div className='flex flex-col'>
          <small className='text-ink-muted'>
            {metric ? t(`forecasting.goal.metric.${metric}`) : t(`${k}.kpi`)}
          </small>
          <b>
            {current?.estimate.projected != null
              ? fmt(current.estimate.projected)
              : t(`${k}.value`)}
          </b>
        </div>
        <div className='flex flex-col'>
          <small className='text-ink-muted'>{t(`${k}.probability`)}</small>
          <b>{t(`${k}.noProbability`)}</b>
          <small className='text-ink-muted'>{t(`${k}.noSample`)}</small>
        </div>
      </div>
      {current && <CurrentForecastDetails scope={scope} current={current} />}
      {!current && (
        <p className='text-sm text-ink-muted'>
          {t(`${k}.current.noCompatible`)}
        </p>
      )}
      <p className='text-sm text-ink-muted'>
        {current?.estimate.projected == null && note}{' '}
        {next && (
          <RecLink
            scope={scope}
            kind={next.kind}
            label={t(`forecasting.${recNameKey(next.kind)}`)}
          />
        )}
      </p>
    </div>
  );
}

function CurrentForecastDetails({
  scope,
  current,
}: {
  scope: ForecastScope;
  current: Schemas['CurrentForecast'];
}) {
  const { t } = useTranslation();
  const c = `${k}.current`;
  const { estimate, schedule } = current;
  return (
    <section className='flex flex-col gap-2 text-sm'>
      <p>
        {t(`evaluation.tools.${current.tool}.label`)} · {current.campaign.name}{' '}
        · № {current.campaign.external_id}
      </p>
      <p>
        {t(`${c}.target`, {
          target: fmt(estimate.target),
          version: schedule.version,
          end: fmtDate(schedule.period.end),
        })}
      </p>
      <p>
        {t(`${c}.actual`, {
          fact: fmt(estimate.actual),
          date: fmtDate(estimate.complete_through),
          left: fmt(estimate.remaining),
          days: estimate.days_left,
        })}
      </p>
      <p>
        {t(`${c}.gap`, {
          gap: fmt(estimate.gap),
          missed: current.missed_intervals,
        })}
      </p>
      <p>{t(`${c}.bottleneck.${estimate.bottleneck}`)}</p>
      {!scope.product && (
        <p className='text-xs text-ink-muted'>{t(`${c}.companyCoverage`)}</p>
      )}

      <CurrentMarketDetails scope={scope} current={current} />

      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId: scope.projectId, gateSlug: 'evaluation' }}
        hash={businessFactHash(
          current.tool,
          scope.product?.id,
          current.campaign.id,
          current.page_key,
          current.report_ids[0],
        )}
        className='text-xs underline'
      >
        {t('forecasting.planContext.sourceFacts')}
      </Link>
      <TargetLink
        projectId={scope.projectId}
        target={goalTarget(!!scope.product)}
        label={t('forecasting.goal.open')}
      />
      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId: scope.projectId, gateSlug: 'implementation' }}
        hash={`g4-${scope.product ? 'product' : 'company'}-direct-${current.tool === 'yandex_rsya' ? 'rsya' : 'search'}`}
        className='text-xs underline'
      >
        {t('forecasting.planContext.sourcePlan')}
      </Link>
      <CurrentForecastEvidence scope={scope} current={current} />
    </section>
  );
}

function CurrentMarketDetails({
  scope,
  current,
}: {
  scope: ForecastScope;
  current: Schemas['CurrentForecast'];
}) {
  const { t } = useTranslation();
  const c = `${k}.current`;
  return (
    <>
      {current.market_conflict && (
        <p className='text-status-work'>
          {t(`${c}.marketConflict`)}{' '}
          <Link
            to='/projects/$projectId/gates/$gateSlug'
            params={{ projectId: scope.projectId, gateSlug: 'analytics' }}
            hash={`market-assessment-${scope.product?.id ?? 'company'}`}
            className='underline'
          >
            {t('market.openSource')}
          </Link>
        </p>
      )}
      {current.market && (
        <div className='flex flex-col gap-1 text-xs'>
          {current.market.restriction && (
            <p>{t(`${c}.marketCap.${current.market.restriction}`)}</p>
          )}
          <p>
            {t(`${c}.marketShare`, {
              sam: current.market.sam_share
                ? `${fmt(current.market.sam_share.low)}–${fmt(current.market.sam_share.high)}%`
                : t('market.unknown'),
              tam: current.market.tam_share
                ? `${fmt(current.market.tam_share.low)}–${fmt(current.market.tam_share.high)}%`
                : t('market.unknown'),
            })}
          </p>
          <Link
            to='/projects/$projectId/gates/$gateSlug'
            params={{ projectId: scope.projectId, gateSlug: 'analytics' }}
            hash={`market-assessment-${scope.product?.id ?? 'company'}`}
            className='underline'
          >
            {t('market.openSource')}
          </Link>
        </div>
      )}
    </>
  );
}

function CurrentEconomicsDetails({
  scope,
  current,
}: {
  scope: ForecastScope;
  current: Schemas['CurrentForecast'];
}) {
  const { t } = useTranslation();
  const c = `${k}.current`;
  return (
    <>
      {current.economics?.source && (
        <div>
          <p>
            {t(`${c}.economics`, {
              cpa: fmt(current.economics.cpa_difference),
              cpl: fmt(current.economics.cpl_difference),
              allowedCpl: fmt(current.economics.allowed_cpl),
              allowedCpa: formatValue(
                current.economics.source.limits.allowed_cpa,
                'rub',
                '—',
              ),
              breakEven: formatValue(
                current.economics.source.limits.break_even_cpa,
                'rub',
                '—',
              ),
              version: current.economics.source.model_version,
            })}
          </p>
          {current.economics.approved_source && (
            <p>
              {t(`${c}.approvedEconomics`, {
                version: current.economics.approved_source.model_version,
              })}
            </p>
          )}
          <Link
            to='/projects/$projectId/gates/$gateSlug'
            params={{ projectId: scope.projectId, gateSlug: 'analytics' }}
            hash='unit-economics-block'
            className='text-xs underline'
          >
            {t('forecasting.inputs.unitLink')}
          </Link>
        </div>
      )}

      {!current.economics?.source && <p>{t(`${c}.economicsUnavailable`)}</p>}
    </>
  );
}

function CurrentForecastEvidence({
  scope,
  current,
}: {
  scope: ForecastScope;
  current: Schemas['CurrentForecast'];
}) {
  const { t } = useTranslation();
  const c = `${k}.current`;
  const { estimate } = current;
  return (
    <details className='text-xs text-ink-muted'>
      <summary className='cursor-pointer'>{t(`${c}.basis`)}</summary>
      <p>{t(`${c}.method`)}</p>
      <p>
        {t(`${c}.budget`, {
          limit: fmt(current.budget_limit),
          projection: fmt(current.budget_projection),
        })}
      </p>
      <p>
        {estimate.range_low != null && estimate.range_high != null
          ? t(`${c}.range`, {
              low: fmt(estimate.range_low),
              high: fmt(estimate.range_high),
              n: estimate.comparable_intervals,
            })
          : t(`${c}.noRange`, { n: estimate.comparable_intervals })}
      </p>
      <p>{t(`${c}.limits`)}</p>
      <CurrentEconomicsDetails scope={scope} current={current} />
      <p>{t(`${c}.history`, { n: current.historical_errors.length })}</p>
      {current.historical_errors.map((row) => (
        <p key={row.forecast_id}>
          {fmtDate(row.period.start)} — {fmtDate(row.period.end)} ·{' '}
          {t(`${c}.error`, {
            predicted: fmt(row.predicted),
            actual: fmt(row.actual),
            error: fmt(row.error),
          })}{' '}
          · {row.forecast_id}
        </p>
      ))}

      <p>
        {t(`${c}.source`, {
          date: current.checked_at ? fmtDateTime(current.checked_at) : '—',
          reports: current.report_ids.length ? '' : '—',
          plan: current.plan_version,
        })}
      </p>
      {current.report_ids.map((report) => (
        <Link
          key={report}
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId: scope.projectId, gateSlug: 'evaluation' }}
          hash={businessFactHash(
            current.tool,
            scope.product?.id,
            current.campaign.id,
            current.page_key,
            report,
          )}
          className='block break-all underline'
        >
          {report}
        </Link>
      ))}
    </details>
  );
}

const changeTexts = (t: TFunction) => ({
  unknown: t(`${k}.noChange`),
  same: t(`${k}.same`),
  points: t(`${k}.points`),
});

/** «После корректировок · совместная модель» (legacy `gsfV14Command` `total(true)`): the goal metric after the
 * supported correction, read from the server. Its probability needs comparable periods at the corrected budget, which
 * are not ported («Не определена»). Without a value: «Численный эффект появится …» + the next guidance link. */
function AfterBody({
  scope,
  data,
}: {
  scope: ForecastScope;
  data: CompanyAladdin;
}) {
  const { t } = useTranslation();
  const { after } = data;
  const metric: GoalMetric | null | undefined = data.forecast.metric;
  const next = data.recommendations.find((r) => r.id === data.forecast.next);
  const measured = after.value !== null && after.value !== undefined;
  return (
    <div aria-live='polite' className='flex flex-col gap-3'>
      <span className='text-sm font-medium text-ink-muted'>
        {t(`${k}.afterTitle`)}
      </span>
      <div>
        <StatusPill
          status={after.status === 'below' ? 'problem' : 'in_progress'}
          label={t(`${k}.afterStatus.${after.status}`)}
        />
      </div>
      <div className='flex flex-wrap gap-8 text-sm'>
        <div className='flex flex-col'>
          <small className='text-ink-muted'>
            {metric ? t(`forecasting.goal.metric.${metric}`) : t(`${k}.kpi`)}
          </small>
          <b>{formatValue(after.value, after.unit, t(`${k}.value`))}</b>
        </div>
        <div className='flex flex-col'>
          <small className='text-ink-muted'>{t(`${k}.probability`)}</small>
          <b>{t(`${k}.noProbability`)}</b>
          <small className='text-ink-muted'>{t(`${k}.noSample`)}</small>
        </div>
      </div>
      <p className='text-sm text-ink-muted'>
        {measured ? (
          formatChange(after.change, after.unit, changeTexts(t))
        ) : (
          <>
            {t(`${k}.afterNote`)}{' '}
            {next && (
              <RecLink
                scope={scope}
                kind={next.kind}
                label={t(`forecasting.${recNameKey(next.kind)}`)}
              />
            )}
          </>
        )}
      </p>
    </div>
  );
}

function useAladdinMutation(scope: ForecastScope) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (body: { id: string } | null) => confirmOrReset(scope, body),
    onSuccess: (next: CompanyAladdin) =>
      qc.setQueryData(aladdinQuery(scope).queryKey, next),
  });
}

/** Gate 5 «Прогноз Aladdin» and «Рекомендации Aladdin» with «После корректировок · совместная модель»
 * (docs/domain/02-gates-3-5.md «Прогноз и рекомендации Aladdin · Компания», «Прогноз · Продукт/Услуга»). */
export function CompanyAladdinParts({
  scope,
  current,
}: {
  scope: ForecastScope;
  current?: Schemas['CurrentForecast'] | null;
}) {
  const { t } = useTranslation();
  const query = useQuery(aladdinQuery(scope));
  const reset = useAladdinMutation(scope);
  if (query.isPending) return <Skeleton className='h-40' />;
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  const data = query.data;
  const next = data.recommendations.find((r) => r.id === data.forecast.next);
  const note = [
    missingText(t, data.forecast.missing),
    next && texts(t, next.kind, scopeName(t, scope)).basis,
  ]
    .filter(Boolean)
    .join(' ');
  const command = data.command.flatMap((id) =>
    data.recommendations.filter((r) => r.id === id),
  );
  return (
    <>
      <div id='summary' className='flex flex-col gap-3'>
        <h2 className='text-lg font-semibold'>{t(`${k}.forecastTitle`)}</h2>
        <ForecastBody scope={scope} data={data} note={note} current={current} />
        {data.forecast.priority &&
          current?.plan_version === data.forecast.current?.plan_version &&
          current?.schedule.version ===
            data.forecast.current?.schedule.version &&
          current?.schedule.period.start ===
            data.forecast.current?.schedule.period.start &&
          current?.schedule.period.end ===
            data.forecast.current?.schedule.period.end &&
          current?.estimate.actual === data.forecast.current?.estimate.actual &&
          current?.estimate.gap === data.forecast.current?.estimate.gap &&
          current?.estimate.bottleneck ===
            data.forecast.current?.estimate.bottleneck &&
          current?.company_goal_id === data.forecast.current?.company_goal_id &&
          current?.checked_at === data.forecast.current?.checked_at &&
          current?.report_ids.join() ===
            data.forecast.current?.report_ids.join() && (
            <PriorityActionCard
              scope={scope}
              priority={data.forecast.priority}
              current={current}
            />
          )}
      </div>
      <div id='command-recommendations' className='flex flex-col gap-3'>
        <div className='flex flex-wrap items-center gap-3'>
          <h2 className='text-lg font-semibold'>
            {t(`${k}.recommendationsTitle`)}
          </h2>
          <button
            type='button'
            disabled={reset.isPending}
            onClick={() => reset.mutate(null)}
            className='rounded-lg border border-line bg-surface px-3 py-1 text-sm'
          >
            {t(`${k}.reset`)}
          </button>
        </div>
        {reset.isError && (
          <span className='text-xs text-status-problem'>
            {errorMessage(reset.error, t('errors.generic'))}
          </span>
        )}
        {command.length > 0 && (
          <p className='text-sm'>
            {command.map((r, i) => (
              <span key={r.id}>
                {i > 0 && ' · '}
                <RecLink
                  scope={scope}
                  kind={r.kind}
                  label={t(`forecasting.${recNameKey(r.kind)}`)}
                />
              </span>
            ))}
          </p>
        )}
        <OrganicLandingRecommendations scope={scope} />
        <div className='rounded-lg border border-line px-4 py-3'>
          <AfterBody scope={scope} data={data} />
        </div>
      </div>
    </>
  );
}

function OrganicLandingRecommendations({ scope }: { scope: ForecastScope }) {
  const { t } = useTranslation();
  const productId = scope.product?.id;
  const { data } = useQuery(
    evaluationDataQuery(scope.projectId, productId ?? null),
  );
  const rows = (data?.webmaster_landings ?? []).flatMap((page) =>
    page.queries
      .filter(
        (row) =>
          !row.target?.not_relevant &&
          (row.status === 'other_page' || row.status === 'several_pages'),
      )
      .map((row) => ({ page, row })),
  );
  if (!rows.length) return null;
  const q = 'evaluation.webmasterLanding.queries';
  return (
    <ul className='flex flex-col gap-2'>
      {rows.map(({ page, row }) => (
        <li
          key={JSON.stringify([page.key, row.key])}
          className='rounded-lg border border-line p-3 text-sm'
        >
          <p>
            {t(`${q}.recommendation`, {
              phrase: row.phrase,
              urls: row.urls
                .filter((url) => url.current.totals.impressions > 0)
                .map((url) => url.url)
                .join(', '),
            })}
          </p>
          <Link
            to='/projects/$projectId/gates/$gateSlug'
            params={{ projectId: scope.projectId, gateSlug: 'evaluation' }}
            hash={webmasterQueryHash(productId, page.key, row.key)}
            className='font-medium text-brand underline underline-offset-2'
          >
            {t(`${q}.openFact`)}
          </Link>
        </li>
      ))}
    </ul>
  );
}

function RecommendationLine({
  scope,
  item,
}: {
  scope: ForecastScope;
  item: AladdinItem;
}) {
  const { t } = useTranslation();
  const confirm = useAladdinMutation(scope);
  const text = texts(t, item.kind, scopeName(t, scope));
  return (
    <li className='flex flex-col gap-1 rounded-lg border border-line p-3 text-sm'>
      <span className='flex flex-wrap items-center gap-2'>
        <b>{t(`forecasting.${recNameKey(item.kind)}`)}</b>
        <StatusPill status='in_progress' label={t(`${k}.check`)} />
      </span>
      <span>{text.action}</span>
      <span className='text-ink-muted'>{text.basis}</span>
      <span className='text-ink-muted'>{text.effect}</span>
      <span className='flex flex-wrap items-center gap-3'>
        <RecLink scope={scope} kind={item.kind} label={t(`${k}.openSource`)} />
        <button
          type='button'
          aria-pressed={item.confirmed}
          disabled={!item.can_confirm || confirm.isPending}
          onClick={() => confirm.mutate({ id: item.id })}
          className='rounded-lg border border-line bg-surface px-3 py-1 text-sm disabled:opacity-60'
        >
          {t(`${k}.${item.confirmed ? 'confirmed' : 'confirm'}`)}
        </button>
      </span>
      {confirm.isError && (
        <span className='text-xs text-status-problem'>
          {errorMessage(confirm.error, t('errors.generic'))}
        </span>
      )}
    </li>
  );
}

/** «Рекомендации Aladdin» and «После корректировок · Изменение» of one 5A stage (legacy `gsfV14Stages`). */
export function StageAladdin({
  scope,
  stage,
  metrics,
  source,
}: {
  scope: ForecastScope;
  stage: FunnelStageKey;
  metrics: FunnelMetric[];
  source: ReactNode;
}) {
  const { t } = useTranslation();
  const query = useQuery(aladdinQuery(scope));
  const items =
    query.data?.recommendations.filter((r) => r.stage === stage) ?? [];
  const rail = query.data?.after.stages.find((s) => s.stage === stage);
  const rows: AdjustedRow[] =
    rail?.rows ??
    metrics.map((metric) => ({
      metric,
      unit: 'count',
      value: null,
      change: { kind: 'unknown' },
    }));
  return (
    <div className='flex flex-col gap-2'>
      <h4 className='text-sm font-semibold'>
        {t(`${k}.recommendationsTitle`)}
      </h4>
      <div className='grid gap-6 md:grid-cols-[minmax(0,1fr)_minmax(0,18rem)]'>
        {query.isPending ? (
          <Skeleton className='h-16' />
        ) : items.length === 0 ? (
          <p className='text-sm text-ink-muted'>{t(`${k}.none`)}</p>
        ) : (
          <ul className='flex flex-col gap-2'>
            {items.map((item) => (
              <RecommendationLine key={item.id} scope={scope} item={item} />
            ))}
          </ul>
        )}
        <div className='flex flex-col gap-2 rounded-lg border border-line p-3'>
          <div className='flex justify-between text-xs font-medium text-ink-muted'>
            <span>{t(`${k}.after`)}</span>
            <span>{t(`${k}.change`)}</span>
          </div>
          <dl className='flex flex-col gap-1 text-sm'>
            {rows.map((row) => (
              <div key={row.metric} className='flex justify-between gap-3'>
                <dt>{t(`forecasting.funnel.metric.${row.metric}`)}</dt>
                <dd className='flex gap-3 text-ink-muted'>
                  <span>
                    {formatValue(row.value, row.unit, t(`${k}.value`))}
                  </span>
                  <span>
                    {formatChange(row.change, row.unit, changeTexts(t))}
                  </span>
                </dd>
              </div>
            ))}
          </dl>
          {(rail?.missing ?? true) && (
            <p className='text-xs text-ink-muted'>
              {t(`${k}.afterNeed`)} {source}
            </p>
          )}
        </div>
      </div>
    </div>
  );
}
