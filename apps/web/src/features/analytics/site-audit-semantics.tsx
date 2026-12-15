import {
  type BlockStatus,
  type PageSemanticSources,
  type SemanticLinkState,
  type SemanticMetrics,
  type SemanticOffer,
  type SemanticsPreview,
  unwrap,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { type ReactNode, useContext, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert } from '../../components/ui';
import { api, isSpreadsheet, spreadsheetRows } from '../../lib/api';
import { csvRows } from '../starting-point/keyword-csv';
import { demandCsv } from './demand-view';
import { AuditPill, k } from './site-audit-parts';
import { semanticsFileName } from './site-audit-view';
import { PageSemanticsCtx, type Mode } from './site-audit-semantics-model';

const METRICS = [
  'vol',
  'query_count',
  'forecast_clicks',
  'click_price',
  'bid',
  'forecast_budget',
  'traffic_volume',
] as const satisfies readonly (keyof SemanticMetrics)[];

function download(name: string, text: string) {
  const url = URL.createObjectURL(
    new Blob(['﻿', text], { type: 'text/csv;charset=utf-8' }),
  );
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  a.click();
  URL.revokeObjectURL(url);
}

type Row = { id: number; value: string };

function newRows(values: string[], nextId: { current: number }): Row[] {
  return values.map((value) => ({ id: nextId.current++, value }));
}

/** «Выбрать из «Семантики и спроса»»: the page's product phrases and how its picked queries stand today. */
const pageSemanticSourcesQuery = (projectId: string, page: string) => ({
  queryKey: ['project', projectId, 'page-semantic-sources', page],
  queryFn: () =>
    unwrap(
      api.GET('/api/projects/{id}/site-audit/semantics/sources', {
        params: { path: { id: projectId }, query: { page } },
      }),
    ),
});

/** «Семантика страницы» (legacy `guruPageSemanticsHtmlV1`), before «Заголовок и описание страницы»: the page's
 * search queries (the SEO-сниппет «Ключевые слова»), «Анализировать текст», «+», «Импорт CSV/XLS/XLSX»,
 * «Экспорт CSV», «Копировать все». */
export function PageSemanticsSection({
  page,
  name,
  status,
  linkable = false,
  children,
}: {
  page: string;
  name: string;
  /** «Карточка товара»: the section's status after the count, and its «Реализовано / Не учитывать» below. */
  status?: BlockStatus;
  /** A product's page («Карточка товара», «Страница услуги»): queries can be picked from «Семантика и спрос». */
  linkable?: boolean;
  children?: ReactNode;
}) {
  const { t } = useTranslation();
  const s = `${k}.semantics`;
  const ctx = useContext(PageSemanticsCtx);
  const sources = useQuery({
    ...pageSemanticSourcesQuery(ctx.projectId, page),
    enabled: linkable && !!ctx.projectId,
  });
  const [picking, setPicking] = useState(false);
  const keywords = ctx.pages.find((p) => p.page === page)?.keywords ?? [];
  const savedKey = JSON.stringify(keywords.map((kw) => kw.value));
  const [rows, setRows] = useState<Row[]>(() =>
    keywords.map((kw, i) => ({ id: i, value: kw.value })),
  );
  const nextId = useRef(rows.length);
  const editing = useRef(false);
  const confirmed = useRef(savedKey);
  const draftKey = useRef<string | null>(null);
  const latestWrite = useRef<{ key: string } | null>(null);
  const [saveFailed, setSaveFailed] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const fileRef = useRef<HTMLInputElement>(null);
  const [pending, setPending] = useState<{
    rows: string[][];
    preview: SemanticsPreview;
  } | null>(null);
  const [notice, setNotice] = useState('');

  useEffect(() => {
    confirmed.current = savedKey;
    if (editing.current || draftKey.current !== null) return;
    setRows(newRows(JSON.parse(savedKey) as string[], nextId));
  }, [savedKey]);

  const commit = (next: Row[]) => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    if (draftKey.current === null) return;
    const values = next.map((r) => r.value);
    const key = JSON.stringify(values);
    if (latestWrite.current?.key === key) return;
    if (!latestWrite.current && key === confirmed.current) {
      draftKey.current = null;
      setSaveFailed(false);
      return;
    }

    draftKey.current = key;
    const write = { key };
    latestWrite.current = write;
    setSaveFailed(false);
    void ctx.save(page, values).then((result) => {
      if (latestWrite.current !== write) return;
      latestWrite.current = null;
      if (!result) {
        setSaveFailed(true);
        return;
      }
      const saved =
        result.semantics.find((entry) => entry.page === page)?.keywords ?? [];
      const savedValues = saved.map((keyword) => keyword.value);
      confirmed.current = JSON.stringify(savedValues);
      if (draftKey.current === key) {
        draftKey.current = null;
        if (!editing.current) setRows(newRows(savedValues, nextId));
      }
    });
  };
  const change = (next: Row[], now = false) => {
    draftKey.current = JSON.stringify(next.map((row) => row.value));
    setRows(next);
    if (now) commit(next);
    else {
      if (timer.current) clearTimeout(timer.current);
      timer.current = setTimeout(() => commit(next), 800);
    }
  };
  const values = keywords.map((kw) => kw.value);

  const add = () => {
    const blank = rows.findIndex((r) => !r.value.trim());
    if (blank < 0) {
      nextId.current += 1;
      setRows([...rows, { id: nextId.current, value: '' }]);
    }
    const index = blank < 0 ? rows.length : blank;
    requestAnimationFrame(() =>
      listRef.current?.querySelectorAll('input')[index]?.focus(),
    );
  };

  const readFile = async (file: File) => {
    setNotice('');
    try {
      const table = isSpreadsheet(file)
        ? await spreadsheetRows(file)
        : csvRows(await file.text());
      const preview = await ctx.preview(table);
      if (!preview) return;
      if (!preview.count) setNotice(t(`${s}.emptyFile`));
      else setPending({ rows: table, preview });
    } catch {
      setNotice(t(`${s}.readFailed`));
    }
  };

  const metricsLine = (m: SemanticMetrics | null | undefined) =>
    METRICS.filter((f) => m?.[f]?.trim())
      .map((f) => `${t(`${s}.metrics.${f}`)}: ${m?.[f] ?? ''}`)
      .join(' · ');

  return (
    <RememberedDetails
      preference={`semantics:${page}:${name}`}
      className='rounded-lg border border-line'
    >
      <summary className='flex cursor-pointer items-center gap-3 px-3 py-2'>
        <span className='font-medium'>{t(`${s}.title`)}</span>
        <span className='ml-auto rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted'>
          {values.length}
        </span>
        {status && <AuditPill status={status} />}
      </summary>
      <div className='flex flex-col gap-3 border-t border-line p-3'>
        {saveFailed && (
          <Alert>
            <p>{t(`${s}.saveFailed`)}</p>
            <ToolButton onClick={() => commit(rows)}>
              {t(`${s}.retrySave`)}
            </ToolButton>
          </Alert>
        )}
        <div className='flex flex-wrap items-center justify-between gap-2'>
          <div className='flex flex-wrap items-center gap-2'>
            <ToolButton onClick={() => void ctx.analyze(page)}>
              {t(`${s}.analyze`)}
            </ToolButton>
            {linkable && (
              <ToolButton
                onClick={() => setPicking(!picking)}
                pressed={picking}
              >
                {t(`${s}.pick.${picking ? 'hide' : 'open'}`)}
              </ToolButton>
            )}
          </div>
          <SemanticsToolbar
            s={s}
            add={add}
            fileRef={fileRef}
            name={name}
            keywords={keywords}
            values={values}
            setNotice={setNotice}
            readFile={readFile}
          />
        </div>
        {linkable && picking && (
          <SourcePicker
            name={name}
            sources={sources.data}
            loading={sources.isPending}
            onPick={(key) => {
              editing.current = false;
              void ctx.pick(page, key);
            }}
          />
        )}
        <div ref={listRef} className='flex flex-col gap-2'>
          {rows.map((row, i) => {
            const keyword = keywords.find((kw) => kw.value === row.value);
            const detail = metricsLine(keyword?.metrics);
            const linked = keyword?.link
              ? sources.data?.links.find((l) => l.key === keyword.key)
              : undefined;
            return (
              <div
                key={row.id}
                id={keyword ? `semantics:${page}:${keyword.key}` : undefined}
                className='flex items-start gap-2'
              >
                <div className='flex min-w-0 flex-1 flex-col gap-0.5'>
                  <input
                    type='text'
                    className='rounded-lg border border-line bg-surface px-2 py-1.5'
                    aria-label={t(`${s}.query`, { n: i + 1 })}
                    placeholder={t(`${s}.placeholder`)}
                    maxLength={200}
                    value={row.value}
                    readOnly={!!keyword?.link}
                    title={keyword?.link ? t(`${s}.pick.readOnly`) : undefined}
                    onFocus={() => (editing.current = true)}
                    onChange={(e) =>
                      change(
                        rows.map((r) =>
                          r.id === row.id ? { ...r, value: e.target.value } : r,
                        ),
                      )
                    }
                    onBlur={() => {
                      editing.current = false;
                      commit(rows);
                    }}
                  />
                  {keyword?.link && (
                    <LinkNote link={keyword.link.relevance} state={linked} />
                  )}
                  {keyword?.not_relevant && (
                    <small className='text-xs text-status-problem'>
                      {t(`${s}.pick.notRelevantNote`)}
                    </small>
                  )}
                  {detail && (
                    <small className='text-xs text-ink-faint'>{detail}</small>
                  )}
                </div>
                {linkable && keyword && (
                  <label className='flex items-center gap-1 py-1.5 text-xs whitespace-nowrap text-ink-muted'>
                    <input
                      type='checkbox'
                      aria-label={t(`${s}.pick.notRelevantLabel`, {
                        query: keyword.value,
                      })}
                      checked={keyword.not_relevant}
                      onChange={(e) =>
                        void ctx.notRelevant(
                          page,
                          keyword.key,
                          e.target.checked,
                        )
                      }
                    />
                    {t(`${s}.pick.notRelevant`)}
                  </label>
                )}
                <button
                  type='button'
                  className='rounded border border-line px-1.5 py-1 text-ink-muted hover:text-ink'
                  aria-label={t(`${s}.remove`, { query: row.value })}
                  title={t(`${s}.removeShort`)}
                  onClick={() =>
                    change(
                      rows.filter((r) => r.id !== row.id),
                      true,
                    )
                  }
                >
                  ×
                </button>
              </div>
            );
          })}
        </div>
        {!rows.length && (
          <p className='text-xs text-ink-muted'>{t(`${s}.empty`)}</p>
        )}
        <span
          role='status'
          aria-live='polite'
          className='text-xs text-ink-muted'
        >
          {notice}
        </span>
        {children}
      </div>
      {pending &&
        createPortal(
          <ImportDialog
            name={name}
            preview={pending.preview}
            onCancel={() => setPending(null)}
            onPick={(mode) => {
              const table = pending.rows;
              setPending(null);
              editing.current = false;
              void ctx.apply(page, mode, table);
            }}
          />,
          document.body,
        )}
    </RememberedDetails>
  );
}

