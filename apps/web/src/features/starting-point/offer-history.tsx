import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import type { OfferVersion, OfferWording } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { history } from '../analytics/audience-view';

/** The clock-with-arrow icon of legacy «История оффера» / «История: <CTA>». */
export function HistoryIcon() {
  return (
    <svg
      viewBox='0 0 24 24'
      width='16'
      height='16'
      fill='none'
      stroke='currentColor'
      strokeWidth='1.7'
      strokeLinecap='round'
      strokeLinejoin='round'
      aria-hidden='true'
    >
      <path d='M3 12a9 9 0 1 0 2.6-6.4' />
      <path d='M3 4v4h4' />
      <path d='M12 7v5l3 2' />
    </svg>
  );
}

/**
 * Version history of a company offer's unified wording or one CTA, newest first
 * (docs/domain/01-gates-0-2.md «Целевая аудитория · Компания» → «Approving the offer and CTAs»; also shown in
 * «Стратегическая основа · Компания»). Renders nothing without versions or a legacy value.
 */
export function OfferHistory({
  versions,
  wording,
  label,
  legacyValue = '',
}: {
  versions: OfferVersion[];
  wording: OfferWording;
  label: string;
  legacyValue?: string;
}) {
  const { t } = useTranslation();
  const k = 'analytics.audience.history';
  const entries = history(versions, wording);
  if (!entries.length && !legacyValue) return null;
  const isOffer = wording === 'unified';
  const empty = isOffer ? t(`${k}.emptyOffer`) : t(`${k}.emptyCta`);
  return (
    <section
      className='flex flex-col gap-2 rounded-lg border border-line bg-surface p-2 text-xs'
      aria-label={isOffer ? t(`${k}.offer`) : t(`${k}.cta`, { label })}
    >
      <ol className='flex flex-col gap-2'>
        {withListKeys(entries).map(({ item: v, key }) => {
          const date = new Date(v.approved_at);
          const need = [
            ['jtbd', v.jtbd],
            ['problem', v.problem],
            ['criteria', v.criteria],
            ['objections', v.objections],
          ].filter(([, x]) => x?.trim());
          const lenses = [
            ['rational', v.rational],
            ['irrational', v.irrational],
            ['social', v.social],
          ].filter(([, x]) => x?.trim());
          return (
            <li
              key={key}
              className='flex flex-col gap-0.5 border-t border-line pt-2 first:border-t-0 first:pt-0'
            >
              <div className='flex items-center justify-between gap-2'>
                <strong>
                  {v.current ? t(`${k}.current`) : t(`${k}.previous`)}
                </strong>
                <time className='text-ink-muted'>
                  {Number.isNaN(date.valueOf())
                    ? t(`${k}.noDate`)
                    : date.toLocaleString('ru-RU')}
                </time>
              </div>
              <p className='whitespace-pre-line'>{v.value || empty}</p>
              {v.before !== undefined && (
                <small className='text-ink-muted'>
                  {t(`${k}.before`, { value: v.before || empty })}
                </small>
              )}
              <small className='text-ink-muted'>
                {v.reason ||
                  (v.origin === 'gate0' ? t(`${k}.gate0`) : t(`${k}.noReason`))}
              </small>
              {isOffer && need.length > 0 && (
                <Evidence
                  title={t(`${k}.need`)}
                  rows={need.map(([f, x]) => [
                    t(`analytics.audience.fields.${f}`),
                    x!,
                  ])}
                />
              )}
              {isOffer && lenses.length > 0 && (
                <Evidence
                  title={t(`${k}.benefits`)}
                  rows={lenses.map(([f, x]) => [
                    t(`analytics.audience.fields.${f}`),
                    x!,
                  ])}
                />
              )}
            </li>
          );
        })}
      </ol>
      {legacyValue && (
        <p className='text-ink-muted'>
          {t(`${k}.legacy`)}
          <br />
          {legacyValue}
        </p>
      )}
    </section>
  );
}

function Evidence({ title, rows }: { title: string; rows: string[][] }) {
  return (
    <RememberedDetails preference='offer-history:Evidence'>
      <summary className='cursor-pointer text-ink-muted'>{title}</summary>
      <dl className='mt-1 grid grid-cols-[7rem_1fr] gap-x-2 gap-y-0.5'>
        {rows.map(([label, value]) => (
          <div key={label} className='contents'>
            <dt className='text-ink-muted'>{label}</dt>
            <dd className='whitespace-pre-line'>{value}</dd>
          </div>
        ))}
      </dl>
    </RememberedDetails>
  );
}
