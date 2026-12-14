import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link, useLocation } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { ProductDirectTracking } from './product-direct-tracking';
import { ProductUtmControl, UtmEvidence } from './product-utm';
import { companyPageTrafficQuery } from './traffic-query';
import { Pill } from './traffic-ui';

const endpoint = '/api/projects/{id}/traffic-readiness/company-direct-pages';
const k = 'traffic.companyPageTraffic';
export const COMPANY_PAGE_TRAFFIC_ANCHOR = 'g2-company-page-traffic';
const hashPrefix = `${COMPANY_PAGE_TRAFFIC_ANCHOR}/`;
type Page = Schemas['CompanyPageTrafficCheck'];
type Check = Schemas['CompanyPageTrafficInput']['check'];

function pageFromHash(hash: string) {
  if (!hash.startsWith(hashPrefix)) return '';
  try {
    return decodeURIComponent(hash.slice(hashPrefix.length));
  } catch {
    return '';
  }
}

export function CompanyPageTraffic({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const hash = useLocation({ select: (location) => location.hash });
  const [picked, setPicked] = useState<{ hash: string; page: string }>();
  const query = companyPageTrafficQuery(projectId);
  const pages = useQuery(query);
  const mutation = useMutation({
    mutationFn: (body: Schemas['CompanyPageTrafficInput']) =>
      unwrap(api.POST(endpoint, { params: { path: { id: projectId } }, body })),
    onSuccess: (value) => client.setQueryData(query.queryKey, value),
    onError: () => void client.invalidateQueries({ queryKey: query.queryKey }),
  });
  const wanted = picked?.hash === hash ? picked.page : pageFromHash(hash);
  const selected =
    pages.data?.find(({ page }) => page.key === wanted) ?? pages.data?.[0];
  if (pages.isPending) return <Skeleton className='h-14' />;
  if (pages.isError)
    return <Alert>{errorMessage(pages.error, t('errors.generic'))}</Alert>;
  if (!selected)
    return <p className='text-xs text-ink-muted'>{t(`${k}.empty`)}</p>;

  const save = (check: Check) =>
    mutation.mutate({
      page_key: selected.page.key,
      page_url: selected.page.url,
      check,
    });
  return (
    <div className='flex flex-col gap-3 text-xs'>
      <label className='flex flex-col gap-1 font-medium'>
        {t(`${k}.page`)}
        <select
          className='rounded-lg border border-line bg-surface px-2 py-1'
          value={selected.page.key}
          disabled={mutation.isPending}
          onChange={(e) => setPicked({ hash, page: e.target.value })}
        >
          {pages.data.map(({ page }) => (
            <option key={page.key} value={page.key}>
              {page.name}
            </option>
          ))}
        </select>
      </label>
      <a
        href={selected.page.url}
        className='wrap-anywhere underline'
        target='_blank'
        rel='noreferrer'
      >
        {selected.page.url}
      </a>
      {mutation.isError && (
        <Alert>{errorMessage(mutation.error, t('errors.generic'))}</Alert>
      )}
      <ProductUtmControl
        company
        url={selected.page.url}
        check={selected.url_check}
        pending={mutation.isPending && mutation.variables?.check.kind === 'url'}
        disabled={mutation.isPending}
        onCheck={() => save({ kind: 'url' })}
      />
      <PageMeasurement page={selected} save={save} busy={mutation.isPending} />
      <ProductDirectTracking
        projectId={projectId}
        companyPageKey={selected.page.key}
        contextKey={JSON.stringify([
          selected.page.url,
          selected.counter_id,
          selected.goal?.id,
        ])}
        disabled={mutation.isPending}
      />
    </div>
  );
}

export function CompanyLaunchPageTraffic({
  projectId,
  pageKey,
  pageUrl,
}: {
  projectId: string;
  pageKey: string;
  pageUrl: string;
}) {
  const { t } = useTranslation();
  const query = useQuery(companyPageTrafficQuery(projectId));
  const page = query.data?.find(
    ({ page }) => page.key === pageKey && page.url === pageUrl,
  );
  return (
    <div className='flex flex-col gap-2 rounded-lg border border-line p-3 text-xs'>
      <Link
        className='self-start font-medium text-accent underline'
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId, gateSlug: 'traffic-readiness' }}
        hash={hashPrefix + encodeURIComponent(pageKey)}
      >
        {t(`${k}.open`)}
      </Link>
      {query.isPending && <Skeleton className='h-10' />}
      {query.isError && (
        <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
      )}
      {page && (
        <>
          {page.url_check ? (
            <UtmEvidence check={page.url_check} company />
          ) : (
            <p>{t(`${k}.urlMissing`)}</p>
          )}
          <PageMeasurement page={page} />
          <ProductDirectTracking
            projectId={projectId}
            companyPageKey={page.page.key}
            contextKey={JSON.stringify([
              page.page.url,
              page.counter_id,
              page.goal?.id,
            ])}
            disabled
            readOnly
          />
        </>
      )}
    </div>
  );
}

function PageMeasurement({
  page,
  save,
  busy,
}: {
  page: Page;
  save?: (check: Check) => void;
  busy?: boolean;
}) {
  const { t } = useTranslation();
  const { counter_id: counter, goal, counter_evidence, action_evidence } = page;
  const manualCounter =
    save && counter && counter_evidence?.source !== 'control_view';
  return (
    <div className='flex flex-col gap-2 rounded-lg border border-line p-2'>
      <Evidence
        label={
          counter
            ? t(`${k}.counter`, { id: counter })
            : t(`${k}.counterMissing`)
        }
        evidence={counter_evidence}
        onChange={
          manualCounter
            ? (confirmed) =>
                save({ kind: 'counter', counter_id: counter, confirmed })
            : undefined
        }
        busy={busy}
        hint={t(`${k}.counterHint`)}
      />
      <Evidence
        label={
          goal
            ? t(`${k}.action`, { name: goal.name, id: goal.id })
            : t(`${k}.goalMissing`)
        }
        evidence={action_evidence}
        onChange={
          save && counter && goal
            ? (confirmed) =>
                save({
                  kind: 'action',
                  counter_id: counter,
                  goal_id: goal.id,
                  confirmed,
                })
            : undefined
        }
        busy={busy}
        hint={t(`${k}.actionHint`)}
      />
    </div>
  );
}

function Evidence({
  label,
  evidence,
  onChange,
  busy,
  hint,
}: {
  label: string;
  evidence: Page['counter_evidence'];
  onChange?: (confirmed: boolean) => void;
  busy?: boolean;
  hint: string;
}) {
  const { t, i18n } = useTranslation();
  return (
    <div className='flex flex-col gap-1'>
      <div className='flex flex-wrap items-center gap-2 font-medium'>
        {label} <Pill status={evidence ? 'ready' : 'not_started'} />
      </div>
      {evidence ? (
        <p className='text-ink-muted'>
          {t(`${k}.source.${evidence.source}`, {
            date: new Date(evidence.checked_at).toLocaleString(i18n.language),
          })}
        </p>
      ) : (
        <p className='text-ink-muted'>{hint}</p>
      )}
      {onChange && (
        <button
          type='button'
          className='self-start rounded-lg border border-line px-2 py-1 disabled:opacity-50'
          disabled={busy}
          onClick={() => onChange(!evidence)}
        >
          {t(`${k}.${evidence ? 'clear' : 'confirm'}`)}
        </button>
      )}
    </div>
  );
}
