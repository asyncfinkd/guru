import type {
  PlanActivityKind,
  PlanCalendarItem,
  PlanCalendarPublication,
  PlanCalendarSource,
  PlanVisualization,
} from '@guru/api-client';
import { revealMaterial } from './content-plan-reveal';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { smallBtn } from './blog-parts';
import { pressed } from './content-plan-direction';
import {
  type PlanScope,
  dayLabel,
  kp,
  kv,
  planAnchor,
  useArticleDate,
  usePlanMutations,
  weekParts,
} from './content-plan-query';
import { revealActivity, revealArticle } from './content-plan-reveal';
import { CALENDAR_ANCHOR, kc } from './marketing-calendar-query';

const field = 'rounded-lg border border-line bg-surface px-2 py-1 text-sm';
const KINDS: PlanActivityKind[] = ['owned', 'paid', 'external'];
const BANK = 'bank';

type Move = (
  source: PlanCalendarSource,
  id: string,
  date: string | null,
) => void;

/**
 * «Недельный календарь идей» (legacy `g4SmmWeekCalendarHtmlV322` with the company promotion calendar): the week
 * controls, the kind filter, «Банк идей» and the seven days. Activities move by their «День активности» select, «В
 * банк» or drag and drop; articles by the select.
 */
export function WeekCalendar({
  scope,
  viz,
  onWeek,
  onShowAll,
}: {
  scope: PlanScope;
  viz: PlanVisualization;
  onWeek: (week: string | undefined) => void;
  onShowAll: () => void;
}) {
  const { t } = useTranslation();
  // «Тип активности» is a view filter (legacy keeps it in memory).
  const [filter, setFilter] = useState<PlanActivityKind | ''>('');
  const { date } = usePlanMutations(scope);
  const articleDate = useArticleDate(scope.projectId);
  // Activities drag only within their own plan's calendar.
  const drag = `application/x-guru-activity-${planAnchor(scope)}`;
  const { week } = viz;
  const publicationCount = viz.days
    .flatMap((day) => day.publications ?? [])
    .filter((publication) => publication.status !== 'cancelled').length;
  const label = (start: string, end: string) => {
    const parts = weekParts(start, end);
    return t(`${kv}.${parts.key}`, parts);
  };
  const move: Move = (source, id, value) => {
    if (source === 'activity')
      date.mutate({ activity: id, scheduled_date: value });
    else if (source === 'article')
      articleDate.mutate({ article: id, scheduled_date: value });
  };
  const columns = [
    {
      key: BANK,
      title: t(`${kv}.bank`),
      sub: t(`${kv}.bankSub`),
      items: viz.bank,
      publications: [],
      preparedAds: [],
    },
    ...viz.days.map((d, i) => ({
      key: d.date,
      title: t(`${kv}.weekdays.${i}`),
      sub: dayLabel(d.date),
      items: d.items,
      publications: d.publications ?? [],
      preparedAds: d.prepared_ads ?? [],
    })),
  ];
  return (
    <section className='flex flex-col gap-3'>
      <div className='flex flex-wrap items-end justify-between gap-3'>
        <div className='flex flex-col'>
          <h5 className='font-semibold'>{t(`${kv}.calendar`)}</h5>
          <p className='text-ink-muted'>
            {t(`${kv}.weekMeta`, { week: label(week.start, week.end) })}
          </p>
          <p className='text-ink-muted'>
            {t(`${kv}.weeklyPublications`, { count: publicationCount })}
          </p>
          {week.coverage && (
            <p className='text-ink-muted'>
              {t(`${kv}.coverage`, {
                covered: week.coverage.covered,
                total: week.coverage.total,
              })}
            </p>
          )}
        </div>
        <div className='flex flex-wrap items-center gap-2'>
          <label className='flex items-center gap-2'>
            {t(`${kv}.week`)}
            {week.options ? (
              <select
                className={field}
                value={week.start}
                onChange={(e) => onWeek(e.target.value)}
              >
                {week.options.map((o) => (
                  <option key={o.start} value={o.start}>
                    {label(o.start, o.end)}
                  </option>
                ))}
              </select>
            ) : (
              <input
                type='date'
                className={field}
                value={week.start}
                onChange={(e) => e.target.value && onWeek(e.target.value)}
              />
            )}
          </label>
          <button
            type='button'
            className={smallBtn}
            aria-label={t(`${kv}.prevWeek`)}
            onClick={() => onWeek(week.previous)}
          >
            ←
          </button>
          <button
            type='button'
            className={smallBtn}
            onClick={() => onWeek(undefined)}
          >
            {t(`${kv}.today`)}
          </button>
          <button
            type='button'
            className={smallBtn}
            aria-label={t(`${kv}.nextWeek`)}
            onClick={() => onWeek(week.next)}
          >
            →
          </button>
        </div>
      </div>
      <div
        className='flex flex-wrap gap-2'
        role='group'
        aria-label={t(`${kv}.filterGroup`)}
      >
        {(['', ...KINDS] as const).map((kind) => (
          <button
            key={kind || 'all'}
            type='button'
            className={pressed}
            aria-pressed={filter === kind}
            onClick={() => setFilter(kind)}
          >
            {kind ? t(`${kp}.kinds.${kind}`) : t(`${kv}.filterAll`)}
          </button>
        ))}
      </div>
      <div className='grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-4'>
        {columns.map((col) => (
          <Day
            key={col.key}
            bank={col.key === BANK}
            target={col.key === BANK ? null : col.key}
            title={col.title}
            sub={col.sub}
            items={col.items}
            publications={col.publications}
            preparedAds={col.preparedAds}
            filter={filter}
            drag={drag}
            move={move}
            onShowAll={onShowAll}
          />
        ))}
      </div>
    </section>
  );
}

