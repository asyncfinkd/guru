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
  const importKey = 'passportSources.directImport';
  const statusKey = {
    received: `${k}.received`,
    pending: 'passportSources.updating',
    incomplete: 'implementation.message.logicView.verdict.partial',
    unavailable: 'navigator.route.list.unavailable',
    not_applicable: 'startingPoint.status.not_required',
  };
  let core = `${k}.received`;
  if (job.status === 'failed' || job.imports.some((item) => item.failed)) {
    core = `${importKey}.partial`;
  } else if (job.status === 'done') {
    core = job.imports.length
      ? `${importKey}.updated`
      : 'passportSources.actions.no_statistics';
  }
  return (
    <div className='mt-3 space-y-2 border-t border-line pt-3 text-sm'>
      <p className='font-medium'>
        {t(`${k}.core`)} · {t(core)}
        {job.imports.length > 0 &&
          ` (${job.imports.filter((item) => !item.failed).length}/${job.imports.length})`}
      </p>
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
                    {t(
                      report.kind === 'goal'
                        ? 'evaluation.directGoal.conversions'
                        : 'implementation.directGallery.title',
                    )}{' '}
                    · {t(`evaluation.tools.${report.placement}.label`)} ·{' '}
                    {report.campaign_id}
                    {report.goal_id
                      ? ` · ${t('traffic.productYandex.directTracking.goal') + ' ' + report.goal_id}`
                      : ''}
                  </span>
                  <span
                    className={
                      ['incomplete', 'unavailable'].includes(report.status)
                        ? 'text-status-problem'
                        : 'text-ink-muted'
                    }
                  >
                    {t(statusKey[report.status])}
                  </span>
                </div>
                <p className='text-ink-muted'>
                  {t(
                    report.status === 'received'
                      ? `${importKey}.fullPeriod`
                      : `${k}.requestedPeriod`,
                    { from: report.from, to: report.to, through: report.to },
                  )}
                </p>
                {report.retained && (
                  <p className='text-ink-muted'>
                    {t(`${importKey}.lastStored`, { date: report.to })}
                  </p>
                )}
                {report.reason && report.reason !== 'search_only' && (
                  <p className='text-ink-muted'>
                    {t(
                      report.reason === 'goal_scope_unconfirmed'
                        ? 'passportSources.facts.scope.unknown'
                        : `${k}.reasons.${report.reason === 'missing_goal_value' || report.reason === 'missing_metric' ? 'missing_value' : report.reason}`,
                      {
                        defaultValue: actionText(
                          t,
                          report.reason === 'invalid_goal_report' ||
                            report.reason === 'invalid_gallery_report'
                            ? 'api_schema'
                            : report.reason,
                          'direct',
                        ),
                      },
                    )}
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
