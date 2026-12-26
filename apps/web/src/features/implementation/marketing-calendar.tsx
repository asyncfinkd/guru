import type {
  CalendarCard,
  CalendarRange,
  CalendarScope,
  MarketingCalendar,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { type FormEvent, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import {
  Alert,
  Button,
  Card,
  SelectField,
  Skeleton,
  TextField,
} from '../../components/ui';
import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { errorMessage } from '../../lib/api';
import { smallBtn } from './blog-parts';
import {
  CalendarCardView,
  EventForm,
  type Feedback,
} from './marketing-calendar-cards';
import {
  calendarErrorMessage,
  newDraft,
} from './marketing-calendar-cards-model';
import {
  formatLongDay,
  formatMonth,
  monthCells,
} from './marketing-calendar-format';
import {
  CALENDAR_ANCHOR,
  type CalendarViewState,
  calendarQuery,
  kc,
  useCalendarMutations,
  useCalendarView,
} from './marketing-calendar-query';

const SCOPES: CalendarScope[] = ['all', 'company', 'product', 'tool'];
const RANGES: CalendarRange[] = ['day', 'week', 'month', 'quarter'];
const MINTRUD = 'https://mintrud.gov.ru/labour/relationship/351';
const linkCls = 'text-brand underline-offset-2 hover:underline';

const cardKey = (c: CalendarCard) =>
  `${c.event?.id ?? c.template?.key}:${c.date ?? ''}`;

function revealCalendarHeading(target: HTMLHeadingElement) {
  const hash = `#${CALENDAR_ANCHOR}`;
  if (window.location.hash !== hash) return;
  const inputEvents = ['pointerdown', 'wheel', 'touchstart', 'keydown'];
  const observer = new ResizeObserver(() => {
    if (window.location.hash !== hash || document.activeElement !== target)
      return;
    const { top } = target.getBoundingClientRect();
    if (top < 0 || top >= window.innerHeight)
      target.scrollIntoView({ block: 'start' });
  });
  const timer = window.setTimeout(() => {
    if (window.location.hash !== hash || !target.isConnected) return;
    target.scrollIntoView({ block: 'start' });
    target.focus({ preventScroll: true });
    // The blocks above can expand after the initial scroll.
    const layout = target.closest('main');
    if (layout) observer.observe(layout);
  }, 300);
  const stop = () => {
    window.clearTimeout(timer);
    observer.disconnect();
    for (const event of inputEvents) window.removeEventListener(event, stop);
  };
  for (const event of inputEvents) window.addEventListener(event, stop);
  return stop;
}

/**
 * «Маркетинговый календарь событий» (docs/domain/03-calendar-reports-tools.md «Маркетинговый календарь событий»): the
 * quarter grid, the selected day with its form, «План периода» and the due lists, at the bottom of Gate 3.
 */
export function MarketingCalendarBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const [view, change] = useCalendarView(projectId);
  const query = useQuery(calendarQuery(projectId, view));
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (heading.current) return revealCalendarHeading(heading.current);
  }, []);
  return (
    <Card className='px-6 py-6'>
      <section className='flex flex-col gap-5 text-sm' data-calendar-embedded>
        <h2
          id={CALENDAR_ANCHOR}
          ref={heading}
          tabIndex={-1}
          className='text-lg font-semibold outline-none'
        >
          {t(`${kc}.title`)}
        </h2>
        {query.isPending && <Skeleton className='h-64' />}
        {query.error && (
          <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
        )}
        {query.data && (
          <CalendarBody
            projectId={projectId}
            data={query.data}
            view={view}
            change={change}
          />
        )}
      </section>
    </Card>
  );
}

