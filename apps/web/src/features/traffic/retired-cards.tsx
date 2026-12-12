import { useTranslation } from 'react-i18next';

import { LazyDetails } from '../starting-point/lazy-details';
import { Pill } from './traffic-ui';

const k = 'traffic.retired';

/**
 * The company archive as the live site shows it (docs/domain/01-gates-0-2.md «Ранее сохранённые разделы»):
 * the count in the summary, two section rows with their card totals, and the ten retired section headers.
 * Static content: nothing in it is stored or editable, so every status is «Не начато».
 */
export const RETIRED_COMPANY = {
  count: 16,
  sections: [
    { key: 'technical', total: 4 },
    { key: 'search', total: 6 },
  ],
  cards: [
    'platform',
    'trust',
    'measurement',
    'visibility',
    'local',
    'paid',
    'leads',
    'handoff',
    'feedback',
    'legal',
  ],
} as const;

/** «Ранее сохранённые разделы · 16 карточек»: the read-only archive under the company blocks of Gate 2. */
export function RetiredCards({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const a = RETIRED_COMPANY;
  return (
    <LazyDetails
      storageKey={`${projectId}:traffic:retired:company`}
      className='rounded-xl border border-line bg-surface'
      bodyClassName='flex flex-col gap-2 border-t border-line px-4 py-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-5 py-4'>
          <span className='text-sm font-semibold text-ink-muted'>
            {t(`${k}.title`)}
          </span>
          <small className='text-xs text-ink-faint'>
            {t(`${k}.count`, { n: a.count })}
          </small>
        </summary>
      }
    >
      {a.sections.map((s) => (
        <div
          key={s.key}
          className='flex flex-wrap items-center justify-between gap-2 rounded-lg border border-line px-4 py-3'
        >
          <span className='flex flex-col gap-0.5'>
            <span className='text-sm font-medium'>
              {t(`${k}.sections.${s.key}`)}
            </span>
            <small className='text-xs text-ink-muted'>
              {t(`${k}.sectionProgress`, { done: 0, total: s.total })}
            </small>
          </span>
          <Pill status='not_started' />
        </div>
      ))}
      <section className='mt-3 flex flex-col gap-2'>
        <h3 className='text-sm font-semibold'>{t(`${k}.listTitle`)}</h3>
        {a.cards.map((key, i) => (
          <article
            key={key}
            className='flex flex-wrap items-center justify-between gap-2 rounded-lg border border-line px-4 py-3'
          >
            <span className='text-sm'>
              {t(`${k}.cardTitle`, { n: i + 1, title: t(`${k}.cards.${key}`) })}
            </span>
            <Pill status='not_started' />
          </article>
        ))}
      </section>
    </LazyDetails>
  );
}
