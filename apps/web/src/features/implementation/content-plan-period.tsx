import type { ContentPlan, PlanPeriodUnit } from '@guru/api-client';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { kp, periodParts, type usePlanMutations } from './content-plan-query';

const UNITS: PlanPeriodUnit[] = ['week', 'month', 'quarter', 'year'];
const field = 'rounded-lg border border-line bg-surface px-2 py-1 text-sm';

type Draft = { count: string; unit: PlanPeriodUnit };

export function ContentPlanPeriod({
  period,
  save,
  disabled,
}: {
  period: ContentPlan['period'];
  save: ReturnType<typeof usePlanMutations>['period']['mutate'];
  disabled: boolean;
}) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState<Draft | null>(null);
  const pending = useRef<{
    timer: ReturnType<typeof setTimeout>;
    commit: () => void;
  } | null>(null);
  const count = draft?.count ?? String(period.count);
  const unit = draft?.unit ?? period.unit;
  const parts = periodParts(period.start, period.end);

  // Flush the old scope's draft when navigating away before the timer fires.
  useEffect(
    () => () => {
      const queued = pending.current;
      if (queued) {
        clearTimeout(queued.timer);
        queued.commit();
      }
    },
    [],
  );

  const change = (next: Draft) => {
    setDraft(next);
    clearTimeout(pending.current?.timer);
    pending.current = null;

    const count = Number(next.count);
    if (!next.count.trim() || !Number.isInteger(count)) return;

    const commit = () => {
      pending.current = null;
      save(
        { count, unit: next.unit },
        {
          onSuccess: () =>
            setDraft((current) => (current === next ? null : current)),
        },
      );
    };
    pending.current = { timer: setTimeout(commit, 400), commit };
  };

  return (
    <div className='flex flex-wrap items-end justify-between gap-4'>
      <div className='flex flex-col'>
        <strong>{t(`${kp}.period`)}</strong>
        <small className='text-ink-muted'>
          {t(`${kp}.${parts.same ? 'periodLabelSame' : 'periodLabel'}`, parts)}
        </small>
      </div>
      <div className='flex flex-wrap gap-3'>
        <label className='flex flex-col gap-1'>
          <span className='text-xs text-ink-muted'>{t(`${kp}.count`)}</span>
          <input
            className={`${field} w-24`}
            type='number'
            min={1}
            max={999}
            step={1}
            disabled={disabled}
            value={count}
            onChange={(e) => change({ count: e.target.value, unit })}
          />
        </label>
        <label className='flex flex-col gap-1'>
          <span className='text-xs text-ink-muted'>{t(`${kp}.unit`)}</span>
          <select
            className={field}
            disabled={disabled}
            value={unit}
            onChange={(e) =>
              change({ count, unit: e.target.value as PlanPeriodUnit })
            }
          >
            {UNITS.map((u) => (
              <option key={u} value={u}>
                {t(`${kp}.units.${u}`)}
              </option>
            ))}
          </select>
        </label>
      </div>
    </div>
  );
}
