import { type Schemas, unwrap } from '@guru/api-client';
import {
  queryOptions,
  useMutation,
  useQuery,
  useQueries,
  useQueryClient,
} from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { type NavTarget } from '../navigator/navigator-anchors';
import { StatusPill } from '../starting-point/status-pill';
import { useOpenTarget } from '../navigator/use-open-target';
import { smallBtn } from './blog-parts';
import { CompanyPaidPlan } from './company-paid-plan';
import { SearchGroupBudget } from './search-group-budget';
import { CompanyLaunchPageTraffic } from '../traffic/company-page-traffic';
import { DirectAdLinks } from './direct-ad-links';
import { DirectLaunchStatus } from './direct-launch-status';
import { DirectGalleryPlacements } from './direct-product-gallery';
import { DirectStrategySummary } from './direct-strategy-summary';
import { RsyaAudienceSummary } from './rsya-audience';
import { type RsyaImageEdit, RsyaImages, rsyaImageLimit } from './rsya-images';

const k = 'implementation.companyLaunch';
const input = 'w-full rounded-lg border border-line bg-surface px-2 py-1';
type Placement = Schemas['CompanyLaunchPlacement'];
type Launch = Schemas['CompanyLaunch'];
type Settings = Schemas['CompanyLaunchSettings'];
type AdImages = Schemas['CompanyLaunchImages'];
const emptyImages: AdImages = { images: [], preview_image: '' };
type AdVideos = Schemas['CompanyLaunchVideos'];
type Scope = { projectId: string; placement: Placement; group: string };
type LaunchGroup = {
  id: string;
  name: string;
  phrases?: readonly string[];
  segment?: string;
  interests?: string;
  forecast?: Schemas['SearchAssessment'] | null;
};
const path = ({ projectId, placement, group }: Scope) => ({
  path: { id: projectId, placement, group },
});
const endpoint =
  '/api/projects/{id}/implementation/company-launch/{placement}/{group}';

const companyLaunchQuery = (scope: Scope) =>
  queryOptions({
    queryKey: [
      'project',
      scope.projectId,
      'implementation',
      'company-launch',
      scope.placement,
      scope.group,
    ],
    queryFn: () => unwrap(api.GET(endpoint, { params: path(scope) })),
    staleTime: 0,
  });

/** Local preparation for this placement, over all of its saved groups. */
export function CompanyPreparationBadge({
  projectId,
  placement,
  groups,
}: {
  projectId: string;
  placement: Placement;
  groups: readonly { id: string }[] | undefined;
}) {
  const { t } = useTranslation();
  const launches = useQueries({
    queries: (groups ?? []).map(({ id: group }) =>
      companyLaunchQuery({ projectId, placement, group }),
    ),
  });
  const ready = launches.every(
    ({ data }) =>
      data && data.issues.length === 0 && data.final_url && !data.goal_issue,
  );
  const status =
    !groups || launches.some((launch) => !launch.isSuccess)
      ? null
      : groups.length === 0
        ? 'not_started'
        : ready
          ? 'ready'
          : 'in_progress';
  return (
    <StatusPill
      status={status ?? 'not_started'}
      label={status === null ? t(`${k}.statusUnavailable`) : undefined}
    />
  );
}

