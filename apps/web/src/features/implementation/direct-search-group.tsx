import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { Disclosure } from '../../components/disclosure';
import { api, errorMessage } from '../../lib/api';
import { withListKeys } from '../../lib/list-keys';
import { fmtDateTime } from '../evaluation/import-api';
import { DirectGalleryAdFacts } from './direct-product-gallery';
import { smallBtn } from './blog-parts';
import {
  type DirectAdScope,
  directAdLinksEndpoint,
  directAdLinksKey,
  directAdLinksParams,
} from './direct-ad-links-model';

const k = 'implementation.directSearchGroup';
const note = 'text-xs text-ink-muted';

export function DirectSearchGroup({ scope }: { scope: DirectAdScope }) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const queryKey = [...directAdLinksKey(scope), 'search-group-facts'];
  const params = directAdLinksParams(scope);
  const query = useQuery({
    queryKey,
    queryFn: () => unwrap(api.GET(directAdLinksEndpoint, { params })),
  });
  const refresh = useMutation({
    mutationFn: () =>
      unwrap(
        api.GET(directAdLinksEndpoint, {
          params: { ...params, query: { ...params.query, from_direct: true } },
        }),
      ),
    onSuccess: (view) => {
      client.setQueryData(queryKey, view);
      void client.invalidateQueries({
        queryKey: directAdLinksKey(scope),
        predicate: (entry) => entry.queryKey.at(-1) !== 'search-group-facts',
      });
    },
  });
  const groups = query.data?.search_groups ?? [];
  const error = query.error ?? refresh.error;
  return (
    <section className='flex flex-col gap-2 rounded-lg border border-line p-3 text-sm'>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <h6 className='font-semibold'>{t(`${k}.title`)}</h6>
        {groups.length > 0 && (
          <button
            type='button'
            className={smallBtn}
            disabled={refresh.isPending}
            onClick={() => refresh.mutate()}
          >
            {t(`${k}.refresh`)}
          </button>
        )}
      </div>
      {query.isPending && <p className={note}>{t(`${k}.loading`)}</p>}
      {error && (
        <p role='alert' className='text-xs text-status-problem'>
          {errorMessage(error, t('errors.generic'))}
        </p>
      )}
      {query.isSuccess && groups.length === 0 && (
        <p className={note}>{t(`${k}.linkRequired`)}</p>
      )}
      {groups.map((group) => (
        <SearchGroupFacts
          key={`${group.campaign_id}:${group.group_id}`}
          group={group}
          refreshFailed={refresh.isError}
        />
      ))}
    </section>
  );
}

function SearchGroupFacts({
  group,
  refreshFailed,
}: {
  group: Schemas['DirectSearchGroupView'];
  refreshFailed: boolean;
}) {
  const { t } = useTranslation();
  const facts = group.facts;
  return (
    <div className='flex flex-col gap-2 rounded border border-line p-2 text-xs'>
      <span className='font-medium'>
        {t(`${k}.source`, {
          campaign: group.campaign_id,
          group: group.group_id,
        })}
        {facts?.group_name && ` · ${facts.group_name}`}
      </span>
      {group.checked_at && (
        <p className={note}>
          {t(`${k}.checkedAt`, { date: fmtDateTime(group.checked_at) })}
        </p>
      )}
      {(refreshFailed || group.refresh_failed) && (
        <p className='text-status-work'>
          {t(`${k}.${facts ? 'stale' : 'unavailable'}`)}
        </p>
      )}
      {facts ? (
        <GroupDetails facts={facts} galleryTarget={group.gallery_target} />
      ) : (
        <p className={note}>{t(`${k}.unknown`)}</p>
      )}
    </div>
  );
}

function GroupDetails({
  facts,
  galleryTarget,
}: {
  facts: Schemas['DirectSearchGroupSnapshot'];
  galleryTarget?: Schemas['DirectGalleryTarget'] | null;
}) {
  const { t } = useTranslation();
  const keywords = facts.keywords?.filter(
    (item) => item.text !== '---autotargeting',
  );
  return (
    <>
      <FactList
        label={t(`${k}.keywords`)}
        values={keywords?.map((item) =>
          [item.text, item.state, item.status].filter(Boolean).join(' · '),
        )}
      />
      <FactList
        label={t(`${k}.groupNegatives`)}
        values={facts.group_negatives}
      />
      <FactList
        label={t(`${k}.campaignNegatives`)}
        values={facts.campaign_negatives}
      />
      <GroupAds facts={facts} galleryTarget={galleryTarget} />
    </>
  );
}

function GroupAds({
  facts,
  galleryTarget,
}: {
  facts: Schemas['DirectSearchGroupSnapshot'];
  galleryTarget?: Schemas['DirectGalleryTarget'] | null;
}) {
  const { t } = useTranslation();
  const label = `${t(`${k}.ads`)} · ${facts.ads?.length ?? t(`${k}.unknown`)}`;
  if (!facts.ads?.length) return <p className='font-medium'>{label}</p>;
  return (
    <Disclosure
      preference={`direct-search-ads:${facts.campaign_id}:${facts.group_id}`}
    >
      <summary className='cursor-pointer font-medium'>{label}</summary>
      <div className='mt-2 flex flex-col gap-2'>
        {facts.ads.map((ad) => (
          <SearchAdFacts key={ad.id} ad={ad} galleryTarget={galleryTarget} />
        ))}
      </div>
    </Disclosure>
  );
}

function SearchAdFacts({
  ad,
  galleryTarget,
}: {
  ad: Schemas['DirectSearchAd'];
  galleryTarget?: Schemas['DirectGalleryTarget'] | null;
}) {
  const { t } = useTranslation();
  return (
    <section className='flex flex-col gap-2 border-t border-line pt-2'>
      <p className='font-medium'>
        {t(`${k}.ad`, { id: ad.id })} ·{' '}
        {[ad.kind, ad.state, ad.status].filter(Boolean).join(' · ')}
      </p>
      {galleryTarget && <DirectGalleryAdFacts ad={ad} target={galleryTarget} />}
      <FactList label={t(`${k}.titles`)} values={ad.titles} />
      <FactList label={t(`${k}.texts`)} values={ad.texts} />
      <FactList label={t(`${k}.callouts`)} values={ad.callouts} />
      <FactList
        label={t(`${k}.sitelinks`)}
        values={ad.sitelinks?.map((link) =>
          [link.title, link.href, link.description].filter(Boolean).join(' · '),
        )}
      />
    </section>
  );
}

function FactList({
  label,
  values,
}: {
  label: string;
  values?: string[] | null;
}) {
  const { t } = useTranslation();
  const total = values?.length;
  return (
    <div>
      <p className='font-medium'>
        {label} · {total ?? t(`${k}.unknown`)}
      </p>
      {!!total && (
        <ul className='list-disc break-words pl-5'>
          {withListKeys(values ?? [], (value) => value).map(({ key, item }) => (
            <li key={key}>{item}</li>
          ))}
        </ul>
      )}
    </div>
  );
}
