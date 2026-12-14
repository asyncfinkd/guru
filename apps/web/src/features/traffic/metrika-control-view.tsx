import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { api, errorMessage } from '../../lib/api';
import { companyPageTrafficQuery } from './traffic-query';

const endpoint = '/api/projects/{id}/traffic-readiness/metrika/control-view';
const k = 'traffic.metrikaControlView';

export function MetrikaControlView({
  projectId,
  counterId,
}: {
  projectId: string;
  counterId?: string | null;
}) {
  const { t } = useTranslation();
  const cache = useQueryClient();
  const params = { path: { id: projectId } };
  const queryKey = ['project', projectId, 'metrika-control-view', counterId];
  const query = useQuery({
    queryKey,
    queryFn: () => unwrap(api.GET(endpoint, { params })),
  });
  const act = useMutation({
    mutationFn: (body: Schemas['MetrikaControlInput']) =>
      unwrap(api.POST(endpoint, { params, body })),
    onSuccess: (next) => {
      cache.setQueryData(queryKey, next);
      void cache.invalidateQueries({
        queryKey: companyPageTrafficQuery(projectId).queryKey,
      });
    },
    onError: () => cache.invalidateQueries({ queryKey }),
  });
  if (query.isPending || query.isFetching)
    return <p className='text-xs text-ink-muted'>{t(`${k}.loading`)}</p>;
  if (query.isError)
    return (
      <p className='text-xs text-status-problem'>
        {errorMessage(query.error, t('errors.generic'))}
      </p>
    );
  const test = query.data;
  const id = test.test_id;
  const canCheck =
    id &&
    test.status !== 'confirmed' &&
    test.status !== 'expired' &&
    test.test_url;
  return (
    <div className='flex flex-col gap-2 text-xs'>
      <p aria-live='polite'>{t(`${k}.status.${test.status}`)}</p>
      {canCheck && (
        <a
          href={test.test_url ?? undefined}
          target='_blank'
          rel='noopener noreferrer'
          className='self-start text-accent underline'
        >
          {t(`${k}.open`)}
        </a>
      )}
      {test.status === 'confirmed' && (
        <div className='flex flex-col gap-1 text-ink-muted'>
          <span className='break-all'>{test.test_url}</span>
          <span>
            {t(`${k}.evidence`, {
              counter: test.counter_id,
              date: test.hit_at?.replace('T', ' '),
            })}
          </span>
        </div>
      )}
      <div className='flex flex-wrap gap-2'>
        {canCheck && (
          <button
            type='button'
            className='rounded-md border border-line px-2 py-1 text-ink'
            disabled={act.isPending}
            onClick={() => act.mutate({ action: 'check', test_id: id })}
          >
            {t(`${k}.check`)}
          </button>
        )}
        {test.counter_id && (
          <button
            type='button'
            className='rounded-md border border-line px-2 py-1 text-ink'
            disabled={act.isPending}
            onClick={() => act.mutate({ action: 'start' })}
          >
            {t(`${k}.${id ? 'restart' : 'start'}`)}
          </button>
        )}
      </div>
      {act.isError && (
        <p className='text-status-problem'>
          {errorMessage(act.error, t('errors.generic'))}
        </p>
      )}
    </div>
  );
}
