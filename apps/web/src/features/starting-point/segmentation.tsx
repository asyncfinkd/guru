import { ApiError, type CompanySegment, unwrap } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { type ReactNode, useRef, useState, useLayoutEffect } from 'react';
import { Trans, useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Button, TextAreaField, TextField } from '../../components/ui';
import { api, errorMessage, segmentsQuery } from '../../lib/api';
import {
  isConflict,
  isFieldError,
  orNull,
  type SaveState,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import {
  requestPortrait,
  targetAudienceQuery,
} from '../analytics/target-audience-model';
import { fieldError } from './field-error';
import { SegmentationSkeleton } from './skeletons';
import {
  toggleVisibility,
  type Visibility,
  visibleIds,
} from './segment-visibility';

const PARTS = [
  'geography',
  'demographics',
  'psychographics',
  'behavior',
  'need_response',
] as const;
const FIELDS = ['name', ...PARTS, 'unified'] as const;
type Field = (typeof FIELDS)[number];
type Draft = Record<Field, string>;
const MAX_ACTIVE = 5;

const toDraft = (s: CompanySegment | null | undefined): Draft => ({
  name: s?.name ?? '',
  geography: s?.geography ?? '',
  demographics: s?.demographics ?? '',
  psychographics: s?.psychographics ?? '',
  behavior: s?.behavior ?? '',
  need_response: s?.need_response ?? '',
  unified: s?.unified ?? '',
});

const sameName = (a: string | null | undefined, b: string | null | undefined) =>
  !!a &&
  !!b &&
  a.split(/\s+/).join(' ').toLowerCase() ===
    b.split(/\s+/).join(' ').toLowerCase();

/** Gate 0 «Сегментация · Компания» (docs/domain/01-gates-0-2.md). */
export function SegmentationBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const segments = useQuery(segmentsQuery(projectId));
  const invalidate = useInvalidateProject(projectId);
  const [visibility, setVisibility] = useState<Visibility>({ mode: 'all' });
  const [actionError, setActionError] = useState<unknown>(null);
  if (segments.isError)
    return <Alert>{errorMessage(segments.error, t('errors.generic'))}</Alert>;
  if (!segments.data) return <SegmentationSkeleton />;
  const { active, archived } = segments.data;
  const full = active.length >= MAX_ACTIVE;
  const ids = active.map((s) => s.id);
  const shown = visibleIds(visibility, ids);
  // «Дополнительный сегмент N» numbers the non-primary segments in display order.
  const titleOf = (s: CompanySegment) =>
    s.name ||
    (s.is_primary
      ? t('startingPoint.segments.primary')
      : t('startingPoint.segments.additional', {
          n: active.filter((x) => !x.is_primary).indexOf(s) + 1,
        }));

  const act = async (request: () => Promise<unknown>) => {
    setActionError(null);
    try {
      await request();
    } catch (err) {
      setActionError(err);
    }
    await invalidate();
  };
  const path = (segmentId: string) => ({
    params: { path: { id: projectId, segment_id: segmentId } },
  });

  return (
    <div className='flex flex-col gap-4'>
      <div>
        <strong className='text-sm'>{t('startingPoint.segments.title')}</strong>
        <p className='text-xs text-ink-muted'>
          {t('startingPoint.segments.count', { count: active.length })}
        </p>
      </div>
      {active.length > 0 && (
        <div
          className='flex flex-wrap gap-2'
          role='group'
          aria-label={t('startingPoint.segments.title')}
        >
          <Chip
            pressed={visibility.mode === 'all'}
            onClick={() =>
              setVisibility(toggleVisibility(visibility, null, ids))
            }
          >
            {t('startingPoint.segments.all')}
          </Chip>
          {active.map((s) => (
            <Chip
              key={s.id}
              pressed={visibility.mode === 'selected' && shown.has(s.id)}
              onClick={() =>
                setVisibility(toggleVisibility(visibility, s.id, ids))
              }
            >
              {titleOf(s)}
            </Chip>
          ))}
        </div>
      )}
      {active.map((s) => (
        <div key={s.id} hidden={!shown.has(s.id)}>
          <SegmentEntry
            projectId={projectId}
            segment={s}
            title={titleOf(s)}
            onPrimary={() =>
              void act(() =>
                api.POST(
                  '/api/projects/{id}/segments/{segment_id}/primary',
                  path(s.id),
                ),
              )
            }
            onDelete={() => {
              if (
                !window.confirm(
                  t('startingPoint.segments.deleteConfirm', {
                    name: titleOf(s),
                  }),
                )
              )
                return;
              setVisibility({ mode: 'all' });
              void act(() =>
                api.POST(
                  '/api/projects/{id}/segments/{segment_id}/archive',
                  path(s.id),
                ),
              );
            }}
          />
        </div>
      ))}
      {!!actionError && (
        <Alert>{errorMessage(actionError, t('errors.generic'))}</Alert>
      )}
      <div>
        <Button
          variant='secondary'
          disabled={full}
          onClick={() =>
            void act(() =>
              unwrap(
                api.POST('/api/projects/{id}/segments', {
                  params: { path: { id: projectId } },
                  body: {},
                }),
              ),
            )
          }
        >
          {full
            ? t('startingPoint.segments.max')
            : t('startingPoint.segments.add')}
        </Button>
      </div>
      {archived.length > 0 && (
        <RememberedDetails
          preference='segmentation:SegmentationBlock'
          className='rounded-lg border border-line'
        >
          <summary className='cursor-pointer px-4 py-2 text-sm font-medium'>
            {t('startingPoint.segments.archived', { count: archived.length })}
          </summary>
          <ul className='divide-y divide-line border-t border-line'>
            {archived.map((s) => {
              const taken = active.some((a) => sameName(a.name, s.name));
              return (
                <li
                  key={s.id}
                  className='flex items-center justify-between gap-3 px-4 py-2 text-sm'
                >
                  <span className='flex flex-col'>
                    <span className={s.unified ? '' : 'text-ink-faint'}>
                      {s.unified || t('startingPoint.segments.untitled')}
                    </span>
                    {taken && (
                      <small className='text-status-problem'>
                        {t('startingPoint.segments.nameTaken')}
                      </small>
                    )}
                  </span>
                  <Button
                    variant='secondary'
                    className='!h-8'
                    disabled={full || taken}
                    onClick={() =>
                      void act(() =>
                        unwrap(
                          api.POST(
                            '/api/projects/{id}/segments/{segment_id}/restore',
                            path(s.id),
                          ),
                        ),
                      )
                    }
                  >
                    {t('startingPoint.segments.restore')}
                  </Button>
                </li>
              );
            })}
          </ul>
        </RememberedDetails>
      )}
    </div>
  );
}

