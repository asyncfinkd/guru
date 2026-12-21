import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api, errorMessage } from '../../lib/api';
import { smallBtn } from './blog-parts';

const endpoint =
  '/api/projects/{id}/implementation/company-launch/{placement}/{group}/plan';
const k = 'implementation.companyPaidPlan';
const input = 'rounded-lg border border-line bg-surface px-2 py-1';
type Scope = {
  projectId: string;
  placement: Schemas['CompanyLaunchPlacement'];
  group: string;
};
type Plan = Schemas['CompanyPlanView'];
type Version = Schemas['CompanyPlanVersion'];

export function CompanyPaidPlan({
  scope,
  launch,
}: {
  scope: Scope;
  launch: Schemas['CompanyLaunch'];
}) {
  const { t } = useTranslation();
  const [editing, setEditing] = useState(false);
  const qc = useQueryClient();
  const params = {
    path: {
      id: scope.projectId,
      placement: scope.placement,
      group: scope.group,
    },
  };
  const queryKey = [
    'project',
    scope.projectId,
    'company-paid-plan',
    scope,
    launch.version,
    launch.page?.key,
    launch.page?.url,
    launch.goal?.id,
    launch.goal?.counter,
  ];
  const query = useQuery({
    queryKey,
    queryFn: () => unwrap(api.GET(endpoint, { params })),
  });
  const approve = useMutation({
    mutationFn: (body: Schemas['CompanyPlanApproval']) =>
      unwrap(api.POST(endpoint, { params, body })),
    onSuccess: (next) => {
      qc.setQueryData(queryKey, next);
      void qc.invalidateQueries({
        queryKey: ['project', scope.projectId, 'direct-launch-status', scope],
      });
      setEditing(false);
    },
    onError: () => qc.invalidateQueries({ queryKey }),
  });
  if (query.isPending) return <p className='text-xs'>{t(`${k}.loading`)}</p>;
  if (query.isError)
    return (
      <p className='text-xs text-status-problem'>
        {errorMessage(query.error, t('errors.generic'))}
      </p>
    );
  const plan = query.data;
  const latest = plan.versions[0];
  const previousContext =
    latest && !matchesContext(latest.snapshot, plan.source);
  return (
    <div className='flex flex-col gap-2 text-sm'>
      {previousContext && (
        <p className='text-xs text-status-work'>{t(`${k}.previousContext`)}</p>
      )}
      {latest && <PlanVersion plan={plan} version={latest} />}
      {plan.versions.length > 1 && (
        <details className='text-xs text-ink-muted'>
          <summary className='cursor-pointer'>{t(`${k}.history`)}</summary>
          <ul className='mt-2 flex flex-col gap-2 pl-3'>
            {plan.versions.slice(1).map((version) => (
              <li key={version.id}>
                <PlanVersion plan={plan} version={version} />
              </li>
            ))}
          </ul>
        </details>
      )}
      {!plan.source && (
        <ul className='list-disc pl-5 text-xs text-ink-muted'>
          {plan.missing.map((issue) => (
            <li key={issue}>{t(`${k}.missing.${issue}`)}</li>
          ))}
        </ul>
      )}
      <button
        type='button'
        className={`${smallBtn} self-start`}
        disabled={!plan.source || approve.isPending}
        onClick={() => setEditing(!editing)}
      >
        {t(`${k}.${editing ? 'cancel' : 'approve'}`)}
      </button>
      {editing && plan.source && (
        <ApprovalForm
          key={plan.revision}
          plan={plan}
          pending={approve.isPending}
          approve={approve.mutate}
        />
      )}
      {approve.isError && (
        <p className='text-xs text-status-problem'>
          {errorMessage(approve.error, t('errors.generic'))}
        </p>
      )}
    </div>
  );
}

function matchesContext(snapshot: Version['snapshot'], source: Plan['source']) {
  return (
    source != null &&
    snapshot.page.key === source.page.key &&
    snapshot.page.url === source.page.url &&
    snapshot.goal.id === source.goal.id &&
    snapshot.goal.counter === source.goal.counter &&
    snapshot.period.start === source.period.start &&
    snapshot.period.end === source.period.end &&
    (snapshot.strategy ?? '') === (source.strategy ?? '')
  );
}

function PlanVersion({ plan, version }: { plan: Plan; version: Version }) {
  const { t } = useTranslation();
  const { snapshot } = version;
  const campaign = plan.campaign_budgets.find(
    (entry) => entry.id === snapshot.shared_budget_id,
  );
  return (
    <div className='flex flex-col gap-1 text-xs'>
      <span>
        {t(`${k}.approvedAt`, {
          date: new Date(version.approved_at).toLocaleString('ru-RU'),
        })}
      </span>
      <span>
        {snapshot.page.name} · {snapshot.goal.name} ·{' '}
        {t(`${k}.period`, snapshot.period)}
      </span>
      <span className='break-all text-ink-muted'>{snapshot.page.url}</span>
      <span>
        {snapshot.strategy
          ? t(`${k}.strategyValue`, { strategy: snapshot.strategy })
          : t('implementation.directStrategy.noApprovedStrategy')}
      </span>
      <span>
        {snapshot.vat_mode
          ? t(`${k}.vatMode.${snapshot.vat_mode}`)
          : snapshot.comparison?.vat_mode ||
            t('implementation.directStrategy.vatUnknown')}
      </span>
      <span>
        {snapshot.budget
          ? t(`${k}.placementAmount`, { amount: snapshot.budget })
          : t(`${k}.placementUnknown`)}
      </span>
      {campaign && (
        <span>
          {t(`${k}.campaignAmount`, {
            name: campaign.snapshot.name,
            amount: campaign.snapshot.budget,
          })}
        </span>
      )}
      {snapshot.clicks != null && (
        <span>{t(`${k}.approvedClicks`, { value: snapshot.clicks })}</span>
      )}
      {snapshot.conversions != null && (
        <span>
          {t(`${k}.approvedConversions`, { value: snapshot.conversions })}
        </span>
      )}
    </div>
  );
}