export function CompanyLaunchPanel({
  projectId,
  placement,
  groups,
  onEditGroup,
}: {
  projectId: string;
  placement: Placement;
  groups: LaunchGroup[];
  onEditGroup?: (id: string) => void;
}) {
  const { t } = useTranslation();
  const [opened, setOpened] = useState(false);
  const [selected, setSelected] = useState('');
  const group =
    groups.find((item) => item.id === selected) ??
    (groups.length === 1 ? groups[0] : undefined);
  const hasGroups = groups.length > 0;
  return (
    <RememberedDetails
      preference='company-launch:CompanyLaunchPanel'
      className='rounded-lg border border-line'
      onToggle={(event) => {
        if (event.currentTarget.open) setOpened(true);
      }}
    >
      <summary className='cursor-pointer px-3 py-2 font-medium'>
        {t(`${k}.title`)}
      </summary>
      {opened && (
        <div className='flex flex-col gap-3 border-t border-line p-3'>
          {hasGroups ? (
            <label className='flex flex-col gap-1'>
              <span>{t(`${k}.group`)}</span>
              <select
                className={input}
                value={group?.id ?? ''}
                onChange={(event) => setSelected(event.target.value)}
              >
                <option value='' disabled>
                  {t(`${k}.chooseGroup`)}
                </option>
                {groups.map((item) => (
                  <option key={item.id} value={item.id}>
                    {item.name}
                  </option>
                ))}
              </select>
            </label>
          ) : (
            <p className='text-sm text-ink-muted'>
              {t(`${k}.createGroupFirst`)}
            </p>
          )}
          {group && (
            <>
              {(group.phrases?.length || group.segment || group.interests) && (
                <dl className='flex flex-col gap-1 text-ink-muted'>
                  {!!group.phrases?.length && (
                    <div>
                      <dt className='font-medium'>{t(`${k}.phrases`)}</dt>
                      <dd className='whitespace-pre-wrap'>
                        {group.phrases.join('\n')}
                      </dd>
                    </div>
                  )}
                  {group.segment && (
                    <div>
                      <dt className='font-medium'>
                        {t('implementation.companyRsya.segment')}
                      </dt>
                      <dd>{group.segment}</dd>
                    </div>
                  )}
                  {group.interests && (
                    <div>
                      <dt className='font-medium'>
                        {t('implementation.paidTools.rsya.groups.interests')}
                      </dt>
                      <dd className='whitespace-pre-wrap'>{group.interests}</dd>
                    </div>
                  )}
                </dl>
              )}
              {group.forecast && (
                <SearchGroupBudget assessment={group.forecast} />
              )}
              <LaunchSettings
                key={group.id}
                scope={{ projectId, placement, group: group.id }}
                onEditGroup={onEditGroup}
              />
            </>
          )}
        </div>
      )}
    </RememberedDetails>
  );
}

function LaunchSettings({
  scope,
  onEditGroup,
}: {
  scope: Scope;
  onEditGroup?: (id: string) => void;
}) {
  const { t } = useTranslation();
  const query = useQuery(companyLaunchQuery(scope));
  if (query.isPending) return <Skeleton className='h-20' />;
  if (!query.data)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  return (
    <>
      {query.isError && (
        <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
      )}
      <LaunchForm scope={scope} data={query.data} onEditGroup={onEditGroup} />
      <DirectAdLinks
        scope={scope}
        context={`${query.data.page?.url ?? ''}:${query.data.version}`}
      />
      {query.data.page && (
        <CompanyLaunchPageTraffic
          projectId={scope.projectId}
          pageKey={query.data.page.key}
          pageUrl={query.data.page.url}
        />
      )}
      <CompanyPaidPlan scope={scope} launch={query.data} />
    </>
  );
}