export function Chip({
  pressed,
  onClick,
  children,
}: {
  pressed: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type='button'
      aria-pressed={pressed}
      onClick={onClick}
      className='rounded-full border border-line px-3 py-1 text-xs text-ink-muted aria-pressed:border-brand aria-pressed:bg-brand-soft aria-pressed:text-brand'
    >
      {children}
    </button>
  );
}

function SegmentEntry({
  projectId,
  segment,
  title,
  onPrimary,
  onDelete,
}: {
  projectId: string;
  segment: CompanySegment;
  title: string;
  onPrimary: () => void;
  onDelete: () => void;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [draft, setDraft] = useState<Draft>(() => toDraft(segment));
  const [state, setState] = useState<SaveState>({ kind: 'idle' });
  const [conflict, setConflict] = useState(false);
  const latest = useRef(segment);
  useLayoutEffect(() => {
    if (segment.version > latest.current.version) latest.current = segment;
  }, [segment]);
  const saved = useRef(draft);

  const save = () => {
    const next = draft;
    if (FIELDS.every((f) => next[f] === saved.current[f])) return;
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        const current = latest.current;
        latest.current = await unwrap(
          api.PATCH('/api/projects/{id}/segments/{segment_id}', {
            params: {
              path: { id: projectId, segment_id: current.id },
              header: { 'If-Match': String(current.version) },
            },
            body: Object.fromEntries(FIELDS.map((f) => [f, orNull(next[f])])),
          }),
        );
        saved.current = next;
        setState({ kind: 'saved' });
      } catch (error) {
        if (isConflict(error) && error instanceof ApiError) {
          const current = (
            error.body?.error.details as
              { current?: CompanySegment } | undefined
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
    value: draft[key],
    error: fieldError(error, key),
    onChange: (e: { target: { value: string } }) => {
      setConflict(false);
      setDraft({ ...draft, [key]: e.target.value });
    },
    onBlur: save,
  });
  const nameExample = segment.is_primary
    ? t('startingPoint.segments.placeholders.namePrimary')
    : t('startingPoint.segments.placeholders.nameAdditional');

  return (
    <article className='flex flex-col gap-4 rounded-lg border border-line p-4'>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <strong className='text-sm'>{title}</strong>
        <span className='flex items-center gap-2'>
          <span
            className={`rounded-full px-2 py-0.5 text-xs font-medium ${segment.is_primary ? 'bg-brand-soft text-brand' : 'bg-canvas text-ink-muted'}`}
          >
            {segment.is_primary
              ? t('startingPoint.segments.primaryBadge')
              : t('startingPoint.segments.additionalBadge')}
          </span>
          {!segment.is_primary && (
            <Button variant='secondary' className='!h-8' onClick={onPrimary}>
              {t('startingPoint.segments.makePrimary')}
            </Button>
          )}
          <Button variant='ghost' className='!h-8' onClick={onDelete}>
            {t('startingPoint.segments.delete')}
          </Button>
        </span>
      </div>
      {conflict && <Alert>{t('startingPoint.segments.conflict')}</Alert>}
      <TextField
        label={t('startingPoint.segments.fields.name')}
        hint={t('startingPoint.segments.hints.name', { example: nameExample })}
        placeholder={nameExample}
        autoComplete='off'
        {...bind('name')}
      />
      <PortraitNote projectId={projectId} segmentId={segment.id} />
      <div className='flex flex-col gap-4'>
        {PARTS.map((key) => (
          <TextAreaField
            key={key}
            rows={2}
            label={t(`startingPoint.segments.fields.${key}`)}
            hint={t(`startingPoint.segments.hints.${key}`)}
            placeholder={t(`startingPoint.segments.placeholders.${key}`)}
            {...bind(key)}
          />
        ))}
      </div>
      <TextAreaField
        rows={2}
        label={t('startingPoint.segments.fields.unified')}
        hint={t('startingPoint.segments.hints.unified')}
        placeholder={t('startingPoint.segments.placeholders.unified')}
        {...bind('unified')}
      />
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
    </article>
  );
}

/** «Портрет ЦА: …» — links to the Gate 1 portrait of this segment when there is one. */
function PortraitNote({
  projectId,
  segmentId,
}: {
  projectId: string;
  segmentId: string;
}) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const audience = useQuery(targetAudienceQuery(projectId));
  const portrait = audience.data?.sources.find(
    (s) => s.id === segmentId,
  )?.portrait_id;
  if (!portrait)
    return (
      <p className='text-xs text-ink-muted'>
        {t('startingPoint.segments.portrait')}
      </p>
    );
  return (
    <p className='text-xs text-ink-muted'>
      <Trans
        i18nKey='startingPoint.segments.portraitLinked'
        components={{
          a: (
            <button
              type='button'
              className='font-medium text-brand hover:underline'
              onClick={() => {
                requestPortrait(projectId, portrait);
                void navigate({
                  to: '/projects/$projectId/gates/$gateSlug',
                  params: { projectId, gateSlug: 'analytics' },
                });
              }}
            />
          ),
        }}
      />
    </p>
  );
}
