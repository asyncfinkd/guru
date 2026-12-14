import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api, errorMessage } from '../../lib/api';
import { directRegistryHash } from '../evaluation/active-tool';
import { smallBtn } from './blog-parts';
import { DirectAdComparison } from './direct-ad-comparison';

const endpoint =
  '/api/projects/{id}/implementation/direct-ad-links/{placement}/{group}';
const k = 'implementation.directAdLinks';
type Selection = Schemas['DirectAdSelection'];
type Candidate = Schemas['DirectAdCandidate'];
export type DirectAdScope = {
  projectId: string;
  productId?: string;
  placement: Schemas['CompanyLaunchPlacement'];
  group: string;
};

const selectionKey = (selection: Selection) =>
  JSON.stringify([selection.registry_id, selection.group_id, selection.ad_id]);

export function DirectAdLinks({
  scope,
  context,
}: {
  scope: DirectAdScope;
  context: string;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  return (
    <div className='flex flex-col gap-2 text-xs'>
      <button
        type='button'
        className={`${smallBtn} self-start`}
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        {t(`${k}.title`)}
      </button>
      {open && <LinkEditor scope={scope} context={context} />}
    </div>
  );
}

function LinkEditor({
  scope,
  context,
}: {
  scope: DirectAdScope;
  context: string;
}) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const queryKey = [
    'project',
    scope.projectId,
    'direct-ad-links',
    scope,
    context,
  ];
  const params = {
    path: {
      id: scope.projectId,
      placement: scope.placement,
      group: scope.group,
    },
    query: { product_id: scope.productId },
  };
  const query = useQuery({
    queryKey,
    queryFn: () => unwrap(api.GET(endpoint, { params })),
  });
  const save = useMutation({
    mutationFn: (body: Schemas['DirectAdLinkInput']) =>
      unwrap(api.PUT(endpoint, { params, body })),
    onSuccess: (view) => client.setQueryData(queryKey, view),
  });
  const refresh = useMutation({
    mutationFn: () =>
      unwrap(
        api.GET(endpoint, {
          params: { ...params, query: { ...params.query, from_direct: true } },
        }),
      ),
    onSuccess: (view) => client.setQueryData(queryKey, view),
  });
  const view = query.data;
  const error = query.error ?? save.error ?? refresh.error;
  const pending = save.isPending || refresh.isPending;
  return (
    <div className='flex flex-col gap-2 border-l border-line pl-3'>
      {query.isPending && <p>{t(`${k}.loading`)}</p>}
      {error && (
        <p className='text-status-problem'>
          {errorMessage(error, t('errors.generic'))}
        </p>
      )}
      {view?.reason && <p>{t(`${k}.reason.${view.reason}`)}</p>}
      {view?.ads.map((ad) => (
        <div key={ad.id} className='flex flex-col gap-2'>
          <AdPicker
            key={ad.linked ? selectionKey(ad.linked) : ''}
            ad={ad}
            candidates={view.candidates}
            pending={pending}
            save={save.mutate}
          />
          {ad.comparison && <DirectAdComparison comparison={ad.comparison} />}
        </div>
      ))}
      <div className='flex flex-wrap items-center gap-3'>
        {view && view.ads.length > 0 && (
          <button
            type='button'
            className={smallBtn}
            disabled={pending}
            onClick={() => refresh.mutate()}
          >
            {t(`${k}.readDirect`)}
          </button>
        )}
        <Link
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId: scope.projectId, gateSlug: 'evaluation' }}
          hash={directRegistryHash(scope.productId)}
          className='text-accent underline'
        >
          {t(`${k}.registry`)}
        </Link>
      </div>
    </div>
  );
}

function AdPicker({
  ad,
  candidates,
  pending,
  save,
}: {
  ad: Schemas['DirectLocalAd'];
  candidates: Candidate[];
  pending: boolean;
  save: (input: Schemas['DirectAdLinkInput']) => void;
}) {
  const { t } = useTranslation();
  const active = ad.linked ? selectionKey(ad.linked) : '';
  return (
    <form
      className='flex flex-wrap items-end gap-2'
      onSubmit={(event) => {
        event.preventDefault();
        const value = new FormData(event.currentTarget).get('ad');
        const selected = candidates.find(
          (candidate) => selectionKey(candidate) === value,
        );
        if (selected) {
          const { registry_id, group_id, ad_id } = selected;
          save({
            local_ad: ad.id,
            selection: { registry_id, group_id, ad_id },
          });
        }
      }}
    >
      <label className='flex min-w-0 flex-col gap-1'>
        <span>
          {t(`${k}.localAd`, ad)}
          {ad.title && ` · ${ad.title}`}
        </span>
        {ad.outdated && (
          <span className='text-status-work'>{t(`${k}.outdated`)}</span>
        )}
        <select
          name='ad'
          defaultValue={active}
          required
          disabled={pending || candidates.length === 0}
          className='min-w-0 max-w-full rounded-lg border border-line bg-surface px-2 py-1'
        >
          <option value=''>{t(`${k}.choose`)}</option>
          {candidates.map((candidate) => (
            <option
              key={selectionKey(candidate)}
              value={selectionKey(candidate)}
            >
              {t(`${k}.candidate`, candidate)}
            </option>
          ))}
        </select>
      </label>
      <button
        type='submit'
        className={smallBtn}
        disabled={pending || candidates.length === 0}
      >
        {t(`${k}.save`)}
      </button>
    </form>
  );
}
