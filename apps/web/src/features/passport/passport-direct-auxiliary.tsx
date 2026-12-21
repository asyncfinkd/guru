import type { DirectImportStatus } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { actionText } from './passport-sources-model';

export function DirectAuxiliaryStatus({
  status,
}: {
  status?: DirectImportStatus;
}) {
  const { t } = useTranslation();
  const job = status?.job;
  if (!job?.main_reports_ready) return null;
  const k = 'passportSources.directImport.auxiliary';
  const reports = job.auxiliary ?? [];
  let core = 'coreReady';
  if (job.status === 'failed' || job.imports.some((item) => item.failed)) {
    core = 'coreIncomplete';
  } else if (job.status === 'done') {
    core = job.imports.length ? 'coreReceived' : 'coreEmpty';
  }
  return (
    <div className='mt-3 space-y-2 border-t border-line pt-3 text-sm'>
      <p className='font-medium'>{t(`${k}.${core}`)}</p>
      {reports.length > 0 && (
        <details
          open={reports.some((report) =>
            ['incomplete', 'unavailable', 'pending'].includes(report.status),
          )}
        >
          <summary className='cursor-pointer text-ink-muted'>
            {t(`${k}.title`)}
          </summary>
          <ul className='mt-2 space-y-2'>
            {reports.map((report) => (
              <li
                key={`${report.kind}:${report.campaign_id}:${report.placement}:${report.goal_id ?? ''}`}
                className='rounded-md border border-line px-3 py-2'
              >
                <div className='flex flex-wrap justify-between gap-2'>
                  <span>
                    {t(`${k}.${report.kind}`)} · {t(`${k}.${report.placement}`)}{' '}
                    · {report.campaign_id}
                    {report.goal_id
                      ? ` · ${t(`${k}.goalId`, { id: report.goal_id })}`
                      : ''}
                  </span>
                  <span
                    className={
                      ['incomplete', 'unavailable'].includes(report.status)
                        ? 'text-status-problem'
                        : 'text-ink-muted'
                    }
                  >
                    {t(`${k}.status.${report.status}`)}
                  </span>
                </div>
                <p className='text-ink-muted'>
                  {t(
                    `${k}.${report.status === 'received' ? 'receivedPeriod' : 'requestedPeriod'}`,
                    { from: report.from, to: report.to },
                  )}
                </p>
                {report.retained && (
                  <p className='text-ink-muted'>{t(`${k}.retained`)}</p>
                )}
                {report.reason && (
                  <p className='text-ink-muted'>
                    {t(`${k}.reasons.${report.reason}`, {
                      defaultValue: actionText(t, report.reason, 'direct'),
                    })}
                  </p>
                )}
              </li>
            ))}
          </ul>
        </details>
      )}
    </div>
  );
}
