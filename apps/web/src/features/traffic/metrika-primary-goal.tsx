import {
  ApiError,
  type MetrikaFields,
  type MetrikaGoalState,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { passportMetricsQuery } from '../passport/passport-metrics-model';
import {
  companyPageTrafficQuery,
  trafficReadinessQuery,
} from './traffic-query';
import { Pill } from './traffic-ui';

const k = 'traffic.metrikaGoal';
const btn =
  'rounded-lg border border-line px-3 py-1 text-xs font-medium hover:bg-canvas disabled:opacity-50';

/** «Главная цель для паспорта проекта» (docs/domain/01-gates-0-2.md «Главная цель»; legacy `primaryGoal`): a goal of
 * the counter bound in the passport, picked from the Metrika goal list, and its «Работает» / «Не работает» check. Once
 * it works, the passport goal rows (Целевые визиты, Достижения, Конверсия) read it. */
export function MetrikaPrimaryGoal({
  projectId,
  values,
  disabled,
}: {
  projectId: string;
  values: MetrikaFields;
  disabled: boolean;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const goal = values.primary_goal ?? null;
  const [picking, setPicking] = useState(false);
  const list = useQuery({
    queryKey: ['project', projectId, 'metrika-goals'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/traffic-readiness/metrika/goals', {
          params: { path: { id: projectId } },
        }),
      ),
    // The bound counter is needed to tell a goal of another counter; the list itself loads on «Выбрать».
    enabled: picking || goal !== null,
    retry: false,
    staleTime: 60_000,
  });
  const save = useMutation({
    mutationFn: (body: { goal_id: string; state?: MetrikaGoalState | null }) =>
      unwrap(
        api.PUT('/api/projects/{id}/traffic-readiness/metrika/primary-goal', {
          params: { path: { id: projectId } },
          body,
        }),
      ),
    onSuccess: (next) => {
      qc.setQueryData(trafficReadinessQuery(projectId).queryKey, next);
      void qc.invalidateQueries({
        queryKey: companyPageTrafficQuery(projectId).queryKey,
      });
      void qc.invalidateQueries({
        queryKey: passportMetricsQuery(projectId).queryKey,
      });
    },
  });
  const notConnected =
    list.error instanceof ApiError && list.error.status === 409;
  const bound = list.data?.counter;
  const otherCounter =
    goal !== null && bound !== undefined && goal.counter !== bound;
  const busy = disabled || save.isPending;
  const stateKey = goal?.state ?? 'unchecked';

  return (
    <div className='flex flex-col gap-2 rounded-lg border border-line px-4 py-3'>
      <h5 className='text-sm font-semibold'>{t(`${k}.title`)}</h5>
      <p className='text-xs text-ink-muted'>{t(`${k}.lead`)}</p>
      <PrimaryGoalStatus
        goal={goal}
        stateKey={stateKey}
        otherCounter={otherCounter}
        bound={bound}
        notConnected={notConnected}
        projectId={projectId}
        list={list}
        save={save}
      />
      <PrimaryGoalPicker
        picking={picking}
        notConnected={notConnected}
        list={list}
        goal={goal}
        otherCounter={otherCounter}
        busy={busy}
        onPick={(id) =>
          save.mutate({ goal_id: id }, { onSuccess: () => setPicking(false) })
        }
      />
      <PrimaryGoalActions
        busy={busy}
        setPicking={setPicking}
        picking={picking}
        goal={goal}
        otherCounter={otherCounter}
        save={save}
      />
    </div>
  );
}

function PrimaryGoalActions({
  busy,
  setPicking,
  picking,
  goal,
  otherCounter,
  save,
}: {
  busy: boolean;
  setPicking: import('react').Dispatch<import('react').SetStateAction<boolean>>;
  picking: boolean;
  goal: MetrikaFields['primary_goal'] | null;
  otherCounter: boolean;
  save: {
    isError: boolean;
    error: unknown;
    mutate: (body: {
      goal_id: string;
      state?: MetrikaGoalState | null;
    }) => void;
  };
}) {
  const { t } = useTranslation();
  return (
    <>
      <div className='flex flex-wrap gap-2'>
        <button
          type='button'
          className={btn}
          disabled={busy}
          onClick={() => setPicking((p) => !p)}
        >
          {t(`${k}.${picking ? 'hide' : goal ? 'change' : 'pick'}`)}
        </button>
        {goal && !otherCounter && (
          <>
            <button
              type='button'
              className={btn}
              aria-pressed={goal.state === 'works'}
              disabled={busy || goal.state === 'works'}
              onClick={() => save.mutate({ goal_id: goal.id, state: 'works' })}
            >
              {t(`${k}.works`)}
            </button>
            <button
              type='button'
              className={btn}
              aria-pressed={goal.state === 'not_works'}
              disabled={busy || goal.state === 'not_works'}
              onClick={() =>
                save.mutate({ goal_id: goal.id, state: 'not_works' })
              }
            >
              {t(`${k}.notWorks`)}
            </button>
          </>
        )}
        {goal && (
          <button
            type='button'
            className={btn}
            disabled={busy}
            onClick={() => save.mutate({ goal_id: '' })}
          >
            {t(`${k}.clear`)}
          </button>
        )}
      </div>
      {goal && !otherCounter && goal.state !== 'works' && (
        <p className='text-xs text-ink-muted'>{t(`${k}.checkHint`)}</p>
      )}
      {goal?.state === 'works' && !otherCounter && (
        <p className='text-xs text-ink-muted'>{t(`${k}.passportNote`)}</p>
      )}
    </>
  );
}

