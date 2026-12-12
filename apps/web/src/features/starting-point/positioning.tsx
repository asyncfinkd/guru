import { ApiError, type CompanyPositioning, unwrap } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, TextAreaField } from '../../components/ui';
import { api, positioningQuery, errorMessage } from '../../lib/api';
import {
  isConflict,
  isFieldError,
  orNull,
  type SaveState,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import { fieldError } from './field-error';
import { PositioningSkeleton } from './skeletons';

const FIELDS = ['category', 'key_difference', 'basis', 'unified'] as const;
type Field = (typeof FIELDS)[number];
type Draft = Record<Field, string>;

const toDraft = (b: CompanyPositioning | null | undefined): Draft => ({
  category: b?.category ?? '',
  key_difference: b?.key_difference ?? '',
  basis: b?.basis ?? '',
  unified: b?.unified ?? '',
});

/** Gate 0 «Позиционирование · Компания» (docs/domain/01-gates-0-2.md). */
export function PositioningBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const positioning = useQuery(positioningQuery(projectId));
  if (positioning.isError)
    return (
      <Alert>{errorMessage(positioning.error, t('errors.generic'))}</Alert>
    );
  if (!positioning.data) return <PositioningSkeleton />;
  return <PositioningForm projectId={projectId} initial={positioning.data} />;
}

function PositioningForm({
  projectId,
  initial,
}: {
  projectId: string;
  initial: CompanyPositioning;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [draft, setDraft] = useState<Draft>(() => toDraft(initial));
  const saved = useRef<Draft>(toDraft(initial));
  const version = useRef(initial.version);
  const [state, setState] = useState<SaveState>({ kind: 'idle' });
  const [conflict, setConflict] = useState(false);

  const save = () => {
    const next = draft;
    if (FIELDS.every((f) => next[f] === saved.current[f])) return;
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        const result = await unwrap(
          api.PUT('/api/projects/{id}/positioning', {
            params: {
              path: { id: projectId },
              header: { 'If-Match': String(version.current) },
            },
            body: Object.fromEntries(FIELDS.map((f) => [f, orNull(next[f])])),
          }),
        );
        version.current = result.version;
        saved.current = next;
        setState({ kind: 'saved' });
      } catch (error) {
        if (isConflict(error) && error instanceof ApiError) {
          const current = (
            error.body?.error.details as
              { current?: CompanyPositioning } | undefined
          )?.current;
          version.current = current?.version ?? version.current;
          saved.current = toDraft(current);
          setDraft(toDraft(current));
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
  const field = (key: Field, className = '') => (
    <TextAreaField
      className={className}
      rows={2}
      label={t(`startingPoint.positioning.fields.${key}`)}
      data-field={key}
      hint={t(`startingPoint.positioning.hints.${key}`)}
      hintAbove={key !== 'unified'}
      placeholder={t(`startingPoint.positioning.placeholders.${key}`)}
      value={draft[key]}
      error={fieldError(error, key)}
      onChange={(e) => {
        setConflict(false);
        setDraft({ ...draft, [key]: e.target.value });
      }}
      onBlur={save}
    />
  );

  return (
    <div className='flex flex-col gap-4'>
      <div>
        <strong className='text-sm'>
          {t('startingPoint.positioning.scope')}
        </strong>
      </div>
      {conflict && <Alert>{t('startingPoint.positioning.conflict')}</Alert>}
      <div className='flex flex-col gap-4'>
        <div className='grid gap-4 md:grid-cols-3'>
          {field('category')}
          {field('key_difference')}
          {field('basis')}
        </div>
        {field('unified')}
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
  );
}
