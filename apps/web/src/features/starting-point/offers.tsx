import {
  ApiError,
  type CompanyOffer,
  type CompanySegment,
  unwrap,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useRef, useState, useLayoutEffect } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Button, TextAreaField, TextField } from '../../components/ui';
import { api, errorMessage, offersQuery, segmentsQuery } from '../../lib/api';
import {
  isConflict,
  isFieldError,
  orNull,
  type SaveState,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import { fieldError } from './field-error';
import { SegmentationSkeleton } from './skeletons';

const LENSES = ['rational', 'irrational', 'social'] as const;
const CTAS = ['cta_primary', 'cta_secondary', 'cta_alternative'] as const;
const FIELDS = [...LENSES, 'unified', ...CTAS] as const;
type Field = (typeof FIELDS)[number];
type Draft = Record<Field, string> & { segment_id: string };
const MAX_OFFERS = 5;

const toDraft = (o: CompanyOffer): Draft => ({
  segment_id: o.segment_id ?? '',
  ...(Object.fromEntries(FIELDS.map((f) => [f, o[f] ?? ''])) as Record<
    Field,
    string
  >),
});

const ctaStyles: Record<(typeof CTAS)[number], string> = {
  cta_primary: 'bg-brand text-on-brand',
  cta_secondary: 'border border-brand text-brand',
  cta_alternative: 'text-brand underline',
};

/** Gate 0 «Оффер и CTA · Компания» (docs/domain/01-gates-0-2.md). */
export function OffersBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const offers = useQuery(offersQuery(projectId));
  const segments = useQuery(segmentsQuery(projectId));
  const invalidate = useInvalidateProject(projectId);
  const [actionError, setActionError] = useState<unknown>(null);
  const failed = offers.error ?? segments.error;
  if (failed) return <Alert>{errorMessage(failed, t('errors.generic'))}</Alert>;
  if (!offers.data || !segments.data) return <SegmentationSkeleton />;
  const { active, archived } = segments.data;
  const full = offers.data.length >= MAX_OFFERS;
  // Same names as in «Сегментация · Компания».
  const nameOf = (s: CompanySegment) =>
    s.name ||
    (s.is_primary
      ? t('startingPoint.segments.primary')
      : t('startingPoint.segments.additional', {
          n: active.filter((x) => !x.is_primary).indexOf(s) + 1,
        }));
  const options = active.map((s) => ({ id: s.id, name: nameOf(s) }));
  const archivedIds = new Set(archived.map((s) => s.id));

  const add = async () => {
    setActionError(null);
    try {
      await unwrap(
        api.POST('/api/projects/{id}/offers', {
          params: { path: { id: projectId } },
        }),
      );
    } catch (err) {
      setActionError(err);
    }
    await invalidate();
  };

  return (
    <div className='flex flex-col gap-4'>
      <div>
        <strong className='text-sm'>{t('startingPoint.offers.title')}</strong>
        <p className='text-xs text-ink-muted'>
          {t('startingPoint.offers.count', { count: offers.data.length })}
        </p>
      </div>
      {offers.data.map((o, i) => (
        <OfferEntry
          key={o.id}
          projectId={projectId}
          offer={o}
          index={i}
          options={options}
          segmentUnavailable={
            !!o.segment_id &&
            !options.some((s) => s.id === o.segment_id) &&
            archivedIds.has(o.segment_id)
          }
        />
      ))}
      {!!actionError && (
        <Alert>{errorMessage(actionError, t('errors.generic'))}</Alert>
      )}
      <div>
        <Button variant='secondary' disabled={full} onClick={() => void add()}>
          {full ? t('startingPoint.offers.max') : t('startingPoint.offers.add')}
        </Button>
      </div>
    </div>
  );
}