function CalendarBody({
  projectId,
  data,
  view: state,
  change,
}: {
  projectId: string;
  data: MarketingCalendar;
  view: CalendarViewState;
  change: (patch: Partial<CalendarViewState>) => void;
}) {
  const { t } = useTranslation();
  const { view } = data;
  const [feedback, setFeedback] = useState('');
  const choose = (date: string) =>
    change({ date: date === view.today ? undefined : date });
  const summary =
    (view.next
      ? t(`${kc}.next`, { date: view.next.date, title: view.next.title })
      : '') + t(`${kc}.overdue`, { count: view.overdue_count });
  return (
    <>
      <section className='flex flex-col gap-1'>
        <h3 className='text-base font-semibold'>
          {t(`${kc}.quarter`, {
            n: view.quarter.number,
            year: view.quarter.year,
          })}
        </h3>
        <p>
          {t(`${kc}.now`, {
            date: view.today,
            time: data.time,
            zone: data.zone,
          })}
        </p>
        <p>{summary}</p>
      </section>
      <div className='flex flex-wrap gap-4' aria-label={t(`${kc}.area`)}>
        <SelectField
          label={t(`${kc}.scope.label`)}
          value={view.scope}
          onChange={(e) => change({ scope: e.target.value as CalendarScope })}
        >
          {SCOPES.map((s) => (
            <option key={s} value={s}>
              {t(`${kc}.scope.${s}`)}
            </option>
          ))}
        </SelectField>
        {view.scope === 'product' && data.products.length > 0 && (
          <SelectField
            label={t(`${kc}.product`)}
            value={view.product ?? ''}
            onChange={(e) => change({ product: e.target.value })}
          >
            {data.products.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </SelectField>
        )}
      </div>
      <QuarterGrid
        data={data}
        onChoose={choose}
        onToday={() => change({ date: undefined })}
      />
      <section className='flex flex-col gap-4' aria-label={t(`${kc}.current`)}>
        <h3 className='text-base font-semibold'>{t(`${kc}.current`)}</h3>
        <SelectField
          label={t(`${kc}.range.label`)}
          className='max-w-xs'
          value={state.range}
          onChange={(e) => change({ range: e.target.value as CalendarRange })}
        >
          {RANGES.map((r) => (
            <option key={r} value={r}>
              {t(`${kc}.range.${r}`)}
            </option>
          ))}
        </SelectField>
        <DayPanel
          projectId={projectId}
          data={data}
          feedback={feedback}
          onFeedback={setFeedback}
          onChoose={choose}
        />
        <section
          className='flex flex-col gap-2'
          id='calendar-recommendations'
          aria-label={t(`${kc}.recommendationsLabel`)}
        >
          <h4 className='font-semibold'>{t(`${kc}.recommendations`)}</h4>
          <p>{t(`${kc}.recommendationsEmpty`)}</p>
        </section>
        <section className='flex flex-col gap-2'>
          <h4 className='font-semibold'>{t(`${kc}.period`)}</h4>
          <p className='text-ink-muted'>
            {t(`${kc}.periodMeta`, {
              from: view.period_from,
              to: view.period_to,
              count: view.period_count,
            })}
          </p>
          {view.period.length ? (
            view.period.map((c) => (
              <CalendarCardView
                key={cardKey(c)}
                projectId={projectId}
                data={data}
                card={c}
                onFeedback={setFeedback}
              />
            ))
          ) : (
            <p>
              {t(
                `${kc}.${view.period_count ? 'periodAllShown' : 'periodEmpty'}`,
              )}
            </p>
          )}
        </section>
      </section>
      <Settings
        projectId={projectId}
        data={data}
        onChoose={choose}
        onTool={(tool) => change({ tool })}
      />
      {view.overdue_count > 0 && (
        <Disclosure
          title={t(`${kc}.overdueTitle`)}
          hint={String(view.overdue_count)}
        >
          {view.overdue.map((d) => (
            <p
              key={`${d.event}:${d.date}`}
              className='flex flex-wrap items-center gap-2'
            >
              {t(`${kc}.overdueLine`, { date: d.date, title: d.title })}
              <button
                type='button'
                className={smallBtn}
                onClick={() => choose(d.date)}
              >
                {t(`${kc}.go`)}
              </button>
            </p>
          ))}
        </Disclosure>
      )}
      {view.undated.length > 0 && (
        <Disclosure
          title={t(`${kc}.undatedTitle`)}
          hint={String(view.undated.length)}
        >
          {view.undated.map((c) => (
            <CalendarCardView
              key={cardKey(c)}
              projectId={projectId}
              data={data}
              card={c}
              onFeedback={setFeedback}
            />
          ))}
        </Disclosure>
      )}
    </>
  );
}

function Disclosure({
  title,
  hint,
  children,
}: {
  title: string;
  hint: string;
  children: React.ReactNode;
}) {
  return (
    <RememberedDetails
      preference='marketing-calendar:Disclosure'
      className='rounded-xl border border-line bg-surface'
    >
      <summary className='flex cursor-pointer flex-col px-4 py-3'>
        <strong>{title}</strong>
        <span className='text-xs text-ink-muted'>{hint}</span>
      </summary>
      <div className='flex flex-col gap-2 border-t border-line px-4 py-3'>
        {children}
      </div>
    </RememberedDetails>
  );
}

/** ‹ «Сегодня» ›, the three months with their marks, the legend. */
function QuarterGrid({
  data,
  onChoose,
  onToday,
}: {
  data: MarketingCalendar;
  onChoose: (date: string) => void;
  onToday: () => void;
}) {
  const { t } = useTranslation();
  const { view } = data;
  const marks = new Map(view.marks.map((m) => [m.date, m]));
  const weekdays = t(`${kc}.weekdays`).split(' ');
  return (
    <section
      className='flex flex-col gap-3'
      aria-label={t(`${kc}.quarterGrid`)}
    >
      <div className='flex gap-2'>
        <Button
          variant='secondary'
          aria-label={t(`${kc}.back`)}
          disabled={!view.quarter_back}
          onClick={() => view.quarter_back && onChoose(view.quarter_back)}
        >
          ‹
        </Button>
        <Button variant='secondary' onClick={onToday}>
          {t(`${kc}.today`)}
        </Button>
        <Button
          variant='secondary'
          aria-label={t(`${kc}.forward`)}
          disabled={!view.quarter_forward}
          onClick={() => view.quarter_forward && onChoose(view.quarter_forward)}
        >
          ›
        </Button>
      </div>
      <div className='grid gap-4 md:grid-cols-3'>
        {view.quarter.months.map((first) => (
          <div key={first}>
            <p className='mb-1 font-medium'>{formatMonth(first)}</p>
            <div className='grid grid-cols-7 gap-1 text-center text-xs'>
              {weekdays.map((w) => (
                <span key={w} className='text-ink-muted'>
                  {w}
                </span>
              ))}
              {monthCells(first).map((day, i) => {
                if (!day) return <span key={`blank-${i}`} />;
                const m = marks.get(day);
                const kinds = [
                  m?.event && t(`${kc}.marks.event`),
                  m?.prep && t(`${kc}.marks.prep`),
                  m?.holiday && t(`${kc}.marks.holiday`),
                ].filter(Boolean);
                const selected = day === view.date;
                return (
                  <button
                    key={day}
                    type='button'
                    aria-label={[formatLongDay(day), ...kinds].join(' · ')}
                    aria-pressed={selected}
                    aria-current={day === view.today ? 'date' : undefined}
                    onClick={() => onChoose(day)}
                    className={`flex h-9 flex-col items-center justify-center rounded-md border ${
                      selected
                        ? 'border-brand bg-brand/10'
                        : 'border-transparent hover:bg-canvas'
                    } ${day === view.today ? 'font-semibold' : ''}`}
                  >
                    <span>{Number(day.slice(8))}</span>
                    <span className='flex h-1.5 gap-0.5' aria-hidden>
                      {m?.event && (
                        <i className='h-1.5 w-1.5 rounded-full bg-brand' />
                      )}
                      {m?.prep && (
                        <i className='h-1.5 w-1.5 rounded-full bg-status-work' />
                      )}
                      {m?.holiday && (
                        <i className='h-1.5 w-1.5 rounded-full bg-status-problem' />
                      )}
                    </span>
                  </button>
                );
              })}
            </div>
          </div>
        ))}
      </div>
      <div className='flex flex-wrap gap-4 text-xs text-ink-muted'>
        {(
          [
            ['event', 'bg-brand'],
            ['prep', 'bg-status-work'],
            ['rule', 'bg-status-ready'],
            ['ai', 'bg-ink-muted'],
            ['holiday', 'bg-status-problem'],
          ] as const
        ).map(([kind, color]) => (
          <span key={kind} className='flex items-center gap-1'>
            <i aria-hidden className={`h-2 w-2 rounded-full ${color}`} />
            {t(`${kc}.legend.${kind}`)}
          </span>
        ))}
      </div>
      <p className='text-ink-muted'>{t(`${kc}.legendNote`)}</p>
    </section>
  );
}

/** «События …»: the selected day's entries, its preparations and «Добавить действие». */
function DayPanel({
  projectId,
  data,
  feedback,
  onFeedback,
  onChoose,
}: {
  projectId: string;
  data: MarketingCalendar;
  feedback: string;
  onFeedback: Feedback;
  onChoose: (date: string) => void;
}) {
  const { t } = useTranslation();
  const { view } = data;
  const names = new Map(data.products.map((p) => [p.id, p.name]));
  const addRef = useRef<HTMLDetailsElement>(null);
  const titleRef = useRef<HTMLInputElement>(null);
  // A new draft whenever the day, the scope's product or «Добавить публикацию» asks for one.
  const [publication, setPublication] = useState(0);
  const owner =
    view.scope === 'product' ? (view.product ?? undefined) : undefined;
  const scopeName = owner ? (names.get(owner) ?? '') : t(`${kc}.company`);
  const empty =
    !view.day_holiday &&
    view.day.length === 0 &&
    view.day_preparations.length === 0;
  const addPublication = () => {
    setPublication((n) => n + 1);
    if (addRef.current) addRef.current.open = true;
    window.setTimeout(() => titleRef.current?.focus(), 0);
  };
  return (
    <section
      className='flex flex-col gap-3'
      aria-labelledby='calendar-day-title'
    >
      <h4 id='calendar-day-title' className='font-semibold' aria-live='polite'>
        {t(`${kc}.dayTitle`, { date: view.date })}
      </h4>
      <div className='flex flex-wrap items-center gap-2'>
        <Button variant='secondary' disabled>
          {t(`${kc}.ai`)}
        </Button>
        <span className='text-ink-muted'>{scopeName}</span>
      </div>
      <p className='text-ink-muted'>{t(`${kc}.aiLimit.${view.ai_limit}`)}</p>
      <p role='status'>{feedback}</p>
      {view.day_holiday && (
        <p>
          {t(`${kc}.holiday`, {
            title: t(`${kc}.holidays.${view.day_holiday}`),
          })}
          <a
            className={linkCls}
            href={MINTRUD}
            target='_blank'
            rel='noopener noreferrer'
          >
            {t(`${kc}.holidaySource`)}
          </a>
        </p>
      )}
      {view.day.map((c) => (
        <CalendarCardView
          key={cardKey(c)}
          projectId={projectId}
          data={data}
          card={c}
          open
          onFeedback={onFeedback}
        />
      ))}
      {view.day_preparations.map((p) => (
        <p
          key={`${p.event ?? p.template}:${p.owner ?? ''}`}
          className='flex flex-wrap items-center gap-2'
        >
          <span>
            {t(`${kc}.dayPreparation`, {
              title: p.template
                ? t(`${kc}.templates.${p.template}.name`)
                : p.title,
            })}
            {p.owner ? ` · ${names.get(p.owner) ?? ''}` : ''}
            {' · '}
            {p.event_date
              ? t(`${kc}.dayPreparationEvent`, { date: p.event_date })
              : t(`${kc}.dayPreparationUndated`)}
          </span>
          {p.event_date && (
            <button
              type='button'
              className={smallBtn}
              onClick={() => onChoose(p.event_date as string)}
            >
              {t(`${kc}.openEvent`)}
            </button>
          )}
        </p>
      ))}
      {empty && <p>{t(`${kc}.dayEmpty`)}</p>}
      <div>
        <Button variant='secondary' onClick={addPublication}>
          {t(`${kc}.addPublication`)}
        </Button>
      </div>
      <RememberedDetails
        preference='marketing-calendar:DayPanel'
        ref={addRef}
        className='rounded-xl border border-line bg-surface'
      >
        <summary className='flex cursor-pointer flex-col px-4 py-3'>
          <strong>{t(`${kc}.add`)}</strong>
          <span className='text-xs text-ink-muted'>{t(`${kc}.addHint`)}</span>
        </summary>
        <div className='border-t border-line px-4 py-3'>
          <EventForm
            key={`${view.date}:${owner ?? ''}:${publication}`}
            projectId={projectId}
            data={data}
            initial={newDraft(
              view.date,
              owner,
              publication ? 'content' : 'internal',
            )}
            titleRef={titleRef}
            onFeedback={onFeedback}
          />
        </div>
      </RememberedDetails>
    </section>
  );
}

/** «Дополнительные настройки»: «Платформа», «Выбранная дата», «Примечание о периоде». */
function Settings({
  projectId,
  data,
  onChoose,
  onTool,
}: {
  projectId: string;
  data: MarketingCalendar;
  onChoose: (date: string) => void;
  onTool: (tool: string | undefined) => void;
}) {
  const { t } = useTranslation();
  const { note } = useCalendarMutations(projectId);
  const [periodDraft, setPeriod] = useState<string>();
  const period = periodDraft ?? data.note;
  const [message, setMessage] = useState('');
  const { view } = data;
  const submit = (e: FormEvent) => {
    e.preventDefault();
    note.mutate(period, {
      onSuccess: () => {
        setPeriod((draft) => (draft === period ? undefined : draft));
        setMessage(t(`${kc}.messages.saved`));
      },
      onError: (err) => setMessage(calendarErrorMessage(err, t)),
    });
  };
  return (
    <Disclosure title={t(`${kc}.settings`)} hint={t(`${kc}.settingsHint`)}>
      <SelectField
        label={t(`${kc}.platform`)}
        value={view.tool ?? ''}
        onChange={(e) => onTool(e.target.value || undefined)}
      >
        <option value=''>{t(`${kc}.allPlatforms`)}</option>
        {view.tool_options.map((tool) => (
          <option key={tool} value={tool}>
            {t(`${kc}.tools.${tool}`)}
          </option>
        ))}
      </SelectField>
      <TextField
        label={t(`${kc}.selectedDate`)}
        type='date'
        min='1901-01-01'
        max='2099-12-31'
        value={view.date}
        onChange={(e) => e.target.value && onChoose(e.target.value)}
      />
      <form className='flex flex-col gap-2' onSubmit={submit}>
        <TextField
          label={t(`${kc}.periodNote`)}
          maxLength={500}
          value={period}
          onChange={(e) => setPeriod(e.target.value)}
        />
        <div className='flex items-center gap-2'>
          <Button type='submit' variant='secondary' disabled={note.isPending}>
            {t(`${kc}.saveNote`)}
          </Button>
          <span role='status' className='text-ink-muted'>
            {message}
          </span>
        </div>
      </form>
      <div className='flex flex-wrap gap-4'>
        <Link
          to='/projects/$projectId/passport'
          params={{ projectId }}
          className={linkCls}
        >
          {t(`${kc}.passportLink`)}
        </Link>
        <Link
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId, gateSlug: 'starting-point' }}
          className={linkCls}
        >
          {t(`${kc}.strategyLink`)}
        </Link>
      </div>
    </Disclosure>
  );
}
