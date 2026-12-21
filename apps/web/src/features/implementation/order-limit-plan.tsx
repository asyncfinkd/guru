import { type Schemas } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { LeadEconomicLimits } from '../evaluation/lead-economic-limits';
import { money } from '../analytics/unit-economics-view';

function comparableOrderPlan(
  source?: Schemas['OrderEconomicSource'] | null,
  start?: string | null,
  end?: string | null,
) {
  const cost =
    source?.goal_metric === 'sales' &&
    start === source.goal_start &&
    end === source.goal_end &&
    source.goal_cost != null
      ? Number(source.goal_cost)
      : null;
  const gap =
    cost != null && source?.goal_cpa_difference != null
      ? Number(source.goal_cpa_difference)
      : null;
  return { cost, gap };
}

export function OrderLimitPlan({
  source,
  approved,
  start,
  end,
  projectId,
  placement,
}: {
  source?: Schemas['OrderEconomicSource'] | null;
  approved?: Schemas['OrderEconomicSource'] | null;
  projectId?: string;
  placement?: 'yandex_search' | 'yandex_rsya';
  start?: string | null;
  end?: string | null;
}) {
  const { t } = useTranslation();
  const k = 'analytics.unitEconomics.order';
  const limit = source?.limits.allowed_cpa;
  const { cost, gap } = comparableOrderPlan(source, start, end);
  return (
    <div className='rounded-lg border border-line p-2 text-xs'>
      <p>
        {t(`${k}.allowed_cpa`)} ·{' '}
        {money(limit) ?? t('analytics.unitEconomics.notSet')}
      </p>
      {source && (
        <p className='text-ink-muted'>
          {t(`${k}.version`, { version: source.model_version })}
        </p>
      )}
      {approved && (
        <p className='text-ink-muted'>
          {t(`${k}.approved_version`, {
            version: approved.model_version,
            value: money(approved.limits.allowed_cpa) ?? '—',
          })}
        </p>
      )}
      {gap != null && (
        <p className={gap > 0 ? 'text-status-problem' : 'text-ink-muted'}>
          {t(`${k}.plan_gap`, { cost: money(cost), gap: money(gap) })}
        </p>
      )}
      {projectId && source?.goal_metric === 'leads' && (
        <LeadEconomicLimits
          projectId={projectId}
          productId={source.product_id}
          placement={placement}
        />
      )}
      {gap == null && (
        <p className='text-ink-muted'>{t(`${k}.plan_unknown`)}</p>
      )}
    </div>
  );
}
