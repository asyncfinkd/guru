import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { AUDIENCE_ANCHOR } from '../analytics/target-audience';
import { smallBtn } from './blog-parts';
import { CompanyLaunchPanel, CompanyPreparationBadge } from './company-launch';
import { RsyaAudienceFields } from './rsya-audience';
import { emptyRsyaAudience } from './rsya-audience-model';
import { RsyaCompetitorSites } from './rsya-competitor-sites';
import { rk } from './rsya-query';
import { companyRsyaQuery } from './company-rsya-model';

const k = 'implementation.companyRsya';
const fields = `${rk}.groups`;
const input = 'w-full rounded-lg border border-line bg-surface px-2 py-1';
type Workspace = Schemas['CompanyRsya'];
type Group = Schemas['CompanyRsyaGroup'];

export function CompanyRsyaCard({
  projectId,
  visible = true,
}: {
  projectId: string;
  visible?: boolean;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const query = useQuery({ ...companyRsyaQuery(projectId), enabled: visible });
  const [editing, setEditing] = useState<Group | 'new' | null>(null);
  const active = editing === 'new' ? null : editing;
  const data = query.data;
  const openEditor = (draft: Group | 'new') => {
    setEditing(draft);
    void query.refetch({ cancelRefetch: false });
  };
  return (
    <RememberedDetails
      id='g4-company-direct-rsya'
      preference='company-rsya:CompanyRsyaCard'
      className='rounded-lg border border-line'
      onToggle={(e) => setOpen(e.currentTarget.open)}
    >
      <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-2 px-3 py-2 font-medium'>
        <span>{t(`${k}.title`)}</span>
        <CompanyPreparationBadge
          projectId={projectId}
          placement='rsya'
          groups={visible && query.isSuccess ? query.data.groups : undefined}
        />
      </summary>
      <div className='flex flex-col gap-3 border-t border-line p-3'>
        <h5 className='font-semibold'>{t(`${fields}.editingTitle`)}</h5>
        {open && query.isPending && <Skeleton className='h-20' />}
        {query.isError && (
          <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
        )}
        {data && (
          <>
            {data.groups.map((group, index) => {
              const segment = data.segments.find(
                (item) => item.id === group.segment_id,
              );
              const page = data.pages.find(
                (item) => item.key === group.page_key,
              );
              return (
                <article
                  key={group.id}
                  id={`company-rsya-group-${group.id}`}
                  className='rounded-lg border border-line p-3'
                >
                  <div className='flex flex-wrap items-center gap-2'>
                    <h6 className='font-medium'>
                      {group.name ||
                        t(`${fields}.title`, { number: index + 1 })}
                    </h6>
                    <span className='text-xs text-ink-muted'>
                      {t(`${k}.draft`)}
                    </span>
                    {active?.id !== group.id && (
                      <button
                        type='button'
                        className={`${smallBtn} ml-auto`}
                        disabled={editing !== null}
                        onClick={() => openEditor(group)}
                      >
                        {t('implementation.paidTools.groups.edit')}
                      </button>
                    )}
                  </div>
                  {active?.id === group.id ? (
                    <GroupEditor
                      projectId={projectId}
                      data={data}
                      group={active}
                      onClose={() => setEditing(null)}
                    />
                  ) : (
                    <p className='mt-1 break-words text-ink-muted'>
                      {segment?.name ||
                        (group.segment_id
                          ? t(`${k}.segmentUnavailable`)
                          : t(`${k}.noSegment`))}
                      {' · '}
                      {page?.name ||
                        (group.page_key
                          ? t(`${k}.pageUnavailable`)
                          : t(`${k}.noPage`))}
                    </p>
                  )}
                </article>
              );
            })}
            {editing === 'new' ? (
              <GroupEditor
                projectId={projectId}
                data={data}
                onClose={() => setEditing(null)}
              />
            ) : (
              <button
                type='button'
                className={`${smallBtn} self-start`}
                disabled={editing !== null}
                onClick={() => openEditor('new')}
              >
                {t(`${fields}.add`)}
              </button>
            )}
            <CompanyLaunchPanel
              projectId={projectId}
              placement='rsya'
              groups={data.groups.map((group, index) => ({
                id: group.id,
                name: group.name || t(`${fields}.title`, { number: index + 1 }),
                segment: data.segments.find(
                  (item) => item.id === group.segment_id,
                )?.name,
                interests: group.interests,
              }))}
              onEditGroup={
                editing === null
                  ? (id) => {
                      const group = data.groups.find((item) => item.id === id);
                      if (!group) return;
                      openEditor(group);
                      document
                        .getElementById(`company-rsya-group-${id}`)
                        ?.scrollIntoView({ block: 'start' });
                    }
                  : undefined
              }
            />
          </>
        )}
      </div>
    </RememberedDetails>
  );
}

function GroupEditor({
  projectId,
  data,
  group,
  onClose,
}: {
  projectId: string;
  data: Workspace;
  group?: Group;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const queryKey = companyRsyaQuery(projectId).queryKey;
  const [name, setName] = useState(group?.name ?? '');
  const [segment, setSegment] = useState(group?.segment_id ?? '');
  const [page, setPage] = useState(group?.page_key ?? '');
  const [interests, setInterests] = useState(group?.interests ?? '');
  const [audience, setAudience] = useState<Schemas['RsyaAudience']>(
    group?.audience ?? emptyRsyaAudience,
  );
  const unavailableSegment =
    segment && !data.segments.some((item) => item.id === segment);
  const unavailablePage = page && !data.pages.some((item) => item.key === page);
  const segmentOffers = data.offers.filter(
    (offer) => offer.segment_id === segment,
  );
  const offers = segmentOffers.length
    ? segmentOffers
    : data.offers.filter((offer) => !offer.segment_id);
  const save = useMutation({
    mutationFn: (body: Schemas['CompanyRsyaDraft']) =>
      group
        ? unwrap(
            api.PUT(
              '/api/projects/{id}/implementation/company-rsya/groups/{group}',
              {
                params: { path: { id: projectId, group: group.id } },
                body: { ...body, version: group.version },
              },
            ),
          )
        : unwrap(
            api.POST('/api/projects/{id}/implementation/company-rsya/groups', {
              params: { path: { id: projectId } },
              body,
            }),
          ),
    onSuccess: (next) => {
      client.setQueryData(queryKey, next);
      onClose();
    },
    onError: () => client.invalidateQueries({ queryKey }),
  });

  return (
    <form
      className='mt-2 flex flex-col gap-3'
      onSubmit={(event) => {
        event.preventDefault();
        if (!save.isPending)
          save.mutate({
            name,
            interests,
            audience,
            segment_id: segment || null,
            page_key: page || null,
          });
      }}
    >
      <fieldset disabled={save.isPending} className='flex flex-col gap-3'>
        <label className='flex flex-col gap-1'>
          <span>{t(`${fields}.name`)}</span>
          <input
            className={input}
            value={name}
            maxLength={200}
            onChange={(event) => setName(event.target.value)}
          />
        </label>
        <div className='grid gap-3 sm:grid-cols-2'>
          <div className='flex flex-col gap-1'>
            <label className='flex flex-col gap-1'>
              <span>{t(`${k}.segment`)}</span>
              <select
                className={input}
                value={segment}
                onChange={(event) => setSegment(event.target.value)}
              >
                <option value=''>{t(`${k}.noSegment`)}</option>
                {unavailableSegment && (
                  <option value={segment} disabled>
                    {t(`${k}.segmentUnavailable`)}
                  </option>
                )}
                {data.segments.map((item) => (
                  <option key={item.id} value={item.id}>
                    {item.name}
                  </option>
                ))}
              </select>
            </label>
            {data.segments.length === 0 && (
              <Link
                className='self-start underline'
                to='/projects/$projectId/gates/$gateSlug'
                params={{ projectId, gateSlug: 'analytics' }}
                hash={AUDIENCE_ANCHOR}
              >
                {t(`${k}.openSegments`)}
              </Link>
            )}
          </div>
          <div className='flex flex-col gap-1'>
            <label className='flex flex-col gap-1'>
              <span>{t(`${k}.page`)}</span>
              <select
                className={input}
                value={page}
                onChange={(event) => setPage(event.target.value)}
              >
                <option value=''>{t(`${k}.noPage`)}</option>
                {unavailablePage && (
                  <option value={page} disabled>
                    {t(`${k}.pageUnavailable`)}
                  </option>
                )}
                {data.pages.map((item) => (
                  <option key={item.key} value={item.key}>
                    {item.name === item.url
                      ? item.url
                      : `${item.name} · ${item.url}`}
                  </option>
                ))}
              </select>
            </label>
            {data.pages.length === 0 && (
              <Link
                className='self-start underline'
                to='/projects/$projectId/gates/$gateSlug'
                params={{ projectId, gateSlug: 'starting-point' }}
                hash='gate0-block-marketing-system'
              >
                {t(`${k}.openPages`)}
              </Link>
            )}
          </div>
        </div>
        <div className='flex flex-col gap-1 rounded-lg border border-dashed border-line p-2'>
          <h6 className='font-medium'>{t(`${k}.offer`)}</h6>
          {offers.map((offer) => (
            <p key={offer.id} className='whitespace-pre-wrap'>
              {offer.text}
            </p>
          ))}
          {offers.length === 0 && (
            <Link
              className='self-start underline'
              to='/projects/$projectId/gates/$gateSlug'
              params={{ projectId, gateSlug: 'starting-point' }}
              hash='gate0-block-offer'
            >
              {t(`${k}.openOffer`)}
            </Link>
          )}
        </div>
        <RsyaAudienceFields value={audience} onChange={setAudience} />
        <div className='grid gap-3 sm:grid-cols-2'>
          <label className='flex flex-col gap-1'>
            <span>{t(`${fields}.interests`)}</span>
            <textarea
              className={input}
              rows={3}
              value={interests}
              maxLength={10_000}
              onChange={(event) => setInterests(event.target.value)}
            />
          </label>
          <RsyaCompetitorSites
            scope={{ projectId }}
            domains={data.competitor_domains}
          />
        </div>
      </fieldset>
      {save.isError && (
        <Alert>{errorMessage(save.error, t('errors.generic'))}</Alert>
      )}
      <div className='flex gap-2'>
        <button type='submit' className={smallBtn} disabled={save.isPending}>
          {t(`${k}.save`)}
        </button>
        <button
          type='button'
          className={smallBtn}
          disabled={save.isPending}
          onClick={onClose}
        >
          {t('projects.cancel')}
        </button>
      </div>
    </form>
  );
}