function useLaunchSettings(scope: Scope, data: Launch) {
  const client = useQueryClient();
  const queryKey = companyLaunchQuery(scope).queryKey;
  const [draft, setDraft] = useState<{ settings: Settings; version: number }>();
  const settings = draft?.settings ?? launchSettings(data);
  const version = draft?.version ?? data.version;
  const update = (edit: (current: Settings) => Settings) => {
    const stored = client.getQueryData<Launch>(queryKey) ?? data;
    setDraft((current) => ({
      settings: edit(current?.settings ?? launchSettings(stored)),
      version: current?.version ?? stored.version,
    }));
  };
  const set = <K extends keyof Settings>(field: K, value: Settings[K]) =>
    update((current) => ({ ...current, [field]: value }));
  const editImage = (edit: RsyaImageEdit) => {
    const newId = edit.op === 'image_add' ? crypto.randomUUID() : '';
    const imageId =
      edit.op === 'image_set' || edit.op === 'item_remove'
        ? settings.ad_images?.images[edit.index]?.id
        : undefined;
    update((current) => ({
      ...current,
      ad_images: applyImageEdit(
        current.ad_images ?? emptyImages,
        edit,
        imageId,
        newId,
      ),
    }));
    return Promise.resolve();
  };
  const save = useMutation({
    mutationFn: () =>
      unwrap(
        api.PUT(endpoint, { params: path(scope), body: { version, settings } }),
      ),
    onSuccess: (next) => {
      client.setQueryData(queryKey, next);
      setDraft((current) =>
        current?.settings === settings
          ? undefined
          : current && { ...current, version: next.version },
      );
    },
    onError: () => client.invalidateQueries({ queryKey }),
  });
  const unchangedUrl =
    settings.page_key === data.settings.page_key &&
    settings.utm_template ===
      (data.settings.utm_template ?? data.recommended_utm);
  const unchanged = Object.entries(settings).every(([key, value]) => {
    const stored =
      key === 'utm_template'
        ? (data.settings.utm_template ?? data.recommended_utm)
        : data.settings[key as keyof Settings];
    return (value ?? null) === (stored ?? null);
  });
  return { settings, set, editImage, version, save, unchangedUrl, unchanged };
}

function launchSettings(data: Launch): Settings {
  return {
    ...data.settings,
    utm_template: data.settings.utm_template ?? data.recommended_utm,
  };
}

function applyImageEdit(
  ad: AdImages,
  edit: RsyaImageEdit,
  imageId: string | undefined,
  newId: string,
): AdImages {
  switch (edit.op) {
    case 'image_add':
      if (ad.images.length >= rsyaImageLimit) return ad;
      return {
        images: [...ad.images, { ...edit.image, id: newId }],
        preview_image: ad.preview_image || newId,
      };
    case 'image_set':
      return {
        ...ad,
        images: ad.images.map((image) =>
          image.id === imageId ? { ...edit.image, id: image.id } : image,
        ),
      };
    case 'item_remove': {
      const images = ad.images.filter((image) => image.id !== imageId);
      return {
        images,
        preview_image:
          imageId === ad.preview_image
            ? (images[0]?.id ?? '')
            : ad.preview_image,
      };
    }
    case 'preview':
      return ad.images.some((image) => image.id === edit.image)
        ? { ...ad, preview_image: edit.image }
        : ad;
  }
}

