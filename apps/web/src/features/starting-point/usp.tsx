import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import {
  ApiError,
  type CompanyUsp,
  type UspVariant,
  unwrap,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { Fragment, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Button, TextAreaField } from '../../components/ui';
import { api, errorMessage, uspQuery } from '../../lib/api';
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

const PARTS = [
  'client_gets',
  'client_change',
  'uniqueness',
  'strength',
] as const;
const FIELDS = [...PARTS, 'unified'] as const;
type Field = (typeof FIELDS)[number];
type Draft = Record<Field, string>;

const toDraft = (u: CompanyUsp | null | undefined): Draft => ({
  client_gets: u?.client_gets ?? '',
  client_change: u?.client_change ?? '',
  uniqueness: u?.uniqueness ?? '',
  strength: u?.strength ?? '',
  unified: u?.unified ?? '',
});

/** «Сохранённые варианты УТП» line: the unified text, then the parts, joined by « · ». */
const variantText = (v: UspVariant) =>
  [v.unified, ...PARTS.map((p) => v[p])]
    .filter((s): s is string => !!s && s !== v.unified)
    .join(' · ') ||
  v.unified ||
  '';

/** Gate 0 «УТП · Компания» (docs/domain/01-gates-0-2.md). Optional block. */
export function UspBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const usp = useQuery(uspQuery(projectId));
  if (usp.isError)
    return <Alert>{errorMessage(usp.error, t('errors.generic'))}</Alert>;
  if (!usp.data) return <PositioningSkeleton />;
  const history = usp.data.history.map(variantText).filter(Boolean);
  return (
    <div className='flex flex-col gap-4'>
      <small className='text-xs text-ink-muted'>
        {t('startingPoint.usp.optional')}
      </small>
      {/* A fresh form after «Удалить УТП»: the history grows by one. */}
      <UspForm
        key={usp.data.history.length}
        projectId={projectId}
        initial={usp.data.current}
      />
      {history.length > 0 && (
        <RememberedDetails
          preference='usp:UspBlock'
          className='rounded-lg border border-line'
        >
          <summary className='cursor-pointer px-4 py-2 text-sm font-medium'>
            {t('startingPoint.usp.history')}
          </summary>
          <ul className='divide-y divide-line border-t border-line'>
            {withListKeys(history).map(({ item: text, key }) => (
              <li key={key} className='px-4 py-2 text-sm'>
                {text}
              </li>
            ))}
          </ul>
        </RememberedDetails>
      )}
    </div>
  );
}

function UspForm({
  projectId,
  initial,
}: {
  projectId: string;
  initial: CompanyUsp;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [draft, setDraft] = useState<Draft>(() => toDraft(initial));
  const saved = useRef(draft);
  const version = useRef(initial.version);
  const [state, setState] = useState<SaveState>({ kind: 'idle' });
  const [conflict, setConflict] = useState(false);

  const onConflict = (error: ApiError) => {
    const current = (
      error.body?.error.details as { current?: CompanyUsp } | undefined
    )?.current;
    version.current = current?.version ?? version.current;
    saved.current = toDraft(current);
    setDraft(toDraft(current));
    setConflict(true);
    setState({ kind: 'idle' });
  };

  const save = () => {
    const next = draft;
    if (FIELDS.every((f) => next[f] === saved.current[f])) return;
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        const result = await unwrap(
          api.PUT('/api/projects/{id}/usp', {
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
        if (isConflict(error) && error instanceof ApiError) onConflict(error);
        else setState({ kind: 'error', error });
      }
      await invalidate();
    });
  };

  const remove = () => {
    if (!window.confirm(t('startingPoint.usp.removeConfirm'))) return;
    void serial(async () => {
      try {
        await unwrap(
          api.POST('/api/projects/{id}/usp/archive', {
            params: {
              path: { id: projectId },
              header: { 'If-Match': String(version.current) },
            },
          }),
        );
      } catch (error) {
        if (isConflict(error) && error instanceof ApiError) onConflict(error);
        else setState({ kind: 'error', error });
      }
      await invalidate();
    });
  };

  const error = state.kind === 'error' ? state.error : null;
  const field = (key: Field, className = '') => (
    <TextAreaField
      className={className}
      rows={2}
      label={t(`startingPoint.usp.fields.${key}`)}
      hint={t(`startingPoint.usp.hints.${key}`)}
      hintAbove={key !== 'unified'}
      placeholder={t(`startingPoint.usp.placeholders.${key}`)}
      value={draft[key]}
      error={fieldError(error, key)}
      onChange={(e) => {
        setConflict(false);
        setDraft({ ...draft, [key]: e.target.value });
      }}
      onBlur={save}
    />
  );
  // «Удалить УТП» is offered once something is saved.
  const hasContent =
    version.current > 0 && FIELDS.some((f) => saved.current[f].trim());

  return (
    <div className='flex flex-col gap-4'>
      {conflict && <Alert>{t('startingPoint.usp.conflict')}</Alert>}
      <div className='flex flex-col gap-1'>
        {PARTS.map((key) => (
          <Fragment key={key}>
            {field(key)}
            <span aria-hidden='true' className='text-center text-ink-faint'>
              ↓
            </span>
          </Fragment>
        ))}
      </div>
      <div className='flex flex-col gap-2'>
        {field('unified')}
        <p className='text-xs text-ink-faint'>
          {t('startingPoint.usp.example')}
        </p>
      </div>
      {!!error && !isFieldError(error) && (
        <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
      )}
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <p role='status' className='text-xs text-ink-muted'>
          {state.kind === 'saving'
            ? t('startingPoint.passport.saving')
            : state.kind === 'saved'
              ? t('startingPoint.passport.saved')
              : t('startingPoint.passport.autosave')}
        </p>
        {hasContent && (
          <Button variant='ghost' className='!h-8' onClick={remove}>
            {t('startingPoint.usp.remove')}
          </Button>
        )}
      </div>
    </div>
  );
}