function Day({
  bank,
  target,
  title,
  sub,
  items,
  publications,
  preparedAds,
  filter,
  drag,
  move,
  onShowAll,
}: {
  bank: boolean;
  target: string | null;
  title: string;
  sub: string;
  items: PlanCalendarItem[];
  publications: PlanCalendarPublication[];
  preparedAds: PlanCalendarPublication[];
  filter: PlanActivityKind | '';
  drag: string;
  move: Move;
  onShowAll: () => void;
}) {
  const { t } = useTranslation();
  const [over, setOver] = useState(false);
  const shown = items.filter((i) => !filter || i.kind === filter);
  const shownPublications = !filter || filter === 'owned' ? publications : [];
  const shownAds = !filter || filter === 'paid' ? preparedAds : [];
  const total = shown.length + shownPublications.length + shownAds.length;
  const count = total
    ? t(`${kv}.ideasCount`, { count: total })
    : t(`${kv}.${bank ? 'bankEmpty' : 'noActivities'}`);
  return (
    <section
      className={`flex min-h-32 flex-col gap-2 rounded-lg border p-3 ${over ? 'border-brand bg-brand-soft' : 'border-line'}`}
      aria-label={`${title} · ${sub}`}
      onDragOver={(e) => {
        if (!e.dataTransfer.types.includes(drag)) return;
        e.preventDefault();
        e.dataTransfer.dropEffect = 'move';
        setOver(true);
      }}
      onDragLeave={() => setOver(false)}
      onDrop={(e) => {
        setOver(false);
        const id = e.dataTransfer.getData(drag);
        const item = items.find((i) => i.id === id);
        if (!id || (item && item.date === target)) return;
        e.preventDefault();
        move('activity', id, target);
      }}
    >
      <header className='flex items-start justify-between gap-2'>
        <div className='flex flex-col'>
          <strong>{title}</strong>
          <span className='text-xs text-ink-muted'>{sub}</span>
        </div>
        <small className='text-ink-muted'>{count}</small>
      </header>
      {shown.map((item) => (
        <Card
          key={item.id}
          item={item}
          inBank={bank}
          drag={drag}
          move={move}
          onShowAll={onShowAll}
        />
      ))}
      {shownPublications.map((publication) => (
        <PublicationCard key={publication.id} publication={publication} />
      ))}
      {shownAds.map((ad) => (
        <PublicationCard key={ad.id} publication={ad} />
      ))}
      {!total && <p className='text-xs text-ink-muted'>{t(`${kv}.empty`)}</p>}
    </section>
  );
}

function PublicationCard({
  publication,
}: {
  publication: PlanCalendarPublication;
}) {
  const { t } = useTranslation();
  return (
    <article className='flex flex-col gap-1 rounded-lg border border-line bg-surface p-2 text-xs'>
      <strong className='text-sm'>{publication.title}</strong>
      <span className='text-ink-muted'>
        {publication.format || t(`${kv}.publicationFormatUnknown`)}
      </span>
      <span>{t(`${kc}.status.${publication.status}`)}</span>
      {!publication.row && !publication.creative_material && (
        <small className='text-ink-muted'>
          {t(`${kv}.publicationUnmapped`)}
        </small>
      )}
      {publication.creative_material ? (
        <button
          type='button'
          className='text-brand underline text-left'
          onClick={() => revealMaterial(publication.id)}
        >
          {t('implementation.message.creative.openMaterial')}
        </button>
      ) : (
        <a className='text-brand underline' href={`#${CALENDAR_ANCHOR}`}>
          {t(`${kv}.publicationSource`)}
        </a>
      )}
    </article>
  );
}

function Card({
  item,
  inBank,
  drag,
  move,
  onShowAll,
}: {
  item: PlanCalendarItem;
  inBank: boolean;
  drag: string;
  move: Move;
  onShowAll: () => void;
}) {
  const { t } = useTranslation();
  const activity = item.source === 'activity';
  const title = activity
    ? t(`${kp}.ideaTitle`, { n: item.number })
    : item.title || t(`${kv}.untitled`);
  const meta = [
    t(`${kp}.kinds.${item.kind}`),
    t(`${kp}.rows.${item.row}.label`),
    inBank && item.date,
  ]
    .filter(Boolean)
    .join(' · ');
  return (
    <article
      className='flex flex-col gap-2 rounded-lg border border-line bg-surface p-2 text-xs'
      draggable={activity}
      onDragStart={(e) => {
        e.dataTransfer.setData(drag, item.id);
        e.dataTransfer.effectAllowed = 'move';
      }}
    >
      <div className='flex flex-col'>
        <strong className='text-sm'>{title}</strong>
        <small className='text-ink-muted'>{meta}</small>
      </div>
      <div className='flex flex-wrap items-center gap-1'>
        <button
          type='button'
          className={smallBtn}
          onClick={() =>
            activity
              ? revealActivity(item.id, onShowAll)
              : revealArticle(item.id)
          }
        >
          {t(`${kv}.open`)}
        </button>
        <select
          className={field}
          aria-label={t(`${kv}.dayLabel`)}
          value={item.date ?? ''}
          onChange={(e) => move(item.source, item.id, e.target.value || null)}
        >
          <option value=''>{t(`${kv}.bank`)}</option>
          {item.options.map((o) => (
            <option key={o.date} value={o.date}>
              {o.outside ? t(`${kv}.outside`, { date: o.date }) : o.date}
            </option>
          ))}
        </select>
        {activity && item.date && (
          <button
            type='button'
            className={smallBtn}
            onClick={() => move(item.source, item.id, null)}
          >
            {t(`${kv}.toBank`)}
          </button>
        )}
      </div>
    </article>
  );
}