function SemanticsToolbar({
  s,
  add,
  fileRef,
  name,
  keywords,
  values,
  setNotice,
  readFile,
}: {
  s: string;
  add: () => void;
  fileRef: import('react').RefObject<HTMLInputElement | null>;
  name: string;
  keywords: import('@guru/api-client').PageSemantics['keywords'];
  values: string[];
  setNotice: import('react').Dispatch<import('react').SetStateAction<string>>;
  readFile: (file: File) => Promise<void>;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-wrap items-center gap-2'>
      <button
        type='button'
        className='rounded border border-line px-2 py-0.5 text-sm text-ink-muted hover:text-ink'
        aria-label={t(`${s}.add`)}
        title={t(`${s}.add`)}
        onClick={add}
      >
        +
      </button>
      <ToolButton onClick={() => fileRef.current?.click()}>
        {t(`${s}.import`)}
      </ToolButton>
      <ToolButton
        onClick={() =>
          download(
            semanticsFileName(name),
            demandCsv(
              [t(`${s}.csv.phrase`), ...METRICS.map((f) => t(`${s}.csv.${f}`))],
              keywords.map((kw) => ({
                phrase: kw.value,
                values: METRICS.map((f) => kw.metrics?.[f] ?? ''),
              })),
            ),
          )
        }
      >
        {t(`${s}.export`)}
      </ToolButton>
      <ToolButton
        onClick={() =>
          void navigator.clipboard.writeText(values.join('\n')).then(
            () => setNotice(t(`${s}.copied`, { count: values.length })),
            () => setNotice(t(`${s}.copyFailed`)),
          )
        }
      >
        {t(`${s}.copy`)}
      </ToolButton>
      <input
        ref={fileRef}
        type='file'
        hidden
        accept='.csv,.xls,.xlsx,text/csv,application/vnd.ms-excel,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'
        aria-label={t(`${s}.file`)}
        onChange={(e) => {
          const file = e.target.files?.[0];
          e.target.value = '';
          if (file) void readFile(file);
        }}
      />
    </div>
  );
}