function LaunchForm({
  scope,
  data,
  onEditGroup,
}: {
  scope: Scope;
  data: Launch;
  onEditGroup?: (id: string) => void;
}) {
  const { t } = useTranslation();
  const { settings, set, editImage, version, save, unchangedUrl, unchanged } =
    useLaunchSettings(scope, data);
  const offer = data.offers.find((item) => item.id === settings.offer_id);
  const showEdit =
    scope.placement === 'rsya' &&
    onEditGroup &&
    data.issues.some(
      (issue) =>
        issue === 'page_missing' ||
        issue === 'page_unavailable' ||
        issue === 'segment_missing',
    );
  return (
    <form
      className='flex flex-col gap-3'
      onSubmit={(event) => {
        event.preventDefault();
        if (!save.isPending && !unchanged && version === data.version)
          save.mutate();
      }}
    >
      <LaunchCreativeFields
        save={save}
        settings={settings}
        set={set}
        editImage={editImage}
        offer={offer}
        data={data}
        scope={scope}
      />
      {scope.placement === 'rsya' && (
        <RsyaAudienceSummary
          value={data.rsya_audience}
          segment={data.rsya_segment}
        />
      )}
      {settings.page_key === data.settings.page_key && (
        <>
          {scope.placement === 'search' && (
            <DirectGalleryPlacements
              scope={scope}
              pageKey={data.page?.key}
              pageUrl={data.page?.url}
            />
          )}
          <DirectLaunchStatus
            scope={scope}
            pageKey={data.page?.key}
            pageUrl={data.page?.url}
          />
          <DirectStrategySummary
            scope={scope}
            pageKey={data.page?.key}
            pageUrl={data.page?.url}
          />
        </>
      )}
      {version !== data.version && <Alert>{t(`${k}.conflict`)}</Alert>}
      {save.isError && (
        <Alert>{errorMessage(save.error, t('errors.generic'))}</Alert>
      )}
      <button
        type='submit'
        className={`${smallBtn} self-start`}
        disabled={save.isPending || unchanged || version !== data.version}
      >
        {t(`${k}.save`)}
      </button>
      {!unchangedUrl && <p className='text-ink-muted'>{t(`${k}.saveUrl`)}</p>}
      {unchangedUrl && data.final_url && (
        <div className='flex flex-col gap-1'>
          <label className='flex flex-col gap-1'>
            {t(`${k}.finalUrl`)}
            <input readOnly className={input} value={data.final_url} />
          </label>
          <CopyLink key={data.final_url} url={data.final_url} />
        </div>
      )}
      {data.issues.length > 0 && (
        <ul className='flex list-disc flex-col gap-1 pl-5 text-ink-muted'>
          {data.issues.map((issue) => {
            const pageIssue =
              issue === 'page_missing' || issue === 'page_unavailable';
            const offerIssue =
              issue === 'offer_missing' || issue === 'offer_unavailable';
            if (
              !unchanged &&
              !pageIssue &&
              !offerIssue &&
              issue !== 'segment_missing'
            )
              return null;
            return (
              <li key={issue}>
                {t(`${k}.issues.${issue}`)}{' '}
                {pageIssue && (
                  <SourceLink projectId={scope.projectId} source='platform' />
                )}
                {offerIssue && (
                  <SourceLink projectId={scope.projectId} source='offer' />
                )}
              </li>
            );
          })}
        </ul>
      )}
      {showEdit && (
        <button
          type='button'
          className={`${smallBtn} self-start`}
          onClick={() => onEditGroup(scope.group)}
        >
          {t(`${k}.editGroup`)}
        </button>
      )}
      <Tracking data={data} projectId={scope.projectId} />
    </form>
  );
}

