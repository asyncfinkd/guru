import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import { reportFactHash } from './active-tool';
import { businessQuery } from './business-api';
import { fmt } from './import-api';

/** A lead cost limit is meaningful only with its original placement and completed cohort. */
export function LeadEconomicLimits({
  projectId,
  productId,
  placement,
  campaignId,
}: {
  projectId: string;
  productId: string;
  placement?: 'yandex_search' | 'yandex_rsya';
  campaignId?: string;
}) {
  const { t } = useTranslation();
  const query = useQuery(businessQuery(projectId, productId));
  const rows = (query.data ?? []).filter(
    ({ context, economics }) =>
      economics &&
      context.product_id === productId &&
      (!placement || context.target.placement === placement) &&
      (!campaignId || context.target.campaign_id === campaignId),
  );
  return (
    <div className='space-y-2 text-xs'>
      <h4 className='font-medium'>
        {t('analytics.unitEconomics.order.allowed_cpl')}
      </h4>
      {rows.length === 0 && (
        <p className='text-ink-muted'>
          {t('analytics.unitEconomics.order.cohort_unknown')}
        </p>
      )}
      {rows.map(({ context: c, economics: e }) => (
        <p
          key={`${c.target.report_id}:${c.target.campaign_id}:${c.target.placement}:${c.target.page_key}`}
          className='text-ink-muted'
        >
          <a
            className='text-brand underline-offset-2 hover:underline'
            href={`/projects/${projectId}/gates/evaluation#${reportFactHash(c.target.placement, productId, 'finance')}`}
          >
            {t(`evaluation.tools.${c.target.placement}.label`)} · {c.campaign}
          </a>{' '}
          · {c.period_start} — {c.period_end} ·{' '}
          {e?.allowed_cpl == null ? '—' : `${fmt(e.allowed_cpl)} ${c.currency}`}{' '}
          · {e && t('analytics.unitEconomics.order.cohort', e.conversion)}
          {e?.goal_cpl_difference != null && (
            <span
              className={
                Number(e.goal_cpl_difference) > 0
                  ? 'text-status-problem'
                  : 'text-ink-muted'
              }
            >
              {' '}
              ·{' '}
              {t('analytics.unitEconomics.order.cpl_plan_gap', {
                gap: fmt(e.goal_cpl_difference),
              })}
            </span>
          )}
        </p>
      ))}
    </div>
  );
}
