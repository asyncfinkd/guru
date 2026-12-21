import { type Schemas, unwrap } from '@guru/api-client';
import {
  queryOptions,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api, errorMessage } from '../../lib/api';
import { useOpenTarget } from '../navigator/use-open-target';

type Scope = { projectId: string; productId: string };
type Period = { start: string; end: string };
const trafficOptions = ['all', 'search', 'network', 'organic'] as const;
const number = new Intl.NumberFormat('ru-RU');
const k = 'traffic.ecommerceEvidence';
const CONVERSION = 'g2-product-yandex-metrika-conversion';
const itemPath =
  '/api/projects/{id}/products/{product_id}/metrika/ecommerce-item';
const visitsPath =
  '/api/projects/{id}/products/{product_id}/metrika/ecommerce-visits';
const path = ({ projectId, productId }: Scope) => ({
  id: projectId,
  product_id: productId,
});

const itemQuery = (scope: Scope) =>
  queryOptions({
    queryKey: ['project', scope.projectId, 'ecommerce-item', scope.productId],
    queryFn: () => unwrap(api.GET(itemPath, { params: { path: path(scope) } })),
  });

export function EcommerceItemConfirmation({
  scope,
  disabled,
}: {
  scope: Scope;
  disabled: boolean;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const query = useQuery(itemQuery(scope));
  const counter = query.data?.counter_id;
  const [draft, setDraft] = useState<string | null>(null);
  const saved = query.data?.item_id ?? '';
  const item = draft ?? saved;
  const confirm = useMutation({
    mutationFn: ({ counterId, id }: { counterId: string; id: string | null }) =>
      unwrap(
        api.PUT(itemPath, {
          params: { path: path(scope) },
          body: { counter_id: counterId, item_id: id },
        }),
      ),
    onSuccess: (next) => {
      qc.setQueryData(itemQuery(scope).queryKey, next);
      setDraft(null);
    },
  });
  if (query.isPending) return null;
  if (query.isError)
    return <p role='alert'>{errorMessage(query.error, t('errors.generic'))}</p>;
  if (!counter)
    return <p className='text-ink-muted'>{t(`${k}.counterRequired`)}</p>;
  return (
    <form
      className='flex flex-col gap-2 rounded-lg border border-line p-2 text-xs'
      onSubmit={(event) => {
        event.preventDefault();
        confirm.mutate({ counterId: counter, id: item.trim() });
      }}
    >
      <label className='flex flex-col gap-1'>
        {t(`${k}.itemLabel`, { counter })}
        <input
          className='w-72 max-w-full rounded-lg border border-line bg-surface px-2 py-1 text-sm'
          value={item}
          maxLength={255}
          disabled={disabled || confirm.isPending}
          onChange={(event) => setDraft(event.currentTarget.value)}
        />
      </label>
      <p className='text-ink-muted'>{t(`${k}.itemHelp`)}</p>
      <div className='flex flex-wrap gap-2'>
        <button
          type='submit'
          className='underline'
          disabled={
            disabled ||
            confirm.isPending ||
            !item.trim() ||
            item.trim() === saved
          }
        >
          {t(`${k}.confirm`)}
        </button>
        {saved && (
          <button
            type='button'
            className='underline'
            disabled={disabled || confirm.isPending}
            onClick={() => confirm.mutate({ counterId: counter, id: null })}
          >
            {t(`${k}.clear`)}
          </button>
        )}
      </div>
      {confirm.isError && (
        <p role='alert'>{errorMessage(confirm.error, t('errors.generic'))}</p>
      )}
      {saved && <p role='status'>{t(`${k}.confirmed`, { id: saved })}</p>}
    </form>
  );
}

export function EcommerceEvidence({
  scope,
  period,
}: {
  scope: Scope;
  period?: Period | null;
}) {
  const { t } = useTranslation();
  const binding = useQuery(itemQuery(scope));
  if (binding.isPending) return null;
  const counter = binding.data?.counter_id;
  const item = binding.data?.item_id;
  return (
    <div className='flex flex-col gap-2 rounded-lg border border-line p-3 text-xs'>
      <p className='font-semibold'>{t(`${k}.title`)}</p>
      {binding.isError ? (
        <p role='alert'>{errorMessage(binding.error, t('errors.generic'))}</p>
      ) : !item || !counter ? (
        <EcommerceBindingLink scope={scope} />
      ) : !period ? (
        <p className='text-ink-muted'>{t(`${k}.periodRequired`)}</p>
      ) : (
        <EcommerceReport
          scope={scope}
          item={item}
          counter={counter}
          period={period}
        />
      )}
    </div>
  );
}

function EcommerceBindingLink({ scope }: { scope: Scope }) {
  const { t } = useTranslation();
  const openTarget = useOpenTarget(scope.projectId);
  return (
    <Link
      to='/projects/$projectId/gates/$gateSlug'
      params={{ projectId: scope.projectId, gateSlug: 'traffic-readiness' }}
      hash={CONVERSION}
      className='text-accent underline'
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
        void openTarget({
          page: { gate: 'traffic-readiness' },
          selector: `#${CONVERSION}`,
          hash: CONVERSION,
          productId: scope.productId,
        });
      }}
    >
      {t(`${k}.bind`)}
    </Link>
  );
}

