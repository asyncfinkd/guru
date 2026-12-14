import type { Schemas } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { reportFactHash } from './active-tool';
import { fmt, fmtDate, fmtDateTime } from './import-api';

const k = 'evaluation.metrikaLanding';

export function MetrikaLandingFacts({
  pages,
}: {
  pages: Schemas['EvalMetrikaLanding'][];
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-col gap-2'>
      {pages.map(({ key, name, url, fact, issue }) => (
        <section
          key={key}
          id={reportFactHash(
            'yandex_metrika',
            key.startsWith('product:') ? key.slice(8) : null,
            key,
          )}
          className='flex flex-col gap-2 rounded-lg border border-line p-3 text-xs'
        >
          <div className='flex flex-wrap items-baseline gap-2'>
            <h5 className='font-semibold'>{name}</h5>
            <a
              className='wrap-anywhere text-accent underline'
              href={url}
              target='_blank'
              rel='noreferrer'
            >
              {url}
            </a>
          </div>
          {issue && (
            <p role='status' className='text-status-work'>
              {t(`${k}.issue.${issue.issue}`, {
                start: fmtDate(issue.start),
                end: fmtDate(issue.end),
              })}
            </p>
          )}
          {fact ? (
            <>
              <div className='flex flex-wrap gap-x-3 gap-y-1 text-ink-muted'>
                <span>{t(`${k}.source`, { id: fact.counter_id })}</span>
                <span>
                  {t(`${k}.period`, {
                    start: fmtDate(fact.start),
                    end: fmtDate(fact.end),
                  })}
                </span>
                <span>
                  {t(`${k}.checkedAt`, { date: fmtDateTime(fact.checked_at) })}
                </span>
              </div>
              <dl className='grid gap-y-1 sm:grid-cols-[auto_1fr] sm:gap-x-3'>
                <dt>{t(`${k}.visits`)}</dt>
                <dd className='font-medium tabular-nums'>
                  {fmt(String(fact.visits), 0)}
                </dd>
                <dt>{t(`${k}.visitors`)}</dt>
                <dd className='font-medium tabular-nums'>
                  {fmt(String(fact.visitors), 0)}
                </dd>
                <dt>{t(`${k}.targetVisits`)}</dt>
                <dd>
                  {fact.target_visits == null || !fact.goal_id ? (
                    t(`${k}.goalUnknown`)
                  ) : (
                    <>
                      <span className='font-medium tabular-nums'>
                        {fmt(String(fact.target_visits), 0)}
                      </span>
                      {' · '}
                      {t(`${k}.goal`, { id: fact.goal_id })}
                    </>
                  )}
                </dd>
              </dl>
            </>
          ) : (
            !issue && <p className='text-ink-muted'>{t(`${k}.empty`)}</p>
          )}
        </section>
      ))}
    </div>
  );
}
