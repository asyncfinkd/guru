import {
  Disclosure as RememberedDetails,
  useRememberedDisclosure,
} from '../../components/disclosure';
import { useClipboard } from '../../lib/clipboard';
import {
  type ProductComparison,
  type ProductComparisonPhrase,
  type ProductCompetitor,
  type ProductCompetitorKind,
  type ProductCompetitorPatch,
  type ProductCriterion,
  type ProductCriterionAnswer,
  unwrap,
} from '@guru/api-client';
import { queryOptions, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  type FormEvent,
  type ReactNode,
  useEffect,
  useRef,
  useState,
} from 'react';
import { Trans, useTranslation } from 'react-i18next';

import { Alert, Card, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { useInvalidateProject, useSerial } from '../../lib/autosave';
import { jump } from '../starting-point/company-foundation-model';
import { StatusPill } from '../starting-point/status-pill';
import { ProductPhoto } from './product-comparison-photo';
import { openPage } from './product-demand-model';
import {
  canGoNext,
  cleanPrice,
  columnsPage,
  currentPhrase,
  looksLikeDomain,
  NARROW_WIDTH,
  nextPhrase,
  pageSize,
  processed,
  queriesDefault,
  type QueriesView,
  queryRows,
  searchUrl,
  sortQueries,
  sourceUrl,
} from './product-comparison-view';

const pk = 'analytics.productComparison';
const KINDS: ProductCompetitorKind[] = [
  'direct',
  'substitute',
  'potential',
  'unrelated',
  'unclassified',
];
const inputClass =
  'w-full rounded-lg border border-line bg-surface px-2 py-1.5 text-sm text-ink';
const smallButton =
  'rounded-lg border border-line px-2 py-1 text-xs disabled:opacity-50';

const productComparisonQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-comparison', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/comparison', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

/** «Наш источник» link of a criterion. */
function openSource(source: ProductCriterion['source']) {
  if (source === 'geography') jump('basic-info');
  else if (['segment', 'phrases', 'jtbd', 'offer'].includes(source))
    jump('product');
  else if (source !== 'channels') openPage('product-card-block');
}

/**
 * Gate 1 «Сравнение проектов · Продукт/Услуга» (docs/domain/01-gates-0-2.md «Сравнение проектов · Продукт/Услуга»).
 */
export function ProductComparisonBlock({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const query = productComparisonQuery(projectId, productId);
  const comparison = useQuery(query);
  const invalidate = useInvalidateProject(projectId);
  const serial = useSerial();
  const [error, setError] = useState<unknown>(null);
  const [chosen, setChosen] = useState<string | null>(null);
  const [notice, setNotice] = useState('');
  const [expanded, setExpanded] = useRememberedDisclosure(
    'product-expanded-competitor',
    '',
  );
  const [formOpen, setFormOpen] = useState(false);
  const [undo, setUndo] = useState<{
    id: string;
    key: string;
    name: string;
  } | null>(null);
  const gridRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!undo) return;
    const timer = setTimeout(() => setUndo(null), 6000);
    return () => clearTimeout(timer);
  }, [undo]);

  if (comparison.isError)
    return <Alert>{errorMessage(comparison.error, t('errors.generic'))}</Alert>;
  if (!comparison.data) return <Skeleton className='h-24 w-full rounded-xl' />;
  const data = comparison.data;
  const path = { params: { path: { id: projectId, product_id: productId } } };
  const base = '/api/projects/{id}/products/{product_id}/comparison';
  const one = (id: string) => ({
    params: {
      path: { id: projectId, product_id: productId, competitor_id: id },
    },
  });

  /** Writes answer with the whole block; the relevance write also refreshes «Семантика и спрос». */
  const run = (
    task: () => Promise<ProductComparison | unknown>,
    after?: () => void,
  ) =>
    serial(async () => {
      setError(null);
      try {
        const result = await task();
        if (result && typeof result === 'object' && 'competitors' in result)
          queryClient.setQueryData(query.queryKey, result as ProductComparison);
        else await queryClient.invalidateQueries({ queryKey: query.queryKey });
        after?.();
      } catch (e) {
        setError(e);
        void invalidate();
      }
    });
  const patch = (id: string, body: ProductCompetitorPatch) =>
    run(() =>
      unwrap(
        api.PATCH(`${base}/competitors/{competitor_id}`, { ...one(id), body }),
      ),
    );
  const setFound = (id: string, key: string, found: boolean) =>
    run(() =>
      unwrap(
        api.PUT(`${base}/competitors/{competitor_id}/found`, {
          ...one(id),
          body: { key, found },
        }),
      ),
    );
  const setRelevance = (key: string, value: string) =>
    serial(async () => {
      setError(null);
      try {
        await unwrap(
          api.PUT('/api/projects/{id}/products/{product_id}/demand/relevance', {
            ...path,
            body: {
              key,
              relevance: (value || null) as 'high' | 'medium' | 'low' | null,
            },
          }),
        );
      } catch (e) {
        setError(e);
      }
      await invalidate();
    });

  const phrases = data.phrases;
  const current = currentPhrase(phrases, chosen);
  const typeLabel = (kind: ProductCompetitorKind) => t(`${pk}.typeOne.${kind}`);

  return (
    <Card className='p-0' id='product-comparison-block'>
      <RememberedDetails
        preference='product-comparison:ProductComparisonBlock'
        className='group'
      >
        <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4'>
          <span>
            <span className='block font-semibold'>{t(`${pk}.title`)}</span>
            <small className='text-xs text-ink-muted'>{data.name}</small>
          </span>
          <span className='flex flex-wrap items-center gap-2 text-xs text-ink-muted'>
            <StatusPill status={data.status} />
            <span>
              {t(`${pk}.answers`, {
                filled: data.filled,
                total: data.total,
                columns: data.competitors.length,
              })}
            </span>
            <i className='group-open:hidden'>{t(`${pk}.expand`)}</i>
            <i className='hidden group-open:inline'>{t(`${pk}.collapse`)}</i>
          </span>
        </summary>
        <div className='flex flex-col gap-4 border-t border-line p-4 text-sm'>
          {error ? (
            <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
          ) : null}
          {!current ? (
            <section className='flex flex-col gap-1 rounded-lg border border-line p-3'>
              <strong>{t(`${pk}.guide.title`)}</strong>
              <p className='text-ink-muted'>{t(`${pk}.guide.noPhrases`)}</p>
              <button
                type='button'
                className='self-start text-brand hover:underline'
                onClick={() => openPage('product-demand-block')}
              >
                {t(`${pk}.guide.openSource`)}
              </button>
            </section>
          ) : (
            <Guide
              data={data}
              current={current}
              typeLabel={typeLabel}
              notice={notice}
              expanded={expanded}
              formOpen={formOpen}
              undo={undo}
              onPick={(key) => {
                setChosen(key);
                setNotice('');
              }}
              onForm={setFormOpen}
              onExpand={(id) => setExpanded((e) => (e === id ? '' : id))}
              onFinish={() =>
                void run(() =>
                  unwrap(
                    api.POST(`${base}/finish`, {
                      ...path,
                      body: { key: current.key },
                    }),
                  ),
                )
              }
              onNext={() => {
                setChosen(nextPhrase(phrases, current.key)?.key ?? null);
                setNotice('');
              }}
              onShow={() =>
                void run(() =>
                  unwrap(
                    api.PUT(`${base}/selected`, {
                      ...path,
                      body: { key: current.key, selected: !current.selected },
                    }),
                  ),
                )
              }
              onRelevance={(value) => void setRelevance(current.key, value)}
              onAdd={(body) =>
                serial(async () => {
                  setError(null);
                  try {
                    const added = await unwrap(
                      api.POST(`${base}/competitors`, { ...path, body }),
                    );
                    setNotice(added.notice);
                    setExpanded(added.id);
                    setFormOpen(false);
                  } catch (e) {
                    await queryClient.invalidateQueries({
                      queryKey: query.queryKey,
                    });
                    throw e;
                  }
                  await queryClient.invalidateQueries({
                    queryKey: query.queryKey,
                  });
                })
              }
              onFound={(c, found) => {
                void setFound(c.id, current.key, found);
                setUndo(
                  found ? null : { id: c.id, key: current.key, name: c.title },
                );
              }}
              onUndo={() => {
                if (undo) void setFound(undo.id, undo.key, true);
                setUndo(null);
              }}
              onFoundKey={(c, key, found) => void setFound(c.id, key, found)}
              onDelete={(c) =>
                void run(() =>
                  unwrap(
                    api.DELETE(
                      `${base}/competitors/{competitor_id}`,
                      one(c.id),
                    ),
                  ).then(() => null),
                )
              }
              onPatch={(c, body) => patch(c.id, body)}
              onCriteria={() =>
                gridRef.current?.scrollIntoView({
                  behavior: 'smooth',
                  block: 'start',
                })
              }
            />
          )}
          {phrases.length > 0 && (
            <Queries
              data={data}
              typeLabel={typeLabel}
              onGo={(key) => setChosen(key)}
            />
          )}
          <div ref={gridRef}>
            <Grid
              data={data}
              onPatch={(c, body) => patch(c.id, body)}
              onOwn={(criterion, value) =>
                void run(() =>
                  unwrap(
                    api.PUT(`${base}/own`, {
                      ...path,
                      body: { criterion, value },
                    }),
                  ),
                )
              }
              onEdit={(c) => {
                setExpanded(c.id);
                document
                  .getElementById(`product-match-${c.id}`)
                  ?.scrollIntoView({ behavior: 'smooth', block: 'center' });
              }}
            />
          </div>
        </div>
      </RememberedDetails>
    </Card>
  );
}