function EcommerceReport({
  scope,
  period,
  counter,
  item,
}: {
  scope: Scope;
  period: Period;
  counter: string;
  item: string;
}) {
  const { t } = useTranslation();
  const [traffic, setTraffic] = useState<Schemas['EcommerceTraffic']>('all');
  const query = useQuery({
    queryKey: [
      'project',
      scope.projectId,
      'ecommerce-visits',
      scope.productId,
      counter,
      item,
      period.start,
      period.end,
      traffic,
    ],
    queryFn: () =>
      unwrap(
        api.GET(visitsPath, {
          params: {
            path: path(scope),
            query: { start: period.start, end: period.end, traffic },
          },
        }),
      ),
    staleTime: 5 * 60 * 1000,
    retry: false,
  });
  const totals =
    query.data?.item_id === item && query.data?.counter_id === counter
      ? query.data
      : undefined;
  return (
    <>
      <label className='flex items-center gap-2'>
        {t(`${k}.traffic.label`)}
        <select
          className='rounded-md border border-line bg-surface px-2 py-1'
          value={traffic}
          onChange={(event) => {
            const value = event.currentTarget.value;
            const next = trafficOptions.find((option) => option === value);
            if (next) setTraffic(next);
          }}
        >
          {trafficOptions.map((option) => (
            <option key={option} value={option}>
              {t(`${k}.traffic.${option}`)}
            </option>
          ))}
        </select>
      </label>
      {query.isError ? (
        <p role='alert'>{errorMessage(query.error, t('errors.generic'))}</p>
      ) : query.isPending ? (
        <p role='status' className='text-ink-muted'>
          {t(`${k}.loading`)}
        </p>
      ) : totals ? (
        <EcommerceTotals totals={totals} />
      ) : (
        <p role='status' className='text-ink-muted'>
          {t(`${k}.bindingChanged`)}
        </p>
      )}
    </>
  );
}

function EcommerceTotals({
  totals,
}: {
  totals: Schemas['EcommerceVisitTotals'];
}) {
  const { t } = useTranslation();
  const metrics = [
    { key: 'detail', value: totals.detail_visits },
    { key: 'cart', value: totals.cart_visits },
    { key: 'order', value: totals.purchase_visits },
  ];
  return (
    <>
      <p className='text-ink-muted'>
        {t(`${k}.source`, {
          counter: totals.counter_id,
          item: totals.item_id,
          start: totals.start,
          end: totals.end,
          zone: totals.time_zone,
        })}
      </p>
      {totals.sampled && <p role='status'>{t(`${k}.sampled`)}</p>}
      {totals.incomplete && <p role='status'>{t(`${k}.incomplete`)}</p>}
      <dl className='grid grid-cols-[1fr_auto] gap-1'>
        {metrics.map(({ key, value }) => (
          <div className='contents' key={key}>
            <dt>{t(`${k}.${key}`)}</dt>
            <dd className='text-right font-medium tabular-nums'>
              {value == null ? t(`${k}.unknown`) : number.format(value)}
            </dd>
          </div>
        ))}
      </dl>
      <p className='text-ink-muted'>{t(`${k}.sequenceUnknown`)}</p>
    </>
  );
}