function PrimaryGoalPicker({
  picking,
  notConnected,
  list,
  goal,
  otherCounter,
  busy,
  onPick,
}: {
  picking: boolean;
  notConnected: boolean;
  list: {
    isPending: boolean;
    isError: boolean;
    error: unknown;
    data?: import('@guru/api-client').MetrikaGoalList;
  };
  goal: MetrikaFields['primary_goal'] | null;
  otherCounter: boolean;
  busy: boolean;
  onPick: (id: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      {picking && !notConnected && (
        <div className='flex flex-col gap-1'>
          {list.isPending ? (
            <p className='text-xs text-ink-muted'>{t(`${k}.loading`)}</p>
          ) : list.data && list.data.goals.length === 0 ? (
            <p className='text-xs text-ink-muted'>
              {t(`${k}.empty`, { counter: list.data.counter })}
            </p>
          ) : list.data ? (
            <label className='flex flex-col gap-1 text-xs'>
              <span className='text-ink-muted'>
                {t(`${k}.select`, { counter: list.data.counter })}
              </span>
              <select
                className='w-full max-w-md rounded-lg border border-line bg-surface px-2 py-1 text-sm'
                value={goal && !otherCounter ? goal.id : ''}
                disabled={busy}
                onChange={(e) => {
                  if (!e.target.value) return;
                  onPick(e.target.value);
                }}
              >
                <option value=''>{t(`${k}.placeholder`)}</option>
                {list.data.goals.map((g) => (
                  <option key={g.id} value={g.id}>
                    {t(`${k}.option`, { name: g.name || '—', id: g.id })}
                  </option>
                ))}
              </select>
            </label>
          ) : null}
        </div>
      )}
    </>
  );
}

function PrimaryGoalStatus({
  goal,
  stateKey,
  otherCounter,
  bound,
  notConnected,
  projectId,
  list,
  save,
}: {
  goal: MetrikaFields['primary_goal'] | null;
  stateKey: string;
  otherCounter: boolean;
  bound: string | undefined;
  notConnected: boolean;
  projectId: string;
  list: {
    isPending: boolean;
    isError: boolean;
    error: unknown;
    data?: import('@guru/api-client').MetrikaGoalList;
  };
  save: {
    isError: boolean;
    error: unknown;
    mutate: (body: {
      goal_id: string;
      state?: MetrikaGoalState | null;
    }) => void;
  };
}) {
  const { t } = useTranslation();
  return (
    <>
      {goal ? (
        <p className='flex flex-wrap items-center gap-2 text-sm'>
          <strong>
            {t(`${k}.current`, { name: goal.name || '—', id: goal.id })}
          </strong>
          <Pill
            status={
              goal.state === 'works'
                ? 'ready'
                : goal.state === 'not_works'
                  ? 'problem'
                  : 'not_started'
            }
            label={t(`${k}.state.${stateKey}`)}
          />
        </p>
      ) : (
        <p className='text-sm text-ink-muted'>{t(`${k}.none`)}</p>
      )}
      {otherCounter && goal && (
        <Alert>
          {t(`${k}.otherCounter`, { counter: goal.counter, bound })}
        </Alert>
      )}
      {notConnected && (
        <p className='flex flex-wrap items-center gap-2 text-xs text-ink-muted'>
          {t(`${k}.notConnected`)}
          <Link
            to='/projects/$projectId/passport'
            params={{ projectId }}
            className='font-medium text-ink underline'
          >
            {t(`${k}.openPassport`)}
          </Link>
        </p>
      )}
      {list.isError && !notConnected && (
        <Alert>{errorMessage(list.error, t('errors.generic'))}</Alert>
      )}
      {save.isError && (
        <Alert>{errorMessage(save.error, t('errors.generic'))}</Alert>
      )}
    </>
  );
}
