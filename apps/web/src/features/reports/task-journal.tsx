import {
  useDetailsActivation,
  useRememberedDisclosure,
} from '../../components/disclosure';
import type {
  JournalSection,
  JournalSectionView,
  JournalTask,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { type DragEvent, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Button, Skeleton, useAutoGrow } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { useOpenSections } from './journal-open';
import {
  downloadJournalCsv,
  journalQuery,
  useAddTask,
  useJournalChange,
} from './journal-query';
import { openPrintable, printableTable } from './print';
import { taskAnchor } from './task-journal-model';

const k = 'reports.journal';

/** The DOM id of a section (`<details>`) and of a row: the sidebar steps open them. */
const sectionAnchor = (section: string) => `journal-section-${section}`;

const cellCls =
  'rounded-lg border border-line bg-surface px-3 text-sm text-ink placeholder:text-ink-faint focus:border-brand focus:outline-none';

/**
 * «Все задачи проекта» (docs/domain/03-calendar-reports-tools.md «Task journal»): «+ Добавить задачу»,
 * «N задач · готово X%», PDF / CSV and the four sections «Новые / Регулярные задачи / В работе / Готово · Компания».
 */
export function TaskJournal({
  projectId,
  gateLabel,
}: {
  projectId: string;
  gateLabel: string;
}) {
  const { t } = useTranslation();
  const query = useQuery(journalQuery(projectId));
  const [open, setOpen] = useOpenSections(projectId);
  const add = useAddTask(projectId);
  const [focus, setFocus] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const data = query.data;

  const addTask = (section: JournalSection) =>
    add.mutate(
      { section, task: '' },
      {
        onSuccess: (created) => {
          setOpen(section, true);
          setFocus(created.id);
        },
      },
    );

  const printPdf = () => {
    if (!data) return;
    const html = printableTable(
      t(`${k}.pdf.title`, { gate: gateLabel }),
      t(`${k}.pdf.heading`, { gate: gateLabel }),
      [
        t(`${k}.columns.title`),
        t(`${k}.columns.date`),
        t(`${k}.columns.status`),
        t(`${k}.columns.result`),
      ],
      data.export.map((r) => [
        r.task,
        r.date,
        t(`${k}.exportStatus.${r.status}`),
        r.result,
      ]),
    );
    setProblem(openPrintable(html) ? null : t(`${k}.popupBlocked`));
  };
  const csv = () => {
    setProblem(null);
    downloadJournalCsv(projectId).catch((e: unknown) =>
      setProblem(errorMessage(e, t('errors.generic'))),
    );
  };

  return (
    <div className='flex flex-col gap-3'>
      <h3 className='text-base font-semibold'>{t(`${k}.title`)}</h3>
      <div className='flex flex-wrap items-center gap-3'>
        <Button
          onClick={() => addTask('new')}
          disabled={!data || add.isPending}
        >
          {t(`${k}.add`)}
        </Button>
        {data && (
          <span className='text-sm text-ink-muted'>
            {t(`${k}.total`, {
              count: data.stats.total,
              percent: data.stats.percent,
            })}
          </span>
        )}
        <span className='flex-1' />
        <Button variant='secondary' onClick={printPdf} disabled={!data}>
          {t(`${k}.pdf.button`)}
        </Button>
        <Button variant='secondary' onClick={csv} disabled={!data}>
          {t(`${k}.csv`)}
        </Button>
      </div>
      {problem && <Alert>{problem}</Alert>}
      {add.isError && (
        <Alert>{errorMessage(add.error, t('errors.generic'))}</Alert>
      )}
      {query.isError && (
        <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
      )}
      {query.isPending && <Skeleton className='h-40' />}
      {data && (
        <div className='flex flex-col gap-2'>
          {data.sections.map((s) => (
            <Section
              key={s.section}
              projectId={projectId}
              view={s}
              open={open.has(s.section)}
              onOpen={(v) => setOpen(s.section, v)}
              onAddRegular={() => addTask('regular')}
              adding={add.isPending}
              focus={focus}
              onFocused={() => setFocus(null)}
            />
          ))}
        </div>
      )}
    </div>
  );
}

function Section({
  projectId,
  view,
  open,
  onOpen,
  onAddRegular,
  adding,
  focus,
  onFocused,
}: {
  projectId: string;
  view: JournalSectionView;
  open: boolean;
  onOpen: (open: boolean) => void;
  onAddRegular: () => void;
  adding: boolean;
  focus: string | null;
  onFocused: () => void;
}) {
  const { t } = useTranslation();
  const change = useJournalChange(projectId);
  const [dragged, setDragged] = useState<string | null>(null);
  const [drop, setDrop] = useState<{ id: string; after: boolean } | null>(null);
  const [details, manual] = useDetailsActivation();
  const [temporary, setTemporary] = useState<boolean>();
  const visible = temporary ?? open;
  const s = view.section;
  const count = view.tasks.length;

  const over = (e: DragEvent<HTMLLIElement>, id: string) => {
    if (!dragged || dragged === id) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    const box = e.currentTarget.getBoundingClientRect();
    setDrop({ id, after: e.clientY > box.top + box.height / 2 });
  };
  const dropped = (e: DragEvent<HTMLLIElement>) => {
    e.preventDefault();
    if (dragged && drop)
      change.mutate({
        kind: 'position',
        taskId: dragged,
        target: drop.id,
        after: drop.after,
      });
    setDragged(null);
    setDrop(null);
  };

  return (
    <details
      id={sectionAnchor(s)}
      open={visible}
      ref={details}
      onToggle={(event) => {
        if (event.target !== event.currentTarget) return;
        const next = event.currentTarget.open;
        if (manual.current === next) {
          setTemporary(undefined);
          onOpen(next);
        } else if (next !== visible) {
          setTemporary(next);
        }
        manual.current = undefined;
      }}
      className='rounded-xl border border-line bg-surface'
    >
      <summary className='flex cursor-pointer flex-wrap items-start justify-between gap-3 px-5 py-4'>
        <span className='flex flex-col gap-0.5'>
          <b className='text-sm font-semibold'>
            {t(`${k}.sections.${s}.title`)}
          </b>
          <em className='text-xs text-ink-muted not-italic'>
            {t(`${k}.sections.${s}.hint`)}
          </em>
        </span>
        <span className='text-xs text-ink-muted'>
          {t(visible ? `${k}.close` : `${k}.open`, { count })}
        </span>
      </summary>
      {visible && (
        <div className='flex flex-col gap-3 border-t border-line px-5 py-4'>
          {change.isError && (
            <Alert>{errorMessage(change.error, t('errors.generic'))}</Alert>
          )}
          {count === 0 ? (
            <p className='text-sm text-ink-muted'>
              {t(`${k}.empty`, { section: t(`${k}.sections.${s}.name`) })}
            </p>
          ) : (
            <div>
              <div
                aria-hidden='true'
                className='hidden grid-cols-[2rem_minmax(0,1fr)_10rem_9rem_auto_2rem] gap-2 px-1 pb-1 text-xs text-ink-faint md:grid'
              >
                <span />
                <span>{t(`${k}.columns.title`)}</span>
                <span>{t(`${k}.columns.date`)}</span>
                <span>{t(`${k}.columns.status`)}</span>
                <span />
                <span />
              </div>
              <ul className='flex flex-col gap-2'>
                {view.tasks.map((task) => (
                  <li
                    key={task.id}
                    id={taskAnchor(task.id)}
                    onDragOver={(e) => over(e, task.id)}
                    onDragLeave={() =>
                      setDrop((d) => (d?.id === task.id ? null : d))
                    }
                    onDrop={dropped}
                    className={`rounded-lg ${dragged === task.id ? 'opacity-50' : ''} ${
                      drop?.id === task.id
                        ? drop.after
                          ? 'shadow-[0_2px_0_0_var(--color-brand)]'
                          : 'shadow-[0_-2px_0_0_var(--color-brand)]'
                        : ''
                    }`}
                  >
                    <TaskRow
                      projectId={projectId}
                      task={task}
                      focus={focus === task.id}
                      onFocused={onFocused}
                      onDragStart={() => setDragged(task.id)}
                      onDragEnd={() => {
                        setDragged(null);
                        setDrop(null);
                      }}
                    />
                  </li>
                ))}
              </ul>
            </div>
          )}
          {s === 'regular' && (
            <div>
              <Button
                variant='secondary'
                onClick={onAddRegular}
                disabled={adding}
              >
                {t(`${k}.addRegular`)}
              </Button>
            </div>
          )}
        </div>
      )}
    </details>
  );
}

/** A row: drag handle, «Название», «Срок», the status select, «Результат ↓», «×». Text is saved when it loses focus. */
function TaskRow({
  projectId,
  task,
  focus,
  onFocused,
  onDragStart,
  onDragEnd,
}: {
  projectId: string;
  task: JournalTask;
  focus: boolean;
  onFocused: () => void;
  onDragStart: () => void;
  onDragEnd: () => void;
}) {
  const { t } = useTranslation();
  const change = useJournalChange(projectId);
  const [title, setTitle] = useState(task.task);
  const [result, setResult] = useState(task.result);
  const [showResult, setShowResult] = useRememberedDisclosure(
    `journal-task-result:${task.id}`,
    false,
  );
  const titleRef = useRef<HTMLTextAreaElement>(null);
  const resultRef = useRef<HTMLTextAreaElement>(null);
  useAutoGrow(titleRef, title);
  useAutoGrow(resultRef, result);
  useEffect(() => setTitle(task.task), [task.task]);
  useEffect(() => setResult(task.result), [task.result]);
  useEffect(() => {
    if (focus) {
      titleRef.current?.focus({ preventScroll: true });
      onFocused();
    }
  }, [focus, onFocused]);

  const save = (field: 'task' | 'result', value: string, saved: string) => {
    if (value !== saved)
      change.mutate({ kind: 'field', taskId: task.id, field, value });
  };
  const remove = () => {
    if (
      !window.confirm(
        t(task.recurring ? `${k}.deleteRegularConfirm` : `${k}.deleteConfirm`),
      )
    )
      return;
    change.mutate({ kind: 'delete', taskId: task.id });
  };

  return (
    <div className='flex flex-col gap-2'>
      <div className='grid grid-cols-[2rem_minmax(0,1fr)] items-start gap-2 md:grid-cols-[2rem_minmax(0,1fr)_10rem_9rem_auto_2rem]'>
        <button
          type='button'
          draggable
          onDragStart={(e) => {
            e.dataTransfer.effectAllowed = 'move';
            e.dataTransfer.setData('text/plain', task.id);
            onDragStart();
          }}
          onDragEnd={onDragEnd}
          title={t(`${k}.drag`)}
          aria-label={t(`${k}.drag`)}
          className='flex h-10 w-8 cursor-grab items-center justify-center rounded-md text-ink-faint hover:bg-canvas hover:text-ink'
        >
          <svg
            viewBox='0 0 10 16'
            width='10'
            height='16'
            aria-hidden='true'
            fill='currentColor'
          >
            {[2, 8, 14].flatMap((y) =>
              [2, 8].map((x) => (
                <circle key={`${x}-${y}`} cx={x} cy={y} r='1.5' />
              )),
            )}
          </svg>
        </button>
        <label className='flex flex-col gap-1'>
          <span className='sr-only'>{t(`${k}.columns.title`)}</span>
          <textarea
            ref={titleRef}
            rows={1}
            value={title}
            placeholder={t(`${k}.titlePlaceholder`)}
            onChange={(e) => setTitle(e.target.value)}
            onBlur={() => save('task', title, task.task)}
            className={`${cellCls} min-h-10 resize-none overflow-hidden py-[9px] leading-5`}
          />
        </label>
        <label className='col-start-2 flex flex-col gap-1 md:col-start-auto'>
          <span className='sr-only'>{t(`${k}.columns.date`)}</span>
          <input
            type='date'
            value={task.date}
            onChange={(e) =>
              change.mutate({
                kind: 'field',
                taskId: task.id,
                field: 'date',
                value: e.target.value,
              })
            }
            className={`${cellCls} h-10`}
          />
        </label>
        <select
          value={task.status}
          aria-label={t(`${k}.statusLabel`)}
          title={t(`${k}.statusTitle`)}
          onChange={(e) =>
            change.mutate({
              kind: 'status',
              taskId: task.id,
              status: e.target.value as JournalTask['status'],
            })
          }
          className={`${cellCls} col-start-2 h-10 md:col-start-auto`}
        >
          {task.options.map((o) => (
            <option key={o} value={o}>
              {t(`${k}.status.${o}`)}
            </option>
          ))}
        </select>
        <Button
          variant='secondary'
          className='col-start-2 md:col-start-auto'
          aria-expanded={showResult}
          onClick={() => setShowResult((v) => !v)}
        >
          {t(task.result ? `${k}.resultDone` : `${k}.result`)}{' '}
          {showResult ? '↑' : '↓'}
        </Button>
        <button
          type='button'
          onClick={remove}
          title={t(`${k}.delete`)}
          aria-label={t(`${k}.delete`)}
          className='col-start-2 flex h-10 w-8 items-center justify-center rounded-md text-lg text-ink-faint hover:bg-canvas hover:text-status-problem md:col-start-auto'
        >
          ×
        </button>
      </div>
      {showResult && (
        <div className='ml-10 flex flex-col gap-2'>
          <label className='flex flex-col gap-1.5'>
            <span className='text-sm font-medium text-ink'>
              {t(`${k}.result`)}
            </span>
            <textarea
              ref={resultRef}
              rows={2}
              value={result}
              placeholder={t(`${k}.resultPlaceholder`)}
              onChange={(e) => setResult(e.target.value)}
              onBlur={() => save('result', result, task.result)}
              className={`${cellCls} min-h-16 resize-none overflow-hidden py-[9px] leading-5`}
            />
          </label>
          <MeasuredResult />
        </div>
      )}
      {change.isError && (
        <Alert>{errorMessage(change.error, t('errors.generic'))}</Alert>
      )}
    </div>
  );
}

/**
 * «Источник измеренного результата» (03 «Task journal · Источник измеренного результата»): the select lists the
 * confirmed Evaluation reports of the task's scope. Evaluation facts are not ported, so it offers only «Без
 * подтверждённой связи» and the result stays unlinked, as live shows without imported reports.
 */
function MeasuredResult() {
  const { t } = useTranslation();
  const m = `${k}.measured`;
  return (
    <div className='flex flex-col gap-1.5 text-sm'>
      <label className='flex flex-col gap-1.5'>
        <span className='font-medium text-ink'>{t(`${m}.label`)}</span>
        <select defaultValue='' className={`${cellCls} h-10 max-w-md`}>
          <option value=''>{t(`${m}.none`)}</option>
        </select>
      </label>
      <p className='text-ink-muted'>{t(`${m}.unlinked`)}</p>
      <p className='text-ink-muted'>
        {t(`${m}.source`)} · {t('reports.baseline.source.unset')}
      </p>
    </div>
  );
}
