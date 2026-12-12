import { ApiError, type BrandPurpose, unwrap } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, TextAreaField } from '../../components/ui';
import { api, brandPurposeQuery, errorMessage } from '../../lib/api';
import {
  isConflict,
  isFieldError,
  orNull,
  type SaveState,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import { fieldError } from './field-error';
import { BrandPurposeSkeleton } from './skeletons';

const FIELDS = ['functional', 'higher', 'unified'] as const;
type Field = (typeof FIELDS)[number];
type Draft = Record<Field, string>;

const toDraft = (b: BrandPurpose | null | undefined): Draft => ({
  functional: b?.functional ?? '',
  higher: b?.higher ?? '',
  unified: b?.unified ?? '',
});

/** Gate 0 «Цель бренда» (docs/domain/01-gates-0-2.md). */
export function BrandPurposeBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const brand = useQuery(brandPurposeQuery(projectId));
  if (brand.isError)
    return <Alert>{errorMessage(brand.error, t('errors.generic'))}</Alert>;
  if (!brand.data) return <BrandPurposeSkeleton />;
  return <BrandPurposeForm projectId={projectId} initial={brand.data} />;
}

function BrandPurposeForm({
  projectId,
  initial,
}: {
  projectId: string;
  initial: BrandPurpose;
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
          api.PUT('/api/projects/{id}/brand-purpose', {
            params: {
              path: { id: projectId },
              header: { 'If-Match': String(version.current) },
            },
            body: {
              functional: orNull(next.functional),
              higher: orNull(next.higher),
              unified: orNull(next.unified),
            },
          }),
        );
        version.current = result.version;
        saved.current = next;
        setState({ kind: 'saved' });
      } catch (error) {
        if (isConflict(error) && error instanceof ApiError) {
          const current = (
            error.body?.error.details as { current?: BrandPurpose } | undefined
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
      label={t(`startingPoint.brand.fields.${key}`)}
      data-field={key}
      hint={t(`startingPoint.brand.hints.${key}`)}
      hintAbove
      placeholder={t(`startingPoint.brand.placeholders.${key}`)}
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
        <strong className='text-sm'>{t('startingPoint.brand.scope')}</strong>
      </div>
      {conflict && <Alert>{t('startingPoint.brand.conflict')}</Alert>}
      <div className='flex flex-col gap-4'>
        <div className='grid gap-4 md:grid-cols-2'>
          {field('functional')}
          {field('higher')}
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
