import type { ProductTrafficReadiness } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

type Check = NonNullable<ProductTrafficReadiness['yandex']['direct_utm_check']>;

const k = 'traffic.productYandex.utm';

export function ProductUtmControl({
  url,
  check,
  pending,
  disabled,
  onCheck,
  company = false,
}: {
  url: string;
  check?: Check | null;
  pending: boolean;
  disabled: boolean;
  onCheck: () => void;
  company?: boolean;
}) {
  const { t } = useTranslation();
  if (!url) return null;
  const current = check?.product_url === url ? check : null;
  return (
    <div className='flex flex-col items-start gap-1 text-xs'>
      <button
        type='button'
        className='rounded-lg border border-line px-3 py-1.5 disabled:opacity-50'
        disabled={disabled || pending}
        onClick={onCheck}
      >
        {t(`${k}.${pending ? 'checking' : current ? 'retry' : 'check'}`)}
      </button>
      {current && <UtmEvidence check={current} company={company} />}
    </div>
  );
}

export function UtmEvidence({
  check,
  company = false,
}: {
  check: Check;
  company?: boolean;
}) {
  const { t, i18n } = useTranslation();
  return (
    <div aria-live='polite' className='space-y-1'>
      <p>
        <strong>{t(`${k}.status.${check.result}`)}</strong>{' '}
        <span className='text-ink-muted'>
          {t('traffic.productYandex.checked', {
            date: new Date(check.checked_at).toLocaleString(i18n.language),
          })}
        </span>
      </p>
      <dl className='grid gap-x-3 gap-y-1 sm:grid-cols-[auto_1fr]'>
        <dt className='text-ink-muted'>{t(`${k}.finalUrl`)}</dt>
        <dd className='wrap-anywhere'>
          {check.final_url || t(`${k}.unavailable`)}
        </dd>
        <dt className='text-ink-muted'>HTTP</dt>
        <dd>{check.http_status ?? t(`${k}.unavailable`)}</dd>
        <dt className='text-ink-muted'>UTM</dt>
        <dd>
          {t(
            `${k}.tags.${check.utm_preserved == null ? 'unknown' : check.utm_preserved ? 'kept' : 'changed'}`,
          )}
        </dd>
      </dl>
      {(check.issues.length > 0 || check.error) && (
        <ul className='list-disc pl-5'>
          {check.issues.map((issue) => (
            <li key={issue}>{t(`${k}.issue.${issue}`)}</li>
          ))}
          {check.error && (
            <li>
              {t(
                company
                  ? `traffic.companyPageTraffic.utmError.${check.error}`
                  : `${k}.error.${check.error}`,
                {
                  defaultValue: t(`${k}.error.${check.error}`, {
                    defaultValue: t(`traffic.webmaster.issue.${check.error}`, {
                      defaultValue: t(`${k}.unknownError`),
                    }),
                  }),
                },
              )}
            </li>
          )}
        </ul>
      )}
    </div>
  );
}
