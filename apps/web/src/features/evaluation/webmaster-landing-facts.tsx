import type { Schemas } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { Disclosure } from '../../components/disclosure';
import { reportFactHash } from './active-tool';
import { fmt, fmtDate, fmtDateTime } from './import-api';

const k = 'evaluation.webmasterLanding';

export function WebmasterLandingFacts({
  pages,
}: {
  pages: Schemas['EvalWebmasterLanding'][];
}) {
  return (
    <div className='flex flex-col gap-2'>
      {pages.map((page) => (
        <WebmasterPage key={page.key} page={page} />
      ))}
    </div>
  );
}

function WebmasterPage({ page }: { page: Schemas['EvalWebmasterLanding'] }) {
  const { t } = useTranslation();
  const totals = page.totals;

  return (
    <section
      id={reportFactHash(
        'yandex_organic',
        page.key.startsWith('product:') ? page.key.slice(8) : null,
        page.key,
      )}
      className='flex flex-col gap-2 rounded-lg border border-line p-3 text-xs'
    >
      <div className='flex flex-wrap items-baseline gap-2'>
        <h5 className='font-semibold'>{page.name}</h5>
        <a
          className='wrap-anywhere text-accent underline'
          href={page.url}
          target='_blank'
          rel='noreferrer'
        >
          {page.url}
        </a>
      </div>
      <p className='text-ink-muted'>{t(`${k}.source`, { id: page.host_id })}</p>
      <p className='text-ink-muted'>
        {t(`${k}.coverage`, {
          start: fmtDate(page.start),
          end: fmtDate(page.end),
          covered: page.days.length,
          expected: page.expected_days,
        })}
      </p>
      {page.days.length < page.expected_days && (
        <p className='text-ink-muted'>{t(`${k}.incomplete`)}</p>
      )}
      {page.checked_at && (
        <p className='text-ink-muted'>
          {t(`${k}.checkedAt`, { date: fmtDateTime(page.checked_at) })}
        </p>
      )}
      {totals && (
        <>
          <dl className='grid grid-cols-2 gap-3 tabular-nums sm:grid-cols-4'>
            <div>
              <dt>{t(`${k}.impressions`)}</dt>
              <dd className='font-medium'>
                {fmt(String(totals.impressions), 0)}
              </dd>
            </div>
            <div>
              <dt>{t(`${k}.clicks`)}</dt>
              <dd className='font-medium'>{fmt(String(totals.clicks), 0)}</dd>
            </div>
            <div>
              <dt>{t(`${k}.ctr`)}</dt>
              <dd className='font-medium'>
                {totals.ctr == null ? '—' : `${fmt(String(totals.ctr))}%`}
              </dd>
            </div>
            <div>
              <dt>{t(`${k}.position`)}</dt>
              <dd className='font-medium'>
                {totals.position == null ? '—' : fmt(String(totals.position))}
              </dd>
            </div>
          </dl>
          <WebmasterDailyResults page={page} />
        </>
      )}
    </section>
  );
}

function WebmasterDailyResults({
  page,
}: {
  page: Schemas['EvalWebmasterLanding'];
}) {
  const { t } = useTranslation();
  return (
    <Disclosure preference={`evaluation:webmaster:${page.key}`}>
      <summary className='cursor-pointer underline underline-offset-2'>
        {t(`${k}.days`)}
      </summary>
      <div className='overflow-x-auto'>
        <table className='mt-2 w-full text-left tabular-nums'>
          <thead>
            <tr className='border-b border-line'>
              {['date', 'impressions', 'clicks', 'ctr', 'position'].map(
                (column) => (
                  <th
                    scope='col'
                    className='px-1 py-1 font-medium'
                    key={column}
                  >
                    {t(`${k}.${column}`)}
                  </th>
                ),
              )}
            </tr>
          </thead>
          <tbody>
            {page.days.map((day) => (
              <tr key={day.date} className='border-b border-line last:border-0'>
                <td className='px-1 py-1'>{fmtDate(day.date)}</td>
                <td className='px-1 py-1'>{fmt(String(day.impressions), 0)}</td>
                <td className='px-1 py-1'>{fmt(String(day.clicks), 0)}</td>
                <td className='px-1 py-1'>
                  {day.ctr == null ? '—' : `${fmt(String(day.ctr))}%`}
                </td>
                <td className='px-1 py-1'>
                  {day.position == null ? '—' : fmt(String(day.position))}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </Disclosure>
  );
}
