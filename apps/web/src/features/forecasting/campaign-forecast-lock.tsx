import { unwrap, type Schemas } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { reportFactHash } from '../evaluation/active-tool';
import { fmt, fmtDate, fmtDateTime } from '../evaluation/import-api';
import {
  campaignForecastKey,
  campaignForecastQuery,
  type ForecastScope,
} from './scope';

const k = 'forecasting.campaignLock';
type Snapshot = Schemas['CampaignForecastSnapshot'];

export function CampaignForecastCapture({ scope }: { scope: ForecastScope }) {
  const { t } = useTranslation();
  const [picked, setPicked] = useState<string>();
  const options = campaignForecastQuery(scope, picked);
  const query = useQuery(options);
  const qc = useQueryClient();
  const save = useMutation({
    mutationFn: (body: Schemas['CampaignForecastInput']) =>
      unwrap(
        api.POST('/api/projects/{id}/forecast/campaign-locks', {
          params: {
            path: { id: scope.projectId },
            query: { product_id: scope.product?.id },
          },
          body,
        }),
      ),
    onSuccess: () =>
      qc.invalidateQueries({ queryKey: campaignForecastKey(scope) }),
  });

  if (query.isPending) return <Skeleton className='h-16' />;
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  const candidate = query.data.candidate;
  const snapshot = candidate?.snapshot;
  const saved = query.data.locks.find(
    (row) =>
      row.snapshot.plan_id === snapshot?.plan_id &&
      row.snapshot.campaign_id === snapshot?.campaign_id,
  );
  return (
    <section className='flex flex-col gap-2 rounded-lg border border-line p-3 text-sm'>
      <h3 className='font-semibold'>{t(`${k}.title`)}</h3>
      <CampaignChoice
        campaigns={query.data.campaigns}
        picked={picked}
        onPick={setPicked}
      />
      {query.data.block && (
        <p className='text-ink-muted'>{t(`${k}.block.${query.data.block}`)}</p>
      )}
      {candidate && (
        <div className='flex flex-col gap-2'>
          <CampaignSnapshot
            snapshot={saved?.snapshot ?? candidate.snapshot}
            scope={scope}
          />
          {saved ? (
            <p>{t(`${k}.savedAt`, { date: fmtDateTime(saved.locked_at) })}</p>
          ) : (
            <button
              type='button'
              className='self-start rounded-lg border border-line px-3 py-1 disabled:opacity-60'
              disabled={save.isPending}
              onClick={() =>
                save.mutate({
                  plan_id: candidate.snapshot.plan_id,
                  campaign_id: candidate.snapshot.campaign_id,
                  revision: candidate.revision,
                })
              }
            >
              {t(`${k}.save`)}
            </button>
          )}
        </div>
      )}
      {save.isError && (
        <Alert>{errorMessage(save.error, t('errors.generic'))}</Alert>
      )}
    </section>
  );
}

function CampaignChoice({
  campaigns,
  picked,
  onPick,
}: {
  campaigns: Schemas['ForecastCampaignBinding'][];
  picked?: string;
  onPick: (value: string | undefined) => void;
}) {
  const { t } = useTranslation();
  if (campaigns.length === 0 || (campaigns.length === 1 && !picked))
    return null;
  const value = campaigns.some((campaign) => campaign.id === picked)
    ? picked
    : '';
  return (
    <label className='flex flex-col gap-1 self-start'>
      {t(`${k}.campaign`)}
      <select
        className='max-w-full rounded-lg border border-line bg-surface px-2 py-1'
        value={value}
        onChange={(event) => onPick(event.target.value || undefined)}
      >
        <option value=''>{t(`${k}.choose`)}</option>
        {campaigns.map((campaign) => (
          <option key={campaign.id} value={campaign.id}>
            {campaign.name} · № {campaign.external_id}
          </option>
        ))}
      </select>
    </label>
  );
}

export function CampaignSnapshot({
  snapshot,
  scope,
}: {
  snapshot: Snapshot;
  scope: ForecastScope;
}) {
  const { t } = useTranslation();
  const { goal } = snapshot;
  const { tool, page_name: pageName, page_url: pageUrl } = snapshot.scope;
  const period = (value: Schemas['ReportFactPeriod']) =>
    `${fmtDate(value.start)} — ${fmtDate(value.end)}`;
  return (
    <div className='flex flex-col gap-2 text-sm'>
      <p className='font-medium'>
        {pageName} · {t(`evaluation.tools.${tool}.label`)} ·{' '}
        {snapshot.campaign_name}
      </p>
      <p className='break-all text-xs text-ink-muted'>{pageUrl}</p>
      <p>
        {period(snapshot.period)} ·{' '}
        {t(`${k}.approvedAt`, { date: fmtDateTime(snapshot.plan_approved_at) })}
      </p>
      {goal?.metric && (
        <p>
          {t(`${k}.goal`, {
            metric: t(`forecasting.goal.metric.${goal.metric}`),
            value: fmt(goal.target),
            version: goal.version,
          })}
        </p>
      )}
      <dl className='grid grid-cols-2 gap-1 tabular-nums'>
        {snapshot.values.map((row) => (
          <div className='contents' key={row.metric}>
            <dt>{t(`${k}.metric.${row.metric}`)}</dt>
            <dd>
              {fmt(row.value)} {row.unit}
            </dd>
          </div>
        ))}
      </dl>
      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId: scope.projectId, gateSlug: 'evaluation' }}
        hash={reportFactHash(tool, scope.product?.id)}
        className='self-start text-brand underline underline-offset-2'
      >
        {t(`${k}.basis`, {
          period: period(snapshot.baseline_period),
          vat: snapshot.basis.vat,
        })}
      </Link>
    </div>
  );
}
