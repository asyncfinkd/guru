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

const field = 'rounded-lg border border-line bg-surface px-2 py-1 text-sm';
type ItemStatus = Schemas['EcommerceItemStatus'];
type Candidate = Schemas['EcommerceItemCandidate'];
type Verification = Schemas['EcommerceItemVerification'];

function activeIds(binding: ItemStatus | undefined): string[] {
  return binding?.items
    ? binding.items.filter((item) => item.current).map((item) => item.item_id)
    : binding?.item_id
      ? [binding.item_id]
      : [];
}

function defaultPeriod(): Period {
  const end = new Date();
  const start = new Date(end.getTime() - 90 * 86_400_000);
  return {
    start: start.toISOString().slice(0, 10),
    end: end.toISOString().slice(0, 10),
  };
}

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
  const [draft, setDraft] = useState('');
  const [period, setPeriod] = useState(defaultPeriod);
  const [selected, setSelected] = useState<string[]>([]);
  const verify = useMutation({
    mutationFn: (body: Schemas['EcommerceItemVerifyInput']) =>
      unwrap(api.POST(itemPath, { params: { path: path(scope) }, body })),
    onSuccess: () => setSelected([]),
  });
  const confirm = useMutation({
    mutationFn: (body: Schemas['EcommerceItemInput']) =>
      unwrap(api.PUT(itemPath, { params: { path: path(scope) }, body })),
    onSuccess: async (next) => {
      qc.setQueryData(itemQuery(scope).queryKey, next);
      verify.reset();
      setSelected([]);
      await qc.invalidateQueries({
        queryKey: [
          'project',
          scope.projectId,
          'ecommerce-visits',
          scope.productId,
        ],
      });
    },
  });
  if (query.isPending) return null;
  if (query.isError)
    return <p role='alert'>{errorMessage(query.error, t('errors.generic'))}</p>;
  if (!counter)
    return <p className='text-ink-muted'>{t(`${k}.counterRequired`)}</p>;
  const busy = disabled || verify.isPending || confirm.isPending;
  const verification =
    verify.data?.counter_id === counter ? verify.data : undefined;
  const ids = draft
    .split(/\r?\n/)
    .map((id) => id.trim())
    .filter(Boolean);
  const resetPreview = () => {
    verify.reset();
    setSelected([]);
  };
  return (
    <div className='flex flex-col gap-2 rounded-lg border border-line p-2 text-xs'>
      <p className='font-medium'>{t(`${k}.itemLabel`, { counter })}</p>
      <p className='text-ink-muted'>{t(`${k}.itemHelp`)}</p>
      <SavedItems
        items={query.data?.items ?? []}
        busy={busy}
        onRemove={(id) =>
          confirm.mutate({ counter_id: counter, remove_item_id: id })
        }
      />
      <form
        className='flex flex-col gap-2'
        onSubmit={(event) => {
          event.preventDefault();
          verify.mutate({
            counter_id: counter,
            selection: { item_ids: ids, ...period },
          });
        }}
      >
        <label className='flex flex-col gap-1'>
          {t(`${k}.ids`)}
          <textarea
            className={field}
            rows={4}
            value={draft}
            required
            disabled={busy}
            onChange={(event) => {
              resetPreview();
              setDraft(event.currentTarget.value);
            }}
          />
        </label>
        <div className='flex flex-wrap gap-2'>
          <label className='flex flex-col gap-1'>
            {t(`${k}.sourceStart`)}
            <input
              className={field}
              required
              type='date'
              value={period.start}
              max={period.end}
              disabled={busy}
              onChange={(event) => {
                resetPreview();
                setPeriod({ ...period, start: event.currentTarget.value });
              }}
            />
          </label>
          <label className='flex flex-col gap-1'>
            {t(`${k}.sourceEnd`)}
            <input
              className={field}
              required
              type='date'
              value={period.end}
              min={period.start}
              disabled={busy}
              onChange={(event) => {
                resetPreview();
                setPeriod({ ...period, end: event.currentTarget.value });
              }}
            />
          </label>
        </div>
        <button
          type='submit'
          className='self-start underline'
          disabled={busy || ids.length === 0 || ids.length > 100}
        >
          {t(`${k}.verify`)}
        </button>
      </form>
      {verification && (
        <CandidateList
          verification={verification}
          selected={selected}
          busy={busy}
          onSelect={setSelected}
          onConfirm={() =>
            confirm.mutate({
              counter_id: counter,
              expected_host: verification.host,
              confirm_items: {
                item_ids: selected,
                start: verification.start,
                end: verification.end,
              },
            })
          }
        />
      )}
      {verify.isError && (
        <p role='alert'>{errorMessage(verify.error, t('errors.generic'))}</p>
      )}
      {confirm.isError && (
        <p role='alert'>{errorMessage(confirm.error, t('errors.generic'))}</p>
      )}
    </div>
  );
}

