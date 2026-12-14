import { unwrap, type Schemas } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { evaluationKey, fmt, fmtDate, fmtDateTime } from './import-api';
import { percent, setPlanLink } from './plan-api';

const k = 'evaluation.approved';
const select =
  'w-full rounded-md border border-line bg-surface px-2 py-1 text-xs';
type Placement = 'yandex_search' | 'yandex_rsya';
type Row = Schemas['EvalApprovedComparison'];
type Query = {
  placement: Placement;
  product_id?: string;
  company_only?: boolean;
  version_id?: string;
  report_id?: string;
};

function useComparisons(projectId: string, query: Query) {
  return useQuery({
    queryKey: [...evaluationKey(projectId), 'approved-comparisons', query],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/evaluation/approved-comparisons', {
          params: { path: { id: projectId }, query },
        }),
      ),
  });
}

function useConfirm(projectId: string, placement: Placement) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({
      campaign,
      version,
      remove,
    }: {
      campaign: string;
      version: string;
      remove?: boolean;
    }) =>
      setPlanLink(projectId, {
        campaign_id: campaign,
        tool: placement,
        approved_version_id: version,
        remove_approved: remove,
      }),
    onSuccess: () =>
      client.invalidateQueries({ queryKey: evaluationKey(projectId) }),
  });
}

function rowKey(row: Row): string {
  return `${row.campaign_id}:${row.product_id ?? row.page_key}:${row.period_start}:${row.period_end}:${row.landing_url}`;
}

export function ApprovedComparisons({
  projectId,
  productId,
  placement,
  reportId,
  mode = 'both',
}: {
  projectId: string;
  productId: string | null;
  placement: Placement;
  reportId?: string;
  mode?: 'both' | 'compare' | 'link';
}) {
  const { t } = useTranslation();
  const response = useComparisons(projectId, {
    placement,
    product_id: productId ?? undefined,
    company_only: productId === null || undefined,
    report_id: reportId,
  });
  const confirmation = useConfirm(projectId, placement);
  if (response.isPending) return <p role='status'>{t(`${k}.loading`)}</p>;
  if (response.isError)
    return <Alert>{errorMessage(response.error, t('errors.generic'))}</Alert>;
  const rows = response.data ?? [];
  if (!rows.length)
    return <p className='text-xs text-ink-muted'>{t(`${k}.noPage`)}</p>;
  return (
    <div className='flex flex-col gap-2' data-approved-comparisons>
      <h5 className='text-sm font-medium'>{t(`${k}.title`)}</h5>
      {rows.map((row) => (
        <section
          key={rowKey(row)}
          className='flex flex-col gap-1 rounded-md border border-line p-2 text-xs'
        >
          <strong>
            {row.campaign_name || row.external_id} · {row.account_id} · №{' '}
            {row.external_id}
          </strong>
          <span className='text-ink-muted'>
            {fmtDate(row.period_start)} — {fmtDate(row.period_end)} ·{' '}
            {row.landing_url}
          </span>
          {mode !== 'compare' &&
            (row.versions.length > 0 ? (
              <label className='flex flex-col gap-1'>
                {t(`${k}.version`)}
                <select
                  className={select}
                  value={row.linked_version_id ?? ''}
                  disabled={confirmation.isPending}
                  onChange={(e) => {
                    const version = e.target.value || row.linked_version_id;
                    if (version)
                      confirmation.mutate({
                        campaign: row.campaign_id,
                        version,
                        remove: !e.target.value,
                      });
                  }}
                >
                  <option value=''>{t(`${k}.unlinked`)}</option>
                  {row.versions.map((version) => (
                    <option key={version.id} value={version.id}>
                      {t(`${k}.approvedOn`, {
                        date: fmtDateTime(version.approved_at),
                      })}
                    </option>
                  ))}
                </select>
              </label>
            ) : (
              <p className='text-ink-muted'>{t(`${k}.noVersion`)}</p>
            ))}
          {mode !== 'link' && (
            <>
              {row.source && <p className='text-ink-muted'>{row.source}</p>}
              <ComparisonTable row={row} />
            </>
          )}
        </section>
      ))}
      {confirmation.error && (
        <Alert>{errorMessage(confirmation.error, t('errors.generic'))}</Alert>
      )}
    </div>
  );
}

