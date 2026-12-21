import type { Schemas } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { errorMessage } from '../../lib/api';
import { fmt, fmtDate, fmtDateTime } from '../evaluation/import-api';
import {
  type DirectLaunchScope,
  directLaunchStatusQuery,
} from './direct-launch-status-model';

const k = 'implementation.directStrategy';
const note = 'text-xs text-ink-muted';

export function DirectStrategySummary({
  scope,
  pageKey,
  pageUrl,
  recommended,
}: {
  scope: DirectLaunchScope;
  pageKey?: string;
  pageUrl?: string;
  recommended?: ReactNode;
}) {
  const { t } = useTranslation();
  const query = useQuery(directLaunchStatusQuery(scope, pageKey, pageUrl));
  return (
    <section className='flex flex-col gap-3 rounded-lg border border-line p-3 text-xs'>
      {recommended && (
        <div className='flex flex-col gap-2'>
          <h6 className='font-semibold'>{t(`${k}.recommended`)}</h6>
          {recommended}
        </div>
      )}
      <ApprovedBudget plan={query.data?.approved} />
      <div className='flex flex-col gap-2'>
        <h6 className='font-semibold'>{t(`${k}.live`)}</h6>
        {query.isPending && <p className={note}>{t(`${k}.loading`)}</p>}
        {query.isError && (
          <p className='text-status-problem'>
            {errorMessage(query.error, t('errors.generic'))}
          </p>
        )}
        {query.data?.status === 'available'
          ? query.data.campaigns.map((campaign) => (
              <LiveStrategy
                key={campaign.id}
                campaign={campaign}
                refreshFailed={query.isRefetchError}
              />
            ))
          : query.data && (
              <p className={note}>
                {t(
                  `implementation.directLaunchStatus.reason.${query.data.status}`,
                )}
              </p>
            )}
      </div>
    </section>
  );
}

function ApprovedBudget({
  plan,
}: {
  plan?: Schemas['DirectApprovedBudgetView'] | null;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-col gap-1'>
      <h6 className='font-semibold'>{t(`${k}.approved`)}</h6>
      {plan ? (
        <>
          <p>
            {t(`${k}.approvedAmount`, {
              amount: fmt(plan.amount),
              currency: plan.currency || '—',
              start: fmtDate(plan.period.from),
              end: fmtDate(plan.period.to),
            })}
          </p>
          <p className={note}>
            {plan.vat_mode || t(`${k}.vatUnknown`)}
            {' · '}
            {t(`${k}.approvedAt`, { date: fmtDateTime(plan.approved_at) })}
          </p>
          <p>
            {plan.strategy_text ||
              (plan.strategy
                ? t(`${k}.approvedStrategy.${plan.strategy}`)
                : t(`${k}.noApprovedStrategy`))}
          </p>
        </>
      ) : (
        <p className={note}>{t(`${k}.noApproved`)}</p>
      )}
    </div>
  );
}

function LiveStrategy({
  campaign,
  refreshFailed,
}: {
  campaign: Schemas['DirectLaunchCampaign'];
  refreshFailed: boolean;
}) {
  const { t } = useTranslation();
  const settings = campaign.strategy;
  return (
    <article className='flex flex-col gap-1 rounded border border-line p-2'>
      <p className='font-medium'>
        {t(`${k}.campaign`, { id: campaign.id })}
        {campaign.name && ` · ${campaign.name}`}
      </p>
      <p className={note}>
        {campaign.checked_at
          ? t(`${k}.checkedAt`, { date: fmtDateTime(campaign.checked_at) })
          : t(`${k}.unchecked`)}
        {(campaign.stale || refreshFailed) && ` · ${t(`${k}.stale`)}`}
      </p>
      <p>
        {settings?.strategy
          ? t(`${k}.types.${settings.strategy}`, {
              defaultValue: settings.strategy,
            })
          : t(`${k}.strategyUnknown`)}
        {' · '}
        {settings?.payment
          ? t(`${k}.payment.${settings.payment}`)
          : t(`${k}.paymentUnknown`)}
      </p>
      {settings && <p>{t(`${k}.scope.${settings.scope}`)}</p>}
      <LiveBudget
        limit={settings?.limit}
        currency={campaign.strategy_currency}
      />
      <BudgetComparison
        result={
          refreshFailed
            ? { status: 'unknown', reason: 'stale' }
            : campaign.budget_comparison
        }
        currency={campaign.strategy_currency}
      />
    </article>
  );
}

function LiveBudget({
  limit,
  currency,
}: {
  limit?: Schemas['DirectLimit'] | null;
  currency?: string | null;
}) {
  const { t } = useTranslation();
  if (!limit) return <p>{t(`${k}.limitUnknown`)}</p>;
  const amount = fmt(limit.amount);
  const code = currency ?? '—';
  return (
    <>
      <p>
        {limit.period.kind === 'week'
          ? t(`${k}.weekly`, { amount, currency: code })
          : t(`${k}.period`, {
              amount,
              currency: code,
              start: fmtDate(limit.period.start),
              end: fmtDate(limit.period.end),
            })}
      </p>
      {limit.adaptive && <p className={note}>{t(`${k}.adaptive`)}</p>}
    </>
  );
}

function BudgetComparison({
  result,
  currency,
}: {
  result?: Schemas['DirectBudgetComparison'];
  currency?: string | null;
}) {
  const { t } = useTranslation();
  if (!result) return null;
  const title =
    result.status === 'unknown'
      ? t(`${k}.reason.${result.reason}`)
      : result.status === 'differs'
        ? t(`${k}.differs`, {
            delta: fmt(result.delta),
            currency: currency ?? '',
          })
        : t(`${k}.matches`);
  return <p className={note}>{title}</p>;
}