function LaunchCreativeFields({
  save,
  settings,
  set,
  editImage,
  offer,
  data,
  scope,
}: {
  save: { isPending: boolean };
  settings: Settings;
  set: <K extends keyof Settings>(field: K, value: Settings[K]) => void;
  editImage: (edit: RsyaImageEdit) => Promise<void>;
  offer: Launch['offers'][number] | undefined;
  data: Launch;
  scope: Scope;
}) {
  const { t } = useTranslation();
  return (
    <fieldset disabled={save.isPending} className='flex flex-col gap-3'>
      <label className='flex flex-col gap-1'>
        {t(`${k}.headline`)}
        <input
          className={input}
          value={settings.headline}
          maxLength={200}
          onChange={(event) => set('headline', event.target.value)}
        />
      </label>
      <label className='flex flex-col gap-1'>
        {t(`${k}.adText`)}
        <textarea
          className={input}
          rows={3}
          value={settings.ad_text}
          maxLength={10_000}
          onChange={(event) => set('ad_text', event.target.value)}
        />
      </label>
      {scope.placement === 'rsya' && (
        <LaunchRsyaMedia
          scope={scope}
          settings={settings}
          data={data}
          editImage={editImage}
          set={set}
        />
      )}
      <label className='flex flex-col gap-1'>
        {t(`${k}.offer`)}
        <select
          className={input}
          value={settings.offer_id ?? ''}
          onChange={(event) => set('offer_id', event.target.value || null)}
        >
          <option value=''>{t(`${k}.noOffer`)}</option>
          {settings.offer_id && !offer && (
            <option value={settings.offer_id} disabled>
              {t(`${k}.issues.offer_unavailable`)}
            </option>
          )}
          {data.offers.map((item) => (
            <option key={item.id} value={item.id}>
              {item.text}
            </option>
          ))}
        </select>
      </label>
      {scope.placement === 'search' ? (
        <label className='flex flex-col gap-1'>
          {t(`${k}.page`)}
          <select
            className={input}
            value={settings.page_key ?? ''}
            onChange={(event) => set('page_key', event.target.value || null)}
          >
            <option value=''>{t(`${k}.noPage`)}</option>
            {settings.page_key &&
              !data.pages.some((page) => page.key === settings.page_key) && (
                <option value={settings.page_key} disabled>
                  {t(`${k}.issues.page_unavailable`)}
                </option>
              )}
            {data.pages.map((page) => (
              <option key={page.key} value={page.key}>
                {page.name} · {page.url}
              </option>
            ))}
          </select>
        </label>
      ) : (
        data.page && (
          <p className='break-all'>
            {t(`${k}.groupPage`, { name: data.page.name })} · {data.page.url}
          </p>
        )
      )}
      <label className='flex flex-col gap-1'>
        {t(`${k}.utm`)}
        <textarea
          className={input}
          rows={2}
          maxLength={2_000}
          value={settings.utm_template ?? ''}
          onChange={(event) => set('utm_template', event.target.value)}
        />
      </label>
      <div className='grid gap-3 sm:grid-cols-2'>
        <label className='flex flex-col gap-1'>
          {t(`${k}.periodStart`)}
          <input
            type='date'
            className={input}
            value={settings.period_start ?? ''}
            onChange={(event) =>
              set('period_start', event.target.value || null)
            }
          />
        </label>
        <label className='flex flex-col gap-1'>
          {t(`${k}.periodEnd`)}
          <input
            type='date'
            className={input}
            value={settings.period_end ?? ''}
            onChange={(event) => set('period_end', event.target.value || null)}
          />
        </label>
        <label className='flex flex-col gap-1'>
          {t(`${k}.strategy`)}
          <input
            className={input}
            value={settings.strategy}
            maxLength={200}
            onChange={(event) => set('strategy', event.target.value)}
          />
        </label>
        <label className='flex flex-col gap-1'>
          {t(`${k}.budget`)}
          <input
            className={input}
            inputMode='decimal'
            value={settings.budget}
            maxLength={32}
            onChange={(event) => set('budget', event.target.value)}
          />
        </label>
      </div>
    </fieldset>
  );
}

const sources = {
  platform: { gate: 'starting-point', id: 'gate0-block-marketing-system' },
  offer: { gate: 'starting-point', id: 'gate0-block-offer' },
  direct: {
    gate: 'traffic-readiness',
    id: 'g2-company-yandex-direct',
    parent: 'g2-group-yandex',
  },
  counter: {
    gate: 'traffic-readiness',
    id: 'g2-company-yandex-metrika-s12-title',
    parent: 'g2-group-yandex',
  },
  goal: {
    gate: 'traffic-readiness',
    id: 'g2-company-yandex-metrika-section-3',
    parent: 'g2-group-yandex',
  },
} as const;

function SourceLink({
  projectId,
  source,
}: {
  projectId: string;
  source: keyof typeof sources;
}) {
  const { t } = useTranslation();
  const open = useOpenTarget(projectId);
  const target = sources[source];
  return (
    <Link
      to='/projects/$projectId/gates/$gateSlug'
      params={{ projectId, gateSlug: target.gate }}
      hash={target.id}
      className='underline underline-offset-2'
      onClick={(event) => {
        if (
          event.button !== 0 ||
          event.metaKey ||
          event.ctrlKey ||
          event.shiftKey ||
          event.altKey
        )
          return;
        event.preventDefault();
        const nav: NavTarget = {
          page: { gate: target.gate },
          selector: `#${target.id}`,
          ...('parent' in target ? { parent: `#${target.parent}` } : {}),
        };
        void open(nav);
      }}
    >
      {t(`${k}.sources.${source}`)}
    </Link>
  );
}

