import type {
  EvalRegistryRow,
  EvaluationTool,
  Schemas,
} from '@guru/api-client';
import { unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { businessKey } from './business-api';
import { evaluationKey, fmt, fmtDate } from './import-api';

const k = 'evaluation.blocks.registry.landings';
const path = '/api/projects/{id}/evaluation/registry/{campaign_id}/landings';
const input = 'w-full rounded-md border border-line bg-surface px-2 py-1';
const button =
  'self-start rounded-md border border-line px-2 py-1 disabled:opacity-50';
const targetKey = (target: Schemas['EvalLandingTarget']) =>
  `${target.level}:${target.id}`;

export function RegistryLandings({
  projectId,
  campaign,
}: {
  projectId: string;
  campaign: EvalRegistryRow;
}) {
  const { t } = useTranslation();
  const placements = campaign.direct_placements ?? [];
  const [open, setOpen] = useState(false);
  const [placement, setPlacement] = useState<EvaluationTool>(
    placements[0] ?? 'yandex_rsya',
  );
  if (
    !campaign.id &&
    (campaign.tool === 'yandex_search' || campaign.tool === 'yandex_rsya')
  ) {
    return <p className='text-ink-muted'>{t(`${k}.needsAccountReport`)}</p>;
  }
  if (!campaign.id || placements.length === 0) return null;
  const selected = placements.includes(placement)
    ? placement
    : (placements[0] ?? placement);
  return (
    <RememberedDetails
      preference='registry-landings:RegistryLandings'
      className='mt-1 min-w-56'
      onToggle={(e) => setOpen(e.currentTarget.open)}
    >
      <summary className='cursor-pointer text-accent'>
        {t(`${k}.title`)}
      </summary>
      {open && (
        <div className='mt-2 flex flex-col gap-2'>
          <label className='flex flex-col gap-1'>
            {t(`${k}.placement`)}
            <select
              className={input}
              value={selected}
              onChange={(e) => setPlacement(e.target.value as EvaluationTool)}
            >
              {placements.map((value) => (
                <option key={value} value={value}>
                  {t(`evaluation.tools.${value}.label`)}
                </option>
              ))}
            </select>
          </label>
          <LandingDetails
            key={selected}
            projectId={projectId}
            campaignId={campaign.id}
            placement={selected}
          />
        </div>
      )}
    </RememberedDetails>
  );
}

function LandingDetails({
  projectId,
  campaignId,
  placement,
}: {
  projectId: string;
  campaignId: string;
  placement: EvaluationTool;
}) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const [direct, setDirect] = useState(false);
  const params = {
    path: { id: projectId, campaign_id: campaignId },
    query: { placement, from_direct: direct || undefined },
  };
  const queryKey = [
    ...evaluationKey(projectId),
    'landings',
    campaignId,
    placement,
    direct,
  ];
  const query = useQuery({
    queryKey,
    queryFn: () => unwrap(api.GET(path, { params })),
  });
  const mutation = useMutation({
    mutationFn: (body: Schemas['EvalLandingInput']) =>
      unwrap(api.PUT(path, { params, body })),
    onSuccess: async (response) => {
      client.setQueryData(queryKey, response);
      await client.invalidateQueries({ queryKey: businessKey(projectId) });
    },
  });
  const [selected, setSelected] = useState<string>();
  if (query.isPending) return <p role='status'>{t(`${k}.loading`)}</p>;
  if (query.isError)
    return (
      <>
        <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
        {direct && (
          <button
            type='button'
            className={button}
            onClick={() => setDirect(false)}
          >
            {t(`${k}.backToReport`)}
          </button>
        )}
      </>
    );
  const data = query.data;
  if (!data) return null;
  const target =
    data.targets.find((entry) => targetKey(entry) === selected) ??
    data.targets[0];
  return (
    <>
      <button
        type='button'
        className={button}
        disabled={mutation.isPending}
        onClick={() => {
          mutation.reset();
          setDirect(!direct);
        }}
      >
        {t(`${k}.${direct ? 'backToReport' : 'readDirect'}`)}
      </button>
      {target && (
        <>
          <label className='flex flex-col gap-1'>
            {t(`${k}.level`)}
            <select
              className={input}
              value={targetKey(target)}
              disabled={mutation.isPending}
              onChange={(e) => {
                mutation.reset();
                setSelected(e.target.value);
              }}
            >
              {data.targets.map((entry) => (
                <option key={targetKey(entry)} value={targetKey(entry)}>
                  {t(`${k}.levels.${entry.level}`, { id: entry.id })}
                </option>
              ))}
            </select>
          </label>
          <ConfirmationForm
            key={`${direct}:${targetKey(target)}:${target.confirmed?.id ?? ''}`}
            target={target}
            pages={data.pages}
            pending={mutation.isPending}
            save={mutation.mutate}
          />
        </>
      )}
      {mutation.error && (
        <Alert>{errorMessage(mutation.error, t('errors.generic'))}</Alert>
      )}
      <p className='text-ink-muted'>{t(`${k}.detailOnly`)}</p>
      {data.results.length > 0 && (
        <ul className='flex flex-col gap-1'>
          {data.results.map((result) => (
            <li
              key={JSON.stringify([
                result.period_start,
                result.period_end,
                result.page_url,
                result.product_id,
              ])}
              className='rounded border border-line px-2 py-1'
            >
              <p className='break-all font-medium'>{result.page_url}</p>
              <p>
                {fmtDate(result.period_start)} — {fmtDate(result.period_end)}
              </p>
              <p className='text-ink-muted'>{result.source}</p>
              <p>
                {t(`${k}.spend`, {
                  spend: fmt(result.spend),
                  currency: result.currency,
                })}
              </p>
              <p>{t(`${k}.clicks`, { clicks: fmt(result.clicks) })}</p>
            </li>
          ))}
        </ul>
      )}
    </>
  );
}

