import type { Schemas } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { Disclosure } from '../../components/disclosure';
import { useOpenTarget } from '../navigator/use-open-target';
import { reportFactHash, webmasterQueryHash } from './active-tool';
import { fmt, fmtDate, fmtDateTime } from './import-api';

const k = 'evaluation.webmasterLanding';

export function WebmasterLandingFacts({
  pages,
  projectId,
}: {
  projectId: string;
  pages: Schemas['EvalWebmasterLanding'][];
}) {
  return (
    <div className='flex flex-col gap-2'>
      {pages.map((page) => (
        <WebmasterPage key={page.key} page={page} projectId={projectId} />
      ))}
    </div>
  );
}

function WebmasterPage({
  page,
  projectId,
}: {
  page: Schemas['EvalWebmasterLanding'];
  projectId: string;
}) {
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
      {page.query_period && (
        <WebmasterQueries page={page} projectId={projectId} />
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

function WebmasterQueries({
  page,
  projectId,
}: {
  page: Schemas['EvalWebmasterLanding'];
  projectId: string;
}) {
  const { t } = useTranslation();
  const period = page.query_period;
  if (!period) return null;
  const q = `${k}.queries`;
  const productId = page.key.startsWith('product:')
    ? page.key.slice(8)
    : undefined;

  return (
    <Disclosure preference={`evaluation:webmaster:queries:${page.key}`}>
      <summary className='cursor-pointer underline underline-offset-2'>
        {t(`${q}.title`)}
      </summary>
      <p className='mt-2 text-ink-muted'>
        {t(`${q}.period`, {
          start: fmtDate(period.start),
          end: fmtDate(period.end),
        })}
      </p>
      {page.queries.length === 0 && <p>{t(`${q}.empty`)}</p>}
      <WebmasterQueryRows
        pageKey={page.key}
        rows={page.queries}
        projectId={projectId}
        productId={productId}
      />
      {page.query_exports.map(({ region, queries }) => (
        <div key={region} className='mt-3'>
          <h6 className='font-semibold'>{t(`${q}.fileRegion`, { region })}</h6>
          <WebmasterQueryRows
            rows={queries}
            projectId={projectId}
            productId={productId}
          />
        </div>
      ))}
      <p className='mt-2 text-ink-muted'>{t(`${q}.fallback`)}</p>
    </Disclosure>
  );
}

function WebmasterQueryRows({
  pageKey,
  rows,
  projectId,
  productId,
}: {
  pageKey?: string;
  rows: Schemas['WebmasterQueryResult'][];
  projectId: string;
  productId: string | undefined;
}) {
  const { t } = useTranslation();
  const open = useOpenTarget(projectId);
  const q = `${k}.queries`;
  if (!rows.length) return null;
  return (
    <ul className='mt-2 flex flex-col gap-3'>
      {rows.map((row) => {
        const target = row.target;
        return (
          <li
            key={row.key}
            id={
              pageKey
                ? webmasterQueryHash(productId, pageKey, row.key)
                : undefined
            }
            className='flex flex-col gap-1 border-t border-line pt-2'
          >
            <div className='flex flex-wrap items-baseline gap-2'>
              <strong>{row.phrase}</strong>
              <span>{t(`${q}.status.${row.status}`)}</span>
              {target && (
                <button
                  type='button'
                  className='text-accent underline'
                  onClick={() =>
                    void open({
                      page: { gate: 'analytics' },
                      selector: `#${CSS.escape(`semantics:${target.semantic_page}:${target.semantic_key}`)}`,
                      parent: productId
                        ? target.semantic_page.startsWith('service:')
                          ? '#service-page-block'
                          : '#product-card-block'
                        : '#site-audit',
                      productId,
                    })
                  }
                >
                  {t(`${q}.gate1`)}
                </button>
              )}
            </div>
            {target?.wordstat_frequency && (
              <span className='text-ink-muted'>
                {t(`${q}.wordstat`, { frequency: target.wordstat_frequency })}
              </span>
            )}
            {target?.relevance && (
              <span className='text-ink-muted'>
                {t('analytics.comparison.relevance.label')}{' '}
                {t(`analytics.comparison.relevance.${target.relevance}`)}
              </span>
            )}
            {target?.not_relevant && <span>{t(`${q}.excluded`)}</span>}
            {row.coverage && row.coverage !== 'complete' && (
              <span className='text-ink-muted'>
                {t(`${q}.coverage.${row.coverage}`)}
              </span>
            )}
            {row.urls.map((url) => (
              <WebmasterQueryUrl key={url.url} row={url} />
            ))}
          </li>
        );
      })}
    </ul>
  );
}

function WebmasterQueryUrl({
  row,
}: {
  row: Schemas['WebmasterQueryUrlResult'];
}) {
  const { t } = useTranslation();
  const q = `${k}.queries`;
  const change = row.change;
  return (
    <div className='rounded-md border border-line p-2 tabular-nums'>
      <a
        className='wrap-anywhere text-accent underline'
        href={row.url}
        target='_blank'
        rel='noreferrer'
      >
        {row.url}
      </a>
      <WebmasterQueryPeriod result={row.current} />
      {row.previous && <WebmasterQueryPeriod result={row.previous} />}
      {change && (
        <p>
          {t(`${q}.change`, {
            impressions: fmt(String(change.impressions), 0),
            clicks: fmt(String(change.clicks), 0),
            ctr:
              change.ctr_points == null ? '—' : fmt(String(change.ctr_points)),
            position:
              change.position == null ? '—' : fmt(String(change.position)),
          })}
        </p>
      )}
    </div>
  );
}

function WebmasterQueryPeriod({
  result,
}: {
  result: Schemas['WebmasterQueryPeriod'];
}) {
  const { t } = useTranslation();
  const { period, totals } = result;
  return (
    <p>
      {t(`${k}.queries.metrics`, {
        start: fmtDate(period.start),
        end: fmtDate(period.end),
        impressions: fmt(String(totals.impressions), 0),
        clicks: fmt(String(totals.clicks), 0),
        ctr: totals.ctr == null ? '—' : `${fmt(String(totals.ctr))}%`,
        position: totals.position == null ? '—' : fmt(String(totals.position)),
      })}
      {!result.complete &&
        ` · ${t(`${k}.queries.partialDays`, { days: result.covered_days })}`}
    </p>
  );
}