function Tracking({ data, projectId }: { data: Launch; projectId: string }) {
  const { t } = useTranslation();
  const cabinet =
    data.direct.cabinet === 'confirmed' ? data.direct.cabinet_id : null;
  return (
    <dl className='grid gap-2 sm:grid-cols-3'>
      <div>
        <dt className='font-medium'>{t(`${k}.cabinet`)}</dt>
        <dd>
          {cabinet
            ? t(`${k}.id`, { id: cabinet })
            : t(`${k}.directStatus.${data.direct.cabinet}`)}
        </dd>
        {cabinet && data.direct.personal !== 'confirmed' && (
          <dd>{t(`${k}.directStatus.${data.direct.personal}`)}</dd>
        )}
        <dd>
          <SourceLink projectId={projectId} source='direct' />
        </dd>
      </div>
      <div>
        <dt className='font-medium'>{t(`${k}.counter`)}</dt>
        <dd>
          {data.counter_id
            ? t(`${k}.id`, { id: data.counter_id })
            : t(`${k}.goalIssues.counter_missing`)}
        </dd>
        <dd>
          <SourceLink projectId={projectId} source='counter' />
        </dd>
      </div>
      <div>
        <dt className='font-medium'>{t(`${k}.goal`)}</dt>
        {data.goal && (
          <dd>
            {data.goal.name} · {t(`${k}.id`, { id: data.goal.id })}
          </dd>
        )}
        {data.goal_issue && <dd>{t(`${k}.goalIssues.${data.goal_issue}`)}</dd>}
        <dd>
          <SourceLink projectId={projectId} source='goal' />
        </dd>
      </div>
    </dl>
  );
}

function CopyLink({ url }: { url: string }) {
  const { t } = useTranslation();
  const [state, setState] = useState<'copied' | 'failed' | null>(null);
  return (
    <div className='flex items-center gap-2'>
      <button
        type='button'
        className={smallBtn}
        onClick={async () => {
          try {
            await navigator.clipboard.writeText(url);
            setState('copied');
          } catch {
            setState('failed');
          }
        }}
      >
        {t(`${k}.copy`)}
      </button>
      {state && <span role='status'>{t(`${k}.${state}`)}</span>}
    </div>
  );
}

function LaunchRsyaMedia({
  scope,
  settings,
  data,
  editImage,
  set,
}: {
  scope: Scope;
  settings: Settings;
  data: Launch;
  editImage: (edit: RsyaImageEdit) => Promise<void>;
  set: <K extends keyof Settings>(field: K, value: Settings[K]) => void;
}) {
  const adImages = settings.ad_images ?? emptyImages;
  const savedImages = data.settings.ad_images?.images ?? [];
  return (
    <>
      <RsyaImages
        projectId={scope.projectId}
        ad={{ id: scope.group, ...adImages }}
        checks={adImages.images.map(
          (image) => data.image_checks?.[savedImages.indexOf(image)],
        )}
        send={editImage}
      />
      <LaunchVideos
        videos={settings.ad_videos}
        onChange={(videos) => set('ad_videos', videos)}
      />
    </>
  );
}

function LaunchVideos({
  videos,
  onChange,
}: {
  videos?: AdVideos | null;
  onChange: (videos: AdVideos) => void;
}) {
  const { t } = useTranslation();
  const fields = [
    ['vertical', '9:16'],
    ['square', '1:1'],
    ['wide', '16:9'],
  ] as const;
  return (
    <section className='flex flex-col gap-2 rounded-lg border border-line p-3'>
      <h4 className='font-medium'>{t(`${k}.videos`)}</h4>
      <p className='text-xs text-ink-muted'>{t(`${k}.videosHint`)}</p>
      {fields.map(([field, ratio]) => (
        <label key={field} className='flex flex-col gap-1'>
          <span>{t(`${k}.videoLink`, { ratio })}</span>
          <input
            type='url'
            className={input}
            value={videos?.[field] ?? ''}
            onChange={(event) =>
              onChange({ ...videos, [field]: event.target.value || null })
            }
          />
        </label>
      ))}
    </section>
  );
}
