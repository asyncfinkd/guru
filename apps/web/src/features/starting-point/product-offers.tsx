import {
  ApiError,
  type CompanyUsp,
  type ProductOffer,
  unwrap,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useRef, useState, useLayoutEffect } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Button, TextAreaField, TextField } from '../../components/ui';
import {
  allProductOffersQuery,
  api,
  catalogQuery,
  errorMessage,
  offersQuery,
  productOffersQuery,
  productUspQuery,
} from '../../lib/api';
import {
  isConflict,
  isFieldError,
  orNull,
  type SaveState,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import { type CtaRole, ctaChoices } from './cta-choices';
import { fieldError } from './field-error';
import { PositioningSkeleton, SegmentationSkeleton } from './skeletons';

function SaveStatus({ state }: { state: SaveState }) {
  const { t } = useTranslation();
  return (
    <p role='status' className='text-xs text-ink-muted'>
      {state.kind === 'saving'
        ? t('startingPoint.passport.saving')
        : state.kind === 'saved'
          ? t('startingPoint.passport.saved')
          : t('startingPoint.passport.autosave')}
    </p>
  );
}

const USP_FIELDS = [
  'client_gets',
  'client_change',
  'uniqueness',
  'strength',
  'unified',
] as const;
type UspField = (typeof USP_FIELDS)[number];
type UspDraft = Record<UspField, string>;
const toUspDraft = (u: CompanyUsp | null | undefined): UspDraft =>
  Object.fromEntries(USP_FIELDS.map((f) => [f, u?.[f] ?? ''])) as UspDraft;

/** «УТП» of the product: its own only, never inherited from the company. */
export function ProductUspSection({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const usp = useQuery(productUspQuery(projectId, productId));
  if (usp.isError)
    return <Alert>{errorMessage(usp.error, t('errors.generic'))}</Alert>;
  if (!usp.data) return <PositioningSkeleton />;
  return (
    <ProductUspForm
      projectId={projectId}
      productId={productId}
      initial={usp.data}
    />
  );
}

function ProductUspForm({
  projectId,
  productId,
  initial,
}: {
  projectId: string;
  productId: string;
  initial: CompanyUsp;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [draft, setDraft] = useState<UspDraft>(() => toUspDraft(initial));
  const saved = useRef(draft);
  const versionRef = useRef(initial.version);
  const [version, setVersion] = useState(initial.version);
  const [state, setState] = useState<SaveState>({ kind: 'idle' });
  const [conflict, setConflict] = useState(false);
  const path = { id: projectId, product_id: productId };

  const reset = (current: CompanyUsp | null | undefined) => {
    versionRef.current = current?.version ?? 0;
    setVersion(versionRef.current);
    saved.current = toUspDraft(current);
    setDraft(toUspDraft(current));
  };
  const onError = (error: unknown) => {
    if (isConflict(error) && error instanceof ApiError) {
      reset(
        (error.body?.error.details as { current?: CompanyUsp } | undefined)
          ?.current,
      );
      setConflict(true);
      setState({ kind: 'idle' });
    } else {
      setState({ kind: 'error', error });
    }
  };
  const save = () => {
    const next = draft;
    if (USP_FIELDS.every((f) => next[f] === saved.current[f])) return;
    if (versionRef.current === 0 && USP_FIELDS.every((f) => !next[f].trim()))
      return;
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        const result = await unwrap(
          api.PUT('/api/projects/{id}/products/{product_id}/usp', {
            params: {
              path,
              header: { 'If-Match': String(versionRef.current) },
            },
            body: Object.fromEntries(
              USP_FIELDS.map((f) => [f, orNull(next[f])]),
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
  const remove = () => {
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        await unwrap(
          api.DELETE('/api/projects/{id}/products/{product_id}/usp', {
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
  return (
    <section className='flex flex-col gap-4'>
      <div className='flex items-start justify-between gap-2'>
        <div>
          <strong className='text-sm'>
            {t('startingPoint.product.usp.title')}
          </strong>
          <p className='text-xs text-ink-muted'>
            {t('startingPoint.product.usp.hint')}
          </p>
        </div>
        {version > 0 && (
          <Button
            variant='ghost'
            className='!h-8'
            aria-label={t('startingPoint.usp.remove')}
            onClick={remove}
          >
            ×
          </Button>
        )}
      </div>
      {conflict && <Alert>{t('startingPoint.usp.conflict')}</Alert>}
      <div className='flex flex-col gap-4'>
        {USP_FIELDS.map((key) => (
          <div key={key} className='flex flex-col gap-2'>
            <TextAreaField
              rows={key === 'unified' ? 2 : 3}
              label={t(`startingPoint.usp.fields.${key}`)}
              hint={t(`startingPoint.usp.hints.${key}`)}
              placeholder={t(`startingPoint.usp.placeholders.${key}`)}
              value={draft[key]}
              error={fieldError(error, key)}
              onChange={(e) => {
                setConflict(false);
                setDraft({ ...draft, [key]: e.target.value });
              }}
              onBlur={save}
            />
            {key === 'unified' && (
              <p className='text-xs text-ink-faint'>
                {t('startingPoint.usp.example')}
              </p>
            )}
          </div>
        ))}
      </div>
      {!!error && !isFieldError(error) && (
        <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
      )}
      <SaveStatus state={state} />
    </section>
  );
}

const LENSES = ['rational', 'irrational', 'social'] as const;
const CTAS = ['cta_primary', 'cta_secondary', 'cta_alternative'] as const;
const OFFER_FIELDS = [...LENSES, 'unified', ...CTAS] as const;
type OfferField = (typeof OFFER_FIELDS)[number];
type OfferDraft = Record<OfferField, string>;
const MAX_OFFERS = 3;
const toOfferDraft = (o: ProductOffer): OfferDraft =>
  Object.fromEntries(OFFER_FIELDS.map((f) => [f, o[f] ?? ''])) as OfferDraft;
const ctaStyles: Record<CtaRole, string> = {
  cta_primary: 'bg-brand text-white',
  cta_secondary: 'border border-brand text-brand',
  cta_alternative: 'text-brand underline',
};

/** «Оффер и CTA · Продукт/Услуга»: up to three offers, each with its own CTA. */
export function ProductOffersSection({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const offers = useQuery(productOffersQuery(projectId, productId));
  const invalidate = useInvalidateProject(projectId);
  const [actionError, setActionError] = useState<unknown>(null);
  if (offers.isError)
    return <Alert>{errorMessage(offers.error, t('errors.generic'))}</Alert>;
  if (!offers.data) return <SegmentationSkeleton />;
  const full = offers.data.length >= MAX_OFFERS;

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
    <section className='flex flex-col gap-4'>
      <div>
        <strong className='text-sm'>
          {t('startingPoint.product.offers.title')}
        </strong>
        <p className='text-xs text-ink-muted'>
          {t('startingPoint.product.offers.hint')}
        </p>
      </div>
      {offers.data.map((o, i) => (
        <ProductOfferEntry
          key={o.id}
          projectId={projectId}
          offer={o}
          index={i}
          onRemove={() =>
            void act(() =>
              unwrap(
                api.DELETE('/api/projects/{id}/product-offers/{offer_id}', {
                  params: { path: { id: projectId, offer_id: o.id } },
                }),
              ),
            )
          }
        />
      ))}
      {!!actionError && (
        <Alert>{errorMessage(actionError, t('errors.generic'))}</Alert>
      )}
      {full ? (
        <small className='text-xs text-ink-muted'>
          {t('startingPoint.product.offers.limit')}
        </small>
      ) : (
        <div className='flex items-center gap-3'>
          <Button
            variant='secondary'
            onClick={() =>
              void act(() =>
                unwrap(
                  api.POST('/api/projects/{id}/products/{product_id}/offers', {
                    params: { path: { id: projectId, product_id: productId } },
                  }),
                ),
              )
            }
          >
            {t('startingPoint.offers.add')}
          </Button>
          {offers.data.length > 0 && (
            <small className='text-xs text-ink-muted'>
              {t('startingPoint.product.offers.count', {
                count: offers.data.length,
                max: MAX_OFFERS,
              })}
            </small>
          )}
        </div>
      )}
    </section>
  );
}

function ProductOfferEntry({
  projectId,
  offer,
  index,
  onRemove,
}: {
  projectId: string;
  offer: ProductOffer;
  index: number;
  onRemove: () => void;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [draft, setDraft] = useState<OfferDraft>(() => toOfferDraft(offer));
  const [state, setState] = useState<SaveState>({ kind: 'idle' });
  const [conflict, setConflict] = useState(false);
  const [picker, setPicker] = useState<CtaRole | null>(null);
  const latest = useRef(offer);
  useLayoutEffect(() => {
    if (offer.version > latest.current.version) latest.current = offer;
  }, [offer]);
  const saved = useRef(draft);

  const save = (next: OfferDraft) => {
    if (OFFER_FIELDS.every((f) => next[f] === saved.current[f])) return;
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        const current = latest.current;
        latest.current = await unwrap(
          api.PATCH('/api/projects/{id}/product-offers/{offer_id}', {
            params: {
              path: { id: projectId, offer_id: current.id },
              header: { 'If-Match': String(current.version) },
            },
            body: Object.fromEntries(
              OFFER_FIELDS.map((f) => [f, orNull(next[f])]),
            ),
          }),
        );
        saved.current = next;
        setState({ kind: 'saved' });
      } catch (error) {
        if (isConflict(error) && error instanceof ApiError) {
          const current = (
            error.body?.error.details as { current?: ProductOffer } | undefined
          )?.current;
          if (current) {
            latest.current = current;
            saved.current = toOfferDraft(current);
            setDraft(toOfferDraft(current));
          }
          setConflict(true);
          setState({ kind: 'idle' });
        } else {
          setState({ kind: 'error', error });
        }
      }
      await invalidate();
    });
  };

  const error = state.kind === 'error' ? state.error : null;
  const bind = (key: OfferField) => ({
    hint: t(`startingPoint.offers.hints.${key}`),
    placeholder: t(`startingPoint.offers.placeholders.${key}`),
    value: draft[key],
    error: fieldError(error, key),
    onChange: (e: { target: { value: string } }) => {
      setConflict(false);
      setDraft({ ...draft, [key]: e.target.value });
    },
    onBlur: () => save(draft),
  });

  return (
    <article className='flex flex-col gap-4 rounded-lg border border-line p-4'>
      <div className='flex items-center justify-between gap-2'>
        <strong className='text-sm'>
          {t('startingPoint.offers.offer', { n: index + 1 })}
        </strong>
        <Button
          variant='ghost'
          className='!h-8'
          aria-label={t('startingPoint.product.offers.remove')}
          onClick={onRemove}
        >
          ×
        </Button>
      </div>
      {conflict && <Alert>{t('startingPoint.offers.conflict')}</Alert>}
      {LENSES.map((key) => (
        <TextAreaField
          key={key}
          rows={3}
          label={t(`startingPoint.offers.fields.${key}`)}
          {...bind(key)}
        />
      ))}
      <div className='flex flex-col gap-2'>
        <TextAreaField
          rows={2}
          label={t('startingPoint.product.offers.unified')}
          {...bind('unified')}
        />
        <p className='text-xs text-ink-faint'>
          {t('startingPoint.offers.example')}
        </p>
      </div>
      {CTAS.map((key) => (
        <div key={key} className='flex flex-col gap-2'>
          <div className='relative'>
            <Button
              variant='secondary'
              className='absolute right-0 top-0 !h-7 text-xs'
              aria-expanded={picker === key}
              aria-label={t('startingPoint.product.offers.reuseLabel', {
                title: t(`startingPoint.offers.fields.${key}`),
              })}
              onClick={() => setPicker(picker === key ? null : key)}
            >
              {t('startingPoint.product.offers.reuse')}
            </Button>
            <TextField
              label={t(`startingPoint.offers.fields.${key}`)}
              autoComplete='off'
              maxLength={200}
              {...bind(key)}
            />
          </div>
          {picker === key && (
            <CtaPicker
              projectId={projectId}
              role={key}
              target={{ id: offer.id, productId: offer.product_id }}
              current={draft[key].trim()}
              onClose={() => setPicker(null)}
              onPick={(value) => {
                const next = { ...draft, [key]: value };
                setDraft(next);
                setPicker(null);
                save(next);
              }}
            />
          )}
          <span className='flex items-center gap-2 text-xs text-ink-muted'>
            {t('startingPoint.offers.preview')}
            <span
              aria-hidden='true'
              className={`rounded-lg px-3 py-1 text-xs font-medium ${ctaStyles[key]}`}
            >
              {draft[key].trim() ||
                t(`startingPoint.offers.placeholders.${key}`)}
            </span>
          </span>
        </div>
      ))}
      {!!error && !isFieldError(error) && (
        <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
      )}
      <SaveStatus state={state} />
    </article>
  );
}

function CtaPicker({
  projectId,
  role,
  target,
  current,
  onClose,
  onPick,
}: {
  projectId: string;
  role: CtaRole;
  target: { id: string; productId: string };
  current: string;
  onClose: () => void;
  onPick: (value: string) => void;
}) {
  const { t } = useTranslation();
  const company = useQuery(offersQuery(projectId));
  const products = useQuery(allProductOffersQuery(projectId));
  const catalog = useQuery(catalogQuery(projectId));
  const [query, setQuery] = useState('');
  const title = t(`startingPoint.offers.fields.${role}`);
  const failed = company.error ?? products.error ?? catalog.error;
  const ready = company.data && products.data && catalog.data;
  const names = new Map(
    (catalog.data?.products ?? []).map((p) => [p.id, p.name]),
  );
  const all = ready
    ? ctaChoices(role, target, company.data ?? [], products.data ?? [], (id) =>
        names.get(id),
      )
    : [];
  const q = query.trim().toLocaleLowerCase('ru-RU');
  const source = (n: number) => t('startingPoint.offers.offer', { n });
  const visible = all.filter((c) =>
    `${c.value} ${c.name} ${source(c.ordinal)}`
      .toLocaleLowerCase('ru-RU')
      .includes(q),
  );
  const groups = (['product', 'company'] as const)
    .map((scope) => ({
      scope,
      items: visible.filter((c) => c.scope === scope),
    }))
    .filter((g) => g.items.length);

  return (
    <dialog
      open
      aria-label={t('startingPoint.product.offers.pickerTitle', { title })}
      className='relative m-0 flex w-full max-w-none flex-col gap-3 rounded-lg border border-line bg-surface p-3'
      onKeyDown={(e) => {
        if (e.key === 'Escape') onClose();
      }}
    >
      <div className='flex items-center justify-between gap-2'>
        <strong className='text-sm'>
          {t('startingPoint.product.offers.pickerTitle', { title })}
        </strong>
        <Button variant='ghost' className='!h-7 text-xs' onClick={onClose}>
          {t('startingPoint.product.offers.close')}
        </Button>
      </div>
      <p className='text-xs text-ink-muted'>
        {t('startingPoint.product.offers.pickerLead')}
      </p>
      <TextField
        label={t('startingPoint.product.offers.search')}
        placeholder={t('startingPoint.product.offers.searchPlaceholder')}
        type='search'
        autoComplete='off'
        autoFocus
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      {failed && <Alert>{errorMessage(failed, t('errors.generic'))}</Alert>}
      {ready &&
        (groups.length ? (
          groups.map((g) => (
            <section key={g.scope} className='flex flex-col gap-1'>
              <h3 className='text-xs font-medium text-ink-muted'>
                {t(
                  g.scope === 'company'
                    ? 'startingPoint.product.offers.groupCompany'
                    : 'startingPoint.product.offers.groupProducts',
                )}
              </h3>
              {g.items.map((c) => {
                const same = c.value === current;
                return (
                  <button
                    key={`${c.name}-${c.ordinal}-${c.value}`}
                    type='button'
                    disabled={same}
                    onClick={() => onPick(c.value)}
                    className='flex flex-col rounded-lg border border-line px-3 py-2 text-left text-sm hover:border-brand disabled:opacity-60'
                  >
                    <strong>{c.value}</strong>
                    <small className='text-xs text-ink-muted'>
                      {c.name} · {source(c.ordinal)}
                      {same &&
                        ` · ${t('startingPoint.product.offers.alreadyIn')}`}
                    </small>
                  </button>
                );
              })}
            </section>
          ))
        ) : (
          <p className='text-xs text-ink-muted'>
            {q
              ? t('startingPoint.product.offers.notFound')
              : t('startingPoint.product.offers.noChoices')}
          </p>
        ))}
      <span role='status' className='text-xs text-ink-muted'>
        {t('startingPoint.product.offers.choices', { count: visible.length })}
      </span>
    </dialog>
  );
}
