import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { Card } from '../../components/ui';
import {
  aladdinQuery,
  type ForecastScope,
  forecastQuery,
  funnelQuery,
} from './scope';
import { linkCls, TargetLink } from './target-link';
import { forecastSources } from './targets';

const k = 'forecasting';

/** «Прогноз и факт» (docs/domain/02-gates-3-5.md «Прогноз и факт»): saved forecasts with their outcome. Its sources
 * (the snapshot of a confirmed recommendation with a measured value, Gate 6 report forecasts, the Gate 3 approved
 * plan) need measurements or blocks that are not ported, so the history is empty as on live without data. */
export function ForecastHistory() {
  const { t } = useTranslation();
  return (
    <Card id='history-panel' className='flex flex-col gap-3 p-6'>
      <h2 className='text-lg font-semibold'>{t(`${k}.history.title`)}</h2>
      <p className='text-sm text-ink-muted'>{t(`${k}.history.empty`)}</p>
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