function ApprovalForm({
  plan,
  pending,
  approve,
}: {
  plan: Plan;
  pending: boolean;
  approve: (value: Schemas['CompanyPlanApproval']) => void;
}) {
  const { t } = useTranslation();
  const [shared, setShared] = useState('');
  const [campaignKey] = useState(() => crypto.randomUUID());
  const budgets = plan.campaign_budgets.filter(
    ({ snapshot }) =>
      snapshot.period.start === plan.source?.period.start &&
      snapshot.period.end === plan.source?.period.end,
  );
  return (
    <form
      className='flex flex-col gap-2 rounded-lg border border-line p-3 text-xs'
      onSubmit={(event) => {
        event.preventDefault();
        const fields = new FormData(event.currentTarget);
        const value = (name: string) => String(fields.get(name) ?? '').trim();
        const vat = value('vat-mode');
        const vatMode =
          vat === 'with_vat' || vat === 'without_vat' ? vat : null;
        approve({
          revision: plan.revision,
          expected_latest: plan.versions[0]?.id,
          budget: value('placement-budget') || null,
          vat_mode: vatMode,
          comparison_confirmed: vatMode === 'without_vat',
          clicks: value('clicks') ? Number(value('clicks')) : null,
          conversions: value('conversions')
            ? Number(value('conversions'))
            : null,
          shared_budget:
            shared === 'approve'
              ? {
                  kind: 'approve',
                  campaign_key: campaignKey,
                  name: value('campaign-name'),
                  budget: value('campaign-budget'),
                }
              : shared
                ? { kind: 'existing', version_id: shared }
                : null,
        });
      }}
    >
      <fieldset disabled={pending} className='flex flex-col gap-2'>
        {plan.source && <p>{t(`${k}.period`, plan.source.period)}</p>}
        <p>
          {plan.source?.strategy
            ? t(`${k}.strategyValue`, { strategy: plan.source.strategy })
            : t(`${k}.strategyUnknown`)}
        </p>
        <label className='flex flex-col gap-1'>
          {t(`${k}.placementBudget`)}
          <input
            name='placement-budget'
            className={input}
            inputMode='decimal'
          />
        </label>
        <label className='flex flex-col gap-1'>
          {t(`${k}.vatLabel`)}
          <select name='vat-mode' className={input} defaultValue=''>
            <option value=''>{t(`${k}.vatMode.unknown`)}</option>
            <option value='without_vat'>{t(`${k}.vatMode.without_vat`)}</option>
            <option value='with_vat'>{t(`${k}.vatMode.with_vat`)}</option>
          </select>
        </label>
        <p className='text-ink-muted'>{t(`${k}.comparison`)}</p>
        {plan.draft_budget && (
          <p className='text-ink-muted'>
            {t(`${k}.draftBudget`, { amount: plan.draft_budget })}
          </p>
        )}
        <label className='flex flex-col gap-1'>
          {t(`${k}.sharedBudget`)}
          <select
            className={input}
            value={shared}
            onChange={(event) => setShared(event.target.value)}
          >
            <option value=''>{t(`${k}.noSharedBudget`)}</option>
            {budgets.map(({ id, snapshot }) => (
              <option value={id} key={id}>
                {snapshot.name} · {snapshot.budget} ₽
              </option>
            ))}
            <option value='approve'>{t(`${k}.approveSharedBudget`)}</option>
          </select>
        </label>
        {shared === 'approve' && (
          <div className='grid gap-2 sm:grid-cols-2'>
            <label className='flex flex-col gap-1'>
              {t(`${k}.campaignName`)}
              <input
                name='campaign-name'
                className={input}
                maxLength={200}
                required
              />
            </label>
            <label className='flex flex-col gap-1'>
              {t(`${k}.campaignBudget`)}
              <input
                name='campaign-budget'
                className={input}
                inputMode='decimal'
                required
              />
            </label>
          </div>
        )}
        <div className='grid gap-2 sm:grid-cols-2'>
          <label className='flex flex-col gap-1'>
            {t(`${k}.clicks`)}
            <input
              name='clicks'
              className={input}
              type='number'
              min='0'
              step='1'
            />
          </label>
          <label className='flex flex-col gap-1'>
            {t(`${k}.conversions`)}
            <input
              name='conversions'
              className={input}
              type='number'
              min='0'
              step='any'
            />
          </label>
        </div>
        <button type='submit' className={`${smallBtn} self-start`}>
          {t(`${k}.save`)}
        </button>
      </fieldset>
    </form>
  );
}