function ToolButton({
  onClick,
  pressed,
  children,
}: {
  onClick: () => void;
  pressed?: boolean;
  children: ReactNode;
}) {
  return (
    <button
      type='button'
      className='rounded border border-line px-2 py-1 text-xs hover:bg-surface-muted'
      aria-pressed={pressed}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

type Relevance = SemanticOffer['relevance'];

/** «Из «Семантики и спроса» · Gate 0 · Релевантность: Высокая» under a picked query, and why it is no longer
 * recommended. */
function LinkNote({
  link,
  state,
}: {
  link: Relevance;
  state: SemanticLinkState | undefined;
}) {
  const { t } = useTranslation();
  const p = `${k}.semantics.pick`;
  const rel = (r: Relevance | null | undefined) =>
    t(`${p}.relevance.${r ?? 'none'}`);
  if (!state)
    return (
      <small className='text-xs text-ink-muted'>
        {t(`${p}.sourceGone`, { picked: rel(link) })}
      </small>
    );
  const names = [
    ...state.sources.map((x) => t(`${p}.sources.${x}`)),
    ...(state.stored ? [t(`${p}.sources.stored`)] : []),
  ];
  return (
    <>
      <small className='text-xs text-ink-muted'>
        {state.status === 'source_missing'
          ? t(`${p}.sourceGone`, { picked: rel(state.picked) })
          : t(`${p}.source`, {
              sources: names.join(', '),
              relevance: rel(state.relevance),
            })}
      </small>
      {state.status !== 'current' && (
        <small
          role='note'
          className='text-xs text-amber-700 dark:text-amber-300'
        >
          {t(
            `${p}.status.${state.not_relevant ? 'not_relevant' : state.status}`,
            {
              picked: rel(state.picked),
              relevance: rel(state.relevance),
            },
          )}
        </small>
      )}
    </>
  );
}

/** «Фразы из «Семантики и спроса»»: «Высокая» offered, «Средняя» on request; nothing is added without a click. */
function SourcePicker({
  name,
  sources,
  loading,
  onPick,
}: {
  name: string;
  sources: PageSemanticSources | undefined;
  loading: boolean;
  onPick: (key: string) => void;
}) {
  const { t } = useTranslation();
  const p = `${k}.semantics.pick`;
  const [medium, setMedium] = useState(false);
  if (!sources)
    return (
      <p className='text-xs text-ink-muted'>
        {loading ? t(`${p}.loading`) : null}
      </p>
    );
  const mediumCount = sources.offers.filter((o) => !o.recommended).length;
  const shown = sources.offers.filter((o) => o.recommended || medium);
  const names = (o: SemanticOffer) =>
    [
      ...o.sources.map((x) => t(`${p}.sources.${x}`)),
      ...(o.stored ? [t(`${p}.sources.stored`)] : []),
    ].join(', ');
  return (
    <section
      className='flex flex-col gap-2 rounded-lg border border-line bg-surface-muted/40 p-3'
      aria-label={t(`${p}.title`, { name })}
    >
      <header className='flex flex-wrap items-baseline justify-between gap-2'>
        <strong className='text-sm'>{t(`${p}.title`, { name })}</strong>
        <button
          type='button'
          className='text-xs text-ink-muted underline hover:text-ink'
          onClick={() =>
            document
              .getElementById('product-demand-block')
              ?.scrollIntoView({ behavior: 'smooth' })
          }
        >
          {t(`${p}.openDemand`)}
        </button>
      </header>
      <p className='text-xs text-ink-muted'>{t(`${p}.lead`)}</p>
      {mediumCount > 0 && (
        <label className='flex items-center gap-2 text-xs'>
          <input
            type='checkbox'
            checked={medium}
            onChange={(e) => setMedium(e.target.checked)}
          />
          {t(`${p}.showMedium`, { count: mediumCount })}
        </label>
      )}
      {shown.length === 0 && !medium && (
        <p className='text-xs text-ink-muted'>{t(`${p}.empty`)}</p>
      )}
      <ul className='flex flex-col gap-1.5'>
        {shown.map((o) => (
          <li
            key={o.key}
            className='flex flex-wrap items-center gap-2 rounded border border-line bg-surface px-2 py-1.5'
          >
            <span className='min-w-0 flex-1'>
              <span className='block text-sm'>{o.phrase}</span>
              <small className='block text-xs text-ink-muted'>
                {names(o)}
                {o.on_page === 'manual' && ` · ${t(`${p}.linkHint`)}`}
              </small>
            </span>
            <span className='rounded-full border border-line px-2 py-0.5 text-xs'>
              {t(`${p}.relevance.${o.relevance}`)}
            </span>
            {o.on_page === 'linked' ? (
              <span className='px-2 py-1 text-xs text-ink-muted'>
                {t(`${p}.picked`)}
              </span>
            ) : (
              <button
                type='button'
                className='rounded border border-line px-2 py-1 text-xs hover:bg-surface-muted'
                aria-label={t(
                  `${p}.${o.on_page === 'manual' ? 'linkLabel' : 'addLabel'}`,
                  { phrase: o.phrase },
                )}
                onClick={() => onPick(o.key)}
              >
                {t(`${p}.${o.on_page === 'manual' ? 'link' : 'add'}`)}
              </button>
            )}
          </li>
        ))}
      </ul>
      {(sources.low > 0 || sources.unrated > 0 || sources.not_relevant > 0) && (
        <p className='text-xs text-ink-muted'>
          {t(`${p}.hidden`, {
            low: sources.low,
            unrated: sources.unrated,
            notRelevant: sources.not_relevant,
          })}
        </p>
      )}
    </section>
  );
}

/** «Импорт CSV/XLS/XLSX · Семантика страницы · как применить N фраз?» (legacy `guruV248OpenKeywordImportDialog`). */
function ImportDialog({
  name,
  preview,
  onCancel,
  onPick,
}: {
  name: string;
  preview: SemanticsPreview;
  onCancel: () => void;
  onPick: (mode: Mode) => void;
}) {
  const { t } = useTranslation();
  const s = `${k}.semantics`;
  return (
    <dialog
      ref={(el) => {
        if (el && !el.open) el.showModal();
      }}
      onCancel={(e) => {
        e.preventDefault();
        onCancel();
      }}
      aria-labelledby='page-semantics-import'
      className='m-auto w-full max-w-lg rounded-xl border border-line bg-surface p-5 text-ink backdrop:bg-black/30'
    >
      <header className='flex items-start justify-between gap-3'>
        <div>
          <small className='text-xs font-medium tracking-wide text-ink-muted uppercase'>
            {t(`${s}.import`)}
          </small>
          <h2 id='page-semantics-import' className='text-base font-semibold'>
            {t(`${s}.importTitle`, { count: preview.count })}
          </h2>
        </div>
        <button
          type='button'
          className='px-1 text-ink-muted hover:text-ink'
          aria-label={t(`${s}.close`)}
          onClick={onCancel}
        >
          ×
        </button>
      </header>
      <p className='mt-2 text-sm'>
        {t(preview.guru_format ? `${s}.formatGuru` : `${s}.formatExternal`)}
      </p>
      <p className='mt-1 text-xs text-ink-muted'>
        {t(`${s}.importNote`, { name })}
      </p>
      <div className='mt-3 grid gap-2 sm:grid-cols-2'>
        {(['add', 'replace'] as const).map((mode) => (
          <button
            key={mode}
            type='button'
            autoFocus={mode === 'add'}
            className='flex flex-col items-start gap-1 rounded-lg border border-line p-3 text-left hover:bg-surface-muted'
            onClick={() => onPick(mode)}
          >
            <strong className='text-sm'>{t(`${s}.${mode}Mode`)}</strong>
            <small className='text-xs text-ink-muted'>
              {t(`${s}.${mode}ModeHint`)}
            </small>
          </button>
        ))}
      </div>
      <footer className='mt-4 flex justify-end'>
        <button
          type='button'
          className='rounded border border-line px-3 py-1 text-sm'
          onClick={onCancel}
        >
          {t(`${s}.cancel`)}
        </button>
      </footer>
    </dialog>
  );
}
