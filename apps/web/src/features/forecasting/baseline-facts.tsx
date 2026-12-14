import type { Schemas } from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { fmt, fmtDate } from '../evaluation/import-api';
import { ReportPageFacts } from '../reports/report-page-facts';

const k = 'forecasting.baselineFacts';

export function BaselineFacts({
  projectId,
  baseline,
}: {
  projectId: string;
  baseline?: Schemas['ForecastBaseline'] | null;
}) {
  const { t } = useTranslation();
  const needsCampaign = baseline?.status === 'paid_scope_unconfirmed';
  return (
    <section className='flex flex-col gap-3'>
      <h3 className='text-sm font-semibold'>{t(`${k}.title`)}</h3>
      {baseline ? (
        <>
          <p className='text-sm text-ink-muted'>
            {fmtDate(baseline.period.start)} — {fmtDate(baseline.period.end)}
          </p>
          {baseline.cpl != null ? (
            <p className='text-sm font-medium'>
              {t(`${k}.cpl`, { value: fmt(baseline.cpl) })}
            </p>
          ) : (
            <p className='text-sm text-ink-muted'>
              {t(`${k}.status.${baseline.status}`)}
            </p>
          )}
          {baseline.facts.length > 0 && (
            <ReportPageFacts
              projectId={projectId}
              facts={baseline.facts}
              showPrevious={false}
            />
          )}
          {(needsCampaign || baseline.facts.length === 0) && (
            <Link
              to='/projects/$projectId/gates/$gateSlug'
              params={{
                projectId,
                gateSlug: needsCampaign ? 'implementation' : 'evaluation',
              }}
              className='self-start text-sm font-medium text-brand underline underline-offset-2'
            >
              {t(`${k}.${needsCampaign ? 'plan' : 'source'}`)}
            </Link>
          )}
        </>
      ) : (
        <p className='text-sm text-ink-muted'>{t(`${k}.periodMissing`)}</p>
      )}
    </section>
  );
}
