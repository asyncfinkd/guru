import type { Schemas } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

const k = 'implementation.directAdLinks.comparison';
const style = {
  matches: 'text-status-ready',
  differs: 'text-status-work',
  unknown: 'text-ink-muted',
};

export function DirectAdComparison({
  comparison,
  readFailed,
}: {
  comparison: Schemas['DirectAdComparison'];
  readFailed?: boolean;
}) {
  const { t } = useTranslation();
  const { ad_id, local_revision, observed_at, state, fields } = comparison;
  const stale = readFailed && state === 'current';
  return (
    <details className='rounded-lg border border-line'>
      <summary className='cursor-pointer px-3 py-2 font-medium'>
        {t(`${k}.summary`, { id: ad_id })}
      </summary>
      <div className='flex flex-col gap-2 border-t border-line px-3 py-2'>
        <div className='flex flex-wrap gap-x-3 gap-y-1 text-ink-muted'>
          <span>{t(`${k}.version`, { revision: local_revision })}</span>
          {observed_at && (
            <time dateTime={observed_at}>
              {t(`${k}.observedAt`, {
                date: new Date(observed_at).toLocaleString('ru-RU'),
              })}
            </time>
          )}
        </div>
        {state === 'current' && !stale ? (
          <ul className='divide-y divide-line'>
            {fields.map((field) => (
              <AdField key={field.field} row={field} />
            ))}
          </ul>
        ) : (
          <p>{t(stale ? `${k}.refreshFailed` : `${k}.state.${state}`)}</p>
        )}
      </div>
    </details>
  );
}

function AdField({ row }: { row: Schemas['DirectAdComparedField'] }) {
  const { t } = useTranslation();
  const button = row.field === 'button';
  const display = (value: string | null | undefined) => {
    if (value == null) return t(`${k}.status.unknown`);
    if (button)
      return t(`implementation.paidTools.rsya.ads.ctaOptions.${value}`, {
        defaultValue: value,
      });
    return value || t(`${k}.noParameters`);
  };
  return (
    <li className='flex flex-col gap-1 py-2'>
      <div className='flex flex-wrap justify-between gap-2 font-medium'>
        <span>{t(`${k}.field.${row.field}`)}</span>
        <span className={style[row.status]}>
          {t(`${k}.status.${row.status}`)}
        </span>
      </div>
      {(row.status === 'differs' || (button && row.local)) && (
        <dl className='grid gap-y-1 break-all sm:grid-cols-[auto_1fr] sm:gap-x-3'>
          <dt className='text-ink-muted'>{t(`${k}.local`)}</dt>
          <dd>{display(row.local)}</dd>
          <dt className='text-ink-muted'>{t(`${k}.source`)}</dt>
          <dd>{display(row.direct)}</dd>
        </dl>
      )}
      {row.reason && (
        <p className='text-ink-muted'>
          {button && row.reason === 'source_missing'
            ? t(`${k}.buttonUnavailable`)
            : t(`${k}.reason.${row.reason}`)}
        </p>
      )}
    </li>
  );
}