function SavedItems({
  items,
  busy,
  onRemove,
}: {
  items: Schemas['EcommerceItemView'][];
  busy: boolean;
  onRemove: (id: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <ul className='space-y-2'>
      {items.map((item) => (
        <li key={item.item_id} className='rounded-md border border-line p-2'>
          <div className='flex flex-wrap items-center justify-between gap-2'>
            <strong className='break-all'>{item.item_id}</strong>
            <button
              type='button'
              className='underline'
              disabled={busy}
              onClick={() => onRemove(item.item_id)}
            >
              {t(`${k}.clear`)}
            </button>
          </div>
          {item.source_start && item.source_end ? (
            <>
              <p>
                {t(`${k}.observedNames`)}{' '}
                {item.observed_names.join(', ') || '—'}
              </p>
              <p className='text-ink-muted'>
                {t(`${k}.sourcePeriod`, {
                  host: item.source_host,
                  start: item.source_start,
                  end: item.source_end,
                })}
              </p>
            </>
          ) : (
            <p className='text-ink-muted'>{t(`${k}.legacySource`)}</p>
          )}
          <p className='text-ink-muted'>
            {item.current
              ? t(`${k}.confirmedAt`, { date: item.confirmed_at })
              : t(`${k}.recheckSource`)}
          </p>
        </li>
      ))}
    </ul>
  );
}

function CandidateList({
  verification,
  selected,
  busy,
  onSelect,
  onConfirm,
}: {
  verification: Verification;
  selected: string[];
  busy: boolean;
  onSelect: (ids: string[]) => void;
  onConfirm: () => void;
}) {
  const { t } = useTranslation();
  const observed = verification.candidates.filter((row) => row.observed);
  const selectedIds = new Set(selected);
  const toggle = (candidate: Candidate, checked: boolean) =>
    onSelect(
      checked
        ? [...selected, candidate.item_id]
        : selected.filter((id) => id !== candidate.item_id),
    );
  return (
    <div className='flex flex-col gap-2 rounded-md border border-line p-2'>
      <p>
        {t(`${k}.sourcePeriod`, {
          host: verification.host,
          start: verification.start,
          end: verification.end,
        })}
      </p>
      <p className='text-ink-muted'>{t(`${k}.verifyHelp`)}</p>
      {verification.candidates.map((candidate) => (
        <label key={candidate.item_id} className='flex items-start gap-2'>
          <input
            type='checkbox'
            checked={selectedIds.has(candidate.item_id)}
            disabled={busy || !candidate.observed}
            onChange={(event) => toggle(candidate, event.currentTarget.checked)}
          />
          <span className='break-all'>
            <strong>{candidate.item_id}</strong>
            <span className='block text-ink-muted'>
              {candidate.observed
                ? candidate.names.join(', ') || t(`${k}.observed`)
                : t(`${k}.notObserved`)}
            </span>
          </span>
        </label>
      ))}
      <div className='flex flex-wrap gap-2'>
        <button
          type='button'
          className='underline'
          disabled={busy || !observed.length}
          onClick={() => onSelect(observed.map((item) => item.item_id))}
        >
          {t(`${k}.selectObserved`)}
        </button>
        <button
          type='button'
          className='underline'
          disabled={busy || selected.length === 0}
          onClick={onConfirm}
        >
          {t(`${k}.confirm`)}
        </button>
      </div>
    </div>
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
  const items = activeIds(binding.data);
  return (
    <div className='flex flex-col gap-2 rounded-lg border border-line p-3 text-xs'>
      <p className='font-semibold'>{t(`${k}.title`)}</p>
      {items.length > 0 && counter && <EcommerceBindingLink scope={scope} />}
      {binding.isError ? (
        <p role='alert'>{errorMessage(binding.error, t('errors.generic'))}</p>
      ) : items.length === 0 || !counter ? (
        <EcommerceBindingLink scope={scope} />
      ) : !period ? (
        <p className='text-ink-muted'>{t(`${k}.periodRequired`)}</p>
      ) : (
        <EcommerceReport
          scope={scope}
          items={items}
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
  items,
}: {
  scope: Scope;
  period: Period;
  counter: string;
  items: string[];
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
      items,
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
  const reportIds =
    query.data?.item_ids ?? (query.data?.item_id ? [query.data.item_id] : []);
  const totals =
    query.data?.counter_id === counter &&
    reportIds.length === items.length &&
    reportIds.every((id, index) => id === items[index])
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
      <p className='break-all text-ink-muted'>
        {t(`${k}.source`, {
          counter: totals.counter_id,
          item: totals.item_ids?.join(', ') ?? totals.item_id,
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
