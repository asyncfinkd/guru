import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api, errorMessage } from '../../lib/api';

const endpoint = '/api/projects/{id}/traffic-readiness/metrika/page-goals';
const k = 'traffic.metrikaPageGoals';
const button = 'rounded-md border border-line px-2 py-1 disabled:opacity-50';
const input = 'rounded-md border border-line bg-surface px-2 py-1';
const minutesFormat = new Intl.NumberFormat('ru-RU', {
  maximumFractionDigits: 2,
});
const utcDateFormat = new Intl.DateTimeFormat('ru-RU', {
  dateStyle: 'short',
  timeStyle: 'short',
  timeZone: 'UTC',
});
type Evidence = Schemas['PageGoalEvidence'];
type Action = Schemas['PageGoalAction'];
type Draft = { id: number; name: string; path: string };
type View = Schemas['PageGoalView'];

export function MetrikaPageGoals({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const params = { path: { id: projectId } };
  const queryKey = ['project', projectId, 'metrika-page-goals'];
  const query = useQuery({
    queryKey,
    queryFn: () => unwrap(api.GET(endpoint, { params })),
    retry: false,
  });
  const act = (body: Action) => unwrap(api.POST(endpoint, { params, body }));
  const [drafts, setDrafts] = useState([{ id: 0, name: '', path: '' }]);
  const [previews, setPreviews] = useState<Evidence[]>([]);
  const preview = useMutation({
    // The provider mutation/read lock is scoped to the counter, so preview rows run in order.
    mutationFn: () =>
      drafts.reduce(
        (previous, { name, path }) =>
          previous.then((results) =>
            act({ action: 'preview', draft: { name, path } }).then((result) => [
              ...results,
              result,
            ]),
          ),
        Promise.resolve([] as Evidence[]),
      ),
    onSuccess: setPreviews,
  });
  const create = useMutation({
    mutationFn: () =>
      previews
        .filter((item) => item.status !== 'error')
        .reduce(
          (previous, item) =>
            previous
              .then(() =>
                act({
                  action: 'create',
                  draft: item.draft,
                  counter: item.counter,
                  expression: item.expression,
                }),
              )
              .then(() => undefined),
          Promise.resolve(),
        ),
    onSettled: async () => {
      setPreviews([]);
      await qc.invalidateQueries({ queryKey });
      await qc.invalidateQueries({
        queryKey: ['project', projectId, 'metrika-goals'],
      });
    },
  });
  const connect = useMutation({
    mutationFn: () =>
      unwrap(
        api.POST('/api/projects/{id}/yandex/{source}/connect', {
          params: {
            path: { id: projectId, source: 'metrika' },
            query: { metrika_write: true },
          },
        }),
      ),
    onSuccess: ({ url }) => window.location.assign(url),
  });
  const test = useMutation({
    mutationFn: act,
    onSettled: () => qc.invalidateQueries({ queryKey }),
  });
  const data = query.data;
  const busy =
    preview.isPending ||
    create.isPending ||
    connect.isPending ||
    test.isPending;
  const updateDrafts = (next: Draft[]) => {
    setPreviews([]);
    setDrafts(next);
  };

  return (
    <div className='flex flex-col gap-3 rounded-lg border border-line p-3 text-xs'>
      <h5 className='text-sm font-semibold'>{t(`${k}.title`)}</h5>
      {query.isPending && <p>{t('traffic.metrikaControlView.loading')}</p>}
      {query.error && (
        <p className='text-status-problem'>
          {errorMessage(query.error, t('errors.generic'))}
        </p>
      )}
      <button
        type='button'
        className={`${button} self-start`}
        onClick={() => void query.refetch()}
        disabled={query.isFetching || busy}
      >
        {t(`${k}.refresh`)}
      </button>
      {data && (
        <>
          <GoalInventory
            data={data}
            busy={busy}
            onConnect={() => connect.mutate()}
          />
          <DraftForm
            drafts={drafts}
            busy={busy}
            updateDrafts={updateDrafts}
            onPreview={() => preview.mutate()}
          />
          {previews.length > 0 && (
            <GoalPreview
              data={data}
              previews={previews}
              busy={busy}
              onCreate={() => create.mutate()}
            />
          )}
          {data.evidence.map((item) => (
            <EvidenceCard
              key={`${item.expression}:${item.draft.name}`}
              item={item}
              visitTimeout={data.visit_timeout_seconds}
              busy={busy}
              act={test.mutate}
            />
          ))}
        </>
      )}
      {[
        { key: 'preview', error: preview.error },
        { key: 'create', error: create.error },
        { key: 'connect', error: connect.error },
        { key: 'test', error: test.error },
      ]
        .filter(({ error }) => Boolean(error))
        .map(({ key, error }) => (
          <p key={key} className='text-status-problem'>
            {errorMessage(error, t('errors.generic'))}
          </p>
        ))}
    </div>
  );
}

function GoalInventory({
  data,
  busy,
  onConnect,
}: {
  data: View;
  busy: boolean;
  onConnect: () => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      <p>
        {data.target} · {t(`${k}.counter`, { id: data.counter })}
      </p>
      <p>
        {t(`${k}.read`)} ·{' '}
        {t(`${k}.${data.write_scope ? 'writeScope' : 'noWriteScope'}`)} ·{' '}
        {t(`${k}.${data.write_permission ? 'canWrite' : 'noWritePermission'}`)}
      </p>
      {!data.write_scope && (
        <button
          type='button'
          className={`${button} self-start`}
          disabled={busy}
          onClick={onConnect}
        >
          {t(`${k}.authorize`)}
        </button>
      )}
      <details>
        <summary>{t(`${k}.inventory`, { count: data.goals.length })}</summary>
        <ul className='mt-2 space-y-2'>
          {data.goals.map((goal) => (
            <li key={goal.id} className='break-all'>
              <strong>{goal.name}</strong> · {goal.id} · {goal.kind}
              <p className='text-ink-muted'>{JSON.stringify(goal.criteria)}</p>
            </li>
          ))}
        </ul>
      </details>
    </>
  );
}

function DraftForm({
  drafts,
  busy,
  updateDrafts,
  onPreview,
}: {
  drafts: Draft[];
  busy: boolean;
  updateDrafts: (rows: Draft[]) => void;
  onPreview: () => void;
}) {
  const { t } = useTranslation();
  const changeDraft = (
    index: number,
    field: 'name' | 'path',
    value: string,
  ) => {
    updateDrafts(
      drafts.map((row, i) => (i === index ? { ...row, [field]: value } : row)),
    );
  };
  return (
    <form
      className='flex flex-col gap-2'
      onSubmit={(event) => {
        event.preventDefault();
        onPreview();
      }}
    >
      {drafts.map((draft, index) => (
        <div key={draft.id} className='flex flex-wrap gap-2'>
          <label className='flex flex-1 flex-col gap-1'>
            {t(`${k}.name`)}
            <input
              className={input}
              value={draft.name}
              required
              disabled={busy}
              maxLength={200}
              onChange={(event) =>
                changeDraft(index, 'name', event.target.value)
              }
            />
          </label>
          <label className='flex flex-1 flex-col gap-1'>
            {t(`${k}.path`)}
            <input
              className={input}
              value={draft.path}
              required
              disabled={busy}
              placeholder='/category'
              onChange={(event) =>
                changeDraft(index, 'path', event.target.value)
              }
            />
          </label>
          {drafts.length > 1 && (
            <button
              type='button'
              className={button}
              disabled={busy}
              onClick={() => {
                updateDrafts(drafts.filter((_, i) => i !== index));
              }}
            >
              {t(`${k}.remove`)}
            </button>
          )}
        </div>
      ))}
      <div className='flex flex-wrap gap-2'>
        <button
          type='button'
          className={button}
          disabled={busy || drafts.length >= 20}
          onClick={() => {
            updateDrafts([
              ...drafts,
              {
                id: Math.max(...drafts.map((row) => row.id)) + 1,
                name: '',
                path: '',
              },
            ]);
          }}
        >
          {t(`${k}.add`)}
        </button>
        <button type='submit' className={button} disabled={busy}>
          {t(`${k}.preview`)}
        </button>
      </div>
    </form>
  );
}
function GoalPreview({
  data,
  previews,
  busy,
  onCreate,
}: {
  data: View;
  previews: Evidence[];
  busy: boolean;
  onCreate: () => void;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-col gap-2 rounded-md border border-line p-2'>
      <p>{t(`${k}.confirm`, { id: data.counter })}</p>
      {previews.map((item) => (
        <div key={item.draft.name + item.expression}>
          <strong>{item.draft.name}</strong>
          <p className='break-all'>
            {item.condition_type} {item.condition_url ?? item.expression}
          </p>
          <p>
            {t(`${k}.status.${item.status}`)} {item.goal_id} {item.goal_name}{' '}
            {item.error &&
              t(`${k}.error.${item.error}`, {
                defaultValue: item.error,
              })}
          </p>
        </div>
      ))}
      <button
        type='button'
        className={`${button} self-start`}
        disabled={
          busy ||
          previews.every((item) => item.status === 'error') ||
          (previews.some((item) => item.status === 'preview') &&
            (!data.write_scope || !data.write_permission))
        }
        onClick={onCreate}
      >
        {t(`${k}.create`)}
      </button>
    </div>
  );
}

function EvidenceCard({
  item,
  visitTimeout,
  busy,
  act,
}: {
  item: Evidence;
  visitTimeout: number | null | undefined;
  busy: boolean;
  act: (action: Action) => void;
}) {
  const { t } = useTranslation();
  const [negativePath, setNegativePath] = useState('');
  const goal = item.goal_id;
  return (
    <div className='flex flex-col gap-2 rounded-md border border-line p-2'>
      <strong>
        {item.goal_name ?? item.draft.name} · {goal} ·{' '}
        {t(`${k}.status.${item.status}`)}
      </strong>
      <p className='break-all'>
        {item.condition_type} {item.condition_url ?? item.expression}
      </p>
      <p>{item.checked_at}</p>
      {item.error && (
        <p className='text-status-problem'>
          {t(`${k}.error.${item.error}`, { defaultValue: item.error })}
        </p>
      )}
      {goal && (
        <>
          <p>{t(`${k}.testHelp`)}</p>
          <p className='text-ink-muted'>
            {visitTimeout == null
              ? t(`${k}.timeoutUnknown`)
              : t(`${k}.timeout`, {
                  minutes: minutesFormat.format(visitTimeout / 60),
                })}
          </p>
          <p className='text-ink-muted'>{t(`${k}.verificationHelp`)}</p>
          <button
            type='button'
            className={`${button} self-start`}
            disabled={busy}
            onClick={() =>
              act({
                action: 'start_test',
                goal_id: goal,
                positive: true,
                path: item.draft.path,
              })
            }
          >
            {t(`${k}.positive`)}
          </button>
          <form
            className='flex flex-wrap gap-2'
            onSubmit={(event) => {
              event.preventDefault();
              act({
                action: 'start_test',
                goal_id: goal,
                positive: false,
                path: negativePath,
              });
            }}
          >
            <label className='flex flex-1 flex-col gap-1'>
              {t(`${k}.negativePath`)}
              <input
                className={input}
                value={negativePath}
                required
                disabled={busy}
                onChange={(event) => setNegativePath(event.target.value)}
              />
            </label>
            <button type='submit' className={button} disabled={busy}>
              {t(`${k}.negative`)}
            </button>
          </form>
          {[item.positive, item.negative].map(
            (check) =>
              check && (
                <div
                  key={check.id}
                  className='flex flex-col gap-1 border-t border-line pt-2'
                >
                  <strong>
                    {t(`${k}.${check.positive ? 'positive' : 'negative'}`)}
                  </strong>
                  <a
                    className='break-all text-accent underline'
                    href={check.url}
                    target='_blank'
                    rel='noopener noreferrer'
                  >
                    {check.url}
                  </a>
                  <p>
                    {t(`${k}.evidence`, {
                      hit: check.hit_at ?? '—',
                      reaches: check.reaches ?? '—',
                    })}
                  </p>
                  {!check.positive &&
                    check.reaches == null &&
                    check.first_seen_at &&
                    visitTimeout != null && (
                      <p className='text-ink-muted'>
                        {t(`${k}.negativeEarliest`, {
                          date: utcDateFormat.format(
                            new Date(
                              Date.parse(check.first_seen_at) +
                                visitTimeout * 1000,
                            ),
                          ),
                        })}
                      </p>
                    )}
                  {check.error && (
                    <p className='text-status-problem'>
                      {t(`${k}.error.${check.error}`, {
                        defaultValue: check.error,
                      })}
                    </p>
                  )}
                  {check.reaches == null && (
                    <button
                      type='button'
                      className={`${button} self-start`}
                      disabled={busy}
                      onClick={() =>
                        act({
                          action: 'check_test',
                          goal_id: goal,
                          test_id: check.id,
                        })
                      }
                    >
                      {t(`${k}.check`)}
                    </button>
                  )}
                </div>
              ),
          )}
        </>
      )}
    </div>
  );
}
