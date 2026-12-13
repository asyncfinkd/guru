import {
  ApiError,
  type CompanyPositioning,
  type CompanySegment,
  type Product,
  type ProductJtbd,
  type ProductPositioning,
  unwrap,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useCallback, useRef, useState, useLayoutEffect } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Button, Popover, TextAreaField } from '../../components/ui';
import {
  api,
  errorMessage,
  jtbdQuery,
  productPositioningQuery,
  productSegmentsQuery,
  segmentsQuery,
} from '../../lib/api';
import {
  isConflict,
  isFieldError,
  orNull,
  type SaveState,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import { fieldError } from './field-error';
import { KeywordFoundationBlock } from './keywords';
import { ProductDescriptionSection } from './product-description';
import { ProductOffersSection, ProductUspSection } from './product-offers';
import {
  toggleVisibility,
  type Visibility,
  visibleIds,
} from './segment-visibility';
import { Chip } from './segmentation';
import { PositioningSkeleton, SegmentationSkeleton } from './skeletons';

const PARTS = ['situation', 'desired_action', 'result'] as const;
type PartKey = (typeof PARTS)[number];
type Draft = Record<PartKey, string>;
const MAX_JTBD = 4;

const toDraft = (j: ProductJtbd): Draft => ({
  situation: j.situation ?? '',
  desired_action: j.desired_action ?? '',
  result: j.result ?? '',
});

/** Gate 0 «Продукт, сегмент и задача клиента · Продукт/Услуга» for the selected product (docs/domain/01-gates-0-2.md). */
export function ProductBlock({
  projectId,
  product,
}: {
  projectId: string;
  product: Product;
}) {
  return (
    <div className='flex flex-col gap-6'>
      <JtbdSection
        key={product.id}
        projectId={projectId}
        productId={product.id}
      />
      <ProductSegmentsSection
        key={`s-${product.id}`}
        projectId={projectId}
        productId={product.id}
      />
      <ProductPositioningSection
        key={`p-${product.id}`}
        projectId={projectId}
        productId={product.id}
      />
      <ProductUspSection
        key={`u-${product.id}`}
        projectId={projectId}
        productId={product.id}
      />
      <ProductOffersSection
        key={`o-${product.id}`}
        projectId={projectId}
        productId={product.id}
      />
      <KeywordFoundationBlock
        key={`k-${product.id}`}
        projectId={projectId}
        product={{ id: product.id, name: product.name }}
      />
      <ProductDescriptionSection
        key={`d-${product.id}`}
        projectId={projectId}
        productId={product.id}
      />
    </div>
  );
}

function JtbdSection({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const list = useQuery(jtbdQuery(projectId, productId));
  const invalidate = useInvalidateProject(projectId);
  const [actionError, setActionError] = useState<unknown>(null);
  if (list.isError)
    return <Alert>{errorMessage(list.error, t('errors.generic'))}</Alert>;
  if (!list.data) return <SegmentationSkeleton />;
  const items = list.data;
  const act = async (request: () => Promise<unknown>) => {
    setActionError(null);
    try {
      await request();
    } catch (err) {
      setActionError(err);
    }
    await invalidate();
  };

  return (
    <section className='flex flex-col gap-3'>
      <div className='flex flex-wrap items-baseline justify-between gap-2'>
        <div>
          <strong className='text-sm'>
            {t('startingPoint.product.jtbd.title')}
          </strong>
          <p className='text-xs text-ink-muted'>
            {t('startingPoint.product.jtbd.hint')}
          </p>
        </div>
        <small className='text-xs text-ink-muted'>
          {t('startingPoint.product.jtbd.count', {
            count: items.length,
            max: MAX_JTBD,
          })}
        </small>
      </div>
      {items.map((j) => (
        <JtbdEntry
          key={j.id}
          projectId={projectId}
          jtbd={j}
          onRemove={() =>
            void act(() =>
              api.DELETE('/api/projects/{id}/jtbd/{jtbd_id}', {
                params: { path: { id: projectId, jtbd_id: j.id } },
              }),
            )
          }
        />
      ))}
      {!!actionError && (
        <Alert>{errorMessage(actionError, t('errors.generic'))}</Alert>
      )}
      <div>
        {items.length < MAX_JTBD ? (
          <Button
            variant='secondary'
            onClick={() =>
              void act(() =>
                unwrap(
                  api.POST('/api/projects/{id}/products/{product_id}/jtbd', {
                    params: { path: { id: projectId, product_id: productId } },
                  }),
                ),
              )
            }
          >
            {t('startingPoint.product.jtbd.add')}
          </Button>
        ) : (
          <small className='text-xs text-ink-muted'>
            {t('startingPoint.product.jtbd.limit')}
          </small>
        )}
      </div>
    </section>
  );
}

function JtbdEntry({
  projectId,
  jtbd,
  onRemove,
}: {
  projectId: string;
  jtbd: ProductJtbd;
  onRemove: () => void;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [draft, setDraft] = useState<Draft>(() => toDraft(jtbd));
  const [error, setError] = useState<unknown>(null);
  const [sentence, setSentence] = useState(jtbd.sentence);
  const latest = useRef(jtbd);
  useLayoutEffect(() => {
    if (jtbd.version > latest.current.version) latest.current = jtbd;
  }, [jtbd]);
  const saved = useRef(draft);

  const save = (next: Draft) => {
    if (PARTS.every((p) => next[p] === saved.current[p])) return;
    void serial(async () => {
      setError(null);
      try {
        const current = latest.current;
        const result = await unwrap(
          api.PATCH('/api/projects/{id}/jtbd/{jtbd_id}', {
            params: {
              path: { id: projectId, jtbd_id: current.id },
              header: { 'If-Match': String(current.version) },
            },
            body: Object.fromEntries(PARTS.map((p) => [p, orNull(next[p])])),
          }),
        );
        latest.current = result;
        saved.current = next;
        setSentence(result.sentence);
      } catch (err) {
        if (isConflict(err) && err instanceof ApiError) {
          const current = (
            err.body?.error.details as { current?: ProductJtbd } | undefined
          )?.current;
          if (current) {
            latest.current = current;
            saved.current = toDraft(current);
            setDraft(toDraft(current));
            setSentence(current.sentence);
          }
        }
        setError(err);
      }
      await invalidate();
    });
  };

  return (
    <article className='relative flex flex-col gap-4 rounded-lg border border-line p-4'>
      <Button
        variant='ghost'
        className='!absolute top-2 right-2 !h-7 !px-2'
        aria-label={t('startingPoint.product.jtbd.remove')}
        onClick={onRemove}
      >
        ×
      </Button>
      {isConflict(error) && (
        <Alert>{t('startingPoint.product.jtbd.conflict')}</Alert>
      )}
      {PARTS.map((p) => (
        <TextAreaField
          key={p}
          rows={2}
          label={t(`startingPoint.product.jtbd.fields.${p}`)}
          hint={t(`startingPoint.product.jtbd.hints.${p}`)}
          placeholder={t(`startingPoint.product.jtbd.placeholders.${p}`)}
          value={draft[p]}
          error={fieldError(error, p)}
          onChange={(e) => setDraft({ ...draft, [p]: e.target.value })}
          onBlur={() => save(draft)}
        />
      ))}
      <div className='flex flex-col gap-1 rounded-md bg-canvas p-3'>
        <small className='text-xs text-ink-muted'>
          {t('startingPoint.product.jtbd.sentence')}
        </small>
        <small className='text-xs text-ink-faint'>
          {t('startingPoint.product.jtbd.template')}
        </small>
        <span className='text-xs text-ink-faint'>
          {t('startingPoint.product.jtbd.example')}
        </span>
        <strong className='text-sm'>{sentence}</strong>
      </div>
    </article>
  );
}

const SEGMENT_PARTS = [
  'geography',
  'demographics',
  'psychographics',
  'behavior',
  'need_response',
] as const;

/** «Сегментация · Продукт/Услуга»: the company segments the product uses (read-only here, edited in the company block). */
function ProductSegmentsSection({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const segments = useQuery(segmentsQuery(projectId));
  const chosen = useQuery(productSegmentsQuery(projectId, productId));
  const invalidate = useInvalidateProject(projectId);
  const serial = useSerial();
  const [visibility, setVisibility] = useState<Visibility>({ mode: 'all' });
  const [actionError, setActionError] = useState<unknown>(null);
  const pickerRef = useRef<HTMLButtonElement>(null);
  const [pickerOpen, setPickerOpen] = useState(false);
  const closePicker = useCallback(() => setPickerOpen(false), []);
  const failed = segments.error ?? chosen.error;
  if (failed) return <Alert>{errorMessage(failed, t('errors.generic'))}</Alert>;
  if (!segments.data || !chosen.data) return <SegmentationSkeleton />;
  const company = segments.data.active;
  const selectedIdSet = new Set(chosen.data.segment_ids);
  const selected = company.filter((s) => selectedIdSet.has(s.id));
  const selectedIds = selected.map((s) => s.id);
  const shown = visibleIds(visibility, selectedIds);
  // Same names as in «Сегментация · Компания».
  const titleOf = (s: CompanySegment) =>
    s.name ||
    (s.is_primary
      ? t('startingPoint.segments.primary')
      : t('startingPoint.segments.additional', {
          n: company.filter((x) => !x.is_primary).indexOf(s) + 1,
        }));

  const choose = (ids: string[] | null) => {
    setActionError(null);
    void serial(async () => {
      try {
        await unwrap(
          api.PUT('/api/projects/{id}/products/{product_id}/segments', {
            params: {
              path: { id: projectId, product_id: productId },
              header: { 'If-Match': String(chosen.data.version) },
            },
            body: { segment_ids: ids },
          }),
        );
      } catch (err) {
        if (!isConflict(err)) setActionError(err);
      }
      setVisibility({ mode: 'all' });
      await invalidate();
    });
  };
  const toggle = (id: string) => {
    const next = selectedIds.includes(id)
      ? selectedIds.filter((x) => x !== id)
      : [...selectedIds, id];
    if (next.length) choose(next);
  };

  return (
    <section className='flex flex-col gap-4'>
      <div className='flex flex-wrap items-start justify-between gap-2'>
        <div>
          <strong className='text-sm'>
            {t('startingPoint.product.segments.title')}
          </strong>
          <p className='text-xs text-ink-muted'>
            {t('startingPoint.product.segments.count', {
              count: selected.length,
              total: company.length,
            })}
          </p>
        </div>
        {company.length > 0 && (
          <>
            <button
              ref={pickerRef}
              type='button'
              aria-expanded={pickerOpen}
              onClick={() => setPickerOpen(!pickerOpen)}
              className='cursor-pointer rounded-lg border border-line px-3 py-1 text-xs text-ink-muted'
            >
              {t('startingPoint.product.segments.change')}
            </button>
            <Popover
              anchor={pickerRef}
              open={pickerOpen}
              onClose={closePicker}
              align='end'
              className='flex min-w-56 flex-col gap-2'
            >
              <Button
                variant='secondary'
                className='!h-8'
                aria-pressed={chosen.data.all}
                onClick={() => choose(null)}
              >
                {t('startingPoint.product.segments.all')}
              </Button>
              {company.map((s) => (
                <label key={s.id} className='flex items-center gap-2 text-sm'>
                  <input
                    type='checkbox'
                    checked={selectedIdSet.has(s.id)}
                    onChange={() => toggle(s.id)}
                  />
                  <span>{titleOf(s)}</span>
                </label>
              ))}
            </Popover>
          </>
        )}
      </div>
      {selected.length > 1 && (
        <div
          className='flex flex-wrap gap-2'
          role='group'
          aria-label={t('startingPoint.product.segments.title')}
        >
          <Chip
            pressed={visibility.mode === 'all'}
            onClick={() =>
              setVisibility(toggleVisibility(visibility, null, selectedIds))
            }
          >
            {t('startingPoint.segments.all')}
          </Chip>
          {selected.map((s) => (
            <Chip
              key={s.id}
              pressed={visibility.mode === 'selected' && shown.has(s.id)}
              onClick={() =>
                setVisibility(toggleVisibility(visibility, s.id, selectedIds))
              }
            >
              {titleOf(s)}
            </Chip>
          ))}
        </div>
      )}
      {selected.map((s) => (
        <article
          key={s.id}
          hidden={!shown.has(s.id)}
          className='flex flex-col gap-3 rounded-lg border border-line p-4'
        >
          <div className='flex flex-wrap items-center justify-between gap-2'>
            <strong className='text-sm'>{titleOf(s)}</strong>
            <span
              className={`rounded-full px-2 py-0.5 text-xs font-medium ${s.is_primary ? 'bg-brand-soft text-brand' : 'bg-canvas text-ink-muted'}`}
            >
              {s.is_primary
                ? t('startingPoint.segments.primaryBadge')
                : t('startingPoint.segments.additionalBadge')}
            </span>
          </div>
          <dl className='flex flex-col gap-2 text-sm'>
            {[...SEGMENT_PARTS, 'unified' as const].map((key) => (
              <div key={key}>
                <dt className='text-xs text-ink-muted'>
                  {t(`startingPoint.segments.fields.${key}`)}
                </dt>
                <dd className={s[key] ? '' : 'text-ink-faint'}>
                  {s[key] || '—'}
                </dd>
              </div>
            ))}
          </dl>
        </article>
      ))}
      {selected.length === 0 && (
        <p className='text-sm text-ink-muted'>
          {company.length
            ? t('startingPoint.product.segments.choose')
            : t('startingPoint.product.segments.none')}
        </p>
      )}
      {!!actionError && (
        <Alert>{errorMessage(actionError, t('errors.generic'))}</Alert>
      )}
    </section>
  );
}

const POSITIONING_FIELDS = [
  'category',
  'key_difference',
  'basis',
  'unified',
] as const;
type PositioningField = (typeof POSITIONING_FIELDS)[number];
type PositioningDraft = Record<PositioningField, string>;
const toPositioningDraft = (
  p: CompanyPositioning | null | undefined,
): PositioningDraft => ({
  category: p?.category ?? '',
  key_difference: p?.key_difference ?? '',
  basis: p?.basis ?? '',
  unified: p?.unified ?? '',
});
const isEmptyPositioning = (p: CompanyPositioning) =>
  POSITIONING_FIELDS.every((f) => !p[f]?.trim());

/** «Позиционирование · Продукт/Услуга»: the product's own record, else «Унаследовано: Весь проект». */
function ProductPositioningSection({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const data = useQuery(productPositioningQuery(projectId, productId));
  if (data.isError)
    return <Alert>{errorMessage(data.error, t('errors.generic'))}</Alert>;
  if (!data.data) return <PositioningSkeleton />;
  return (
    <ProductPositioningForm
      projectId={projectId}
      productId={productId}
      initial={data.data}
    />
  );
}

function ProductPositioningForm({
  projectId,
  productId,
  initial,
}: {
  projectId: string;
  productId: string;
  initial: ProductPositioning;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [draft, setDraft] = useState<PositioningDraft>(() =>
    toPositioningDraft(initial.own),
  );
  const saved = useRef(draft);
  // 0 = the product has no own positioning and inherits the company's.
  const [version, setVersion] = useState(initial.own?.version ?? 0);
  const versionRef = useRef(version);
  const [state, setState] = useState<SaveState>({ kind: 'idle' });
  const [conflict, setConflict] = useState(false);
  const path = { id: projectId, product_id: productId };

  const reset = (current: CompanyPositioning | null | undefined) => {
    versionRef.current = current?.version ?? 0;
    setVersion(versionRef.current);
    saved.current = toPositioningDraft(current);
    setDraft(toPositioningDraft(current));
  };
  const onError = (error: unknown) => {
    if (isConflict(error) && error instanceof ApiError) {
      reset(
        (
          error.body?.error.details as
            { current?: CompanyPositioning } | undefined
        )?.current,
      );
      setConflict(true);
      setState({ kind: 'idle' });
    } else {
      setState({ kind: 'error', error });
    }
  };
  const put = (next: PositioningDraft) => {
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        const result = await unwrap(
          api.PUT('/api/projects/{id}/products/{product_id}/positioning', {
            params: {
              path,
              header: { 'If-Match': String(versionRef.current) },
            },
            body: Object.fromEntries(
              POSITIONING_FIELDS.map((f) => [f, orNull(next[f])]),
            ),
          }),
        );
        versionRef.current = result.version;
        setVersion(result.version);
        saved.current = next;
        setState({ kind: 'saved' });
      } catch (error) {
        onError(error);
      }
      await invalidate();
    });
  };
  const save = () => {
    const next = draft;
    if (POSITIONING_FIELDS.every((f) => next[f] === saved.current[f])) return;
    // An untouched draft creates nothing: the product keeps inheriting.
    if (
      versionRef.current === 0 &&
      POSITIONING_FIELDS.every((f) => !next[f].trim())
    )
      return;
    put(next);
  };
  const override = () => {
    const next = toPositioningDraft(initial.company);
    setDraft(next);
    put(next);
  };
  const remove = () => {
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        await unwrap(
          api.DELETE('/api/projects/{id}/products/{product_id}/positioning', {
            params: {
              path,
              header: { 'If-Match': String(versionRef.current) },
            },
          }),
        );
        reset(null);
        setState({ kind: 'idle' });
      } catch (error) {
        onError(error);
      }
      await invalidate();
    });
  };

  const error = state.kind === 'error' ? state.error : null;
  const inherited = version === 0 && !isEmptyPositioning(initial.company);
  const company = initial.company;
  return (
    <section className='flex flex-col gap-4'>
      <div className='flex items-start justify-between gap-2'>
        <div>
          <strong className='text-sm'>
            {t('startingPoint.product.positioning.title')}
          </strong>
          <p className='text-xs text-ink-muted'>
            {t('startingPoint.product.positioning.hint')}
          </p>
        </div>
        {version > 0 && (
          <Button
            variant='ghost'
            className='!h-8'
            aria-label={t('startingPoint.product.positioning.remove')}
            onClick={remove}
          >
            ×
          </Button>
        )}
      </div>
      {inherited && (
        <div className='flex flex-wrap items-center justify-between gap-3 rounded-lg border border-line bg-canvas p-4'>
          <div className='flex flex-col gap-1 text-sm'>
            <strong>{t('startingPoint.product.positioning.inherited')}</strong>
            <span>
              {company.unified ||
                POSITIONING_FIELDS.map((f) => company[f])
                  .filter(Boolean)
                  .join(' · ')}
            </span>
            <small className='text-xs text-ink-muted'>
              {t('startingPoint.product.positioning.projectValue')}
            </small>
          </div>
          <Button variant='secondary' className='!h-8' onClick={override}>
            {t('startingPoint.product.positioning.override')}
          </Button>
        </div>
      )}
      {conflict && <Alert>{t('startingPoint.positioning.conflict')}</Alert>}
      <div className='flex flex-col gap-4'>
        {POSITIONING_FIELDS.map((key) => (
          <TextAreaField
            key={key}
            rows={2}
            label={t(`startingPoint.positioning.fields.${key}`)}
            hint={t(`startingPoint.product.positioning.hints.${key}`)}
            placeholder={t(`startingPoint.positioning.placeholders.${key}`)}
            value={draft[key]}
            error={fieldError(error, key)}
            onChange={(e) => {
              setConflict(false);
              setDraft({ ...draft, [key]: e.target.value });
            }}
            onBlur={save}
          />
        ))}
      </div>
      <p className='text-xs text-ink-faint'>
        {t('startingPoint.product.positioning.example')}
      </p>
      {!!error && !isFieldError(error) && (
        <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
      )}
      <p role='status' className='text-xs text-ink-muted'>
        {state.kind === 'saving'
          ? t('startingPoint.passport.saving')
          : state.kind === 'saved'
            ? t('startingPoint.passport.saved')
            : t('startingPoint.passport.autosave')}
      </p>
    </section>
  );
}
