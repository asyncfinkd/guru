import { FrequencyReadout, WordstatEditor } from './wordstat-frequency';
import type { Schemas } from '@guru/api-client';
import {
  type DemandMetric,
  type ProductDemand,
  type ProductDemandJtbd,
  type ProductDemandPhrase,
  type ProductDemandSource,
  unwrap,
} from '@guru/api-client';
import { queryOptions, useQuery, useQueryClient } from '@tanstack/react-query';
import { type FormEvent, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import {
  Disclosure as RememberedDetails,
  useRememberedDisclosure,
} from '../../components/disclosure';
import { Alert, Card, Popover, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { useInvalidateProject, useSerial } from '../../lib/autosave';
import { jump } from '../starting-point/company-foundation-model';
import { StatusPill } from '../starting-point/status-pill';
import {
  CopyButton,
  type Rating,
  RelevanceSelect,
  MetricInputs,
} from './demand-cells';
import { DEMAND_GRID, METRICS } from './demand-cells-model';
import { demandCsv } from './demand-view';
import { CardCandidates } from './product-card-candidates';
import { MetricsImport } from './product-demand-import';
import {
  DEFAULT_SORT,
  exportFileName,
  type Membership,
  type Narrow,
  NO_NARROW,
  nextSort,
  type Sort,
  type SortField,
  sortPhrases,
  visiblePhrases,
} from './product-demand-view';
import { openPage } from './product-demand-model';

const pk = 'analytics.productDemand';
const demandEndpoint = '/api/projects/{id}/products/{product_id}/demand';

const productDemandQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-demand', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/demand', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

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

type Undo = { phrase: string; key: string; previous: string };

/** Where a source link «↗» leads (Gate 0 is a jump to its block). */
const SOURCE_TARGETS: Record<Exclude<ProductDemandSource, 'gate0'>, string> = {
  product_page: 'product-card-block',
  service_page: 'service-page-block',
  card: 'product-card-candidates',
};

/**
 * Gate 1 «Спрос, ценность, позиционирование · Продукт/Услуга» (docs/domain/01-gates-0-2.md): «Семантика и спрос».
 */
function useProductDemandData(projectId: string, productId: string) {
  const queryClient = useQueryClient();
  const query = productDemandQuery(projectId, productId);
  const demand = useQuery(query);
  const invalidate = useInvalidateProject(projectId);
  const serial = useSerial();
  const [error, setError] = useState<unknown>(null);
  /** The answer of every write is the whole block; other blocks (Gate 0 keywords and JTBD, company demand) refetch. */
  const run = (task: () => Promise<ProductDemand>, after?: () => void) =>
    serial(async () => {
      setError(null);
      try {
        queryClient.setQueryData(query.queryKey, await task());
        after?.();
        void queryClient.invalidateQueries({
          queryKey: ['project', projectId],
          predicate: (q) => q.queryKey[2] !== 'product-demand',
        });
      } catch (e) {
        setError(e);
        void invalidate();
      }
    });
  /** Gate 0 JTBD writes return the JTBD, so the block refetches. */
  const runJtbd = (task: () => Promise<unknown>, after?: () => void) =>
    serial(async () => {
      setError(null);
      try {
        await task();
        after?.();
      } catch (e) {
        setError(e);
      }
      await invalidate();
    });

  return { demand, invalidate, serial, run, runJtbd, error, setError };
}

export function ProductDemandBlock({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const { demand, invalidate, serial, run, runJtbd, error, setError } =
    useProductDemandData(projectId, productId);
  const [filter, setFilter] = useState('all');
  const [search, setSearch] = useState('');
  const [narrow, setNarrow] = useState<Narrow>(NO_NARROW);
  const [sort, setSort] = useState<Sort>(DEFAULT_SORT);
  const [copy, setCopy] = useState('');
  const [undo, setUndo] = useState<Undo | null>(null);
  const [adding, setAdding] = useState(false);
  const [newPhrase, setNewPhrase] = useState('');

  if (demand.isError)
    return <Alert>{errorMessage(demand.error, t('errors.generic'))}</Alert>;
  if (!demand.data) return <Skeleton className='h-24 w-full rounded-xl' />;
  const data = demand.data;
  const path = { params: { path: { id: projectId, product_id: productId } } };

  const additional = data.jtbd.slice(1);
  if (
    filter.startsWith('additional:') &&
    !additional.some((j) => `additional:${j.id}` === filter)
  )
    setFilter('all');
  const bucketLabel = (bucket: string) => {
    if (bucket === 'primary') return t(`${pk}.primary`);
    const j = additional.find((x) => `additional:${x.id}` === bucket);
    return j ? t(`${pk}.jtbdN`, { n: j.number }) : t(`${pk}.outside`);
  };
  const tabs: [string, string][] = [
    ['all', t(`${pk}.all`)],
    ['primary', t(`${pk}.primary`)],
    ...additional.map((j): [string, string] => [
      `additional:${j.id}`,
      t(`${pk}.jtbdN`, { n: j.number }),
    ]),
    ['outside', t(`${pk}.outside`)],
  ];
  const newCount = data.phrases.filter((p) => p.new_from_import).length;
  if (narrow.newOnly && !newCount) setNarrow({ ...narrow, newOnly: false });
  const visible = sortPhrases(
    visiblePhrases(data.phrases, filter, search, narrow),
    sort,
  );
  /** «Источник» as one line: the JTBD group and «Семантика страницы» (company moves are not a product source). */
  const sourceLabel = (p: ProductDemandPhrase) =>
    [
      p.bucket === 'primary' || p.bucket.startsWith('additional:')
        ? bucketLabel(p.bucket)
        : t(`${pk}.outside`),
    ]
      .concat(p.on_page ? [t(`${pk}.source.page`)] : [])
      .join(' · ');
  const pageBlocked = data.page_blocked
    ? t(`${pk}.pageBlocked.${data.page_blocked}`)
    : null;
  const selection =
    data.selections.find((s) => s.filter === filter) ?? data.selections[0];
  const count = (key: string) => data.counts[key] ?? 0;
  const headers = [
    t(`${pk}.keyword`),
    ...METRICS.map((m) => t(`analytics.demand.metrics.${m}`)),
  ];

  const assign = (phrase: ProductDemandPhrase, bucket: string | null) =>
    void run(
      () =>
        unwrap(
          api.PUT(`${demandEndpoint}/assignment`, {
            ...path,
            body: { key: phrase.key, bucket },
          }),
        ),
      () =>
        setUndo(
          bucket === 'company'
            ? null
            : {
                phrase: phrase.phrase,
                key: phrase.key,
                previous: phrase.bucket,
              },
        ),
    );
  const copyAll = async () => {
    const phrases = visible.map((p) => p.phrase);
    try {
      await navigator.clipboard.writeText(phrases.join('\n'));
      setCopy(
        t(`${pk}.copied`, {
          phrases: t(`${pk}.phrases`, { count: phrases.length }),
        }),
      );
    } catch {
      setCopy(t(`${pk}.copyFailed`));
    }
    setTimeout(() => setCopy(''), 1600);
  };
  const addPhrase = (e: FormEvent) => {
    e.preventDefault();
    const value = newPhrase.trim();
    if (!value) return;
    void run(
      () =>
        unwrap(
          api.POST(`${demandEndpoint}/phrases`, { ...path, body: { value } }),
        ),
      () => {
        setNewPhrase('');
        setAdding(false);
      },
    );
  };
  const empty = search
    ? t(`${pk}.emptySearch`)
    : filter === 'outside'
      ? t(`${pk}.emptyOutside`)
      : filter !== 'all'
        ? t(`${pk}.emptyJtbd`)
        : t(`${pk}.empty`);

  return (
    <Card className='p-0' id='product-demand-block'>
      <RememberedDetails
        preference='product-demand:ProductDemandBlock'
        open
        className='group'
      >
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-5 py-4'>
          <span>
            <span className='block font-semibold'>{t(`${pk}.title`)}</span>
            <small className='text-xs text-ink-muted'>{data.progress}</small>
          </span>
          <StatusPill status={data.status} />
        </summary>
        <div className='flex flex-col gap-3 border-t border-line p-4 text-sm'>
          <header>
            <h3 className='font-medium'>{t(`${pk}.heading`)}</h3>
            <p className='text-xs text-ink-muted'>{data.summary}</p>
          </header>

          <DemandFilterBar
            tabs={tabs}
            filter={filter}
            setFilter={setFilter}
            count={count}
            additional={additional}
            data={data}
            serial={serial}
            setError={setError}
            path={path}
            invalidate={invalidate}
          />

          <DemandListControls
            search={search}
            setSearch={setSearch}
            visible={visible}
            data={data}
            productId={productId}
            filter={filter}
            headers={headers}
            sourceLabel={sourceLabel}
            copyAll={copyAll}
            copy={copy}
            narrow={narrow}
            setNarrow={setNarrow}
            newCount={newCount}
            projectId={projectId}
            run={run}
          />

          <DemandFeedback
            undo={undo}
            error={error}
            setUndo={setUndo}
            run={run}
            path={path}
          />

          <JtbdContext
            key={filter}
            projectId={projectId}
            filter={filter}
            jtbd={data.jtbd}
            count={count(filter)}
            runJtbd={runJtbd}
            onDeleted={() => setFilter('outside')}
          />

          <DemandPhraseTable
            visible={visible}
            additional={additional}
            bucketLabel={bucketLabel}
            pageBlocked={pageBlocked}
            run={run}
            path={path}
            assign={assign}
            empty={empty}
            sort={sort}
            setSort={setSort}
            totals={selection?.totals}
          />
          <DemandBenchmarks benchmarks={selection?.benchmarks} />
          <AddDemandPhrase
            adding={adding}
            addPhrase={addPhrase}
            newPhrase={newPhrase}
            setNewPhrase={setNewPhrase}
            setAdding={setAdding}
          />
          {data.card && (
            <CardCandidates
              projectId={projectId}
              product={{ id: productId, name: data.name }}
              card={data.card}
              run={run}
            />
          )}
        </div>
      </RememberedDetails>
    </Card>
  );
}

function DemandFeedback({
  undo,
  error,
  setUndo,
  run,
  path,
}: {
  undo: Undo | null;
  error: unknown;
  setUndo: (undo: Undo | null) => void;
  run: (task: () => Promise<ProductDemand>) => Promise<unknown>;
  path: { params: { path: { id: string; product_id: string } } };
}) {
  const { t } = useTranslation();
  return (
    <>
      {undo && (
        <p aria-live='polite' className='text-xs'>
          {t(`${pk}.moved`, { phrase: undo.phrase })}{' '}
          <button
            type='button'
            className='underline'
            onClick={() => {
              const back = undo;
              setUndo(null);
              void run(() =>
                unwrap(
                  api.PUT(`${demandEndpoint}/assignment`, {
                    ...path,
                    body: { key: back.key, bucket: back.previous },
                  }),
                ),
              );
            }}
          >
            {t(`${pk}.undo`)}
          </button>
        </p>
      )}
      {error != null && (
        <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
      )}
    </>
  );
}

function AddDemandPhrase({
  adding,
  addPhrase,
  newPhrase,
  setNewPhrase,
  setAdding,
}: {
  adding: boolean;
  addPhrase: (e: FormEvent) => void;
  newPhrase: string;
  setNewPhrase: import('react').Dispatch<
    import('react').SetStateAction<string>
  >;
  setAdding: import('react').Dispatch<import('react').SetStateAction<boolean>>;
}) {
  const { t } = useTranslation();
  return (
    <>
      {adding ? (
        <form className='flex gap-2' onSubmit={addPhrase}>
          <input
            autoFocus
            aria-label={t(`${pk}.newPhrase`)}
            placeholder={t(`${pk}.newPhrase`)}
            className='min-w-0 flex-1 rounded-lg border border-line bg-surface px-2 py-1'
            value={newPhrase}
            onChange={(e) => setNewPhrase(e.target.value)}
            onBlur={() => {
              if (!newPhrase.trim()) setAdding(false);
            }}
          />
          <button
            type='submit'
            className='rounded-lg border border-line px-2 py-1 text-xs'
          >
            {t(`${pk}.addPhrase`)}
          </button>
        </form>
      ) : (
        <button
          type='button'
          className='self-start rounded-lg border border-line px-2 py-1 text-xs'
          onClick={() => setAdding(true)}
        >
          {t(`${pk}.addPhrase`)}
        </button>
      )}
    </>
  );
}

function DemandListControls({
  search,
  setSearch,
  visible,
  data,
  productId,
  filter,
  headers,
  sourceLabel,
  copyAll,
  copy,
  narrow,
  setNarrow,
  newCount,
  projectId,
  run,
}: {
  search: string;
  setSearch: import('react').Dispatch<import('react').SetStateAction<string>>;
  visible: ProductDemandPhrase[];
  data: ProductDemand;
  productId: string;
  filter: string;
  headers: string[];
  sourceLabel: (p: ProductDemandPhrase) => string;
  copyAll: () => Promise<void>;
  copy: string;
  narrow: Narrow;
  setNarrow: import('react').Dispatch<import('react').SetStateAction<Narrow>>;
  newCount: number;
  projectId: string;
  run: (request: () => Promise<ProductDemand>) => Promise<unknown>;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-wrap items-end gap-2'>
      <label className='flex flex-col gap-1 text-xs'>
        <span>{t(`${pk}.search`)}</span>
        <input
          type='search'
          className='rounded-lg border border-line bg-surface px-2 py-1 text-sm'
          placeholder={t(`${pk}.searchPlaceholder`)}
          value={search}
          onChange={(e) => setSearch(e.target.value)}
        />
      </label>
      <button
        type='button'
        className='rounded-lg border border-line px-2 py-1 text-xs disabled:opacity-50'
        disabled={!visible.length}
        onClick={() =>
          download(
            exportFileName(data.name, productId, filter),
            demandCsv(
              [...headers, t(`${pk}.relevance`), t(`${pk}.source.title`)],
              visible.map((p) => ({
                phrase: p.phrase,
                values: [
                  ...p.values,
                  t(
                    `${pk}.relevanceValues.${p.not_relevant ? 'not_relevant' : (p.relevance ?? 'none')}`,
                  ),
                  sourceLabel(p),
                ],
              })),
            ),
          )
        }
      >
        {t(`${pk}.export`)}
      </button>
      <button
        type='button'
        className='rounded-lg border border-line px-2 py-1 text-xs disabled:opacity-50'
        disabled={!visible.length}
        onClick={() => void copyAll()}
      >
        {copy || t(`${pk}.copy`)}
      </button>
      <label className='flex flex-col gap-1 text-xs'>
        <span>{t(`${pk}.source.title`)}</span>
        <select
          aria-label={t(`${pk}.membershipFilter`)}
          className='rounded-lg border border-line bg-surface px-2 py-1 text-sm'
          value={narrow.membership}
          onChange={(e) =>
            setNarrow({
              ...narrow,
              membership: e.target.value as Membership | 'all',
            })
          }
        >
          <option value='all'>{t(`${pk}.membershipAll`)}</option>
          {(['jtbd', 'page', 'both', 'neither'] as const).map((m) => (
            <option key={m} value={m}>
              {t(`${pk}.membership.${m}`)}
            </option>
          ))}
        </select>
      </label>
      {newCount > 0 && (
        <label className='flex items-center gap-1 self-center text-xs'>
          <input
            type='checkbox'
            checked={narrow.newOnly}
            onChange={(e) =>
              setNarrow({ ...narrow, newOnly: e.target.checked })
            }
          />
          {t(`${pk}.newOnly`, { count: newCount })}
        </label>
      )}
      <MetricsImport
        projectId={projectId}
        productId={productId}
        filter={filter}
        last={data.last_import}
        run={run}
      />
    </div>
  );
}

function DemandSortButton({
  field,
  label,
  sort,
  setSort,
}: {
  field: SortField;
  label: string;
  sort: Sort;
  setSort: (sort: Sort) => void;
}) {
  const { t } = useTranslation();
  const active = sort.field === field;
  const next =
    active && sort.direction === 'desc'
      ? t(`${pk}.sortAsc`)
      : t(`${pk}.sortDesc`);
  return (
    <button
      key={field}
      type='button'
      className='text-left'
      aria-pressed={active}
      aria-label={t(`${pk}.sortBy`, { label, next })}
      title={t(`${pk}.sortBy`, { label, next })}
      onClick={() => setSort(nextSort(sort, field))}
    >
      {label}{' '}
      <span aria-hidden='true'>
        {active ? (sort.direction === 'asc' ? '↑' : '↓') : '↕'}
      </span>
    </button>
  );
}

function DemandPhraseTable({
  visible,
  additional,
  bucketLabel,
  pageBlocked,
  run,
  path,
  assign,
  empty,
  sort,
  setSort,
  totals,
}: {
  visible: ProductDemandPhrase[];
  additional: ProductDemandJtbd[];
  bucketLabel: (bucket: string) => string;
  pageBlocked: string | null;
  run: (task: () => Promise<ProductDemand>) => Promise<unknown>;
  path: { params: { path: { id: string; product_id: string } } };
  assign: (phrase: ProductDemandPhrase, bucket: string | null) => void;
  empty: string;
  sort: Sort;
  setSort: (sort: Sort) => void;
  totals: ProductDemand['selections'][number]['totals'] | undefined;
}) {
  const { t } = useTranslation();
  const grid = DEMAND_GRID;
  return (
    <section id='gate1-product-jtbd' className='overflow-x-auto'>
      <div className='flex min-w-[72rem] flex-col gap-2'>
        <div className={`${grid} text-xs text-ink-muted`}>
          <span>{t(`${pk}.keyword`)}</span>
          {METRICS.map((m) => (
            <DemandSortButton
              key={m}
              field={m as SortField}
              label={t(`analytics.demand.metrics.${m}`)}
              sort={sort}
              setSort={setSort}
            />
          ))}
          <span title={t(`${pk}.copyTitle`)} aria-label={t(`${pk}.copyTitle`)}>
            ⧉
          </span>
          <DemandSortButton
            field='relevance'
            label={t(`${pk}.relevance`)}
            sort={sort}
            setSort={setSort}
          />
          <span>{t(`${pk}.source.title`)}</span>
          <span />
        </div>
        {visible.map((p) => (
          <PhraseRow
            key={p.key}
            grid={grid}
            phrase={p}
            additional={additional}
            bucketLabel={bucketLabel}
            pageBlocked={pageBlocked}
            onPage={(on) =>
              void run(() =>
                unwrap(
                  api.POST(
                    `${demandEndpoint}/phrases/${on ? 'to-page' : 'from-page'}`,
                    { ...path, body: { key: p.key } },
                  ),
                ),
              )
            }
            onWordstat={(observation) =>
              run(() =>
                unwrap(
                  api.PUT(`${demandEndpoint}/wordstat`, {
                    ...path,
                    body: { key: p.key, observation },
                  }),
                ),
              )
            }
            onMetric={(metric, value) =>
              void run(() =>
                unwrap(
                  api.PUT(`${demandEndpoint}/metric`, {
                    ...path,
                    body: { key: p.key, metric, value },
                  }),
                ),
              )
            }
            onRename={(value) =>
              void run(() =>
                unwrap(
                  api.POST(`${demandEndpoint}/phrases/rename`, {
                    ...path,
                    body: { key: p.key, value },
                  }),
                ),
              )
            }
            onRemove={() =>
              void run(() =>
                unwrap(
                  api.POST(`${demandEndpoint}/phrases/to-candidates`, {
                    ...path,
                    body: { key: p.key },
                  }),
                ),
              )
            }
            onRelevance={(relevance, notRelevant) =>
              void run(() =>
                unwrap(
                  api.PUT(`${demandEndpoint}/relevance`, {
                    ...path,
                    body: {
                      key: p.key,
                      relevance,
                      not_relevant: notRelevant,
                    },
                  }),
                ),
              )
            }
            onAssign={(bucket) => assign(p, bucket)}
          />
        ))}
        {!visible.length && <p className='text-ink-muted'>{empty}</p>}
        <div
          className={`${grid} border-t border-line pt-2 font-medium`}
          aria-label={t(`${pk}.total`)}
        >
          <span>{t(`${pk}.total`)}</span>
          {totals?.map((x) => (
            <span
              key={x.metric}
              aria-label={`${t(`analytics.demand.metrics.${x.metric}`)}: итог`}
            >
              {x.label}
            </span>
          ))}
        </div>
      </div>
    </section>
  );
}

function DemandBenchmarks({
  benchmarks,
}: {
  benchmarks: ProductDemand['selections'][number]['benchmarks'] | undefined;
}) {
  return (
    <ul className='flex flex-col gap-1 text-xs'>
      {benchmarks?.map((b) => (
        <li key={b.kind} data-level={b.level} className='flex gap-2'>
          <span
            aria-hidden='true'
            className={`mt-1 size-2 shrink-0 rounded-full ${
              b.level === 'ready'
                ? 'bg-status-ready'
                : b.level === 'problem'
                  ? 'bg-status-problem'
                  : b.level === 'attention'
                    ? 'bg-status-progress'
                    : 'bg-ink-faint'
            }`}
          />
          <div>
            <strong className='font-medium'>{b.title}</strong>
            {b.notes.map((n) => (
              <span key={n} className='block text-ink-muted'>
                {n}
              </span>
            ))}
          </div>
        </li>
      ))}
    </ul>
  );
}

function DemandFilterBar({
  tabs,
  filter,
  setFilter,
  count,
  additional,
  data,
  serial,
  setError,
  path,
  invalidate,
}: {
  tabs: [string, string][];
  filter: string;
  setFilter: import('react').Dispatch<import('react').SetStateAction<string>>;
  count: (key: string) => number;
  additional: ProductDemand['jtbd'];
  data: ProductDemand;
  serial: ReturnType<typeof useSerial>;
  setError: import('react').Dispatch<unknown>;
  path: { params: { path: { id: string; product_id: string } } };
  invalidate: () => Promise<void>;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-wrap items-center gap-2'>
      <div
        role='group'
        aria-label={t(`${pk}.filterGroup`)}
        className='flex flex-wrap gap-1'
      >
        {tabs.map(([key, label]) => (
          <button
            key={key}
            type='button'
            aria-pressed={filter === key}
            className={`rounded-lg border px-2 py-1 text-xs ${filter === key ? 'border-brand bg-brand/10' : 'border-line'}`}
            onClick={() => setFilter(key)}
          >
            {label} <b>{count(key)}</b>
          </button>
        ))}
      </div>
      {additional.length < 3 && (
        <button
          type='button'
          className='rounded-lg border border-line px-2 py-1 text-xs disabled:opacity-50'
          disabled={!data.jtbd.length}
          title={data.jtbd.length ? undefined : t(`${pk}.addJtbdDisabled`)}
          onClick={() =>
            void serial(async () => {
              setError(null);
              try {
                const created = await unwrap(
                  api.POST(
                    '/api/projects/{id}/products/{product_id}/jtbd',
                    path,
                  ),
                );
                setFilter(`additional:${created.id}`);
              } catch (e) {
                setError(e);
              }
              await invalidate();
            })
          }
        >
          {t(`${pk}.addJtbd`)}
        </button>
      )}
    </div>
  );
}

function PhraseRow({
  grid,
  phrase,
  additional,
  bucketLabel,
  pageBlocked,
  onPage,
  onMetric,
  onWordstat,
  onRename,
  onRemove,
  onRelevance,
  onAssign,
}: {
  grid: string;
  phrase: ProductDemandPhrase;
  additional: ProductDemandJtbd[];
  bucketLabel: (bucket: string) => string;
  /** Why «Семантика страницы» cannot be ticked (`null` = it can). */
  pageBlocked: string | null;
  onPage: (on: boolean) => void;
  onMetric: (metric: DemandMetric, value: string) => void;
  onWordstat: (
    observation: Schemas['FrequencyObservation'] | null,
  ) => Promise<unknown> | void;
  onRename: (value: string) => void;
  onRemove: () => void;
  onRelevance: (value: Rating | null, notRelevant: boolean) => void;
  onAssign: (bucket: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <div
      className={grid}
      data-phrase={phrase.key}
      data-not-relevant={phrase.not_relevant || undefined}
    >
      <div className='min-w-0 space-y-1'>
        {phrase.stored ? (
          <input
            key={phrase.phrase}
            aria-label={t(`${pk}.keyword`)}
            className={`rounded-lg border border-line bg-surface px-2 py-1 ${phrase.not_relevant ? 'text-ink-muted line-through' : ''}`}
            defaultValue={phrase.phrase}
            onBlur={(e) => {
              const value = e.target.value.trim();
              if (value && value !== phrase.phrase) onRename(value);
            }}
          />
        ) : (
          <span
            className={`rounded-lg border border-line bg-canvas px-2 py-1 ${phrase.not_relevant ? 'text-ink-muted line-through' : ''}`}
          >
            {phrase.phrase}
          </span>
        )}
        <FrequencyReadout
          frequency={phrase.frequency}
          intent={phrase.intent}
          relevance={phrase.relevance}
        />
        <WordstatEditor
          phraseKey={phrase.key}
          frequency={phrase.frequency}
          save={onWordstat}
        />
      </div>
      <MetricInputs
        values={phrase.values}
        anomaly={phrase.anomaly}
        onMetric={onMetric}
      />
      <CopyButton phrase={phrase.phrase} />
      <RelevanceSelect
        phrase={phrase.phrase}
        relevance={phrase.relevance}
        notRelevant={phrase.not_relevant}
        onRelevance={onRelevance}
      />
      <SourceCell
        phrase={phrase}
        additional={additional}
        bucketLabel={bucketLabel}
        pageBlocked={pageBlocked}
        onAssign={onAssign}
        onPage={onPage}
      />
      <button
        type='button'
        className='rounded border border-line px-1.5 py-1 text-ink-muted hover:text-ink'
        aria-label={t(`${pk}.removeOf`, { phrase: phrase.phrase })}
        title={t(`${pk}.remove`)}
        onClick={onRemove}
      >
        ×
      </button>
    </div>
  );
}

/**
 * «Источник»: where the phrase goes (its JTBD group and «Семантика страницы»), set by hand in a popover, and below
 * it where the phrase came from (links to Gate 0, «Кандидаты из карточки», the page; «Импорт · новая»).
 */
function SourceCell({
  phrase,
  additional,
  bucketLabel,
  pageBlocked,
  onAssign,
  onPage,
}: {
  phrase: ProductDemandPhrase;
  additional: ProductDemandJtbd[];
  bucketLabel: (bucket: string) => string;
  pageBlocked: string | null;
  onAssign: (bucket: string) => void;
  onPage: (on: boolean) => void;
}) {
  const { t } = useTranslation();
  const anchor = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useRememberedDisclosure(
    `demand-phrase:${phrase.key}`,
    false,
  );
  const jtbd =
    phrase.bucket === 'primary' || phrase.bucket.startsWith('additional:')
      ? phrase.bucket
      : 'pending';
  const label = [jtbd === 'pending' ? t(`${pk}.outside`) : bucketLabel(jtbd)]
    .concat(phrase.on_page ? [t(`${pk}.source.page`)] : [])
    .join(' · ');
  const groups: [string, string][] = [
    ['pending', t(`${pk}.outside`)],
    ['primary', bucketLabel('primary')],
    ...additional.map((j): [string, string] => [
      `additional:${j.id}`,
      t(`${pk}.jtbdN`, { n: j.number }),
    ]),
  ];
  const origins = phrase.sources;
  return (
    <div className='flex min-w-0 flex-col gap-1'>
      <button
        ref={anchor}
        type='button'
        aria-haspopup='dialog'
        aria-expanded={open}
        aria-label={t(`${pk}.source.of`, {
          phrase: phrase.phrase,
          value: label,
        })}
        className={`flex items-center justify-between gap-1 rounded-lg border bg-surface px-2 py-1 text-left text-xs ${
          phrase.membership === 'both' ? 'border-brand' : 'border-line'
        }`}
        onClick={() => setOpen(!open)}
      >
        <span className='truncate'>{label}</span>
        <span aria-hidden='true'>▾</span>
      </button>
      <small className='flex flex-wrap items-center gap-x-1 text-xs text-ink-muted'>
        {origins.map((s, i) => (
          <span key={s}>
            {i > 0 && <span aria-hidden='true'>· </span>}
            <button
              type='button'
              className='underline'
              title={t(`${pk}.sourceTitle`)}
              onClick={() =>
                s === 'gate0' ? jump('product') : openPage(SOURCE_TARGETS[s])
              }
            >
              {t(`${pk}.sources.${s}`)} <span aria-hidden='true'>↗</span>
            </button>
          </span>
        ))}
        {phrase.new_from_import && (
          <span
            className='rounded-full border border-status-progress px-1.5'
            title={t(`${pk}.newFromImportHint`)}
          >
            {t(`${pk}.source.importedNew`)}
          </span>
        )}
        {!origins.length && !phrase.new_from_import && phrase.stored && (
          <span>{t(`${pk}.source.analysis`)}</span>
        )}
      </small>
      <Popover
        anchor={anchor}
        open={open}
        onClose={() => setOpen(false)}
        align='end'
        role='dialog'
        aria-label={t(`${pk}.source.title`)}
        className='flex w-64 flex-col gap-3 text-sm'
      >
        <fieldset className='flex flex-col gap-1'>
          <legend className='mb-1 text-xs text-ink-muted'>
            {t(`${pk}.source.jtbd`)}
          </legend>
          {groups.map(([value, text]) => (
            <label key={value} className='flex items-center gap-2'>
              <input
                type='radio'
                name={`jtbd-${phrase.key}`}
                checked={jtbd === value}
                onChange={() => onAssign(value)}
              />
              {text}
            </label>
          ))}
        </fieldset>
        <label
          className='flex items-start gap-2 border-t border-line pt-2'
          title={pageBlocked ?? undefined}
        >
          <input
            type='checkbox'
            className='mt-1'
            checked={phrase.on_page}
            disabled={!phrase.on_page && !!pageBlocked}
            onChange={(e) => onPage(e.target.checked)}
          />
          <span className='flex flex-col'>
            {t(`${pk}.source.page`)}
            {!phrase.on_page && pageBlocked && (
              <small className='text-xs text-ink-muted'>{pageBlocked}</small>
            )}
          </span>
        </label>
      </Popover>
    </div>
  );
}

/** The text above the table: the tab's explanation or its JTBD. */
function JtbdContext({
  projectId,
  filter,
  jtbd,
  count,
  runJtbd,
  onDeleted,
}: {
  projectId: string;
  filter: string;
  jtbd: ProductDemandJtbd[];
  count: number;
  runJtbd: (
    task: () => Promise<unknown>,
    after?: () => void,
  ) => Promise<unknown>;
  onDeleted: () => void;
}) {
  const { t } = useTranslation();
  const finalLink = (
    <button
      type='button'
      className='self-start text-xs underline'
      onClick={() =>
        document
          .getElementById('gate1-product-jtbd')
          ?.scrollIntoView({ behavior: 'smooth', block: 'center' })
      }
    >
      {t(`${pk}.finalLink`, { phrases: t(`${pk}.phrases`, { count }) })}
    </button>
  );
  if (filter === 'all')
    return <p className='text-xs text-ink-muted'>{t(`${pk}.contextAll`)}</p>;
  if (filter === 'outside')
    return (
      <p className='text-xs text-ink-muted'>{t(`${pk}.contextOutside`)}</p>
    );
  if (filter === 'primary') {
    const main = jtbd[0];
    const value =
      main && (main.situation || main.desired_action || main.result)
        ? main.sentence.replace(/…/g, '').trim()
        : '';
    return (
      <div className='flex flex-col gap-1'>
        <strong>{t(`${pk}.primaryTitle`)}</strong>
        <small className='text-xs text-ink-muted'>
          {t(`${pk}.primaryNote`)}
        </small>
        <div className='rounded-lg border border-line bg-canvas px-2 py-1'>
          {value ? main?.sentence : t(`${pk}.notFilled`)}
        </div>
        {finalLink}
      </div>
    );
  }
  const entry = jtbd.find((j) => `additional:${j.id}` === filter);
  if (!entry) return null;
  const parts = [
    ['situation', t(`${pk}.situation`)],
    ['desired_action', t(`${pk}.desired`)],
    ['result', t(`${pk}.result`)],
  ] as const;
  return (
    <div className='flex flex-col gap-2'>
      <div className='flex items-center justify-between gap-2'>
        <strong>{t(`${pk}.jtbdN`, { n: entry.number })}</strong>
        <button
          type='button'
          className='rounded-lg border border-line px-2 py-1 text-xs'
          onClick={() =>
            void runJtbd(
              () =>
                unwrap(
                  api.DELETE('/api/projects/{id}/jtbd/{jtbd_id}', {
                    params: { path: { id: projectId, jtbd_id: entry.id } },
                  }),
                ),
              onDeleted,
            )
          }
        >
          {t(`${pk}.deleteJtbd`)}
        </button>
      </div>
      <div className='grid gap-2 sm:grid-cols-3'>
        {parts.map(([field, label]) => (
          <label key={field} className='flex flex-col gap-1 text-xs'>
            <span>{label}</span>
            <textarea
              key={`${field}:${entry.version}`}
              rows={1}
              className='rounded-lg border border-line bg-surface px-2 py-1 text-sm'
              defaultValue={entry[field]}
              onBlur={(e) => {
                const value = e.target.value.trim();
                if (value === entry[field].trim()) return;
                void runJtbd(() =>
                  unwrap(
                    api.PATCH('/api/projects/{id}/jtbd/{jtbd_id}', {
                      params: {
                        path: { id: projectId, jtbd_id: entry.id },
                        header: { 'If-Match': String(entry.version) },
                      },
                      body: {
                        situation: entry.situation || null,
                        desired_action: entry.desired_action || null,
                        result: entry.result || null,
                        [field]: value || null,
                      },
                    }),
                  ),
                );
              }}
            />
          </label>
        ))}
      </div>
      <small className='text-xs text-ink-muted'>{t(`${pk}.sentence`)}</small>
      <div className='rounded-lg border border-line bg-canvas px-2 py-1'>
        {entry.sentence}
      </div>
      {finalLink}
    </div>
  );
}
