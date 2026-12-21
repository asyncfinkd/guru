import { FrequencyReadout, WordstatEditor } from './wordstat-frequency';
import {
  type CompanyDemand,
  type Schemas,
  type DemandMetric,
  unwrap,
} from '@guru/api-client';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { type FormEvent, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Button, Skeleton, useAutoGrow } from '../../components/ui';
import {
  api,
  errorMessage,
  isSpreadsheet,
  projectQuery,
  spreadsheetRows,
} from '../../lib/api';
import { useInvalidateProject, useSerial } from '../../lib/autosave';
import { csvRows } from '../starting-point/keyword-csv';
import { useDemandSort } from './demand-sort';
import {
  type DemandSort,
  demandCsv,
  demandFileName,
  sortRows,
} from './demand-view';
import { companyDemandQuery } from './company-demand-model';

const METRICS: DemandMetric[] = [
  'vol',
  'query_count',
  'forecast_clicks',
  'click_price',
  'bid',
  'forecast_budget',
];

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

/** Gate 1 «Спрос · Компания» (docs/domain/01-gates-0-2.md «Спрос · Компания»). */
export function CompanyDemandBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const demand = useQuery(companyDemandQuery(projectId));
  const project = useQuery(projectQuery(projectId));
  const invalidate = useInvalidateProject(projectId);
  const serial = useSerial();
  const file = useRef<HTMLInputElement>(null);
  const [sort, setSort] = useDemandSort(projectId);
  const [copy, setCopy] = useState('');
  const [newWord, setNewWord] = useState('');
  const [feedback, setFeedback] = useState('');
  const [error, setError] = useState<unknown>(null);

  if (demand.isError)
    return <Alert>{errorMessage(demand.error, t('errors.generic'))}</Alert>;
  if (!demand.data) return <Skeleton className='h-40 w-full' />;
  const data = demand.data;

  /** The answer of every write is the whole block; other blocks (Gate 0 keywords, statuses) refetch. */
  const apply = (next: CompanyDemand) => {
    queryClient.setQueryData(companyDemandQuery(projectId).queryKey, next);
    void queryClient.invalidateQueries({
      queryKey: ['project', projectId],
      predicate: (q) => q.queryKey[2] !== 'company-demand',
    });
  };
  const run = (task: () => Promise<CompanyDemand>) =>
    serial(async () => {
      setError(null);
      try {
        apply(await task());
      } catch (e) {
        setError(e);
        void invalidate();
      }
    });

  const saveMetric = (key: string, metric: DemandMetric, value: string) =>
    run(() =>
      unwrap(
        api.PUT('/api/projects/{id}/company-demand/metric', {
          params: { path: { id: projectId } },
          body: { key, metric, value },
        }),
      ),
    );

  const remove = (key: string) =>
    run(() =>
      unwrap(
        api.POST('/api/projects/{id}/company-demand/keywords/remove', {
          params: { path: { id: projectId } },
          body: { key },
        }),
      ),
    );

  const add = (e: FormEvent) => {
    e.preventDefault();
    const value = newWord.trim();
    setFeedback('');
    void serial(async () => {
      setError(null);
      try {
        apply(
          await unwrap(
            api.POST('/api/projects/{id}/company-demand/keywords', {
              params: { path: { id: projectId } },
              body: { value },
            }),
          ),
        );
        setNewWord('');
        setFeedback(t('analytics.demand.added', { phrase: value }));
      } catch (err) {
        setFeedback(errorMessage(err, t('errors.generic')));
      }
    });
  };

  const onFile = async (f: File | undefined) => {
    if (!f) return;
    await run(async () =>
      unwrap(
        api.POST('/api/projects/{id}/company-demand/import', {
          params: { path: { id: projectId } },
          body: {
            file_name: f.name,
            rows: isSpreadsheet(f)
              ? await spreadsheetRows(f)
              : csvRows(await f.text()),
          },
        }),
      ),
    );
  };

  const headers = [
    t('analytics.demand.keyword'),
    ...METRICS.map((m) => t(`analytics.demand.metrics.${m}`)),
  ];
  const copyAll = async () => {
    const words = data.rows.map((r) => r.phrase);
    try {
      await navigator.clipboard.writeText(words.join('\n'));
      setCopy(t('analytics.demand.copied', { count: words.length }));
    } catch {
      setCopy(t('analytics.demand.copyFailed'));
    }
  };

  const last = data.last_import;
  const visible = sortRows(data.rows, sort);
  const grid =
    'grid grid-cols-[minmax(12rem,2fr)_repeat(6,minmax(7rem,1fr))_2rem] gap-2 items-start';

  return (
    <div className='flex flex-col gap-3 text-sm'>
      <div>
        <h3 className='font-medium'>{t('analytics.demand.title')}</h3>
        <p className='mt-1 text-xs text-ink-muted'>
          {t('analytics.demand.noteList')}
        </p>
        <p className='text-xs text-ink-muted'>
          {t('analytics.demand.noteReady')}
        </p>
      </div>

      <div className='flex flex-wrap items-center gap-2'>
        <Button
          variant='secondary'
          disabled={!data.rows.length}
          onClick={() =>
            download(
              demandFileName(project.data?.name ?? '', projectId),
              demandCsv(
                headers,
                data.rows.map((r) => ({ phrase: r.phrase, values: r.values })),
              ),
            )
          }
        >
          {t('analytics.demand.export')}
        </Button>
        <Button variant='secondary' onClick={() => file.current?.click()}>
          {t('analytics.demand.import')}
        </Button>
        <Button
          variant='secondary'
          disabled={!data.rows.length}
          onClick={() => void copyAll()}
        >
          {t('analytics.demand.copy')}
        </Button>
        <input
          ref={file}
          type='file'
          accept='.csv,.xls,.xlsx,text/csv,text/plain'
          hidden
          onChange={(e) => {
            void onFile(e.target.files?.[0]);
            e.target.value = '';
          }}
        />
        {copy && <small className='text-xs text-ink-muted'>{copy}</small>}
        {last && (
          <small className='text-xs text-ink-muted'>
            {last.unmatched.length
              ? t('analytics.demand.lastImportUnmatched', {
                  applied: last.applied,
                  count: last.unmatched.length,
                })
              : t('analytics.demand.lastImport', { applied: last.applied })}
          </small>
        )}
      </div>

      {error != null && (
        <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
      )}

      {last && last.unmatched.length > 0 && (
        <RememberedDetails
          preference='company-demand:CompanyDemandBlock'
          className='rounded-lg border border-line px-3 py-2 text-xs'
        >
          <summary className='cursor-pointer'>
            {t('analytics.demand.unmatched', { count: last.unmatched.length })}
          </summary>
          <div className='mt-2 flex flex-wrap gap-1'>
            {last.unmatched.map((u, i) => (
              <span key={i} className='rounded border border-line px-2 py-0.5'>
                {u.phrase ||
                  t('analytics.demand.unmatchedRow', { row: u.row || '—' })}
              </span>
            ))}
          </div>
          <p className='mt-2 text-ink-muted'>
            {t('analytics.demand.unmatchedNote')}
          </p>
        </RememberedDetails>
      )}

      {data.duplicates.length > 0 && (
        <p className='text-xs text-ink-muted'>
          {t('analytics.demand.duplicates', {
            list: data.duplicates.join(', '),
          })}
        </p>
      )}

      <CompanyDemandRows
        rowCount={data.rows.length}
        sort={sort}
        setSort={setSort}
        grid={grid}
        headers={headers}
        visible={visible}
        saveMetric={saveMetric}
        saveWordstat={(key, observation) =>
          run(() =>
            unwrap(
              api.PUT('/api/projects/{id}/company-demand/wordstat', {
                params: { path: { id: projectId } },
                body: { key, observation },
              }),
            ),
          )
        }
        remove={remove}
      />

      <form className='flex flex-wrap items-end gap-2' onSubmit={add}>
        <label className='flex flex-col gap-1 text-xs text-ink-muted'>
          {t('analytics.demand.newKeyword')}
          <input
            className='h-10 w-72 rounded-lg border border-line bg-surface px-3 text-sm text-ink'
            autoComplete='off'
            placeholder={t('analytics.demand.newPlaceholder')}
            value={newWord}
            onChange={(e) => setNewWord(e.target.value)}
          />
        </label>
        <Button type='submit' variant='secondary'>
          {t('analytics.demand.add')}
        </Button>
        <small role='status' className='text-xs text-ink-muted'>
          {feedback}
        </small>
      </form>

      <div className='overflow-x-auto'>
        <div
          className={`${grid} min-w-[60rem] rounded-lg bg-canvas px-3 py-2 font-medium`}
        >
          <span>{t('analytics.demand.total')}</span>
          {data.totals.map((x) => (
            <span
              key={x.metric}
              className={x.label === '—' ? 'text-ink-faint' : ''}
            >
              {x.label}
            </span>
          ))}
          <span />
        </div>
      </div>
    </div>
  );
}

