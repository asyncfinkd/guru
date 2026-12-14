import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { errorMessage } from '../../lib/api';
import {
  type DirectLaunchScope,
  directLaunchStatusQuery,
} from './direct-launch-status-model';

const k = 'implementation.directLaunchStatus';
export function DirectLaunchStatus({
  scope,
  pageKey,
  pageUrl,
}: {
  scope: DirectLaunchScope;
  pageKey?: string;
  pageUrl?: string;
}) {
  const { t } = useTranslation();
  const query = useQuery(directLaunchStatusQuery(scope, pageKey, pageUrl));
  return (
    <div className='flex flex-col gap-2 rounded-lg border border-line p-3 text-xs'>
      <h5 className='font-medium'>{t(`${k}.title`)}</h5>
      {query.isPending && <p>{t(`${k}.loading`)}</p>}
      {query.isError && (
        <p className='text-status-problem'>
          {errorMessage(query.error, t('errors.generic'))}
        </p>
      )}
      {query.data?.status === 'available' ? (
        <ul className='flex flex-col gap-2'>
          {query.data.campaigns.map((campaign) => (
            <li key={campaign.id} className='flex flex-col gap-1'>
              <span>
                {t(`${k}.campaign`, { id: campaign.id })}
                {campaign.name && ` · ${campaign.name}`}
                {' · '}
                {t(`${k}.state.${campaign.state}`)}
              </span>
              <span className='text-ink-muted'>
                {campaign.checked_at
                  ? t(`${k}.checked`, {
                      date: new Date(campaign.checked_at).toLocaleString(
                        'ru-RU',
                      ),
                    })
                  : t(`${k}.unchecked`)}
                {campaign.stale && ` ${t(`${k}.stale`)}`}
              </span>
              <span className='text-ink-muted'>
                {campaign.impressions
                  ? t(`${k}.impressions`, campaign.impressions)
                  : t(`${k}.impressionsUnknown`)}
              </span>
            </li>
          ))}
        </ul>
      ) : (
        query.data && <p>{t(`${k}.reason.${query.data.status}`)}</p>
      )}
      <Link
        to='/projects/$projectId/passport'
        params={{ projectId: scope.projectId }}
        className='self-start text-accent underline'
      >
        {t(`${k}.passport`)}
      </Link>
    </div>
  );
}