type AddBody = {
  key: string;
  domain: string;
  name: string;
  title: string;
  description: string;
  rating: string;
  reviews: string;
  price: string;
  landing_url: string;
  product: string;
  ctas: string[];
  image: string;
  kind?: string | null;
  similar?: boolean | null;
  without_landing: boolean;
};

function Guide(props: {
  data: ProductComparison;
  current: ProductComparisonPhrase;
  typeLabel: (k: ProductCompetitorKind) => string;
  notice: string;
  expanded: string;
  formOpen: boolean;
  undo: { name: string } | null;
  onPick: (key: string) => void;
  onForm: (open: boolean) => void;
  onExpand: (id: string) => void;
  onFinish: () => void;
  onNext: () => void;
  onShow: () => void;
  onRelevance: (value: string) => void;
  onAdd: (body: AddBody) => Promise<unknown>;
  onFound: (c: ProductCompetitor, found: boolean) => void;
  onUndo: () => void;
  onFoundKey: (c: ProductCompetitor, key: string, found: boolean) => void;
  onDelete: (c: ProductCompetitor) => void;
  onPatch: (
    c: ProductCompetitor,
    body: ProductCompetitorPatch,
  ) => Promise<unknown>;
  onCriteria: () => void;
}) {
  const { t } = useTranslation();
  const k = `${pk}.guide`;
  const { data, current } = props;
  const { copy, status } = useClipboard(1600);
  const [matchesOpen, setMatchesOpen] = useRememberedDisclosure(
    'product-matches',
    true,
  );
  const phrases = data.phrases;
  const counts = current.counts;
  return (
    <section className='flex flex-col gap-3 rounded-lg border border-line p-3'>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <strong>{t(`${k}.title`)}</strong>
        <QueryNavigator
          phrases={phrases}
          current={current}
          onPick={props.onPick}
        />
      </div>
      <p className='text-xs text-ink-muted'>{t(`${k}.text`)}</p>
      <div className='flex flex-col'>
        <strong className='text-base'>{current.phrase}</strong>
        <small className='text-ink-muted'>
          {current.frequency == null
            ? t(`${k}.frequencyNone`)
            : t(`${k}.frequency`, {
                value: current.frequency.toLocaleString('ru-RU'),
              })}
        </small>
      </div>
      <div className='flex flex-wrap gap-2'>
        <button
          type='button'
          className={smallButton}
          aria-expanded={props.formOpen}
          onClick={() => props.onForm(!props.formOpen)}
        >
          {t(`${k}.addCompetitor`)}
        </button>
        <button
          type='button'
          className={smallButton}
          onClick={() => void copy(current.phrase)}
        >
          {t(
            status === 'error'
              ? 'errors.clipboard'
              : `${k}.${status === 'copied' ? 'copied' : 'copy'}`,
          )}
        </button>
        <button
          type='button'
          className={smallButton}
          disabled={current.finished}
          onClick={props.onFinish}
        >
          {current.finished ? t(`${k}.finished`) : t(`${k}.finish`)}
        </button>
        <button
          type='button'
          className={smallButton}
          disabled={!canGoNext(current, phrases.length)}
          onClick={props.onNext}
        >
          {t(`${k}.next`)}
        </button>
      </div>
      {props.formOpen && (
        <CompetitorForm
          data={data}
          phraseKey={current.key}
          onCancel={() => props.onForm(false)}
          onSubmit={props.onAdd}
        />
      )}
      <div className='flex flex-wrap items-center gap-3'>
        {current.finished ? (
          <>
            <label className='flex items-center gap-2 text-xs text-ink-muted'>
              {t('analytics.comparison.relevance.label')}
              <select
                className='h-8 rounded-lg border border-line bg-surface px-2 text-sm text-ink'
                aria-label={`${t('analytics.comparison.relevance.label')} ${current.phrase}`}
                value={current.relevance ?? ''}
                onChange={(e) => props.onRelevance(e.target.value)}
              >
                <option value=''>
                  {t('analytics.comparison.relevance.none')}
                </option>
                <option value='high'>
                  {t('analytics.comparison.relevance.high')}
                </option>
                <option value='medium'>
                  {t('analytics.comparison.relevance.medium')}
                </option>
                <option value='low'>
                  {t('analytics.comparison.relevance.low')}
                </option>
              </select>
            </label>
            <button
              type='button'
              className={smallButton}
              aria-pressed={current.selected}
              onClick={props.onShow}
            >
              {current.selected ? t(`${k}.hide`) : t(`${k}.show`)}
            </button>
          </>
        ) : (
          <small className='text-ink-muted'>{t(`${k}.afterFinish`)}</small>
        )}
      </div>
      {current.finished && (
        <div className='flex flex-wrap gap-x-4 gap-y-1 text-xs' role='status'>
          <span>{t(`${k}.found`, { count: counts.total })}</span>
          {KINDS.map((kind) => (
            <span key={kind}>
              {t(`${pk}.types.${kind}`)}: <strong>{counts[kind]}</strong>
            </span>
          ))}
        </div>
      )}
      {props.notice && (
        <small role='status' className='text-ink-muted'>
          {props.notice}
        </small>
      )}
      {props.undo && (
        <div
          role='status'
          className='flex items-center gap-3 rounded-lg bg-canvas px-3 py-2 text-xs'
        >
          <span>{t(`${k}.unmarked`, { name: props.undo.name })}</span>
          <button
            type='button'
            className='text-brand hover:underline'
            onClick={props.onUndo}
          >
            {t(`${k}.undo`)}
          </button>
        </div>
      )}
      <div className='rounded-lg border border-line'>
        <div className='flex flex-wrap items-center justify-between gap-2 px-3 py-2'>
          <button
            type='button'
            className='font-medium'
            aria-expanded={matchesOpen}
            onClick={() => setMatchesOpen((o) => !o)}
          >
            {t(`${k}.matches`, { count: data.competitors.length })}
          </button>
          <span className='text-xs text-ink-muted' aria-live='polite'>
            {t(`${k}.found`, { count: counts.total })}
          </span>
        </div>
        {matchesOpen && (
          <div className='flex flex-col gap-2 border-t border-line p-3'>
            {data.competitors.length === 0 && (
              <small className='text-ink-muted'>{t(`${k}.noMatches`)}</small>
            )}
            {data.competitors.map((c) => (
              <Match
                key={c.id}
                data={data}
                competitor={c}
                current={current}
                expanded={props.expanded === c.id}
                onExpand={() => props.onExpand(c.id)}
                onFound={(found) => props.onFound(c, found)}
                onFoundKey={(key, found) => props.onFoundKey(c, key, found)}
                onDelete={() => props.onDelete(c)}
                onPatch={(body) => props.onPatch(c, body)}
                onCriteria={props.onCriteria}
              />
            ))}
          </div>
        )}
      </div>
    </section>
  );
}

