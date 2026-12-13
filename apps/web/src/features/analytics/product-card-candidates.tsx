import {
  ApiError,
  type DemandMetric,
  type Keyword,
  type ProductCardCandidates,
  type ProductDemand,
  type SemanticsPreview,
  unwrap,
} from '@guru/api-client';
import { useRef, useState, useLayoutEffect } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Button } from '../../components/ui';
import {
  api,
  errorMessage,
  isSpreadsheet,
  spreadsheetRows,
} from '../../lib/api';
import {
  isConflict,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import { fieldError } from '../starting-point/field-error';
import {
  csvRows,
  keywordsCsv,
  productCardKeywordsFileName,
} from '../starting-point/keyword-csv';
import { ImportDialog, KeywordOverlaps } from '../starting-point/keywords';
import {
  CopyButton,
  type Rating,
  RelevanceSelect,
  MetricInputs,
} from './demand-cells';
import { DEMAND_GRID, METRICS } from './demand-cells-model';
import { METRICS_FILES } from './product-demand-import';

const ck = 'analytics.productDemand.card';
const kw = 'startingPoint.keywords';
const pk = 'analytics.productDemand';

type CandidateData = ProductCardCandidates['rows'][number];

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

type Pending = { rows: string[][]; preview: SemanticsPreview };

/**
 * «Кандидаты из карточки · Gate 1» (legacy «Фундамент ключевых слов (середина)»; docs/domain/01-gates-0-2.md
 * «Кандидаты из карточки»): phrases from the «Карточка товара» texts and the ones «×» moved out of the analysis
 * with their data, in the table of «Спрос, ценность, позиционирование»; «Подтвердить» brings one into the analysis.
 */
export function CardCandidates({
  projectId,
  product,
  card,
  run,
}: {
  projectId: string;
  product: { id: string; name: string };
  card: ProductCardCandidates;
  run: (task: () => Promise<ProductDemand>) => Promise<unknown>;
}) {
  const { t } = useTranslation();
  const invalidate = useInvalidateProject(projectId);
  const file = useRef<HTMLInputElement>(null);
  const [focusId, setFocusId] = useState<string | null>(null);
  const [pending, setPending] = useState<Pending | null>(null);
  const [error, setError] = useState<unknown>(null);
  const path = { params: { path: { id: projectId, product_id: product.id } } };
  const base = '/api/projects/{id}/products/{product_id}/demand/card';
  const demand = '/api/projects/{id}/products/{product_id}/demand';

  const act = async (request: () => Promise<unknown>) => {
    setError(null);
    try {
      await request();
    } catch (e) {
      setError(e);
    }
    await invalidate();
  };
  const onFile = async (f: File | undefined) => {
    if (!f) return;
    setError(null);
    try {
      const rows = isSpreadsheet(f)
        ? await spreadsheetRows(f)
        : csvRows(await f.text());
      const preview = await unwrap(
        api.POST('/api/projects/{id}/site-audit/semantics/import/preview', {
          params: { path: { id: projectId } },
          body: { rows },
        }),
      );
      if (!preview.count) window.alert(t(`${ck}.emptyFile`));
      else setPending({ rows, preview });
    } catch (e) {
      setError(e);
    }
  };

  return (
    <div id='product-card-candidates'>
      <details className='rounded-lg border border-line'>
        <summary className='cursor-pointer px-3 py-2 font-medium'>
          {t(`${ck}.summary`)}
        </summary>
        <section className='flex flex-col gap-3 border-t border-line p-3'>
          <div>
            <strong className='text-sm'>{t(`${ck}.title`)}</strong>
            <p className='mt-1 text-xs text-ink-muted'>{t(`${ck}.hint`)}</p>
          </div>
          <p className='flex flex-wrap gap-3 text-xs text-ink-muted'>
            <span>{t(`${kw}.total`, { count: card.total })}</span>
            <span>{t(`${kw}.confirmed`, { count: card.confirmed })}</span>
            <small>{t(`${ck}.scope`)}</small>
          </p>
          <div className='flex flex-wrap items-center gap-2'>
            <Button
              variant='secondary'
              className='!h-8'
              disabled={!card.can_generate}
              onClick={() =>
                void run(() => unwrap(api.POST(`${base}/generate`, path)))
              }
            >
              {t(`${kw}.generate`)}
            </Button>
            <Button
              variant='secondary'
              className='!h-8'
              onClick={() =>
                void act(async () => {
                  const row = await unwrap(api.POST(base, path));
                  setFocusId(row.id);
                })
              }
            >
              {t(`${kw}.add`)}
            </Button>
            <Button
              variant='secondary'
              className='!h-8'
              onClick={() =>
                download(
                  productCardKeywordsFileName(product.name, product.id),
                  keywordsCsv(card.keywords),
                )
              }
            >
              {t(`${kw}.export`)}
            </Button>
            <Button
              variant='secondary'
              className='!h-8'
              onClick={() => file.current?.click()}
            >
              {t(`${ck}.import`)}
            </Button>
            <input
              ref={file}
              type='file'
              accept={METRICS_FILES}
              hidden
              onChange={(e) => {
                void onFile(e.target.files?.[0]);
                e.target.value = '';
              }}
            />
            {card.last_generation_added != null && (
              <small className='text-xs text-ink-muted'>
                {t(`${kw}.lastRun`, { count: card.last_generation_added })}
              </small>
            )}
          </div>
          {!card.can_generate && (
            <p className='text-sm text-ink-muted'>{t(`${ck}.noSources`)}</p>
          )}
          {error != null && (
            <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
          )}
          {card.keywords.length ? (
            <section
              className='overflow-x-auto'
              aria-label={t(`${ck}.summary`)}
            >
              <div className='flex min-w-[72rem] flex-col gap-2'>
                <div className={`${DEMAND_GRID} text-xs text-ink-muted`}>
                  <span>{t(`${pk}.keyword`)}</span>
                  {METRICS.map((m) => (
                    <span key={m}>{t(`analytics.demand.metrics.${m}`)}</span>
                  ))}
                  <span
                    title={t(`${pk}.copyTitle`)}
                    aria-label={t(`${pk}.copyTitle`)}
                  >
                    ⧉
                  </span>
                  <span>{t(`${pk}.relevance`)}</span>
                  <span>{t(`${pk}.source.title`)}</span>
                  <span />
                </div>
                {card.keywords.map((k, i) => {
                  const d = card.rows[i];
                  if (!d) return null;
                  return (
                    <CandidateRow
                      key={k.id}
                      projectId={projectId}
                      product={product}
                      keyword={k}
                      data={d}
                      autoFocus={k.id === focusId}
                      onAction={(request) => void act(request)}
                      onMetric={(metric, value) =>
                        void run(() =>
                          unwrap(
                            api.PUT(`${demand}/metric`, {
                              ...path,
                              body: { key: d.key, metric, value },
                            }),
                          ),
                        )
                      }
                      onRelevance={(relevance, notRelevant) =>
                        void run(() =>
                          unwrap(
                            api.PUT(`${demand}/relevance`, {
                              ...path,
                              body: {
                                key: d.key,
                                relevance,
                                not_relevant: notRelevant,
                              },
                            }),
                          ),
                        )
                      }
                    />
                  );
                })}
                <div
                  className={`${DEMAND_GRID} border-t border-line pt-2 font-medium`}
                  aria-label={t(`${pk}.total`)}
                >
                  <span>{t(`${pk}.total`)}</span>
                  {card.totals.map((x) => (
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
          ) : (
            <p className='text-sm text-ink-faint'>{t(`${kw}.none`)}</p>
          )}
        </section>
      </details>
      {pending && (
        <ImportDialog
          eyebrow={t(`${ck}.import`)}
          title={t(`${ck}.importTitle`, { count: pending.preview.count })}
          guruFormat={pending.preview.guru_format}
          note={t(`${ck}.importNote`, { name: product.name })}
          replaceHint={t(`${ck}.replaceModeHint`)}
          onCancel={() => setPending(null)}
          onApply={(mode) => {
            const rows = pending.rows;
            setPending(null);
            void run(() =>
              unwrap(
                api.POST(`${base}/import`, { ...path, body: { mode, rows } }),
              ),
            );
          }}
        />
      )}
    </div>
  );
}

/**
 * One candidate in the columns of «Спрос, ценность, позиционирование»: the phrase (edited as a Gate 0 phrase), its
 * metrics and rating (kept for when it is confirmed), «Источник» (where it came from, its status, «Подтвердить») and
 * «×» (deletes it with its data).
 */
function CandidateRow({
  projectId,
  product,
  keyword,
  data,
  autoFocus,
  onAction,
  onMetric,
  onRelevance,
}: {
  projectId: string;
  product: { id: string; name: string };
  keyword: Keyword;
  data: CandidateData;
  autoFocus: boolean;
  onAction: (request: () => Promise<unknown>) => void;
  onMetric: (metric: DemandMetric, value: string) => void;
  onRelevance: (value: Rating | null, notRelevant: boolean) => void;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [value, setValue] = useState(keyword.value);
  const [error, setError] = useState<unknown>(null);
  const latest = useRef(keyword);
  useLayoutEffect(() => {
    if (keyword.version > latest.current.version) latest.current = keyword;
  }, [keyword]);
  const saved = useRef(keyword.value);
  const path = { params: { path: { id: projectId, keyword_id: keyword.id } } };
  const draft = keyword.status !== 'confirmed';
  const ownedElsewhere =
    !!keyword.owner_product_id && keyword.owner_product_id !== product.id;
  const ownerName = (id: string) =>
    keyword.overlaps.find((o) => o.product_id === id)?.product_name ?? id;

  const save = () => {
    const next = value;
    if (next === saved.current) return;
    void serial(async () => {
      setError(null);
      try {
        const current = latest.current;
        latest.current = await unwrap(
          api.PATCH('/api/projects/{id}/keywords/{keyword_id}', {
            params: {
              ...path.params,
              header: { 'If-Match': String(current.version) },
            },
            body: { value: next },
          }),
        );
        saved.current = next;
      } catch (err) {
        if (isConflict(err) && err instanceof ApiError) {
          const current = (
            err.body?.error.details as { current?: Keyword } | undefined
          )?.current;
          if (current) {
            latest.current = current;
            saved.current = current.value;
            setValue(current.value);
          }
        }
        setError(err);
      }
      await invalidate();
    });
  };

  return (
    <div
      className={DEMAND_GRID}
      data-candidate={data.key}
      data-not-relevant={data.not_relevant || undefined}
    >
      <div className='flex min-w-0 flex-col gap-1'>
        <input
          // Focus the row just added by «+ Добавить вручную».
          autoFocus={autoFocus}
          aria-label={t(`${kw}.phrase`)}
          placeholder={t(`${kw}.placeholder`)}
          value={value}
          onChange={(e) => setValue(e.target.value)}
          onBlur={save}
          className={`rounded-lg border bg-surface px-2 py-1 ${draft ? 'border-dashed border-line' : 'border-line'} ${
            data.not_relevant ? 'text-ink-muted line-through' : ''
          }`}
        />
        {!!fieldError(error, 'value') && (
          <small className='text-xs text-status-problem'>
            {fieldError(error, 'value')}
          </small>
        )}
        {isConflict(error) && (
          <small className='text-xs text-status-problem'>
            {t(`${kw}.conflict`)}
          </small>
        )}
      </div>
      <MetricInputs
        values={data.values}
        anomaly={data.anomaly}
        onMetric={onMetric}
      />
      <CopyButton phrase={value} />
      <RelevanceSelect
        phrase={value}
        relevance={data.relevance}
        notRelevant={data.not_relevant}
        onRelevance={onRelevance}
      />
      <div className='flex min-w-0 flex-col gap-1 text-xs'>
        <span className='text-ink-muted'>
          {data.origin === 'analysis'
            ? t(`${ck}.fromAnalysis`)
            : t(`${kw}.sources.${data.origin}`)}
        </span>
        <span className='flex flex-wrap items-center gap-2'>
          <span
            className={
              ownedElsewhere
                ? 'text-ink-muted'
                : draft
                  ? 'text-status-work'
                  : 'text-status-ready'
            }
            title={
              ownedElsewhere
                ? t('startingPoint.product.keywords.ownedElsewhereTitle', {
                    name: ownerName(keyword.owner_product_id ?? ''),
                  })
                : undefined
            }
          >
            {ownedElsewhere
              ? t('startingPoint.product.keywords.ownedElsewhere')
              : draft
                ? t(`${kw}.draft`)
                : t(`${kw}.confirmedStatus`)}
          </span>
          {draft && (
            <Button
              variant='secondary'
              className='!h-7 !px-2 text-xs'
              title={t(`${ck}.confirmHint`)}
              onClick={() =>
                onAction(() =>
                  unwrap(
                    api.POST(
                      '/api/projects/{id}/keywords/{keyword_id}/confirm',
                      path,
                    ),
                  ),
                )
              }
            >
              {t(`${kw}.confirm`)}
            </Button>
          )}
        </span>
        {keyword.overlaps.length > 0 && (
          <KeywordOverlaps
            projectId={projectId}
            product={product}
            keyword={keyword}
            phrase={value}
            onAction={onAction}
          />
        )}
        {keyword.stale && (
          <small className='text-status-problem'>{t(`${kw}.stale`)}</small>
        )}
      </div>
      <button
        type='button'
        className='rounded border border-line px-1.5 py-1 text-ink-muted hover:text-ink'
        aria-label={t(`${ck}.removeOf`, { phrase: value })}
        title={t(`${kw}.remove`)}
        onClick={() =>
          onAction(() =>
            api.DELETE('/api/projects/{id}/keywords/{keyword_id}', path),
          )
        }
      >
        ×
      </button>
    </div>
  );
}