function OfferEntry({
  projectId,
  offer,
  index,
  options,
  segmentUnavailable,
}: {
  projectId: string;
  offer: CompanyOffer;
  index: number;
  options: { id: string; name: string }[];
  segmentUnavailable: boolean;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [draft, setDraft] = useState<Draft>(() => toDraft(offer));
  const [state, setState] = useState<SaveState>({ kind: 'idle' });
  const [conflict, setConflict] = useState(false);
  const latest = useRef(offer);
  useLayoutEffect(() => {
    if (offer.version > latest.current.version) latest.current = offer;
  }, [offer]);
  const saved = useRef(draft);

  const save = (next: Draft) => {
    if (
      next.segment_id === saved.current.segment_id &&
      FIELDS.every((f) => next[f] === saved.current[f])
    )
      return;
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        const current = latest.current;
        latest.current = await unwrap(
          api.PATCH('/api/projects/{id}/offers/{offer_id}', {
            params: {
              path: { id: projectId, offer_id: current.id },
              header: { 'If-Match': String(current.version) },
            },
            body: {
              segment_id: next.segment_id || null,
              ...Object.fromEntries(FIELDS.map((f) => [f, orNull(next[f])])),
            },
          }),
        );
        saved.current = next;
        setState({ kind: 'saved' });
      } catch (error) {
        if (isConflict(error) && error instanceof ApiError) {
          const current = (
            error.body?.error.details as { current?: CompanyOffer } | undefined
          )?.current;
          if (current) {
            latest.current = current;
            saved.current = toDraft(current);
            setDraft(toDraft(current));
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
  const bind = (key: Field) => ({
    label: t(`startingPoint.offers.fields.${key}`),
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
  const title = t('startingPoint.offers.offer', { n: index + 1 });

  return (
    <RememberedDetails
      preference={`offer:${offer.id}`}
      className='rounded-lg border border-line'
      open={index === 0}
    >
      <summary className='flex cursor-pointer flex-wrap items-center gap-x-4 gap-y-2 px-4 py-3'>
        <strong className='text-sm'>{title}</strong>
        {segmentUnavailable && (
          <span className='text-xs text-status-problem'>
            {t('startingPoint.offers.segmentUnavailable')}
          </span>
        )}
        <label className='ml-auto flex items-center gap-2 text-xs text-ink-muted'>
          <span>{t('startingPoint.offers.forSegment')}</span>
          <select
            className='h-8 rounded-lg border border-line bg-surface px-2 text-sm text-ink'
            aria-label={`${t('startingPoint.offers.forSegment')} · ${title}`}
            disabled={!options.length}
            value={
              options.some((s) => s.id === draft.segment_id)
                ? draft.segment_id
                : ''
            }
            onChange={(e) => {
              const next = { ...draft, segment_id: e.target.value };
              setDraft(next);
              save(next);
            }}
          >
            <option value=''>
              {segmentUnavailable
                ? t('startingPoint.offers.chooseOtherSegment')
                : t('startingPoint.offers.chooseSegment')}
            </option>
            {options.map((s) => (
              <option key={s.id} value={s.id}>
                {s.name}
              </option>
            ))}
          </select>
        </label>
      </summary>
      <div className='flex flex-col gap-4 border-t border-line p-4'>
        {conflict && <Alert>{t('startingPoint.offers.conflict')}</Alert>}
        {fieldError(error, 'segment_id') && (
          <Alert>{fieldError(error, 'segment_id')}</Alert>
        )}
        <div className='flex flex-col gap-4'>
          {LENSES.map((key) => (
            <TextAreaField key={key} rows={3} {...bind(key)} />
          ))}
        </div>
        <div className='flex flex-col gap-2'>
          <TextAreaField rows={2} {...bind('unified')} />
          <p className='text-xs text-ink-faint'>
            {t('startingPoint.offers.example')}
          </p>
        </div>
        <div className='flex flex-col gap-4'>
          {CTAS.map((key) => (
            <div key={key} className='flex flex-col gap-2'>
              <TextField autoComplete='off' maxLength={200} {...bind(key)} />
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
        </div>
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
      </div>
    </RememberedDetails>
  );
}