function QueryNavigator({
  phrases,
  current,
  onPick,
}: {
  phrases: ProductComparisonPhrase[];
  current: ProductComparisonPhrase;
  onPick: (key: string) => void;
}) {
  const { t } = useTranslation();
  const k = `${pk}.guide`;
  const [open, setOpen] = useState(false);
  const done = phrases.filter(processed).length;
  const index = phrases.findIndex((p) => p.key === current.key) + 1;
  return (
    <div className='relative'>
      <button
        type='button'
        className='flex items-center gap-3 rounded-lg border border-line px-3 py-1.5 text-xs'
        aria-expanded={open}
        aria-label={t(`${k}.navLabel`, {
          processed: done,
          total: phrases.length,
        })}
        onClick={() => setOpen((o) => !o)}
        onKeyDown={(e) => e.key === 'Escape' && setOpen(false)}
      >
        <span>
          <Trans
            i18nKey={`${k}.processed`}
            values={{ processed: done, total: phrases.length }}
            components={{ strong: <strong /> }}
          />
        </span>
        <span className='text-ink-muted'>
          {t(`${k}.position`, { index, total: phrases.length })}
        </span>
        <span
          className='h-1.5 w-16 overflow-hidden rounded-full bg-canvas'
          aria-hidden
        >
          <span
            className='block h-full bg-brand'
            style={{
              width: `${phrases.length ? (done / phrases.length) * 100 : 0}%`,
            }}
          />
        </span>
      </button>
      {open && (
        <div className='absolute right-0 z-20 mt-1 max-h-80 w-96 overflow-y-auto rounded-lg border border-line bg-surface p-1 shadow-lg'>
          {phrases.map((p, i) => (
            <button
              key={p.key}
              type='button'
              aria-current={p.key === current.key}
              className={`flex w-full flex-col gap-1 rounded-md px-3 py-2 text-left text-xs hover:bg-canvas ${p.key === current.key ? 'bg-canvas' : ''}`}
              onClick={() => {
                setOpen(false);
                onPick(p.key);
              }}
            >
              <span className='flex items-center gap-2'>
                <span className='text-ink-muted'>{i + 1}</span>
                <strong className='flex-1 text-sm'>{p.phrase}</strong>
                <small className='text-ink-muted'>
                  {processed(p) ? t(`${k}.navProcessed`) : t(`${k}.navPending`)}
                </small>
              </span>
              <span className='flex flex-wrap gap-x-3 text-ink-muted'>
                <span>{t(`${k}.found`, { count: p.counts.total })}</span>
                {KINDS.slice(0, 4).map((kind) => (
                  <span key={kind}>
                    {t(`${pk}.types.${kind}`)}: <b>{p.counts[kind]}</b>
                  </span>
                ))}
              </span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

/** A text saved on blur. */
function Saved({
  value,
  label,
  placeholder,
  multiline,
  className = inputClass,
  inputMode,
  onSave,
}: {
  value: string;
  label: string;
  placeholder?: string;
  multiline?: boolean;
  className?: string;
  inputMode?: 'decimal' | 'numeric' | 'url';
  onSave: (value: string) => unknown;
}) {
  const [draft, setDraft] = useState(value);
  const [base, setBase] = useState(value);
  if (value !== base) {
    setBase(value);
    setDraft(value);
  }
  const props = {
    'aria-label': label,
    placeholder,
    value: draft,
    onChange: (e: { target: { value: string } }) => setDraft(e.target.value),
    onBlur: () => {
      if (draft !== value) void onSave(draft);
    },
  };
  return multiline ? (
    <textarea {...props} rows={2} className={`${className} resize-y`} />
  ) : (
    <input {...props} inputMode={inputMode} className={className} />
  );
}

function Choice({
  name,
  options,
  value,
  note,
  onChange,
}: {
  name: string;
  options: [string, string][];
  value: string;
  note?: string;
  onChange: (value: string) => void;
}) {
  return (
    <div className='flex flex-col gap-1' role='group'>
      <div className='flex flex-wrap gap-1'>
        {options.map(([key, label]) => (
          <label
            key={key}
            className={`cursor-pointer rounded-full border px-3 py-1 text-xs ${value === key ? 'border-ink bg-ink text-surface' : 'border-line'}`}
          >
            <input
              type='radio'
              className='sr-only'
              name={name}
              value={key}
              checked={value === key}
              onChange={() => onChange(key)}
            />
            {label}
          </label>
        ))}
      </div>
      {note && <small className='text-xs text-ink-muted'>{note}</small>}
    </div>
  );
}

type CtaRow = { id: number; value: string };

function createCtaRows(values: string[], previous: CtaRow[] = []): CtaRow[] {
  const available = previous.slice();
  let nextId = previous.reduce((max, row) => Math.max(max, row.id), 0) + 1;
  return (values.length ? values : ['']).map((value) => {
    const index = available.findIndex((row) => row.value === value);
    if (index >= 0) {
      const [existing] = available.splice(index, 1);
      if (existing) return existing;
    }
    return { id: nextId++, value };
  });
}

function appendCta(rows: CtaRow[]): CtaRow[] {
  const id = rows.reduce((max, row) => Math.max(max, row.id), 0) + 1;
  return [...rows, { id, value: '' }];
}

function CompetitorForm({
  data,
  phraseKey,
  onCancel,
  onSubmit,
}: {
  data: ProductComparison;
  phraseKey: string;
  onCancel: () => void;
  onSubmit: (body: AddBody) => Promise<unknown>;
}) {
  const { t } = useTranslation();
  const k = `${pk}.form`;
  const [f, setF] = useState({
    domain: '',
    title: '',
    description: '',
    rating: '',
    reviews: '',
    price: '',
    landing_url: '',
    name: '',
    product: '',
  });
  const [ctas, setCtas] = useState(() => createCtaRows([]));
  const [image, setImage] = useState('');
  const [kind, setKind] = useState('');
  const [similar, setSimilar] = useState('');
  const [error, setError] = useState('');
  const set = (key: keyof typeof f) => (e: { target: { value: string } }) => {
    setError('');
    setF((x) => ({
      ...x,
      [key]: key === 'price' ? cleanPrice(e.target.value) : e.target.value,
    }));
  };
  const site = looksLikeDomain(f.domain);
  const known = site
    ? data.known.find((x) => x.site_domain === site)
    : undefined;
  const submit = (withoutLanding: boolean) => (e?: FormEvent) => {
    e?.preventDefault();
    void onSubmit({
      key: phraseKey,
      ...f,
      ctas: ctas.map((row) => row.value),
      image,
      kind: kind || null,
      similar: similar === '' ? null : similar === 'yes',
      without_landing: withoutLanding,
    }).catch((err: unknown) =>
      setError(errorMessage(err, t('errors.generic'))),
    );
  };
  const field = (
    key: keyof typeof f,
    label: string,
    placeholder?: string,
    multiline = false,
  ) => (
    <label className='flex flex-col gap-1 text-xs text-ink-muted'>
      {label}
      {multiline ? (
        <textarea
          className={`${inputClass} resize-y`}
          rows={2}
          placeholder={placeholder}
          value={f[key]}
          onChange={set(key)}
        />
      ) : (
        <input
          className={inputClass}
          placeholder={placeholder}
          value={f[key]}
          onChange={set(key)}
        />
      )}
    </label>
  );
  return (
    <form
      className='flex flex-col gap-3 rounded-lg border border-line bg-canvas/40 p-3'
      onSubmit={submit(false)}
    >
      <section className='flex flex-col gap-2'>
        <h4 className='text-xs font-semibold uppercase text-ink-muted'>
          {t(`${k}.serp`)}
        </h4>
        <small className='text-xs text-ink-muted'>
          {t(`${k}.previewNote`)}
        </small>
        <div className='grid gap-2 sm:grid-cols-2'>
          {field('title', t(`${k}.title`), t(`${k}.titlePlaceholder`), true)}
          <div className='flex flex-col gap-1'>
            {field('domain', t(`${k}.domain`), 'example.ru')}
            {known && (
              <small className='text-xs text-ink-muted' aria-live='polite'>
                {t(`${k}.known`, {
                  label: known.label,
                  name: known.name || site,
                })}
              </small>
            )}
          </div>
          {field(
            'description',
            t(`${k}.description`),
            t(`${k}.descriptionPlaceholder`),
            true,
          )}
          <div className='grid grid-cols-3 gap-2'>
            {field('rating', t(`${k}.rating`), '0')}
            {field('reviews', t(`${k}.reviews`), '0')}
            {field('price', `${t(`${k}.price`)}, ₽`, '—')}
          </div>
          <div className='flex flex-col gap-1 text-xs text-ink-muted'>
            {t(`${k}.photo.section`)}
            <ProductPhoto
              value={image}
              alt={t(`${k}.photo.alt`)}
              size='h-20 w-20'
              removable
              onChange={async (v) => setImage(v)}
            />
          </div>
        </div>
      </section>
      <section className='flex flex-col gap-2'>
        <h4 className='text-xs font-semibold uppercase text-ink-muted'>
          {t(`${k}.type`)}
        </h4>
        <Choice
          name='product-comparison-draft-type'
          options={[
            ['direct', t(`${k}.direct`)],
            ['substitute', t(`${k}.substitute`)],
          ]}
          value={kind}
          note={t(`${k}.chooseType`)}
          onChange={setKind}
        />
      </section>
      <section className='flex flex-col gap-2'>
        <h4 className='text-xs font-semibold uppercase text-ink-muted'>
          {t(`${k}.landing`)}
        </h4>
        <input
          className={inputClass}
          type='url'
          inputMode='url'
          placeholder={t(`${k}.landingUrl`)}
          aria-label={t(`${k}.landingUrl`)}
          value={f.landing_url}
          onChange={set('landing_url')}
        />
        <div className='grid gap-2 sm:grid-cols-2'>
          {field('name', t(`${k}.name`), t(`${k}.namePlaceholder`))}
          {field('price', `${t(`${k}.price`)}, ₽`, '—')}
          {field('product', t(`${k}.about`), t(`${k}.aboutPlaceholder`), true)}
          <div className='flex flex-col gap-1 text-xs text-ink-muted'>
            {t(`${k}.cta`)}
            {ctas.map(({ id, value }, i) => (
              <div key={id} className='flex gap-1'>
                <input
                  className={inputClass}
                  placeholder={t(`${k}.ctaPlaceholder`)}
                  aria-label={`CTA ${i + 1}`}
                  value={value}
                  onChange={(e) => {
                    const value = e.target.value;
                    setCtas((rows) =>
                      rows.map((row) =>
                        row.id === id ? { ...row, value } : row,
                      ),
                    );
                  }}
                />
                {i > 0 && (
                  <button
                    type='button'
                    className='px-2'
                    aria-label={t(`${k}.removeCta`, { n: i + 1 })}
                    onClick={() =>
                      setCtas((rows) => rows.filter((row) => row.id !== id))
                    }
                  >
                    ×
                  </button>
                )}
              </div>
            ))}
            <button
              type='button'
              className='self-start text-brand hover:underline'
              onClick={() => setCtas(appendCta)}
            >
              {t(`${k}.addCta`)}
            </button>
          </div>
        </div>
        <div className='flex flex-wrap items-center gap-2'>
          <button
            type='button'
            className={smallButton}
            onClick={() => submit(true)()}
          >
            {t(`${k}.withoutLanding`)}
          </button>
          <small className='text-xs text-ink-muted'>
            {t(`${k}.withoutLandingNote`)}
          </small>
        </div>
      </section>
      <section className='flex flex-col gap-2'>
        <h4 className='text-xs font-semibold uppercase text-ink-muted'>
          {t(`${k}.similarity`)}
        </h4>
        <Choice
          name='product-comparison-draft-similarity'
          options={[
            ['yes', t(`${k}.yes`)],
            ['no', t(`${k}.no`)],
            ['', t(`${k}.unset`)],
          ]}
          value={similar}
          note={t(`${k}.similarityNote`)}
          onChange={setSimilar}
        />
      </section>
      {error && (
        <small role='alert' className='text-xs text-danger'>
          {error}
        </small>
      )}
      <div className='flex gap-2'>
        <button
          type='submit'
          className='rounded-lg bg-ink px-3 py-1.5 text-xs text-surface'
        >
          {known?.scope === 'current'
            ? t(`${k}.mark`)
            : known
              ? t(`${k}.reuse`)
              : t(`${k}.add`)}
        </button>
        <button type='button' className={smallButton} onClick={onCancel}>
          {t(`${pk}.guide.cancel`)}
        </button>
      </div>
    </form>
  );
}

function Match({
  data,
  competitor: c,
  current,
  expanded,
  onExpand,
  onFound,
  onFoundKey,
  onDelete,
  onPatch,
  onCriteria,
}: {
  data: ProductComparison;
  competitor: ProductCompetitor;
  current: ProductComparisonPhrase;
  expanded: boolean;
  onExpand: () => void;
  onFound: (found: boolean) => void;
  onFoundKey: (key: string, found: boolean) => void;
  onDelete: () => void;
  onPatch: (body: ProductCompetitorPatch) => Promise<unknown>;
  onCriteria: () => void;
}) {
  const { t } = useTranslation();
  const k = `${pk}.guide`;
  const [menu, setMenu] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const found = c.found.includes(current.key);
  return (
    <div
      id={`product-match-${c.id}`}
      className='flex flex-col gap-2 rounded-lg border border-line p-2'
    >
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <div className='flex flex-col'>
          <b>{c.title}</b>
          <small className='text-xs text-ink-muted'>
            {c.site_domain ||
              looksLikeDomain(c.domain) ||
              t(`${k}.domainMissing`)}{' '}
            · {t(`${k}.foundBy`, { count: c.found.length })}
          </small>
        </div>
        {confirm ? (
          <div className='flex items-center gap-2 text-xs'>
            <span>{t(`${k}.deleteConfirm`, { name: c.title })}</span>
            <button
              type='button'
              className={smallButton}
              onClick={() => setConfirm(false)}
            >
              {t(`${k}.cancel`)}
            </button>
            <button
              type='button'
              className='rounded-lg bg-danger px-2 py-1 text-xs text-surface'
              onClick={onDelete}
            >
              {t(`${k}.deleteYes`)}
            </button>
          </div>
        ) : (
          <div className='flex flex-wrap items-center gap-2'>
            <button
              type='button'
              className={smallButton}
              aria-expanded={expanded}
              onClick={onExpand}
            >
              {expanded ? t(`${k}.hideData`) : t(`${k}.edit`)}
            </button>
            <button type='button' className={smallButton} onClick={onCriteria}>
              {t(`${k}.toCriteria`)}
            </button>
            <div className='relative'>
              <button
                type='button'
                className={smallButton}
                aria-haspopup='menu'
                aria-expanded={menu}
                aria-label={t(`${k}.menu`, { name: c.title })}
                onClick={() => setMenu((m) => !m)}
                onKeyDown={(e) => e.key === 'Escape' && setMenu(false)}
              >
                ⋯
              </button>
              {menu && (
                <div
                  role='menu'
                  className='absolute right-0 z-20 mt-1 flex w-56 flex-col rounded-lg border border-line bg-surface p-1 text-xs shadow-lg'
                >
                  <button
                    type='button'
                    role='menuitem'
                    className='rounded px-2 py-1.5 text-left hover:bg-canvas'
                    onClick={() => {
                      setMenu(false);
                      onFound(!found);
                    }}
                  >
                    {found ? t(`${k}.unmarkFound`) : t(`${k}.markFound`)}
                  </button>
                  <hr className='my-1 border-t border-line' />
                  <button
                    type='button'
                    role='menuitem'
                    className='rounded px-2 py-1.5 text-left text-danger hover:bg-canvas'
                    onClick={() => {
                      setMenu(false);
                      setConfirm(true);
                    }}
                  >
                    {t(`${k}.delete`)}
                  </button>
                </div>
              )}
            </div>
          </div>
        )}
      </div>
      {expanded && (
        <MatchPanel
          data={data}
          competitor={c}
          current={current}
          onFoundKey={onFoundKey}
          onPatch={onPatch}
        />
      )}
    </div>
  );
}

function MatchPanel({
  data,
  competitor: c,
  current,
  onFoundKey,
  onPatch,
}: {
  data: ProductComparison;
  competitor: ProductCompetitor;
  current: ProductComparisonPhrase;
  onFoundKey: (key: string, found: boolean) => void;
  onPatch: (body: ProductCompetitorPatch) => Promise<unknown>;
}) {
  const { t } = useTranslation();
  const k = `${pk}.form`;
  const value = (key: string) => c.fields[key] ?? '';
  const saveField = (key: string) => (v: string) =>
    onPatch({ field: { key, value: v } });
  const label = (text: string, node: ReactNode) => (
    <label className='flex flex-col gap-1 text-xs text-ink-muted'>
      {text}
      {node}
    </label>
  );
  const found = new Set(c.found);
  return (
    <div className='flex flex-col gap-3 border-t border-line pt-3'>
      <section className='flex flex-col gap-2'>
        <h4 className='text-xs font-semibold uppercase text-ink-muted'>
          {t(`${k}.serp`)}
        </h4>
        <small className='text-xs text-ink-muted'>
          {t(`${k}.previewNote`)}
        </small>
        <div className='grid gap-2 sm:grid-cols-2'>
          {label(
            t(`${k}.title`),
            <Saved
              multiline
              label={t(`${k}.title`)}
              placeholder={t(`${k}.titlePlaceholder`)}
              value={value('title')}
              onSave={saveField('title')}
            />,
          )}
          {label(
            t(`${k}.domain`),
            <Saved
              label={t(`${k}.domain`)}
              placeholder='example.ru'
              inputMode='url'
              value={c.domain}
              onSave={(v) => onPatch({ domain: v })}
            />,
          )}
          {label(
            t(`${k}.description`),
            <Saved
              multiline
              label={t(`${k}.description`)}
              placeholder={t(`${k}.descriptionPlaceholder`)}
              value={value('description')}
              onSave={saveField('description')}
            />,
          )}
          {label(
            t(`${k}.details`),
            <Saved
              multiline
              label={t(`${k}.details`)}
              placeholder={t(`${k}.details`)}
              value={value('details')}
              onSave={saveField('details')}
            />,
          )}
          <div className='grid grid-cols-3 gap-2'>
            {label(
              t(`${k}.rating`),
              <Saved
                label={t(`${k}.rating`)}
                placeholder='0'
                inputMode='decimal'
                value={value('rating')}
                onSave={saveField('rating')}
              />,
            )}
            {label(
              t(`${k}.reviews`),
              <Saved
                label={t(`${k}.reviews`)}
                placeholder='0'
                inputMode='numeric'
                value={value('reviews')}
                onSave={saveField('reviews')}
              />,
            )}
            {label(
              `${t(`${k}.price`)}, ₽`,
              <Saved
                label={t(`${k}.price`)}
                placeholder='—'
                inputMode='decimal'
                value={value('price')}
                onSave={saveField('price')}
              />,
            )}
          </div>
          <div className='flex flex-col gap-1 text-xs text-ink-muted'>
            {t(`${k}.photo.section`)}
            <ProductPhoto
              value={value('image')}
              alt={c.name || t(`${k}.photo.alt`)}
              size='h-20 w-20'
              removable
              onChange={saveField('image')}
            />
          </div>
        </div>
      </section>
      <section className='flex flex-col gap-2'>
        <h4 className='text-xs font-semibold uppercase text-ink-muted'>
          {t(`${k}.type`)}
        </h4>
        <Choice
          name={`product-type-editor-${c.id}`}
          options={[
            ['direct', t(`${k}.direct`)],
            ['substitute', t(`${k}.substitute`)],
          ]}
          value={c.kind === 'direct' || c.kind === 'substitute' ? c.kind : ''}
          note={c.kind_note}
          onChange={(kind) => void onPatch({ kind })}
        />
      </section>
      <section className='flex flex-col gap-2'>
        <h4 className='text-xs font-semibold uppercase text-ink-muted'>
          {t(`${k}.landing`)}
        </h4>
        <Saved
          label={t(`${k}.landingUrl`)}
          placeholder={t(`${k}.landingUrl`)}
          inputMode='url'
          value={value('landingUrl')}
          onSave={saveField('landingUrl')}
        />
        <div className='grid gap-2 sm:grid-cols-2'>
          {label(
            t(`${k}.name`),
            <Saved
              label={t(`${k}.name`)}
              placeholder={t(`${k}.namePlaceholder`)}
              value={c.name}
              onSave={(v) => onPatch({ name: v })}
            />,
          )}
          {label(
            t(`${k}.about`),
            <Saved
              multiline
              label={t(`${k}.about`)}
              placeholder={t(`${k}.aboutPlaceholder`)}
              value={value('product')}
              onSave={saveField('product')}
            />,
          )}
          <Ctas competitor={c} onSave={(ctas) => onPatch({ ctas })} />
        </div>
      </section>
      <section className='flex flex-col gap-2'>
        <h4 className='text-xs font-semibold uppercase text-ink-muted'>
          {t(`${k}.similarity`)}
        </h4>
        <Choice
          name={`product-similarity-editor-${c.id}`}
          options={[
            ['yes', t(`${k}.yes`)],
            ['no', t(`${k}.no`)],
            ['', t(`${k}.unset`)],
          ]}
          value={c.similar == null ? '' : c.similar ? 'yes' : 'no'}
          note={t(`${k}.similarityNote`)}
          onChange={(similarity) => void onPatch({ similarity })}
        />
      </section>
      <div className='flex flex-col gap-1'>
        <strong className='text-xs'>
          {t(`${k}.foundBy`, {
            found: data.phrases.filter((p) => found.has(p.key)).length,
            total: data.phrases.length,
          })}
        </strong>
        <ul className='flex flex-col gap-1'>
          {data.phrases
            .filter((p) => p.key !== current.key)
            .map((p) => (
              <li key={p.key}>
                <label className='flex items-center gap-2 text-xs'>
                  <input
                    type='checkbox'
                    checked={found.has(p.key)}
                    onChange={(e) => onFoundKey(p.key, e.target.checked)}
                  />
                  <span>{p.phrase}</span>
                </label>
              </li>
            ))}
        </ul>
      </div>
    </div>
  );
}

function Ctas({
  competitor: c,
  onSave,
}: {
  competitor: ProductCompetitor;
  onSave: (ctas: string[]) => unknown;
}) {
  const { t } = useTranslation();
  const k = `${pk}.form`;
  const [list, setList] = useState(() => createCtaRows(c.ctas));
  const [base, setBase] = useState(c.ctas);
  if (c.ctas !== base) {
    setBase(c.ctas);
    setList(createCtaRows(c.ctas, list));
  }
  const save = (next: CtaRow[]) => {
    const clean = next.map((row) => row.value.trim()).filter(Boolean);
    if (JSON.stringify(clean) !== JSON.stringify(c.ctas)) void onSave(clean);
  };
  return (
    <div className='flex flex-col gap-1 text-xs text-ink-muted'>
      {t(`${k}.cta`)}
      {list.map(({ id, value }, i) => (
        <div key={id} className='flex gap-1'>
          <input
            className={inputClass}
            placeholder={t(`${k}.ctaPlaceholder`)}
            aria-label={`CTA ${i + 1}`}
            value={value}
            onChange={(e) => {
              const value = e.target.value;
              setList((rows) =>
                rows.map((row) => (row.id === id ? { ...row, value } : row)),
              );
            }}
            onBlur={() => save(list)}
          />
          <button
            type='button'
            className='px-2'
            aria-label={t(`${k}.removeCta`, { n: i + 1 })}
            onClick={() => {
              const next = list.filter((row) => row.id !== id);
              setList(next.length ? next : appendCta(list).slice(-1));
              save(next);
            }}
          >
            ×
          </button>
        </div>
      ))}
      <button
        type='button'
        className='self-start text-brand hover:underline'
        onClick={() => setList(appendCta)}
      >
        {t(`${k}.addCta`)}
      </button>
    </div>
  );
}

function Queries({
  data,
  typeLabel,
  onGo,
}: {
  data: ProductComparison;
  typeLabel: (k: ProductCompetitorKind) => string;
  onGo: (key: string) => void;
}) {
  const { t } = useTranslation();
  const k = `${pk}.queries`;
  const [open, setOpen] = useRememberedDisclosure('product-queries', false);
  const [view, setView] = useState<QueriesView>(queriesDefault);
  const [expanded, setExpanded] = useRememberedDisclosure(
    'product-expanded-query',
    '',
  );
  const phrases = data.phrases;
  const { rows, shown } = queryRows(phrases, view);
  const relevanceLabel = (r: string | null | undefined) =>
    r
      ? t(`analytics.comparison.relevance.${r}`)
      : t('analytics.comparison.relevance.unrated');
  const sortHead = (sort: QueriesView['sort'], label: string) => (
    <button
      key={sort}
      type='button'
      className='text-left'
      aria-pressed={view.sort === sort}
      onClick={() => setView((v) => sortQueries(v, sort))}
    >
      {label}
      {view.sort === sort ? (view.direction === 'asc' ? ' ↑' : ' ↓') : ''}
    </button>
  );
  const grid =
    'grid grid-cols-[minmax(10rem,2fr)_repeat(3,minmax(6rem,1fr))] items-center gap-2';
  return (
    <div className='rounded-lg border border-line'>
      <button
        type='button'
        className='w-full px-3 py-2 text-left font-medium'
        aria-expanded={open}
        onClick={() => setOpen((o) => !o)}
      >
        {t(`${k}.title`, { count: phrases.length })}
      </button>
      {open && (
        <div className='flex flex-col gap-2 border-t border-line p-3 text-xs'>
          <div className='flex flex-wrap items-center gap-2'>
            <input
              type='search'
              className='rounded-lg border border-line bg-surface px-2 py-1 text-sm'
              placeholder={t(`${k}.search`)}
              aria-label={t(`${k}.search`)}
              value={view.search}
              onChange={(e) =>
                setView((v) => ({ ...v, search: e.target.value }))
              }
            />
            <div
              role='group'
              aria-label={t(`${k}.relevance`)}
              className='flex flex-wrap gap-1'
            >
              {(['', 'high', 'medium', 'low', 'unrated'] as const).map((r) => (
                <button
                  key={r}
                  type='button'
                  aria-pressed={view.rating === r}
                  className={`rounded-full border px-3 py-1 ${view.rating === r ? 'border-ink bg-ink text-surface' : 'border-line'}`}
                  onClick={() => setView((v) => ({ ...v, rating: r }))}
                >
                  {r ? relevanceLabel(r) : t(`${k}.all`)}{' '}
                  {r
                    ? phrases.filter((p) => (p.relevance ?? 'unrated') === r)
                        .length
                    : phrases.length}
                </button>
              ))}
            </div>
          </div>
          <div className={`${grid} font-medium text-ink-muted`}>
            {sortHead('phrase', t(`${k}.phrase`))}
            {sortHead('relevance', t(`${k}.relevance`))}
            {sortHead('found', t(`${k}.found`))}
            {sortHead('frequency', t(`${k}.frequency`))}
          </div>
          {rows.map((p) => (
            <div key={p.key} className='rounded-md border border-line'>
              <button
                type='button'
                className={`${grid} w-full px-2 py-1.5 text-left`}
                aria-expanded={expanded === p.key}
                onClick={() => setExpanded((e) => (e === p.key ? '' : p.key))}
              >
                <span>{p.phrase}</span>
                <span>{relevanceLabel(p.relevance)}</span>
                <span>
                  <Trans
                    i18nKey={`${k}.foundCount`}
                    values={{ count: p.counts.total }}
                    components={{ strong: <strong /> }}
                  />
                </span>
                <span>
                  {p.frequency == null
                    ? '—'
                    : p.frequency.toLocaleString('ru-RU')}
                </span>
              </button>
              {expanded === p.key && (
                <div className='flex flex-wrap items-center gap-2 border-t border-line px-2 py-2'>
                  {data.competitors
                    .filter((c) => c.found.includes(p.key))
                    .map((c) => (
                      <span key={c.id}>
                        {c.title}{' '}
                        <small className='text-ink-muted'>
                          · {typeLabel(c.kind)}
                        </small>
                      </span>
                    ))}
                  {!p.counts.total && (
                    <small className='text-ink-muted'>{t(`${k}.none`)}</small>
                  )}
                  <button
                    type='button'
                    className={smallButton}
                    onClick={() => onGo(p.key)}
                  >
                    {t(`${k}.goTo`)}
                  </button>
                </div>
              )}
            </div>
          ))}
          {!shown && <p className='text-ink-muted'>{t(`${k}.empty`)}</p>}
          <div className='flex items-center gap-3 text-ink-muted'>
            <span>{t(`${k}.shown`, { shown, total: phrases.length })}</span>
            {(view.search.trim() || view.rating) && (
              <button
                type='button'
                className='text-brand hover:underline'
                onClick={() =>
                  setView((v) => ({ ...v, search: '', rating: '' }))
                }
              >
                {t(`${k}.reset`)}
              </button>
            )}
          </div>
        </div>
      )}
    </div>
  );
}

/** A screen up to `NARROW_WIDTH` px wide, where the grid shows one competitor per page. */
function useNarrow() {
  const query = `(max-width: ${NARROW_WIDTH}px)`;
  const [narrow, setNarrow] = useState(
    () => window.matchMedia?.(query).matches ?? false,
  );
  useEffect(() => {
    const list = window.matchMedia?.(query);
    if (!list) return;
    const change = () => setNarrow(list.matches);
    list.addEventListener('change', change);
    return () => list.removeEventListener('change', change);
  }, [query]);
  return narrow;
}

function Grid({
  data,
  onPatch,
  onOwn,
  onEdit,
}: {
  data: ProductComparison;
  onPatch: (
    c: ProductCompetitor,
    body: ProductCompetitorPatch,
  ) => Promise<unknown>;
  onOwn: (criterion: string, value: string) => void;
  onEdit: (c: ProductCompetitor) => void;
}) {
  const { t } = useTranslation();
  const k = `${pk}.grid`;
  const c2 = `${pk}.criteria`;
  const [filter, setFilter] = useState('');
  const [page, setPage] = useState(0);
  const [storedDetails, setDetails] = useRememberedDisclosure<string[]>(
    'product-criteria',
    [],
  );
  const details = new Set(storedDetails);
  const narrow = useNarrow();
  const view = columnsPage(data.competitors, filter, page, pageSize(narrow));
  const columns = view.rows;
  const own = data.own;
  const indexOf = (c: ProductCompetitor) => data.competitors.indexOf(c);
  const counts = (kind: string) =>
    data.competitors.filter((c) => c.kind === kind).length;
  // Tracks share the width and never grow with their text (legacy `--g1pc-columns`); long texts wrap. Only a
  // screen narrower than the minimums scrolls sideways.
  const template = {
    gridTemplateColumns: `minmax(6rem, 12rem) repeat(${columns.length + 1}, minmax(10rem, 1fr))`,
  };
  const row = (
    label: ReactNode,
    ownCell: ReactNode,
    cell: (c: ProductCompetitor) => ReactNode,
    key: string,
  ) => (
    <div
      key={key}
      className='grid min-w-fit items-start gap-2 border-t border-line py-2'
      style={template}
    >
      <div className='text-xs font-medium text-ink-muted'>{label}</div>
      <div className='min-w-0 [overflow-wrap:anywhere]'>{ownCell}</div>
      {columns.map((c) => (
        <div key={c.id} className='min-w-0 [overflow-wrap:anywhere]'>
          {cell(c)}
        </div>
      ))}
    </div>
  );
  const empty = (c?: ProductCompetitor) => (
    <div className='text-xs text-ink-muted'>
      {t(`${k}.empty`)} ·{' '}
      {c ? (
        <SourceLink competitor={c} onEdit={() => onEdit(c)} />
      ) : (
        <button
          type='button'
          className='text-brand hover:underline'
          onClick={() => openPage('product-card-block')}
        >
          {t(`${pk}.guide.openSource`)}
        </button>
      )}
    </div>
  );
  const answerLabel = (a: ProductCriterionAnswer) =>
    t(`${c2}.${a === 'not_required' ? 'notRequired' : a}`);
  const segments = (
    value: ProductCriterionAnswer,
    onPick: (v: string) => void,
    label: string,
  ) => (
    <div
      role='radiogroup'
      aria-label={label}
      className='inline-flex overflow-hidden rounded-lg border border-line text-xs'
    >
      {(['yes', 'no', 'unknown'] as const).map((a) => (
        <button
          key={a}
          type='button'
          role='radio'
          aria-checked={value === a}
          className={`px-2 py-1 ${value === a ? 'bg-ink text-surface' : ''}`}
          onClick={() => onPick(a)}
        >
          {answerLabel(a)}
        </button>
      ))}
    </div>
  );
  const stage = (group: number) =>
    data.criteria
      .map((c, i) => ({ c, i }))
      .filter(({ c }) => c.group === group);
  return (
    <section className='flex flex-col gap-2'>
      <h3 className='font-semibold'>{t(`${k}.title`)}</h3>
      <ComparisonGridToolbar
        k={k}
        data={data}
        counts={counts}
        filter={filter}
        setFilter={setFilter}
        setPage={setPage}
        view={view}
        columns={columns}
      />
      <div className='overflow-x-auto'>
        {row(
          t(`${k}.who`),
          <header className='flex flex-col'>
            <strong>{t(`${k}.we`)}</strong>
            <b>{own.name}</b>
            <small className='text-xs text-ink-muted'>
              {own.url || t(`${k}.noAddress`)}
            </small>
            <span className='text-xs text-ink-muted'>
              {t(`${k}.ourProduct`)}
            </span>
          </header>,
          (c) => (
            <header className='flex flex-col gap-1'>
              <span className='flex flex-col gap-1 text-xs text-ink-muted'>
                {t(`${k}.competitorN`, { n: indexOf(c) + 1 })}
                <Saved
                  label={t(`${k}.nameLabel`, { n: indexOf(c) + 1 })}
                  value={c.name || c.title}
                  onSave={(v) => onPatch(c, { name: v })}
                />
              </span>
              {c.site_domain && (
                <span className='flex items-center gap-2 text-xs'>
                  <a
                    className='text-brand hover:underline'
                    href={`https://${c.site_domain}`}
                    target='_blank'
                    rel='noopener noreferrer'
                  >
                    {c.site_domain}
                  </a>
                  <button
                    type='button'
                    aria-label={t(`${k}.copyLink`)}
                    title={t(`${k}.copyLink`)}
                    onClick={() =>
                      void navigator.clipboard.writeText(
                        `https://${c.site_domain}`,
                      )
                    }
                  >
                    ⧉
                  </button>
                </span>
              )}
              <small className='text-xs text-ink-muted'>
                {t(`${k}.summary`, c.summary)}
              </small>
            </header>
          ),
          'who',
        )}
        {row(
          t(`${k}.search`),
          own.title || own.description ? <SearchCard own={own} /> : empty(),
          (c) =>
            c.fields.title || c.fields.description || c.fields.image ? (
              <SearchCard competitor={c} />
            ) : (
              empty(c)
            ),
          'search',
        )}
        {row(
          t(`${pk}.form.type`),
          <span className='text-xs text-ink-muted'>{t(`${k}.typeOwn`)}</span>,
          (c) => (
            <Choice
              name={`product-type-grid-${c.id}`}
              options={[
                ['direct', t(`${pk}.form.direct`)],
                ['substitute', t(`${pk}.form.substitute`)],
              ]}
              value={
                c.kind === 'direct' || c.kind === 'substitute' ? c.kind : ''
              }
              note={c.kind_note}
              onChange={(kind) => void onPatch(c, { kind })}
            />
          ),
          'type',
        )}
        {row(
          t(`${k}.landing`),
          own.about || own.url ? <Landing own={own} /> : empty(),
          (c) =>
            c.fields.product ||
            c.fields.landingUrl ||
            c.fields.image ||
            c.ctas.length ? (
              <Landing
                competitor={c}
                onPhoto={(image) =>
                  onPatch(c, { field: { key: 'image', value: image } })
                }
              />
            ) : (
              empty(c)
            ),
          'landing',
        )}
        {row(
          t(`${pk}.form.similarity`),
          <span className='text-xs text-ink-muted'>
            {t(`${k}.similarityOwn`)}
          </span>,
          (c) => (
            <Choice
              name={`product-similarity-grid-${c.id}`}
              options={[
                ['yes', t(`${pk}.form.yes`)],
                ['no', t(`${pk}.form.no`)],
                ['', t(`${pk}.form.unset`)],
              ]}
              value={c.similar == null ? '' : c.similar ? 'yes' : 'no'}
              note={t(`${pk}.form.similarityNote`)}
              onChange={(similarity) => void onPatch(c, { similarity })}
            />
          ),
          'similarity',
        )}
        <ComparisonCriteria
          template={template}
          c2={c2}
          data={data}
          columns={columns}
          stage={stage}
          details={details}
          row={row}
          setDetails={setDetails}
          segments={segments}
          onOwn={onOwn}
          k={k}
          onPatch={onPatch}
        />
        {row(
          t(`${k}.verified`),
          <span className='text-xs text-ink-muted'>
            {t(`${k}.verifiedOwn`)}
          </span>,
          (c) => (
            <div className='flex flex-col gap-2 text-xs'>
              <span className='flex flex-col gap-1 text-ink-muted'>
                {t(`${k}.date`)}
                <Saved
                  label={t(`${k}.date`)}
                  value={c.fields.fixedDate ?? ''}
                  onSave={(v) =>
                    onPatch(c, { field: { key: 'fixedDate', value: v } })
                  }
                />
              </span>
              <span className='flex flex-col gap-1 text-ink-muted'>
                {t(`${k}.evidence`)}
                <Saved
                  multiline
                  label={t(`${k}.evidence`)}
                  value={c.fields.evidence ?? ''}
                  onSave={(v) =>
                    onPatch(c, { field: { key: 'evidence', value: v } })
                  }
                />
              </span>
              <SourceLink competitor={c} onEdit={() => onEdit(c)} />
            </div>
          ),
          'verified',
        )}
      </div>
    </section>
  );
}

function ComparisonCriteria({
  template,
  c2,
  data,
  columns,
  stage,
  details,
  row,
  setDetails,
  segments,
  onOwn,
  k,
  onPatch,
}: {
  template: { gridTemplateColumns: string };
  c2: string;
  data: ProductComparison;
  columns: ProductCompetitor[];
  stage: (
    group: number,
  ) => { c: ProductComparison['criteria'][number]; i: number }[];
  details: Set<string>;
  row: (
    label: ReactNode,
    ownCell: ReactNode,
    cell: (c: ProductCompetitor) => ReactNode,
    key: string,
  ) => import('react').JSX.Element;
  setDetails: (change: (current: string[]) => string[]) => void;
  segments: (
    value: ProductCriterionAnswer,
    onPick: (v: string) => void,
    label: string,
  ) => import('react').JSX.Element;
  onOwn: (criterion: string, value: string) => void;
  k: string;
  onPatch: (
    c: ProductCompetitor,
    body: ProductCompetitorPatch,
  ) => Promise<unknown>;
}) {
  const { t } = useTranslation();
  return (
    <>
      <div
        className='grid min-w-fit items-center gap-2 border-t border-line py-2'
        style={template}
      >
        <h4 className='font-semibold'>{t(`${c2}.title`)}</h4>
        <div className='flex items-center gap-2 text-xs'>
          <StatusPill status={data.criteria_status} />
          <small>
            {t(`${c2}.count`, {
              answered: data.criteria_answered,
              total: data.criteria_total,
            })}
          </small>
        </div>
      </div>
      {[1, 2].map((group) => (
        <div key={group}>
          <div
            className='grid min-w-fit gap-2 border-t border-line bg-canvas/40 py-2 text-xs font-medium'
            style={template}
          >
            <span>{t(`${c2}.stage${group}`)}</span>
            <span>{t(`${c2}.stage${group}Own`)}</span>
            {columns.map((c) => (
              <span key={c.id}>{t(`${c2}.stage${group}Them`)}</span>
            ))}
          </div>
          {stage(group).map(({ c: criterion, i }) => {
            const open = details.has(criterion.id);
            return (
              <div key={criterion.id}>
                {row(
                  <button
                    type='button'
                    className='flex flex-col items-start text-left'
                    aria-expanded={open}
                    onClick={() =>
                      setDetails((d) => {
                        const next = new Set(d);
                        if (next.has(criterion.id)) next.delete(criterion.id);
                        else next.add(criterion.id);
                        return [...next];
                      })
                    }
                  >
                    <span>
                      <span aria-hidden>{open ? '▾' : '▸'}</span>{' '}
                      <b className='text-ink'>{criterion.title}</b>
                    </span>
                    <small>{t(`${c2}.details`)}</small>
                  </button>,
                  criterion.group === 1 ? (
                    <span className='whitespace-pre-line text-xs'>
                      {criterion.source_text || t(`${c2}.sourceEmpty`)}
                    </span>
                  ) : (
                    segments(
                      criterion.own ?? 'unknown',
                      (v) => onOwn(criterion.id, v),
                      `${criterion.title} · ${t(`${k}.we`)}`,
                    )
                  ),
                  (c) => {
                    const answer = c.answers[i] ?? 'unknown';
                    if (answer === 'not_required')
                      return (
                        <span className='text-xs text-ink-muted'>
                          {t(`${c2}.notRequired`)}
                        </span>
                      );
                    const signal =
                      criterion.group === 2 &&
                      criterion.own === 'yes' &&
                      answer === 'no'
                        ? '▲'
                        : criterion.group === 2 &&
                            criterion.own === 'no' &&
                            answer === 'yes'
                          ? '▼'
                          : '';
                    return (
                      <span className='flex items-center gap-2'>
                        {segments(
                          answer,
                          (v) =>
                            void onPatch(c, {
                              answer: { criterion: criterion.id, value: v },
                            }),
                          `${criterion.title} · ${c.title}`,
                        )}
                        {signal && (
                          <span
                            aria-label={
                              signal === '▲'
                                ? t(`${c2}.advantage`)
                                : t(`${c2}.lag`)
                            }
                          >
                            {signal}
                          </span>
                        )}
                      </span>
                    );
                  },
                  `${criterion.id}-row`,
                )}
                {open &&
                  row(
                    t(`${c2}.details`),
                    <div className='flex flex-col gap-1 text-xs'>
                      <strong>{t(`${c2}.source`)}</strong>
                      <p className='whitespace-pre-line'>
                        {criterion.source_text || t(`${c2}.sourceEmpty`)}
                      </p>
                      {criterion.source !== 'channels' && (
                        <button
                          type='button'
                          className='self-start text-brand hover:underline'
                          onClick={() => openSource(criterion.source)}
                        >
                          {t(`${pk}.guide.openSource`)}
                        </button>
                      )}
                    </div>,
                    (c) => (
                      <div className='flex flex-col gap-2 text-xs'>
                        <strong>{c.title}</strong>
                        <span className='flex flex-col gap-1 text-ink-muted'>
                          {t(`${c2}.note`)}
                          <Saved
                            multiline
                            label={t(`${c2}.note`)}
                            placeholder={t(`${c2}.note`)}
                            value={c.notes[criterion.id] ?? ''}
                            onSave={(v) =>
                              onPatch(c, {
                                note: { criterion: criterion.id, value: v },
                              })
                            }
                          />
                        </span>
                        <b>
                          {t(`${c2}.oldFields`, {
                            fields: criterion.fields
                              .map((f) => f.label)
                              .join(', '),
                          })}
                        </b>
                        {criterion.fields.map((f) => (
                          <span
                            key={f.key}
                            className='flex flex-col gap-1 text-ink-muted'
                          >
                            {f.label}
                            <Saved
                              multiline
                              label={f.label}
                              placeholder={t(`${c2}.answerPlaceholder`)}
                              value={c.fields[f.key] ?? ''}
                              onSave={(v) =>
                                onPatch(c, {
                                  field: { key: f.key, value: v },
                                })
                              }
                            />
                          </span>
                        ))}
                      </div>
                    ),
                    `${criterion.id}-details`,
                  )}
              </div>
            );
          })}
        </div>
      ))}
    </>
  );
}

function ComparisonGridToolbar({
  k,
  data,
  counts,
  filter,
  setFilter,
  setPage,
  view,
  columns,
}: {
  k: string;
  data: ProductComparison;
  counts: (kind: string) => number;
  filter: string;
  setFilter: import('react').Dispatch<import('react').SetStateAction<string>>;
  setPage: import('react').Dispatch<import('react').SetStateAction<number>>;
  view: ReturnType<typeof columnsPage>;
  columns: ProductCompetitor[];
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-wrap items-center justify-between gap-2 text-xs'>
      <div
        role='group'
        aria-label={t(`${k}.filterLabel`)}
        className='flex flex-wrap gap-1'
      >
        {[
          ['', t(`${k}.all`, { count: data.competitors.length })],
          ['direct', `${t(`${pk}.types.direct`)} · ${counts('direct')}`],
          [
            'substitute',
            `${t(`${pk}.types.substitute`)} · ${counts('substitute')}`,
          ],
        ].map(([key, label]) => (
          <button
            key={key}
            type='button'
            aria-pressed={filter === key}
            className={`rounded-full border px-3 py-1 ${filter === key ? 'border-ink bg-ink text-surface' : 'border-line'}`}
            onClick={() => {
              setFilter(key ?? '');
              setPage(0);
            }}
          >
            {label}
          </button>
        ))}
      </div>
      <nav
        className='flex items-center gap-2'
        aria-label={t(`${k}.filterLabel`)}
      >
        <span>
          {t(`${k}.pager`, {
            from: view.total ? view.start + 1 : 0,
            to: view.start + columns.length,
            total: view.total,
          })}
        </span>
        <button
          type='button'
          className={smallButton}
          aria-label={t(`${k}.prev`)}
          disabled={view.page === 0}
          onClick={() => setPage(view.page - 1)}
        >
          ‹
        </button>
        <button
          type='button'
          className={smallButton}
          aria-label={t(`${k}.next`)}
          disabled={view.page === view.lastPage}
          onClick={() => setPage(view.page + 1)}
        >
          ›
        </button>
      </nav>
    </div>
  );
}

function SourceLink({
  competitor: c,
  onEdit,
}: {
  competitor: ProductCompetitor;
  onEdit: () => void;
}) {
  const { t } = useTranslation();
  const url = sourceUrl(c.fields.landingUrl ?? '', c.domain || c.site_domain);
  return url ? (
    <a
      className='text-brand hover:underline'
      href={url}
      target='_blank'
      rel='noopener noreferrer'
    >
      {t(`${pk}.grid.openSource`)}
    </a>
  ) : (
    <button
      type='button'
      className='text-brand hover:underline'
      onClick={onEdit}
    >
      {t(`${pk}.grid.openSource`)}
    </button>
  );
}

function searchCardDetails(
  own: ProductComparison['own'] | undefined,
  competitor: ProductCompetitor | undefined,
) {
  return own
    ? {
        title: own.title,
        url: own.url,
        description: own.description,
        rating: '',
        reviews: String(own.reviews),
        details: own.details,
        price: own.price,
        image: own.image,
      }
    : {
        title: competitor?.fields.title ?? '',
        url: competitor?.fields.landingUrl ?? '',
        description: competitor?.fields.description ?? '',
        rating: competitor?.fields.rating ?? '',
        reviews: competitor?.fields.reviews ?? '',
        details: competitor?.fields.details ?? '',
        price: competitor?.fields.price ?? '',
        image: competitor?.fields.image ?? '',
      };
}

function SearchCard({
  own,
  competitor,
}: {
  own?: ProductComparison['own'];
  competitor?: ProductCompetitor;
}) {
  const { t } = useTranslation();
  const k = `${pk}.grid`;
  const d = searchCardDetails(own, competitor);
  return (
    <div className='flex gap-3 rounded-lg border border-line p-2 text-xs'>
      <div className='flex min-w-0 flex-1 flex-col gap-0.5'>
        <strong className='text-sm text-brand'>
          {d.title || t(`${k}.searchTitle`)}
        </strong>
        <span className='text-ink-muted'>
          {searchUrl(d.url) || t(`${k}.searchAddress`)}
        </span>
        <span>{d.description || t(`${k}.searchDescription`)}</span>
        <span className='text-ink-muted'>
          {t(`${k}.ratingLine`, {
            rating: d.rating || '0',
            reviews: d.reviews || '0',
          })}
        </span>
        {d.details && <span className='text-ink-muted'>{d.details}</span>}
        {d.price && <strong>{d.price} ₽</strong>}
      </div>
      <ProductPhoto
        value={d.image ?? ''}
        alt={d.title || t(`${k}.photo`)}
        size='h-16 w-16'
      />
    </div>
  );
}

function landingDetails(
  own: ProductComparison['own'] | undefined,
  competitor: ProductCompetitor | undefined,
  t: ReturnType<typeof useTranslation>['t'],
) {
  const k = `${pk}.grid`;
  return own
    ? {
        address: own.url || t(`${k}.searchAddress`),
        name: own.name,
        about: own.about,
        ctas: own.ctas,
        price: own.price,
        image: own.image,
      }
    : {
        address:
          competitor?.fields.landingUrl ||
          (competitor?.site_domain
            ? `https://${competitor.site_domain}`
            : t(`${k}.searchAddress`)),
        name: competitor?.name || t(`${pk}.form.namePlaceholder`),
        about: competitor?.fields.product ?? '',
        ctas: competitor?.ctas ?? [],
        price: competitor?.fields.price ?? '',
        image: competitor?.fields.image ?? '',
      };
}

function Landing({
  own,
  competitor,
  onPhoto,
}: {
  own?: ProductComparison['own'];
  competitor?: ProductCompetitor;
  /** A competitor's card: «Загрузить фото продукта» in its photo tile. */
  onPhoto?: (value: string) => Promise<unknown>;
}) {
  const { t } = useTranslation();
  const k = `${pk}.grid`;
  const d = landingDetails(own, competitor, t);
  return (
    <div className='flex flex-col gap-2 rounded-lg border border-line text-xs'>
      <div className='flex gap-2 border-b border-line px-2 py-1 text-ink-muted'>
        <span aria-hidden>● ● ●</span>
        <span className='truncate'>{d.address}</span>
      </div>
      <div className='flex gap-3 px-2 pb-2'>
        <ProductPhoto
          value={d.image ?? ''}
          alt={d.name}
          size='h-20 w-20'
          onChange={competitor && onPhoto}
        />
        <div className='flex min-w-0 flex-col gap-1'>
          <small className='text-ink-muted'>{t(`${k}.landingName`)}</small>
          <h4 className='font-semibold'>{d.name}</h4>
          <small className='text-ink-muted'>{t(`${k}.about`)}</small>
          <p>{d.about || t(`${k}.notSet`)}</p>
          <small className='text-ink-muted'>{t(`${k}.cta`)}</small>
          {d.ctas.length ? (
            <div className='flex flex-wrap gap-1'>
              {d.ctas.map((cta) => (
                <span
                  key={cta}
                  className='rounded bg-ink px-2 py-0.5 text-surface'
                >
                  {cta}
                </span>
              ))}
            </div>
          ) : (
            <p>{t(`${k}.notSet`)}</p>
          )}
          <small className='text-ink-muted'>{t(`${k}.price`)}</small>
          <strong>{d.price ? `${d.price} ₽` : t(`${k}.priceNone`)}</strong>
        </div>
      </div>
      {own && (
        <div className='border-t border-line px-2 py-1'>
          <small className='text-ink-muted'>{t(`${k}.website`)}</small>{' '}
          <span>{own.website || t(`${k}.websiteNone`)}</span>
        </div>
      )}
    </div>
  );
}
