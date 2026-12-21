import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { Alert, Button } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import type { NavTarget } from '../navigator/navigator-anchors';
import { useOpenTarget } from '../navigator/use-open-target';
import { LazyDetails } from '../starting-point/lazy-details';

const endpoint = '/api/projects/{id}/traffic-readiness/page-content/{page}';
const k = 'traffic.content';
const verdictKeys = {
  match: 'implementation.directAdLinks.comparison.status.matches',
  different: 'implementation.directAdLinks.comparison.status.differs',
  unverifiable: 'traffic.domain.results.unknown',
  not_confirmed: `${k}.not_confirmed`,
  not_checked: 'traffic.domain.notChecked',
  stale: 'traffic.productYandex.recheck',
};

export function PublishedContent({
  projectId,
  productId,
}: {
  projectId: string;
  productId?: string;
}) {
  const { t } = useTranslation();
  const id = `g2-${productId ? 'product' : 'company'}-content-comparison`;
  return (
    <LazyDetails
      id={id}
      anchor={id}
      bodyClassName=''
      className='rounded-lg border border-line p-3 text-sm'
      summary={
        <summary className='cursor-pointer font-medium'>
          {t(`${k}.title`)}
        </summary>
      }
    >
      <Comparison
        key={productId ?? 'catalog'}
        projectId={projectId}
        productId={productId}
      />
    </LazyDetails>
  );
}

function Comparison({
  projectId,
  productId,
}: {
  projectId: string;
  productId?: string;
}) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const open = useOpenTarget(projectId);
  const params = { path: { id: projectId, page: productId ?? 'catalog' } };
  const queryKey = [
    'project',
    projectId,
    'published-content',
    params.path.page,
  ];
  const query = useQuery({
    queryKey,
    staleTime: 0,
    queryFn: () => unwrap(api.GET(endpoint, { params })),
  });
  const check = useMutation({
    mutationFn: () => unwrap(api.POST(endpoint, { params })),
    onSuccess: (next) => client.setQueryData(queryKey, next),
  });
  const data = query.data;
  const error = query.error ?? check.error;
  return (
    <div className='mt-3 flex flex-col gap-3'>
      {error && <Alert>{errorMessage(error, t('errors.generic'))}</Alert>}
      {query.isPending && <p>{t('startingPoint.gate.loading')}</p>}
      {data && (
        <>
          <p className='break-all'>{data.url || '—'}</p>
          <div>
            <Button
              variant='secondary'
              disabled={
                !data.url ||
                !data.fields.some((f) => f.expected) ||
                check.isPending
              }
              onClick={() => check.mutate()}
            >
              {t(
                check.isPending
                  ? 'traffic.domain.checking'
                  : 'traffic.domain.check',
              )}
            </Button>
          </div>
          {data.latest && (
            <div className='text-xs break-all text-ink-muted'>
              <p>
                {new Date(data.latest.checked_at).toLocaleString('ru-RU')} ·
                HTTP {data.latest.http_status ?? '—'}
              </p>
              <p>{data.latest.final_url}</p>
              <p>Canonical: {data.latest.canonical.join(', ') || '—'}</p>
              {data.latest.error && (
                <p className='text-status-problem'>
                  {t(verdictKeys.unverifiable)} ({data.latest.error})
                </p>
              )}
            </div>
          )}
          {!data.fields.some((f) => f.expected) && (
            <div className='flex flex-wrap items-center gap-2'>
              <p>{t(`${k}.not_confirmed`)}</p>
              <button
                type='button'
                className='text-accent underline'
                onClick={() =>
                  void open({
                    page: { gate: 'analytics' },
                    selector: productId
                      ? '#product-card-block > details'
                      : '#site-audit-catalog-hub > details',
                    parent: productId ? '#product-card-block' : '#site-audit',
                    productId,
                  })
                }
              >
                {t(`${k}.open_reference`)}
              </button>
            </div>
          )}
          <ul className='flex flex-col gap-2'>
            {data.fields.map((field) => (
              <FieldRow
                key={`${field.section}:${field.key}`}
                field={field}
                open={open}
                productId={productId}
              />
            ))}
          </ul>
        </>
      )}
    </div>
  );
}

function FieldRow({
  field,
  open,
  productId,
}: {
  field: Schemas['FieldResult'];
  open: (target: NavTarget) => Promise<void>;
  productId?: string;
}) {
  const { t } = useTranslation();
  const base = `analytics.siteAudit.${productId ? 'product' : 'hub'}`;
  const label = (key: string) => {
    if (key === 'button_primary')
      return t('analytics.siteAudit.product.primaryButton');
    if (key === 'button_secondary')
      return t('analytics.siteAudit.product.secondaryButton');
    if (key.startsWith('condition:'))
      return t('analytics.siteAudit.product.sections.delivery');
    return t(`${base}.fields.${key}.label`, {
      defaultValue: t(`analytics.siteAudit.home.fields.${key}.label`, {
        defaultValue: key,
      }),
    });
  };
  const target = productId
    ? field.key.startsWith('condition:')
      ? '#product-card-conditions'
      : `#product-card-field-${field.key}`
    : `#catalog-hub-field-${field.key}`;
  const color =
    field.verdict === 'different' && field.critical
      ? 'text-status-problem'
      : field.verdict === 'match'
        ? 'text-status-ready'
        : 'text-ink-muted';
  return (
    <li className='border-t border-line pt-2 break-words'>
      <button
        type='button'
        className='text-accent underline'
        onClick={() =>
          void open({
            page: { gate: 'analytics' },
            selector: target,
            parent: productId
              ? `#product-card-section-${field.section}`
              : '#site-audit-catalog-hub',
            productId,
          })
        }
      >
        {label(field.key)}
      </button>
      <p className={color}>{t(verdictKeys[field.verdict])}</p>
      <p>GURU: {field.expected ?? '—'}</p>
      <p>
        {t('startingPoint.passport.website')}: {field.observed ?? '—'}
      </p>
      {field.confirmed_at && (
        <p className='text-xs text-ink-muted'>
          {new Date(field.confirmed_at).toLocaleString('ru-RU')}
        </p>
      )}
    </li>
  );
}