function ComparisonTable({ row }: { row: Row }) {
  const { t } = useTranslation();
  const columns = t('evaluation.active.compare.columns', {
    returnObjects: true,
  }) as string[];
  return (
    <div className='overflow-x-auto'>
      <table className='w-full text-left text-xs'>
        <thead>
          <tr>
            {columns.map((column) => (
              <th key={column} scope='col' className='px-2 py-1'>
                {column}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {row.metrics.map((value) => (
            <tr key={value.metric} className='border-t border-line'>
              <th scope='row' className='px-2 py-1 font-normal'>
                {t(`evaluation.active.metrics.${value.metric}`)}
              </th>
              <td className='px-2 py-1'>{fmt(value.plan)}</td>
              <td className='px-2 py-1'>
                {fmt(value.fact)}
                {value.metric === 'spend' &&
                  value.fact != null &&
                  ` ${row.currency}`}
              </td>
              <td className='px-2 py-1'>
                {value.reason ? (
                  <span className='text-ink-muted'>
                    {t(`${k}.reasons.${value.reason}`)}
                  </span>
                ) : (
                  `${fmt(value.absolute)}${value.relative == null ? '' : ` (${fmt(percent(value.relative))} %)`}`
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function ApprovedCampaignLink({
  projectId,
  productId,
  placement,
  versionId,
}: {
  projectId: string;
  productId: string;
  placement: Placement;
  versionId: string;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  return (
    <RememberedDetails
      preference='approved-comparison:ApprovedCampaignLink'
      className='rounded border border-line p-2'
      onToggle={(e) => setOpen(e.currentTarget.open)}
    >
      <summary className='cursor-pointer font-medium'>
        {t(`${k}.campaign`)}
      </summary>
      {open && (
        <CampaignPicker
          projectId={projectId}
          productId={productId}
          placement={placement}
          versionId={versionId}
        />
      )}
    </RememberedDetails>
  );
}

function CampaignPicker({
  projectId,
  productId,
  placement,
  versionId,
}: {
  projectId: string;
  productId: string;
  placement: Placement;
  versionId: string;
}) {
  const { t } = useTranslation();
  const response = useComparisons(projectId, {
    placement,
    product_id: productId,
    version_id: versionId,
  });
  const confirmation = useConfirm(projectId, placement);
  if (response.isPending) return <p role='status'>{t(`${k}.loading`)}</p>;
  if (response.isError)
    return <Alert>{errorMessage(response.error, t('errors.generic'))}</Alert>;
  const rows = response.data ?? [];
  const selected = rows.find((row) => row.linked_version_id === versionId);
  return (
    <div className='mt-2 flex flex-col gap-2'>
      {rows.length ? (
        <select
          className={select}
          aria-label={t(`${k}.campaign`)}
          disabled={confirmation.isPending}
          value={selected?.campaign_id ?? ''}
          onChange={(e) => {
            const campaign = e.target.value || selected?.campaign_id;
            if (campaign)
              confirmation.mutate({
                campaign,
                version: versionId,
                remove: !e.target.value,
              });
          }}
        >
          <option value=''>{t(`${k}.unlinked`)}</option>
          {rows.map((row) => (
            <option
              key={row.campaign_id}
              value={row.campaign_id}
              disabled={!!selected && selected.campaign_id !== row.campaign_id}
            >
              {row.campaign_name || row.external_id} · {row.account_id} · №{' '}
              {row.external_id}
            </option>
          ))}
        </select>
      ) : (
        <p className='text-ink-muted'>{t(`${k}.noCampaign`)}</p>
      )}
      {confirmation.error && (
        <Alert>{errorMessage(confirmation.error, t('errors.generic'))}</Alert>
      )}
    </div>
  );
}
