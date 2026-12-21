import type { Schemas } from '@guru/api-client';
import { OrderLimitPlan } from './order-limit-plan';
import { useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { ddmmyyyy } from './paid-tools-query';
import { rk } from './rsya-query';

const input = 'w-full rounded-lg border border-line bg-surface px-2 py-1';

function validateRsyaPlan(
  start: string,
  end: string,
  amount: string,
  missingCount: number,
) {
  const invalidBudget =
    !!amount &&
    (!/^\d{1,12}([.,]\d{1,2})?$/.test(amount) ||
      Number(amount.replace(',', '.')) <= 0);
  const invalidPeriod = !!start && !!end && start > end;
  const ready =
    !!start &&
    !!end &&
    !!amount &&
    !invalidBudget &&
    !invalidPeriod &&
    missingCount === 0;
  return { invalidBudget, invalidPeriod, ready };
}

export function RsyaPlanForm({
  plan,
  startDate,
  projectId,
  pending,
  approve,
}: {
  plan: Schemas['RsyaPlanView'];
  startDate: string;
  projectId?: string;
  pending: boolean;
  approve: (input: Schemas['RsyaPlanApprovalInput']) => void;
}) {
  const { t } = useTranslation();
  const k = `${rk}.plan`;
  const approved = plan.approved;
  const snapshot = approved?.snapshot;
  const currency = snapshot?.currency;
  const budgetFormat = useMemo(
    () =>
      currency
        ? new Intl.NumberFormat('ru-RU', { style: 'currency', currency })
        : undefined,
    [currency],
  );
  const comparison = plan.source.comparison;
  const [start, setStart] = useState(snapshot?.period.start ?? startDate);
  const [end, setEnd] = useState(snapshot?.period.end ?? '');
  const [budget, setBudget] = useState(snapshot?.budget ?? '');
  const amount = budget.trim();
  const { invalidBudget, invalidPeriod, ready } = validateRsyaPlan(
    start,
    end,
    amount,
    plan.missing.length,
  );
  const goal = plan.source.goal;
  return (
    <form
      className='mt-2 flex flex-col gap-2 rounded-lg border border-line p-2'
      onSubmit={(e) => {
        e.preventDefault();
        if (ready && !pending)
          approve({
            period: { start, end },
            budget: amount,
            revision: plan.revision,
            expected_latest: approved?.id ?? null,
            comparison_confirmed: !!comparison,
          });
      }}
    >
      <h6 className='font-semibold'>{t(`${k}.title`)}</h6>
      <div className='grid gap-2 sm:grid-cols-3'>
        <label className='flex flex-col gap-1'>
          <span>{t(`${k}.start`)}</span>
          <input
            type='date'
            min='0001-01-01'
            max='9999-12-31'
            required
            className={input}
            value={start}
            disabled={pending}
            onChange={(e) => setStart(e.target.value)}
          />
        </label>
        <label className='flex flex-col gap-1'>
          <span>{t(`${k}.end`)}</span>
          <input
            type='date'
            min={start || '0001-01-01'}
            max='9999-12-31'
            required
            className={input}
            value={end}
            disabled={pending}
            onChange={(e) => setEnd(e.target.value)}
          />
        </label>
        <label className='flex flex-col gap-1'>
          <span>
            {comparison
              ? t(`${k}.budgetBasis`, { vat: comparison.vat_mode })
              : t(`${k}.budget`)}
          </span>
          <input
            inputMode='decimal'
            maxLength={15}
            required
            className={input}
            value={budget}
            disabled={pending}
            onChange={(e) => setBudget(e.target.value)}
          />
        </label>
      </div>
      <OrderLimitPlan
        source={plan.source.order_economics}
        approved={snapshot?.order_economics}
        projectId={projectId}
        placement='yandex_rsya'
        start={start}
        end={end}
      />
      <RsyaPlanChecks
        comparison={comparison}
        k={k}
        invalidPeriod={invalidPeriod}
        invalidBudget={invalidBudget}
        goal={goal}
        plan={plan}
      />
      <button
        type='submit'
        className='self-start rounded-lg border border-line px-2 py-1 disabled:opacity-50'
        disabled={pending || !ready}
      >
        {t(`${k}.approve`)}
      </button>
      <ApprovedRsyaPlan snapshot={snapshot} k={k} budgetFormat={budgetFormat} />
    </form>
  );
}

function RsyaPlanChecks({
  comparison,
  k,
  invalidPeriod,
  invalidBudget,
  goal,
  plan,
}: {
  comparison: Schemas['RsyaPlanView']['source']['comparison'];
  k: string;
  invalidPeriod: boolean;
  invalidBudget: boolean;
  goal: Schemas['RsyaPlanView']['source']['goal'];
  plan: Schemas['RsyaPlanView'];
}) {
  const { t } = useTranslation();
  return (
    <>
      {comparison && (
        <p className='text-ink-muted'>
          {t(`${k}.comparison`, {
            coverage: comparison.coverage,
            zone: comparison.time_zone,
          })}
        </p>
      )}
      {(invalidPeriod || invalidBudget) && (
        <p role='alert' className='text-status-problem'>
          {t(`${k}.${invalidPeriod ? 'periodInvalid' : 'budgetInvalid'}`)}
        </p>
      )}
      {goal && (
        <p>
          {t(`${k}.goal`, {
            name: goal.name,
            id: goal.id,
            counter: goal.counter_id,
          })}
        </p>
      )}
      {plan.missing.length > 0 && (
        <ul className='list-disc pl-4 text-status-work'>
          {plan.missing.map((item) => (
            <li key={item}>{t(`${k}.missing.${item}`)}</li>
          ))}
        </ul>
      )}
    </>
  );
}

function ApprovedRsyaPlan({
  snapshot,
  k,
  budgetFormat,
}: {
  snapshot:
    NonNullable<Schemas['RsyaPlanView']['approved']>['snapshot'] | undefined;
  k: string;
  budgetFormat: Intl.NumberFormat | undefined;
}) {
  const { t } = useTranslation();
  return (
    <>
      {snapshot && (
        <div className='flex flex-col gap-1 border-t border-line pt-2'>
          <p className='font-medium'>
            {t(`${k}.approved`, {
              start: ddmmyyyy(snapshot.period.start),
              end: ddmmyyyy(snapshot.period.end),
              amount: budgetFormat?.format(Number(snapshot.budget)),
            })}
          </p>
          <p className='break-all'>{snapshot.landing_url}</p>
          {snapshot.comparison && (
            <p className='text-ink-muted'>
              {t(`${k}.approvedComparison`, {
                coverage: snapshot.comparison.coverage,
                zone: snapshot.comparison.time_zone,
                vat: snapshot.comparison.vat_mode,
              })}
            </p>
          )}
          <p className='text-ink-muted'>{t(`${k}.unknownForecast`)}</p>
        </div>
      )}
    </>
  );
}
