import {
  ApiError,
  type Keyword,
  type KeywordFoundation,
  unwrap,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useRef, useState, useLayoutEffect } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Button, Popover, useAutoGrow } from '../../components/ui';
import {
  api,
  errorMessage,
  isSpreadsheet,
  keywordsQuery,
  productKeywordsQuery,
  projectQuery,
  spreadsheetSheets,
} from '../../lib/api';
import {
  isConflict,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import { fieldError } from './field-error';
import {
  isKeywordFile,
  keywordsCsv,
  keywordsFileName,
  type ParsedKeywords,
  parseKeywordCsv,
  parseKeywordTables,
  productKeywordsFileName,
} from './keyword-csv';
import { SegmentationSkeleton } from './skeletons';

function download(name: string, text: string) {
  const url = URL.createObjectURL(
    new Blob(['\uFEFF', text], { type: 'text/csv;charset=utf-8' }),
  );
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  a.click();
  URL.revokeObjectURL(url);
}

type ProductRef = { id: string; name: string };

/**
 * Gate 0 «Фундамент ключевых слов · Компания», or «· Продукт/Услуга» when `product` is given
 * (docs/domain/01-gates-0-2.md).
 */
export function KeywordFoundationBlock({
  projectId,
  product,
}: {
  projectId: string;
  product?: ProductRef;
}) {
  const { t } = useTranslation();
  const foundation = useQuery(
    product
      ? productKeywordsQuery(projectId, product.id)
      : keywordsQuery(projectId),
  );
  const project = useQuery(projectQuery(projectId));
  const invalidate = useInvalidateProject(projectId);
  const [actionError, setActionError] = useState<unknown>(null);
  const [pending, setPending] = useState<{
    parsed: ParsedKeywords;
    fileName: string;
  } | null>(null);
  const [focusId, setFocusId] = useState<string | null>(null);
  const file = useRef<HTMLInputElement>(null);
  if (foundation.isError)
    return <Alert>{errorMessage(foundation.error, t('errors.generic'))}</Alert>;
  if (!foundation.data) return <SegmentationSkeleton />;
  const data: KeywordFoundation = foundation.data;

  const act = async (request: () => Promise<unknown>) => {
    setActionError(null);
    try {
      await request();
    } catch (err) {
      setActionError(err);
    }
    await invalidate();
  };
  const path = { params: { path: { id: projectId } } };
  const productPath = product
    ? { params: { path: { id: projectId, product_id: product.id } } }
    : null;
  const generate = () =>
    productPath
      ? unwrap(
          api.POST(
            '/api/projects/{id}/products/{product_id}/keywords/generate',
            productPath,
          ),
        )
      : unwrap(api.POST('/api/projects/{id}/keywords/generate', path));
  const addRow = () =>
    productPath
      ? unwrap(
          api.POST(
            '/api/projects/{id}/products/{product_id}/keywords',
            productPath,
          ),
        )
      : unwrap(api.POST('/api/projects/{id}/keywords', path));
  const p = (key: string) =>
    product
      ? `startingPoint.product.keywords.${key}`
      : `startingPoint.keywords.${key}`;

  const onFile = async (f: File | undefined) => {
    if (!f) return;
    setActionError(null);
    if (!isKeywordFile(f.name)) {
      window.alert(t('startingPoint.keywords.fileType'));
      return;
    }
    let parsed: ParsedKeywords;
    try {
      parsed = isSpreadsheet(f)
        ? parseKeywordTables(await spreadsheetSheets(f))
        : parseKeywordCsv(await f.text());
    } catch (err) {
      window.alert(errorMessage(err, t('startingPoint.keywords.readError')));
      return;
    }
    if (!parsed.entries.length) {
      window.alert(t('startingPoint.keywords.emptyFile'));
      return;
    }
    setPending({ parsed, fileName: f.name });
  };
  const applyImport = (mode: 'add' | 'replace') => {
    if (!pending) return;
    if (
      mode === 'replace' &&
      data.confirmed &&
      !window.confirm(
        t('startingPoint.keywords.replaceConfirm', { count: data.confirmed }),
      )
    )
      return;
    const entries = pending.parsed.entries.map((e) => ({
      value: e.value,
      source: e.source ?? null,
      status: e.status ?? null,
    }));
    setPending(null);
    void act(() =>
      productPath
        ? unwrap(
            api.POST(
              '/api/projects/{id}/products/{product_id}/keywords/import',
              {
                ...productPath,
                body: { mode, entries },
              },
            ),
          )
        : unwrap(
            api.POST('/api/projects/{id}/keywords/import', {
              ...path,
              body: { mode, entries },
            }),
          ),
    );
  };

  return (
    <div className='flex flex-col gap-4'>
      {!product && (
        <>
          <div>
            <strong className='text-sm'>
              {t('startingPoint.keywords.scopeTitle')}
            </strong>
          </div>
        </>
      )}
      <div>
        <strong className='text-sm'>{t(p('title'))}</strong>
        <p className='mt-1 text-xs text-ink-muted'>{t(p('hint'))}</p>
      </div>
      <p className='flex flex-wrap gap-3 text-xs text-ink-muted'>
        <span>{t('startingPoint.keywords.total', { count: data.total })}</span>
        <span>
          {t('startingPoint.keywords.confirmed', { count: data.confirmed })}
        </span>
        <span>{t(p('scope'))}</span>
      </p>
      <div className='flex flex-wrap items-center gap-2'>
        <Button
          variant='secondary'
          className='!h-8'
          disabled={!data.can_generate}
          onClick={() => void act(generate)}
        >
          {t('startingPoint.keywords.generate')}
        </Button>
        <Button
          variant='secondary'
          className='!h-8'
          onClick={() =>
            void act(async () => {
              const row = await addRow();
              setFocusId(row.id);
            })
          }
        >
          {t('startingPoint.keywords.add')}
        </Button>
        <Button
          variant='secondary'
          className='!h-8'
          onClick={() =>
            download(
              product
                ? productKeywordsFileName(product.name, product.id)
                : keywordsFileName(project.data?.name ?? '', projectId),
              keywordsCsv(data.keywords),
            )
          }
        >
          {t('startingPoint.keywords.export')}
        </Button>
        <Button
          variant='secondary'
          className='!h-8'
          onClick={() => file.current?.click()}
        >
          {t('startingPoint.keywords.import')}
        </Button>
        <input
          ref={file}
          type='file'
          accept='.csv,.xls,.xlsx,text/csv,application/vnd.ms-excel,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'
          hidden
          onChange={(e) => {
            void onFile(e.target.files?.[0]);
            e.target.value = '';
          }}
        />
        {data.last_generation_added != null && (
          <small className='text-xs text-ink-muted'>
            {t('startingPoint.keywords.lastRun', {
              count: data.last_generation_added,
            })}
          </small>
        )}
      </div>
      {!data.can_generate && (
        <p className='text-sm text-ink-muted'>{t(p('noStrategy'))}</p>
      )}
      {!!actionError && (
        <Alert>{errorMessage(actionError, t('errors.generic'))}</Alert>
      )}
      {data.keywords.length ? (
        <ul className='flex flex-col gap-2'>
          {data.keywords.map((k) => (
            <KeywordRow
              key={k.id}
              projectId={projectId}
              product={product}
              keyword={k}
              autoFocus={k.id === focusId}
              onAction={(request) => void act(request)}
            />
          ))}
        </ul>
      ) : (
        <p className='text-sm text-ink-faint'>
          {t('startingPoint.keywords.none')}
        </p>
      )}
      {pending && (
        <ImportDialog
          title={t(
            product
              ? 'startingPoint.product.keywords.importTitle'
              : 'startingPoint.keywords.importTitle',
            {
              count: pending.parsed.entries.length,
            },
          )}
          guruFormat={pending.parsed.format === 'guru'}
          note={t('startingPoint.keywords.importNote', {
            file: pending.fileName,
          })}
          replaceHint={t(
            product
              ? 'startingPoint.product.keywords.replaceModeHint'
              : 'startingPoint.keywords.replaceModeHint',
          )}
          onCancel={() => setPending(null)}
          onApply={applyImport}
        />
      )}
    </div>
  );
}

/** «… · как применить N фраз?»: «Добавить к существующим» / «Заменить полностью» (`guruV248OpenKeywordImportDialog`). */
export function ImportDialog({
  eyebrow,
  title,
  guruFormat,
  note,
  replaceHint,
  onCancel,
  onApply,
}: {
  /** The import button's label; «Импорт CSV» by default. */
  eyebrow?: string;
  title: string;
  guruFormat: boolean;
  note: string;
  replaceHint: string;
  onCancel: () => void;
  onApply: (mode: 'add' | 'replace') => void;
}) {
  const { t } = useTranslation();
  return (
    <dialog
      ref={(el) => {
        if (el && !el.open) el.showModal();
      }}
      onCancel={onCancel}
      aria-labelledby='keyword-import-title'
      className='m-auto max-w-lg rounded-xl border border-line bg-surface p-6 text-ink backdrop:bg-black/30'
    >
      <p className='text-xs font-medium text-ink-muted'>
        {eyebrow ?? t('startingPoint.keywords.import')}
      </p>
      <h2 id='keyword-import-title' className='mt-1 text-base font-semibold'>
        {title}
      </h2>
      <p className='mt-3 text-sm'>
        {guruFormat
          ? t('startingPoint.keywords.formatGuru')
          : t('startingPoint.keywords.formatExternal')}
      </p>
      <p className='mt-1 text-xs text-ink-muted'>{note}</p>
      <div className='mt-4 flex flex-col gap-2'>
        {(['add', 'replace'] as const).map((mode) => (
          <button
            key={mode}
            type='button'
            onClick={() => onApply(mode)}
            className='flex flex-col items-start gap-1 rounded-lg border border-line px-4 py-3 text-left hover:bg-canvas'
          >
            <strong className='text-sm'>
              {t(`startingPoint.keywords.${mode}Mode`)}
            </strong>
            <small className='text-xs text-ink-muted'>
              {mode === 'replace'
                ? replaceHint
                : t('startingPoint.keywords.addModeHint')}
            </small>
          </button>
        ))}
      </div>
      <div className='mt-4 flex justify-end'>
        <Button variant='ghost' onClick={onCancel}>
          {t('startingPoint.keywords.cancel')}
        </Button>
      </div>
    </dialog>
  );
}

/** One phrase: text, source, status, «✓ Подтвердить», ×; with `product`, overlaps and «За другим продуктом». */
function KeywordRow({
  projectId,
  product,
  keyword,
  autoFocus,
  onAction,
}: {
  projectId: string;
  product?: ProductRef;
  keyword: Keyword;
  autoFocus: boolean;
  onAction: (request: () => Promise<unknown>) => void;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [value, setValue] = useState(keyword.value);
  const phraseRef = useRef<HTMLTextAreaElement>(null);
  useAutoGrow(phraseRef, value);
  const [error, setError] = useState<unknown>(null);
  const latest = useRef(keyword);
  useLayoutEffect(() => {
    if (keyword.version > latest.current.version) latest.current = keyword;
  }, [keyword]);
  const saved = useRef(keyword.value);
  const path = { params: { path: { id: projectId, keyword_id: keyword.id } } };
  const draft = keyword.status !== 'confirmed';
  const ownerName = (id: string) =>
    keyword.overlaps.find((o) => o.product_id === id)?.product_name ?? id;
  const ownedElsewhere =
    !!product &&
    !!keyword.owner_product_id &&
    keyword.owner_product_id !== product.id;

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
    <li
      className={`flex flex-col gap-1 rounded-lg border px-3 py-2 ${draft ? 'border-dashed border-line' : 'border-line'}`}
    >
      <div className='flex flex-wrap items-center gap-2'>
        <textarea
          ref={phraseRef}
          rows={1}
          // Focus the row just added by «+ Добавить вручную».
          autoFocus={autoFocus}
          aria-label={t('startingPoint.keywords.phrase')}
          placeholder={t('startingPoint.keywords.placeholder')}
          value={value}
          onChange={(e) => setValue(e.target.value)}
          onBlur={save}
          className='min-w-48 flex-1 resize-none overflow-hidden rounded-md border border-line bg-surface px-2 py-1 text-sm'
        />
        {product && keyword.overlaps.length > 0 && (
          <KeywordOverlaps
            projectId={projectId}
            product={product}
            keyword={keyword}
            phrase={value}
            onAction={onAction}
          />
        )}
        <span className='text-xs text-ink-muted'>
          {t(`startingPoint.keywords.sources.${keyword.source}`)}
        </span>
        <span
          className={`text-xs ${ownedElsewhere ? 'text-ink-muted' : draft ? 'text-status-work' : 'text-status-ready'}`}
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
              ? t('startingPoint.keywords.draft')
              : t('startingPoint.keywords.confirmedStatus')}
        </span>
        {draft && (
          <Button
            variant='secondary'
            className='!h-7 !px-2 text-xs'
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
            {t('startingPoint.keywords.confirm')}
          </Button>
        )}
        <Button
          variant='ghost'
          className='!h-7 !px-2'
          aria-label={t('startingPoint.keywords.remove')}
          onClick={() =>
            onAction(() =>
              api.DELETE('/api/projects/{id}/keywords/{keyword_id}', path),
            )
          }
        >
          ×
        </Button>
      </div>
      {keyword.stale && (
        <small className='text-xs text-status-problem'>
          {t('startingPoint.keywords.stale')}
        </small>
      )}
      {!!fieldError(error, 'value') && (
        <small className='text-xs text-status-problem'>
          {fieldError(error, 'value')}
        </small>
      )}
      {isConflict(error) && (
        <small className='text-xs text-status-problem'>
          {t('startingPoint.keywords.conflict')}
        </small>
      )}
    </li>
  );
}