function CompanyDemandRows({
  rowCount,
  sort,
  setSort,
  grid,
  headers,
  visible,
  saveMetric,
  saveWordstat,
  remove,
}: {
  rowCount: number;
  sort: DemandSort;
  setSort: (sort: DemandSort) => void;
  grid: string;
  headers: string[];
  visible: CompanyDemand['rows'];
  saveMetric: (id: string, metric: DemandMetric, value: string) => void;
  saveWordstat: (
    key: string,
    observation: Schemas['FrequencyObservation'] | null,
  ) => Promise<unknown> | void;
  remove: (id: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <RememberedDetails
      preference='company-demand:CompanyDemandRows'
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 font-medium'>
        {t('analytics.demand.showRows', { count: rowCount })}
      </summary>
      <div className='border-t border-line px-3 py-3'>
        <label className='mb-3 flex flex-col gap-1 text-xs text-ink-muted sm:w-96'>
          {t('analytics.demand.sort')}
          <select
            className='h-9 rounded-lg border border-line bg-surface px-2 text-sm text-ink'
            value={sort}
            onChange={(e) => setSort(e.target.value as DemandSort)}
          >
            <option value='none'>{t('analytics.demand.sortNone')}</option>
            <option value='desc'>{t('analytics.demand.sortDesc')}</option>
            <option value='asc'>{t('analytics.demand.sortAsc')}</option>
          </select>
        </label>
        <div className='overflow-x-auto'>
          <div className='min-w-[60rem]'>
            <div className={`${grid} pb-2 text-xs text-ink-muted`}>
              {headers.map((h) => (
                <span key={h}>{h}</span>
              ))}
              <span />
            </div>
            {visible.length ? (
              visible.map((row) => (
                <div
                  key={row.key}
                  className={`${grid} border-t border-line py-2`}
                >
                  <div className='py-2 break-words'>
                    <span>{row.phrase}</span>
                    <FrequencyReadout
                      frequency={row.frequency}
                      intent={row.intent}
                      relevance={row.relevance}
                    />
                    <WordstatEditor
                      phraseKey={row.key}
                      frequency={row.frequency}
                      save={(observation) => saveWordstat(row.key, observation)}
                    />
                  </div>
                  {METRICS.map((m, i) => (
                    <MetricCell
                      key={m}
                      label={`${row.phrase} · ${headers[i + 1]}`}
                      value={row.values[i] ?? ''}
                      onSave={(v) => void saveMetric(row.key, m, v)}
                    />
                  ))}
                  <button
                    type='button'
                    className='mt-1 h-8 w-8 rounded-lg text-ink-muted hover:bg-canvas hover:text-ink'
                    aria-label={t('analytics.demand.remove', {
                      phrase: row.phrase,
                    })}
                    title={t('analytics.demand.remove', {
                      phrase: row.phrase,
                    })}
                    onClick={() => void remove(row.key)}
                  >
                    ×
                  </button>
                </div>
              ))
            ) : (
              <p className='py-2 text-ink-muted'>
                {t('analytics.demand.empty')}
              </p>
            )}
          </div>
        </div>
      </div>
    </RememberedDetails>
  );
}

/** One metric value; saved on blur when it changed. */
function MetricCell({
  label,
  value,
  onSave,
}: {
  label: string;
  value: string;
  onSave: (value: string) => void;
}) {
  const [draft, setDraft] = useState(value);
  const [base, setBase] = useState(value);
  const ref = useRef<HTMLTextAreaElement>(null);
  if (value !== base) {
    setBase(value);
    setDraft(value);
  }
  useAutoGrow(ref, draft);
  return (
    <textarea
      ref={ref}
      rows={1}
      aria-label={label}
      maxLength={64}
      className='min-h-10 w-full resize-none overflow-hidden rounded-lg border border-line bg-surface px-2 py-2 text-sm'
      value={draft}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={() => {
        if (draft !== value) onSave(draft);
      }}
    />
  );
}
