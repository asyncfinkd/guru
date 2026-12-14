import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { Alert, Card, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { fmtDateTime } from '../evaluation/import-api';
import { CampaignSnapshot } from './campaign-forecast-lock';
import {
  aladdinQuery,
  campaignForecastQuery,
  type ForecastScope,
  forecastQuery,
  funnelQuery,
} from './scope';
import { linkCls, TargetLink } from './target-link';
import { forecastSources } from './targets';

const k = 'forecasting';

export function ForecastHistory({ scope }: { scope: ForecastScope }) {
  const { t } = useTranslation();
  const query = useQuery(campaignForecastQuery(scope));
  return (
    <Card id='history-panel' className='flex flex-col gap-3 p-6'>
      <h2 className='text-lg font-semibold'>{t(`${k}.history.title`)}</h2>
      {query.isPending && <Skeleton className='h-12' />}
      {query.isError && (
        <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
      )}
      {query.data?.locks.length === 0 && (
        <p className='text-sm text-ink-muted'>{t(`${k}.history.empty`)}</p>
      )}
      {query.data?.locks.map((row) => (
        <article
          id={`campaign-forecast-${row.id}`}
          className='flex flex-col gap-2 rounded-lg border border-line p-3'
          key={row.id}
        >
          <p className='text-xs text-ink-muted'>
            {t(`${k}.campaignLock.savedAt`, {
              date: fmtDateTime(row.locked_at),
            })}
          </p>
          <CampaignSnapshot snapshot={row.snapshot} scope={scope} />
        </article>
      ))}
    </Card>
  );
}

/** «Источники» (docs/domain/02-gates-3-5.md «Источники»): the methodology links, then every source the page links
 * to, once each, with its gate. */
export function ForecastSources({ scope }: { scope: ForecastScope }) {
  const { t } = useTranslation();
  const forecast = useQuery(forecastQuery(scope));
  const funnel = useQuery(funnelQuery(scope));
  const aladdin = useQuery(aladdinQuery(scope));
  const rows = forecastSources(
    !!scope.product,
    forecast.data?.timing.planned ?? false,
    funnel.data?.stages ?? [],
    aladdin.data,
  );
  return (
    <Card id='sources-panel' className='flex flex-col gap-3 p-6'>
      <h2 className='text-lg font-semibold'>{t(`${k}.sources.title`)}</h2>
      <p className='flex flex-wrap gap-x-3 text-sm'>
        <a
          className={linkCls}
          href={t(`${k}.sources.aladdinUrl`)}
          target='_blank'
          rel='noopener noreferrer'
        >
          {t(`${k}.sources.aladdin`)}
        </a>
        <span aria-hidden='true'>·</span>
        <a
          className={linkCls}
          href={t(`${k}.sources.yandexUrl`)}
          target='_blank'
          rel='noopener noreferrer'
        >
          {t(`${k}.sources.yandex`)}
        </a>
      </p>
      <ul className='flex flex-col gap-1 text-sm'>
        {rows.map((row) => (
          <li key={JSON.stringify(row.target)} className='flex flex-wrap gap-2'>
            <TargetLink
              projectId={scope.projectId}
              target={row.target}
              label={t(`${k}.${row.label}`)}
            />
            <span className='text-ink-muted'>
              {row.gate === null
                ? t(`${k}.inputs.passportLink`)
                : t('gates.number', { n: row.gate })}
            </span>
          </li>
        ))}
      </ul>
      <p className='text-xs text-ink-muted'>{t(`${k}.sources.model`)}</p>
    </Card>
  );
}