/** «Точно N · Похоже M»: other products with the same or a similar phrase; «Закрепить» picks the product it belongs to. */
export function KeywordOverlaps({
  projectId,
  product,
  keyword,
  phrase,
  onAction,
}: {
  projectId: string;
  product: ProductRef;
  keyword: Keyword;
  phrase: string;
  onAction: (request: () => Promise<unknown>) => void;
}) {
  const { t } = useTranslation();
  const ref = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const owner = keyword.owner_product_id ?? '';
  const [choice, setChoice] = useState(owner);
  const exact = new Set(
    keyword.overlaps.filter((o) => o.kind === 'exact').map((o) => o.product_id),
  ).size;
  const similar = new Set(
    keyword.overlaps
      .filter((o) => o.kind === 'meaning')
      .map((o) => o.product_id),
  ).size;
  const related = [...new Set(keyword.overlaps.map((o) => o.product_id))].map(
    (id) => ({
      id,
      name:
        keyword.overlaps.find((o) => o.product_id === id)?.product_name ?? id,
      sources: keyword.overlaps.filter((o) => o.product_id === id),
    }),
  );
  const options = [
    { id: product.id, name: product.name, sources: [] as Keyword['overlaps'] },
    ...related,
  ];
  const close = () => {
    setOpen(false);
    setChoice(owner);
  };

  return (
    <>
      <button
        ref={ref}
        type='button'
        aria-expanded={open}
        onClick={() => (open ? close() : setOpen(true))}
        className='cursor-pointer rounded-full border border-line px-2 py-0.5 text-xs text-status-work'
        aria-label={t('startingPoint.product.keywords.overlapLabel', {
          exact,
          similar,
        })}
        title={t('startingPoint.product.keywords.overlapTitle')}
      >
        {[
          exact
            ? t('startingPoint.product.keywords.exact', { count: exact })
            : '',
          similar
            ? t('startingPoint.product.keywords.similar', { count: similar })
            : '',
        ]
          .filter(Boolean)
          .join(' · ')}
      </button>
      <Popover
        anchor={ref}
        open={open}
        onClose={close}
        align='end'
        className='flex w-80 flex-col gap-3'
      >
        <div className='flex flex-col'>
          <small className='text-xs text-ink-muted'>
            {t('startingPoint.product.keywords.term')}
          </small>
          <strong className='text-sm'>{phrase}</strong>
        </div>
        <div
          role='radiogroup'
          aria-label={t('startingPoint.product.keywords.choose')}
          className='flex flex-col gap-2'
        >
          {options.map((o) => (
            <label
              key={o.id}
              className='flex items-start gap-2 rounded-lg border border-line p-2 text-sm'
            >
              <input
                type='radio'
                name={`keyword-owner-${keyword.id}`}
                value={o.id}
                checked={choice === o.id}
                onChange={() => setChoice(o.id)}
                className='mt-1'
              />
              <span className='flex flex-col'>
                <small className='text-xs text-ink-muted'>
                  {t('startingPoint.product.keywords.productLabel')}
                </small>
                <span>{o.name}</span>
                {o.sources.length ? (
                  o.sources.map((s) => (
                    <small
                      key={`${s.kind}-${s.phrase}`}
                      className='text-xs text-ink-muted'
                    >
                      {t(
                        s.kind === 'exact'
                          ? 'startingPoint.product.keywords.exactMatch'
                          : 'startingPoint.product.keywords.meaningMatch',
                        {
                          phrase: s.phrase,
                        },
                      )}
                    </small>
                  ))
                ) : (
                  <small className='text-xs text-ink-muted'>
                    {t('startingPoint.product.keywords.current')}
                  </small>
                )}
              </span>
            </label>
          ))}
        </div>
        <div className='flex justify-end gap-2'>
          <Button variant='ghost' className='!h-8' onClick={close}>
            {t('startingPoint.product.keywords.cancel')}
          </Button>
          <Button
            variant='secondary'
            className='!h-8'
            disabled={!choice || choice === owner}
            onClick={() => {
              const productId = choice;
              setOpen(false);
              onAction(() =>
                unwrap(
                  api.POST(
                    '/api/projects/{id}/products/{product_id}/keywords/{keyword_id}/owner',
                    {
                      params: {
                        path: {
                          id: projectId,
                          product_id: product.id,
                          keyword_id: keyword.id,
                        },
                      },
                      body: { product_id: productId },
                    },
                  ),
                ),
              );
            }}
          >
            {owner
              ? t('startingPoint.product.keywords.repin')
              : t('startingPoint.product.keywords.pin')}
          </Button>
        </div>
      </Popover>
    </>
  );
}