function canConfirmLanding(
  eligible: boolean,
  reportedCount: number,
  url: string,
  level: Schemas['EvalLandingTarget']['level'],
  sameDestination: boolean,
) {
  return (
    eligible &&
    reportedCount < 2 &&
    (reportedCount === 1 || !!url.trim()) &&
    (level === 'ad' || sameDestination)
  );
}

function ConfirmationForm({
  target,
  pages,
  pending,
  save,
}: {
  target: Schemas['EvalLandingTarget'];
  pages: Schemas['EvalLandingPage'][];
  pending: boolean;
  save: (input: Schemas['EvalLandingInput']) => void;
}) {
  const { t } = useTranslation();
  const reported = target.source_urls;
  const options =
    reported.length === 1
      ? pages.filter((page) => page.url === reported[0])
      : pages;
  const [page, setPage] = useState(
    target.confirmed?.page_key ?? target.suggested_page ?? '',
  );
  const [url, setUrl] = useState('');
  const [sameDestination, setSameDestination] = useState(false);
  const eligible = options.some((p) => p.key === page);
  const ready = canConfirmLanding(
    eligible,
    reported.length,
    url,
    target.level,
    sameDestination,
  );
  return (
    <form
      className='flex flex-col gap-1'
      onSubmit={(e) => {
        e.preventDefault();
        if (!pending && ready) {
          save({
            level: target.level,
            entity_id: target.id,
            page_key: page,
            checked_url: url.trim() || null,
            same_destination: sameDestination,
          });
        }
      }}
    >
      {target.confirmed && <ConfirmedLanding confirmed={target.confirmed} />}
      {reported.length > 0 && (
        <ul className='list-disc break-all pl-4 text-ink-muted'>
          {reported.map((href) => (
            <li key={href}>{href}</li>
          ))}
        </ul>
      )}
      {reported.length > 1 ? (
        <p>{t(`${k}.multiple`)}</p>
      ) : (
        <>
          {reported.length === 0 && (
            <>
              <a
                className='self-start text-accent underline'
                href='https://direct.yandex.ru/'
                target='_blank'
                rel='noreferrer'
              >
                {t(`${k}.openDirect`)}
              </a>
              <label className='flex flex-col gap-1'>
                {t(`${k}.checkedUrl`)}
                <input
                  type='url'
                  required
                  className={input}
                  value={url}
                  disabled={pending}
                  onChange={(e) => setUrl(e.target.value)}
                />
              </label>
            </>
          )}
          <label className='flex flex-col gap-1'>
            {t(`${k}.page`)}
            <select
              required
              className={input}
              value={eligible ? page : ''}
              disabled={pending}
              onChange={(e) => setPage(e.target.value)}
            >
              <option value=''>{t(`${k}.choose`)}</option>
              {options.map((entry) => (
                <option key={entry.key} value={entry.key}>
                  {entry.name || t(`${k}.company`)} · {entry.url}
                </option>
              ))}
            </select>
          </label>
          {options.length === 0 && <p>{t(`${k}.missingPage`)}</p>}
          {target.level !== 'ad' && (
            <label className='flex items-start gap-1'>
              <input
                type='checkbox'
                checked={sameDestination}
                disabled={pending}
                onChange={(e) => setSameDestination(e.target.checked)}
              />
              {t(`${k}.entireObject`)}
            </label>
          )}
          <button type='submit' className={button} disabled={pending || !ready}>
            {t(`${k}.confirm`)}
          </button>
        </>
      )}
    </form>
  );
}

function ConfirmedLanding({
  confirmed,
}: {
  confirmed: NonNullable<Schemas['EvalLandingTarget']['confirmed']>;
}) {
  const { t } = useTranslation();
  return (
    <p className='break-all'>
      {t(`${k}.confirmed`, { url: confirmed.page_url })}
      {confirmed.effective_from &&
        ` · ${t(`${k}.effective`, { date: fmtDate(confirmed.effective_from) })}`}
    </p>
  );
}
