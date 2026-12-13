import {
  ApiError,
  type CompanyGoal,
  type GoalMetric,
  type ProjectEconomics,
  unwrap,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { type ReactNode, useRef, useState, useLayoutEffect } from 'react';
import { useTranslation } from 'react-i18next';

import {
  Alert,
  Button,
  SelectField,
  TextAreaField,
  TextField,
} from '../../components/ui';
import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { api, economicsQuery, errorMessage, goalsQuery } from '../../lib/api';
import {
  decimalOrNull,
  isConflict,
  isFieldError,
  orNull,
  type SaveState,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import { fieldError } from './field-error';
import { LazyDetails } from './lazy-details';
import { EconomicsSkeleton, ProjectGoalSkeleton } from './skeletons';

const METRICS: GoalMetric[] = [
  'leads',
  'sales',
  'revenue',
  'profit',
  'cpl',
  'cpa',
  'roi',
];
const FIELDS = [
  'description',
  'metric',
  'target_value',
  'deadline',
  'budget',
  'allowed_cost',
] as const;
type Field = (typeof FIELDS)[number];
type Draft = Record<Field, string>;

const toDraft = (g: CompanyGoal | null): Draft => ({
  description: g?.description ?? '',
  metric: g?.metric ?? '',
  target_value: g?.target_value ?? '',
  deadline: g?.deadline ?? '',
  budget: g?.budget ?? '',
  allowed_cost: g?.allowed_cost ?? '',
});

const toBody = (d: Draft) => ({
  description: orNull(d.description),
  metric: (d.metric || null) as GoalMetric | null,
  target_value: decimalOrNull(d.target_value),
  deadline: d.deadline || null,
  budget: decimalOrNull(d.budget),
  allowed_cost: decimalOrNull(d.allowed_cost),
});

/** Gate 0 «Цель проекта и ограничения» (docs/domain/01-gates-0-2.md). */
export function ProjectGoalBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const goals = useQuery(goalsQuery(projectId));
  const invalidate = useInvalidateProject(projectId);
  const [actionError, setActionError] = useState<unknown>(null);
  if (goals.isError)
    return <Alert>{errorMessage(goals.error, t('errors.generic'))}</Alert>;
  if (!goals.data) return <ProjectGoalSkeleton />;
  const { active, archived } = goals.data;
  const full = active.length >= 3;

  const act = async (request: () => Promise<unknown>) => {
    setActionError(null);
    try {
      await request();
    } catch (err) {
      setActionError(err);
    }
    await invalidate();
  };
  const path = (goalId: string) => ({
    params: { path: { id: projectId, goal_id: goalId } },
  });

  return (
    <div className='flex flex-col gap-4'>
      {active.length === 0 && archived.length === 0 ? (
        // A project without goals shows one empty primary goal; it is created on the first saved field.
        <GoalEntry
          projectId={projectId}
          goal={null}
          heading={t('startingPoint.goal.primary')}
          actions={
            <>
              <span className='rounded-full bg-brand-soft px-2 py-0.5 text-xs font-medium text-brand'>
                {t('startingPoint.goal.primaryBadge')}
              </span>
              <Button variant='ghost' className='!h-8' disabled>
                {t('startingPoint.goal.archive')}
              </Button>
            </>
          }
        />
      ) : (
        active.map((g, i) => (
          <GoalEntry
            key={g.id}
            projectId={projectId}
            goal={g}
            heading={
              g.is_primary
                ? t('startingPoint.goal.primary')
                : t('startingPoint.goal.additional', { n: i })
            }
            actions={
              <>
                {g.is_primary ? (
                  <span className='rounded-full bg-brand-soft px-2 py-0.5 text-xs font-medium text-brand'>
                    {t('startingPoint.goal.primaryBadge')}
                  </span>
                ) : (
                  <Button
                    variant='secondary'
                    className='!h-8'
                    onClick={() =>
                      void act(() =>
                        api.POST(
                          '/api/projects/{id}/goals/{goal_id}/primary',
                          path(g.id),
                        ),
                      )
                    }
                  >
                    {t('startingPoint.goal.makePrimary')}
                  </Button>
                )}
                <Button
                  variant='ghost'
                  className='!h-8'
                  onClick={() =>
                    void act(() =>
                      api.POST(
                        '/api/projects/{id}/goals/{goal_id}/archive',
                        path(g.id),
                      ),
                    )
                  }
                >
                  {t('startingPoint.goal.archive')}
                </Button>
              </>
            }
          />
        ))
      )}
      {!!actionError && (
        <Alert>{errorMessage(actionError, t('errors.generic'))}</Alert>
      )}
      {(active.length > 0 || archived.length > 0) && (
        <div>
          <Button
            variant='secondary'
            disabled={full}
            onClick={() =>
              void act(() =>
                unwrap(
                  api.POST('/api/projects/{id}/goals', {
                    params: { path: { id: projectId } },
                    body: {},
                  }),
                ),
              )
            }
          >
            {full ? t('startingPoint.goal.max') : t('startingPoint.goal.add')}
          </Button>
        </div>
      )}
      {archived.length > 0 && (
        <RememberedDetails
          preference='project-goal:ProjectGoalBlock'
          className='rounded-lg border border-line'
        >
          <summary className='cursor-pointer px-4 py-2 text-sm font-medium'>
            {t('startingPoint.goal.archived', { count: archived.length })}
          </summary>
          <ul className='divide-y divide-line border-t border-line'>
            {archived.map((g) => (
              <li
                key={g.id}
                className='flex items-center justify-between gap-3 px-4 py-2 text-sm'
              >
                <span className={g.description ? '' : 'text-ink-faint'}>
                  {g.description || t('startingPoint.goal.untitled')}
                </span>
                <Button
                  variant='secondary'
                  className='!h-8'
                  disabled={full}
                  onClick={() =>
                    void act(() =>
                      unwrap(
                        api.POST(
                          '/api/projects/{id}/goals/{goal_id}/restore',
                          path(g.id),
                        ),
                      ),
                    )
                  }
                >
                  {t('startingPoint.goal.restore')}
                </Button>
              </li>
            ))}
          </ul>
        </RememberedDetails>
      )}
      <EconomicsSection projectId={projectId} />
      <p className='text-xs text-ink-muted'>{t('startingPoint.goal.note')}</p>
    </div>
  );
}

function GoalEntry({
  projectId,
  goal,
  heading,
  actions,
}: {
  projectId: string;
  goal: CompanyGoal | null;
  heading: string;
  actions?: ReactNode;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [draft, setDraft] = useState<Draft>(() => toDraft(goal));
  const [state, setState] = useState<SaveState>({ kind: 'idle' });
  const [conflict, setConflict] = useState(false);
  // The latest saved goal; `null` until the first save of a project without goals.
  const latest = useRef<CompanyGoal | null>(goal);
  useLayoutEffect(() => {
    if (goal && (!latest.current || goal.version > latest.current.version))
      latest.current = goal;
  }, [goal]);
  const saved = useRef(draft);

  const save = (next: Draft) => {
    if (FIELDS.every((f) => next[f] === saved.current[f])) return;
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        const current = latest.current;
        latest.current = current
          ? await unwrap(
              api.PATCH('/api/projects/{id}/goals/{goal_id}', {
                params: {
                  path: { id: projectId, goal_id: current.id },
                  header: { 'If-Match': String(current.version) },
                },
                body: toBody(next),
              }),
            )
          : await unwrap(
              api.POST('/api/projects/{id}/goals', {
                params: { path: { id: projectId } },
                body: toBody(next),
              }),
            );
        saved.current = next;
        setState({ kind: 'saved' });
      } catch (error) {
        if (isConflict(error) && error instanceof ApiError) {
          const current =
            (error.body?.error.details as { current?: CompanyGoal } | undefined)
              ?.current ?? null;
          latest.current = current;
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
  const text = (
    key: Exclude<Field, 'metric'>,
    extra: Record<string, unknown> = {},
  ) => ({
    label: t(`startingPoint.goal.fields.${key}`),
    hint: t(`startingPoint.goal.hints.${key}`),
    value: draft[key],
    error: fieldError(error, key),
    onChange: (e: { target: { value: string } }) => {
      setConflict(false);
      setDraft({ ...draft, [key]: e.target.value });
    },
    onBlur: () => save(draft),
    'data-field': key,
    ...extra,
  });

  return (
    <article
      className='flex flex-col gap-4 rounded-lg border border-line p-4'
      data-goal-primary={goal === null || goal.is_primary || undefined}
    >
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <strong className='text-sm'>{heading}</strong>
        {actions && <span className='flex items-center gap-2'>{actions}</span>}
      </div>
      {conflict && <Alert>{t('startingPoint.goal.conflict')}</Alert>}
      <div className='flex flex-col gap-4'>
        <TextAreaField rows={2} {...text('description')} />
        <SelectField
          label={t('startingPoint.goal.fields.metric')}
          data-field='metric'
          hint={t('startingPoint.goal.hints.metric')}
          value={draft.metric}
          onChange={(e) => {
            const next = { ...draft, metric: e.target.value };
            setDraft(next);
            save(next);
          }}
        >
          <option value=''>{t('startingPoint.goal.chooseMetric')}</option>
          {METRICS.map((m) => (
            <option key={m} value={m}>
              {t(`startingPoint.goal.metrics.${m}`)}
            </option>
          ))}
        </SelectField>
        <TextField {...text('target_value', { inputMode: 'decimal' })} />
        <TextField {...text('deadline', { type: 'date' })} />
        <TextField {...text('budget', { inputMode: 'decimal' })} />
        <TextField {...text('allowed_cost', { inputMode: 'decimal' })} />
      </div>
      <SaveLine state={state} />
    </article>
  );
}

function SaveLine({ state }: { state: SaveState }) {
  const { t } = useTranslation();
  const error = state.kind === 'error' ? state.error : null;
  return (
    <>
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
    </>
  );
}

function EconomicsSection({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  return (
    <LazyDetails
      storageKey={`${projectId}:starting-point:project-goal:economics`}
      className='rounded-lg border border-line'
      bodyClassName='border-t border-line p-4'
      summary={
        <summary className='cursor-pointer px-4 py-2 text-sm font-medium'>
          {t('startingPoint.goal.economics')}
        </summary>
      }
    >
      <EconomicsBody projectId={projectId} />
    </LazyDetails>
  );
}

function EconomicsBody({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const economics = useQuery(economicsQuery(projectId));
  if (economics.isError)
    return <Alert>{errorMessage(economics.error, t('errors.generic'))}</Alert>;
  if (!economics.data) return <EconomicsSkeleton />;
  return <EconomicsForm projectId={projectId} economics={economics.data} />;
}

function EconomicsForm({
  projectId,
  economics,
}: {
  projectId: string;
  economics: ProjectEconomics;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const initial = {
    average_check: economics.average_check ?? '',
    target_cpa: economics.target_cpa ?? '',
  };
  const [draft, setDraft] = useState(initial);
  const saved = useRef(initial);
  const version = useRef(economics.version);
  const [state, setState] = useState<SaveState>({ kind: 'idle' });

  const save = () => {
    const next = draft;
    if (
      next.average_check === saved.current.average_check &&
      next.target_cpa === saved.current.target_cpa
    )
      return;
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        const result = await unwrap(
          api.PUT('/api/projects/{id}/economics', {
            params: {
              path: { id: projectId },
              header: { 'If-Match': String(version.current) },
            },
            body: {
              average_check: decimalOrNull(next.average_check),
              target_cpa: decimalOrNull(next.target_cpa),
            },
          }),
        );
        version.current = result.version;
        saved.current = next;
        setState({ kind: 'saved' });
      } catch (error) {
        if (isConflict(error) && error instanceof ApiError) {
          const current = (
            error.body?.error.details as
              { current?: ProjectEconomics } | undefined
          )?.current;
          if (current) {
            version.current = current.version;
            const fresh = {
              average_check: current.average_check ?? '',
              target_cpa: current.target_cpa ?? '',
            };
            saved.current = fresh;
            setDraft(fresh);
          }
        }
        setState({ kind: 'error', error });
      }
      await invalidate();
    });
  };

  const error = state.kind === 'error' ? state.error : null;
  const field = (key: 'average_check' | 'target_cpa', label: string) => (
    <TextField
      label={label}
      inputMode='decimal'
      value={draft[key]}
      error={fieldError(error, key)}
      onChange={(e) => setDraft({ ...draft, [key]: e.target.value })}
      onBlur={save}
    />
  );
  return (
    <div className='flex flex-col gap-3'>
      <div className='flex flex-col gap-4'>
        {field('average_check', t('startingPoint.goal.averageCheck'))}
        {field('target_cpa', t('startingPoint.goal.targetCpa'))}
      </div>
      <SaveLine
        state={
          state.kind === 'error' && isConflict(state.error)
            ? { kind: 'idle' }
            : state
        }
      />
      {state.kind === 'error' && isConflict(state.error) && (
        <Alert>{t('startingPoint.goal.conflict')}</Alert>
      )}
    </div>
  );
}
