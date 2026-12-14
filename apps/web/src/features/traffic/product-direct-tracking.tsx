import { type Schemas, unwrap } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { Alert } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';

const k = 'traffic.productYandex.directTracking';

export function ProductDirectTracking({
  projectId,
  productId,
  companyPageKey,
  contextKey,
  disabled,
  readOnly = false,
}: {
  projectId: string;
  contextKey: string;
  disabled: boolean;
  readOnly?: boolean;
} & (
  | { productId: string; companyPageKey?: never }
  | { companyPageKey: string; productId?: never }
)) {
  const { t } = useTranslation();
  const check = useQuery({
    queryKey: [
      'project',
      projectId,
      'direct-tracking',
      productId,
      companyPageKey,
      contextKey,
    ],
    enabled: readOnly && companyPageKey !== undefined,
    refetchOnMount: readOnly ? 'always' : true,
    refetchOnWindowFocus: false,
    refetchOnReconnect: false,
    gcTime: companyPageKey ? undefined : 0,
    retry: false,
    queryFn: () =>
      companyPageKey !== undefined
        ? unwrap(
            api.GET(
              '/api/projects/{id}/traffic-readiness/company-direct-pages/tracking',
              {
                params: {
                  path: { id: projectId },
                  query: { page_key: companyPageKey },
                },
                cache: 'no-store',
              },
            ),
          )
        : unwrap(
            api.GET(
              '/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/direct-tracking',
              {
                params: { path: { id: projectId, product_id: productId } },
                cache: 'no-store',
              },
            ),
          ),
  });
  const result = check.isSuccess && !check.isFetching ? check.data : undefined;
  if (readOnly && !result && !check.isError) return null;
  return (
    <div className='flex flex-col gap-2 rounded-lg border border-line p-2 text-xs'>
      {!readOnly && (
        <button
          type='button'
          className='self-start rounded-lg border border-line px-3 py-1.5 disabled:opacity-50'
          disabled={disabled || check.isFetching}
          onClick={() => void check.refetch()}
        >
          {t(`${k}.${check.isFetching ? 'checking' : 'check'}`)}
        </button>
      )}
      {check.isError && (
        <Alert>{errorMessage(check.error, t(`${k}.apiError`))}</Alert>
      )}
      {result && (
        <TrackingResults
          result={result}
          projectId={projectId}
          companyPage={companyPageKey !== undefined}
        />
      )}
    </div>
  );
}

function TrackingResults({
  result,
  projectId,
  companyPage,
}: {
  result: Schemas['ProductDirectTracking'];
  projectId: string;
  companyPage: boolean;
}) {
  const { t } = useTranslation();
  return (
    <>
      {result.state !== 'checked' && (
        <p role='status'>
          {t(
            companyPage && result.state === 'no_campaign'
              ? 'traffic.companyPageTraffic.noCampaign'
              : `${k}.${result.state}`,
          )}
        </p>
      )}
      {result.campaigns.map((campaign) => (
        <div key={campaign.campaign_id} className='flex flex-col gap-1'>
          <strong>{t(`${k}.campaign`, { id: campaign.campaign_id })}</strong>
          <TrackingField label='counter' field={campaign.counter} />
          <TrackingField label='goal' field={campaign.goal} />
        </div>
      ))}
      <TrackingOmissions
        items={result?.omissions ?? []}
        projectId={projectId}
      />
    </>
  );
}

function TrackingOmissions({
  items,
  projectId,
}: {
  items: Schemas['TrackingOmission'][];
  projectId: string;
}) {
  const { t } = useTranslation();
  if (!items.length) return null;
  const unique = new Map(
    items.map((item) => [`${item.campaign_id}:${item.reason}`, item] as const),
  );
  return (
    <div className='flex flex-col gap-1'>
      <ul className='list-disc pl-5'>
        {[...unique].map(([key, { campaign_id, reason }]) => (
          <li key={key}>
            {t(`${k}.campaign`, { id: campaign_id })} ·{' '}
            {t(`${k}.omission.${reason}`)}
          </li>
        ))}
      </ul>
      {items.some(({ reason }) => reason === 'missing_from_passport') && (
        <a
          className='self-start text-accent underline'
          href={`/projects/${projectId}/passport`}
        >
          {t(`${k}.refreshPassport`)}
        </a>
      )}
    </div>
  );
}

function TrackingField({
  label,
  field,
}: {
  label: 'counter' | 'goal';
  field: Schemas['TrackingField'];
}) {
  const { t } = useTranslation();
  const actual = field.actual?.length
    ? field.actual.join(', ')
    : t(`${k}.${field.actual ? 'empty' : 'unavailable'}`);
  return (
    <p>
      {t(`${k}.values`, {
        label: t(`${k}.${label}`),
        expected: field.expected ?? t(`${k}.notSelected`),
        actual,
      })}{' '}
      <strong>{t(`${k}.${field.state}`)}</strong>
    </p>
  );
}
