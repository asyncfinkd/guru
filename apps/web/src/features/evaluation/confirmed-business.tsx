import { CustomerLinkEditor } from './customer-link';
import { LifecycleSummary } from '../analytics/customer-lifecycle';
import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { type ReactNode, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert } from '../../components/ui';
import { api, catalogQuery, errorMessage } from '../../lib/api';
import { businessKey, businessPath, businessQuery } from './business-api';
import {
  periodKey,
  useBusinessSelection,
  type BusinessSelection,
  type Period,
  type Placement,
} from './business-selection';
import { fmt } from './import-api';

type Revision = Schemas['BusinessRevision'];
type Lead = Schemas['BusinessLead'];
type Order = Schemas['BusinessOrder'];
type Costs = Schemas['BusinessCosts'];

const k = 'evaluation.business';
const field = 'rounded border border-line bg-surface px-2 py-1 text-sm';
const idPattern = String.raw`[A-Za-z0-9._:\-]+`;
const btn =
  'rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50';
const SOURCES = ['tilda', 'workshop', 'crm'] as const;
const QUALIFICATIONS = [
  'unverified',
  'qualified',
  'duplicate',
  'spam',
  'test',
] as const;
const STATUSES = ['awaiting_payment', 'confirmed', 'cancelled'] as const;
const COSTS = [
  'goods',
  'packaging',
  'commission',
  'seller_shipping',
  'fixed',
  'taxes',
  'other',
] as const;

function Label({ name, children }: { name: string; children: ReactNode }) {
  const { t } = useTranslation();
  return (
    <label className='flex min-w-0 flex-col gap-1 text-xs'>
      {t(`${k}.${name}`)}
      {children}
    </label>
  );
}

function reportSource(
  period: Period,
  t: ReturnType<typeof useTranslation>['t'],
) {
  return period.report_source
    ? t(`${k}.reportSources.${period.report_source}`, {
        defaultValue: period.report_source,
      })
    : t(`${k}.reportSourceUnknown`);
}

function PeriodIdentity({ period }: { period: Period }) {
  const { t } = useTranslation();
  const c = period.context;
  return (
    <div className='space-y-1 break-words text-xs text-ink-muted'>
      <p>
        {t(`evaluation.tools.${c.target.placement}.label`)} ·{' '}
        {c.campaign || c.external_campaign_id} · № {c.external_campaign_id} ·{' '}
        {c.account_id}
      </p>
      <p>
        {c.page_url} · {c.period_start} — {c.period_end}
      </p>
      <p>
        {reportSource(period, t)} ·{' '}
        {t(`${k}.reportIdentifier`, { id: c.target.report_id })} ·{' '}
        {t(`${k}.vatMode`, { value: c.vat || '—' })}
      </p>
      {period.read_only_variant && <p>{t(`${k}.historicalVariant`)}</p>}
      {!period.read_only_variant &&
        period.records.some(
          (row) => row.target.report_id !== c.target.report_id,
        ) && <p>{t(`${k}.cohortVersions`)}</p>}
      {period.report_status && (
        <p>
          {t(`${k}.reportImportStatus`)} ·{' '}
          {t(`evaluation.imports.status.${period.report_status}`, {
            defaultValue: period.report_status,
          })}
        </p>
      )}
    </div>
  );
}

type BusinessProps = {
  projectId: string;
  productId: string | null;
  placement?: Placement;
  editable?: boolean;
  selection?: BusinessSelection;
  shared?: boolean;
};
export function ConfirmedBusiness(props: BusinessProps) {
  if (props.selection)
    return <SelectedBusiness {...props} selection={props.selection} shared />;
  return <IndependentBusiness {...props} />;
}
function IndependentBusiness({
  projectId,
  productId,
  placement,
  editable = false,
}: BusinessProps) {
  const selection = useBusinessSelection({
    projectId,
    productId,
    placement,
    editable,
    variants: false,
  });
  return (
    <SelectedBusiness
      projectId={projectId}
      productId={productId}
      placement={placement}
      editable={editable}
      selection={selection}
    />
  );
}
function SelectedBusiness({
  projectId,
  productId,
  editable = false,
  selection,
  shared = false,
}: BusinessProps & { selection: BusinessSelection }) {
  const { t } = useTranslation();
  const catalog = useQuery(catalogQuery(projectId));
  const { current, targetId, unavailable, result, periods, locked } = selection;
  if (result.isPending)
    return (
      <p id={targetId} role='status'>
        {t(`${k}.loading`)}
      </p>
    );
  if (result.isError)
    return <Alert>{errorMessage(result.error, t('errors.generic'))}</Alert>;
  return (
    <section
      id={targetId}
      className='flex min-w-0 flex-col gap-3 text-sm'
      aria-label={t(`${k}.title`)}
      data-business-report-id={current?.context.target.report_id}
      data-business-campaign-id={current?.context.target.campaign_id}
      onChangeCapture={(event) => {
        const form = (event.target as HTMLElement).closest('form');
        if (form) selection.markDirty(form);
      }}
    >
      {unavailable && (
        <p role='status' className='text-status-work'>
          {t(`${k}.${locked ? 'exactUnavailable' : 'linkedUnavailable'}`)}
        </p>
      )}
      <PeriodSelector selection={selection} />
      {current ? (
        <>
          <PeriodIdentity period={current} />
          <p className='break-words text-xs text-ink-muted'>
            {current.context.attribution &&
              t(`${k}.attribution`, {
                value: current.context.attribution,
              })}{' '}
            {t(`${k}.cohort`)} {current.context.time_zone}
          </p>
          <PeriodBusinessContent
            current={current}
            productId={productId}
            projectId={projectId}
            editable={editable && !current.read_only_variant}
            products={catalog.data?.products ?? []}
            selection={selection}
            shared={shared}
          />
        </>
      ) : (
        (!unavailable || (!locked && !periods.length)) && (
          <p className='text-sm text-ink-muted'>
            {t(
              `${k}.${selection.hasCampaign ? 'noCampaignPeriod' : editable ? 'noPeriod' : 'noFacts'}`,
            )}
          </p>
        )
      )}
    </section>
  );
}

function PeriodSelector({ selection }: { selection: BusinessSelection }) {
  const { t } = useTranslation();
  const { periods, current, locked } = selection;
  return periods.length > 0 ? (
    <Label name='period'>
      <select
        className={`${field} min-w-0 w-full`}
        value={current ? periodKey(current) : ''}
        disabled={locked}
        onChange={(event) => {
          if (!selection.selectPeriod(event.target.value))
            event.target.value = current ? periodKey(current) : '';
        }}
      >
        {!current && (
          <option value='' disabled>
            {t(`${k}.choosePeriod`)}
          </option>
        )}
        {periods.map((p) => {
          const c = p.context;
          return (
            <option key={periodKey(p)} value={periodKey(p)}>
              {t(`evaluation.tools.${c.target.placement}.label`)} ·{' '}
              {c.campaign || c.external_campaign_id} · №{' '}
              {c.external_campaign_id} · {c.account_id} · {c.page_url} ·{' '}
              {c.period_start} — {c.period_end} · {reportSource(p, t)} ·{' '}
              {c.target.report_id}
            </option>
          );
        })}
      </select>
    </Label>
  ) : null;
}

export function ConfirmedBusinessFinance({
  productId,
  selection,
}: {
  projectId: string;
  productId: string | null;
  selection: BusinessSelection;
}) {
  const { t } = useTranslation();
  const { current, result, targetId, unavailable } = selection;
  if (result.isPending) return <p role='status'>{t(`${k}.loading`)}</p>;
  if (result.isError)
    return <Alert>{errorMessage(result.error, t('errors.generic'))}</Alert>;
  if (!current)
    return (
      <p className='text-sm text-ink-muted'>
        {t(
          `${k}.${unavailable ? (selection.locked ? 'exactUnavailable' : 'linkedUnavailable') : selection.hasCampaign ? 'noCampaignPeriod' : 'noFacts'}`,
        )}
      </p>
    );
  const acquisition = !productId || current.context.product_id === productId;
  return (
    <section
      className='flex min-w-0 flex-col gap-3 text-sm'
      aria-label={t(`${k}.financeSelection`)}
      data-business-report-id={current.context.target.report_id}
      data-business-campaign-id={current.context.target.campaign_id}
    >
      <PeriodIdentity period={current} />
      {acquisition ? (
        <Outcomes period={current} mode='finance' />
      ) : (
        <ScopedSalesFinance period={current} />
      )}
      <a
        className='self-start text-brand underline'
        href={`#${targetId}`}
        onClick={(event) => {
          event.preventDefault();
          const target = targetId && document.getElementById(targetId);
          if (!target) return;
          for (
            let detail = target.closest('details');
            detail;
            detail = detail.parentElement?.closest('details') ?? null
          )
            detail.open = true;
          target.scrollIntoView?.({ block: 'start' });
        }}
      >
        {t(`${k}.toLeads`)}
      </a>
    </section>
  );
}
function ScopedSalesFinance({ period }: { period: Period }) {
  const { t } = useTranslation();
  const sales = period.scope_sales;
  return (
    <dl className='grid grid-cols-2 gap-3'>
      {(['received', 'paid_order_cost'] as const).map((label) => (
        <div key={label} className='min-w-0 break-words'>
          <dt className='text-xs text-ink-muted'>{t(`${k}.${label}`)}</dt>
          <dd>
            {sales?.[label] == null
              ? '—'
              : `${fmt(String(sales[label]))} ${period.context.currency}`}
          </dd>
        </div>
      ))}
    </dl>
  );
}

function PeriodBusinessContent({
  current,
  productId,
  projectId,
  editable,
  products,
  selection,
  shared,
}: {
  current: Period;
  productId: string | null;
  projectId: string;
  editable: boolean;
  products: ProductChoice[];
  selection: BusinessSelection;
  shared: boolean;
}) {
  const acquisitionScope =
    !productId || current.context.product_id === productId;
  return (
    <>
      {acquisitionScope && (
        <Outcomes period={current} mode={shared ? 'business' : 'all'} />
      )}
      {editable && (
        <LifecycleSummary
          projectId={projectId}
          productId={productId ?? undefined}
        />
      )}
      <SoldProducts
        period={current}
        productId={productId}
        products={products}
      />
      {(!editable || !acquisitionScope) && (
        <ReadOnlyEvents
          period={current}
          products={products}
          productId={productId}
        />
      )}
      {editable && acquisitionScope && current.profit_basis && (
        <ProfitConfirmation
          key={current.profit_basis}
          projectId={projectId}
          productId={productId}
          period={current}
          selection={selection}
        />
      )}
      {editable && acquisitionScope && (
        <BusinessEditor
          key={periodKey(current)}
          projectId={projectId}
          productId={productId}
          period={current}
          products={products}
          selection={selection}
        />
      )}
    </>
  );
}

function ProfitConfirmation({
  projectId,
  productId,
  period,
  selection,
}: {
  projectId: string;
  productId: string | null;
  period: Period;
  selection: BusinessSelection;
}) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const confirm = useMutation({
    mutationFn: ({ costs }: { costs: string; form: HTMLFormElement }) =>
      unwrap(
        api.PUT('/api/projects/{id}/evaluation/business/close', {
          params: {
            path: { id: projectId },
            query: { product_id: productId ?? undefined },
          },
          body: {
            target: period.context.target,
            basis: period.profit_basis ?? '',
            period_costs: costs,
            previous_period_costs: period.period_costs ?? null,
          },
        }),
      ),
    onMutate: selection.markSaving,
    onSuccess: (_, { form }) => selection.clearDirty(form),
    onSettled: () => {
      selection.finishSaving();
      return client.invalidateQueries({ queryKey: businessKey(projectId) });
    },
  });
  return (
    <details className='border-t border-line pt-3'>
      <summary className='cursor-pointer font-medium'>
        {t(`${k}.confirmProfit`)}
      </summary>
      <form
        className='mt-3 flex flex-col gap-3'
        onSubmit={(event) => {
          event.preventDefault();
          confirm.mutate({
            costs: text(new FormData(event.currentTarget), 'period_costs'),
            form: event.currentTarget,
          });
        }}
      >
        <Label name='period_costs'>
          <input
            className={field}
            name='period_costs'
            aria-label={t(`${k}.period_costs`)}
            type='number'
            min='0'
            step='0.01'
            required
            key={period.period_costs ?? 'unknown'}
            defaultValue={period.period_costs ?? ''}
          />
        </Label>
        <label className='flex items-start gap-2 text-xs'>
          <input className='mt-0.5' type='checkbox' required />
          {t(`${k}.complete`)}
        </label>
        <button
          className={`${btn} self-start`}
          type='submit'
          disabled={confirm.isPending}
        >
          {t(`${k}.save`)}
        </button>
        {confirm.isError && (
          <Alert>{errorMessage(confirm.error, t('errors.generic'))}</Alert>
        )}
      </form>
    </details>
  );
}

type ProductChoice = { id: string; name: string };

function SoldProducts({
  period,
  productId,
  products,
}: {
  period: Period;
  productId: string | null;
  products: ProductChoice[];
}) {
  const { t } = useTranslation();
  const sales =
    productId && period.scope_sales
      ? [[productId, period.scope_sales] as const]
      : Object.entries(period.sold_products ?? {});
  return (
    <section className='space-y-2 border-t border-line pt-3'>
      <h4 className='font-medium'>{t(k + '.soldProducts')}</h4>
      <p className='text-xs text-ink-muted'>{t(k + '.soldExplanation')}</p>
      {sales.map(([id, value]) => (
        <div key={id} className='rounded-lg border border-line p-3'>
          <p className='font-medium'>
            {products.find((product) => product.id === id)?.name ?? id}
          </p>
          <dl className='grid grid-cols-2 gap-2'>
            {(
              [
                ['paid_orders', value.paid_orders],
                ['quantity', value.quantity],
                ['received', value.received],
                ['paid_order_cost', value.paid_order_cost],
              ] as const
            ).map(([label, amount]) => (
              <div key={label} className='min-w-0 break-words'>
                <dt className='text-xs text-ink-muted'>{t(k + '.' + label)}</dt>
                <dd>
                  {amount == null ? '—' : fmt(String(amount))}
                  {amount != null &&
                    (label === 'received' || label === 'paid_order_cost') &&
                    ' ' + period.context.currency}
                </dd>
              </div>
            ))}
          </dl>
          {value.unknown_composition_orders > 0 && (
            <p className='text-xs text-ink-muted'>
              {t(k + '.unknownComposition', {
                count: value.unknown_composition_orders,
              })}
            </p>
          )}
          {value.unallocated_paid_orders > value.unknown_composition_orders && (
            <p className='text-xs text-ink-muted'>
              {t(k + '.unallocated', {
                count:
                  value.unallocated_paid_orders -
                  value.unknown_composition_orders,
              })}
            </p>
          )}
        </div>
      ))}
    </section>
  );
}

function Outcomes({
  period,
  mode = 'all',
}: {
  period: Period;
  mode?: 'all' | 'business' | 'finance';
}) {
  const { t } = useTranslation();
  const { metrics: m, spend } = period;
  const includedCosts = COSTS.filter((category) =>
    period.records.some(
      ({ lead }) =>
        (lead.qualification === 'qualified' ||
          lead.record_kind === 'direct_order') &&
        lead.orders.some((order) => order.costs[category] != null),
    ),
  );
  const counts = [
    ['qualified_leads', m.qualified_leads],
    ['orders', m.orders],
    ['paid_orders', m.paid_orders],
    ['payment_events', m.payment_events],
    ['refund_events', m.refund_events],
    ['unverified_leads', m.unverified_leads || null],
    ['excluded_leads', m.excluded_leads || null],
  ] as const;
  const money = [
    ['spend', spend],
    ['qualified_cpl', m.qualified_cpl],
    ['paid_order_cost', m.paid_order_cost],
    ['payments', m.payments],
    ['refunds', m.refunds],
    ['received', m.received],
    ['verified_costs', m.verified_costs],
    ['period_costs', period.period_costs],
    ['net_profit', period.net_profit],
  ] as const;
  return (
    <>
      {mode !== 'finance' && (
        <h4 className='font-medium'>{t(k + '.acquisitionTotals')}</h4>
      )}
      <dl className='grid grid-cols-2 gap-3 sm:grid-cols-3'>
        {mode !== 'finance' &&
          counts.map(([label, value]) => (
            <div key={label} className='min-w-0 break-words'>
              <dt className='text-xs text-ink-muted'>{t(`${k}.${label}`)}</dt>
              <dd>{value == null ? '—' : fmt(String(value))}</dd>
            </div>
          ))}
        {mode !== 'business' &&
          money.map(([label, value]) => (
            <div key={label} className='min-w-0 break-words'>
              <dt className='text-xs text-ink-muted'>{t(`${k}.${label}`)}</dt>
              <dd>
                {value == null
                  ? '—'
                  : `${fmt(value)} ${period.context.currency}`}
              </dd>
            </div>
          ))}
      </dl>
      {mode !== 'finance' && period.economics && (
        <EconomicDiagnostic
          economics={period.economics}
          currency={period.context.currency}
        />
      )}
      {mode !== 'business' && includedCosts.length > 0 && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.includedCosts`, {
            categories: includedCosts
              .map((category) => t(`${k}.costs.${category}`))
              .join(', '),
          })}
        </p>
      )}
      {mode !== 'business' && period.net_profit == null && (
        <p className='text-xs text-ink-muted'>{t(`${k}.profitPending`)}</p>
      )}
    </>
  );
}

export function ScopedEconomicDiagnostics({
  projectId,
  productId,
  placement,
  reportId,
  campaignId,
  start,
  end,
}: {
  projectId: string;
  productId: string | null;
  placement: 'yandex_search' | 'yandex_rsya';
  reportId?: string;
  campaignId?: string;
  start?: string;
  end?: string;
}) {
  const { t } = useTranslation();
  const query = useQuery(businessQuery(projectId, productId));
  const periods = (query.data ?? []).filter(
    ({ context: c, economics }) =>
      economics &&
      c.target.placement === placement &&
      (!reportId || c.target.report_id === reportId) &&
      (!campaignId || c.target.campaign_id === campaignId) &&
      (!start || c.period_start === start) &&
      (!end || c.period_end === end),
  );
  if (!periods.length)
    return (
      <p className='text-xs text-ink-muted'>
        {t('analytics.unitEconomics.order.check_source')}
      </p>
    );
  return (
    <div className='space-y-2'>
      {periods.map((period) => (
        <div key={periodKey(period)}>
          <p className='text-xs text-ink-muted'>
            {period.context.page_url} · {period.context.campaign} ·{' '}
            {period.context.period_start} — {period.context.period_end}
          </p>
          {period.economics && (
            <EconomicDiagnostic
              economics={period.economics}
              currency={period.context.currency}
            />
          )}
        </div>
      ))}
    </div>
  );
}

function EconomicDiagnostic({
  economics: e,
  currency,
}: {
  economics: NonNullable<Period['economics']>;
  currency: string;
}) {
  const { t } = useTranslation();
  const order = 'analytics.unitEconomics.order';
  const values = [
    ['allowed_cpa', e.source?.limits.allowed_cpa],
    ['allowed_cpl', e.allowed_cpl],
    ['allowed_cpc', e.allowed_cpc],
    ['cpa_difference', e.cpa_difference],
    ['cpl_difference', e.cpl_difference],
    ['remaining_approved_budget', e.remaining_approved_budget],
  ] as const;
  return (
    <section className='space-y-2 border-t border-line pt-3'>
      <h4 className='font-semibold'>{t(`${order}.title`)}</h4>
      {e.source && (
        <p className='text-xs text-ink-muted'>
          {t(`${order}.version`, { version: e.source.model_version })}
        </p>
      )}
      {e.approved_source && (
        <p className='text-xs text-ink-muted'>
          {t(`${order}.approved_version`, {
            version: e.approved_source.model_version,
            value:
              e.approved_source.limits.allowed_cpa == null
                ? '—'
                : `${fmt(String(e.approved_source.limits.allowed_cpa))} ₽`,
          })}
        </p>
      )}
      <dl className='grid grid-cols-2 gap-3 sm:grid-cols-3'>
        {values.map(([key, value]) => (
          <div key={key} className='min-w-0 break-words'>
            <dt className='text-xs text-ink-muted'>{t(`${order}.${key}`)}</dt>
            <dd>{value == null ? '—' : `${fmt(String(value))} ${currency}`}</dd>
          </div>
        ))}
      </dl>
      <p className='text-xs text-ink-muted'>
        {t(`${order}.cohort`, e.conversion)}
      </p>
      {e.conversion.ratio == null && (
        <p className='text-xs text-status-work'>
          {t(`${order}.cohort_unknown`)}
        </p>
      )}
      {e.budget_risk && (
        <p className='text-xs text-status-work'>{t(`${order}.budget_risk`)}</p>
      )}
      {e.learning && (
        <div className='text-xs text-ink-muted'>
          <p>
            {t(`${order}.learning`, {
              strategy: e.learning.strategy,
              goal: e.learning.goal_id ?? '—',
              count: fmt(e.learning.conversions),
              date: e.learning.checked_at.slice(0, 10),
            })}
          </p>
          <p>
            {t(`${order}.learning_budget`, {
              cost: fmt(e.learning.ten_conversion_cost),
              budget: fmt(e.learning.weekly_budget),
            })}
          </p>
          {e.learning.goal_tracking_check && (
            <p className='text-status-work'>{t(`${order}.learning_check`)}</p>
          )}
        </div>
      )}
      <p className='text-xs text-status-work'>
        {t(`${order}.${e.over_limit ? 'over_limit' : 'check_source'}`)}
      </p>
    </section>
  );
}

function recordKey(record: Revision) {
  return `${record.lead.source}:${record.lead.lead_id}`;
}

function BusinessEditor({
  projectId,
  productId,
  period,
  products,
  selection,
}: {
  projectId: string;
  productId: string | null;
  period: Period;
  products: ProductChoice[];
  selection: BusinessSelection;
}) {
  const { t } = useTranslation();
  const submitted = useRef<HTMLFormElement | null>(null);
  const client = useQueryClient();
  const [selected, setSelected] = useState('');
  const record = period.records.find((row) => recordKey(row) === selected);
  const write = useMutation({
    mutationFn: (lead: Lead) =>
      unwrap(
        api.PUT(businessPath, {
          params: {
            path: { id: projectId },
            query: { product_id: productId ?? undefined },
            header: { 'If-Match': record?.version ?? 0 },
          },
          body: { lead, target: record?.target ?? period.context.target },
        }),
      ),
    onMutate: selection.markSaving,
    onSuccess: async (saved) => {
      if (submitted.current) selection.clearDirty(submitted.current);
      setSelected(recordKey(saved));
      await Promise.all([
        client.invalidateQueries({
          queryKey: ['project', projectId, 'evaluation'],
        }),
        client.invalidateQueries({
          queryKey: ['project', projectId, 'forecast'],
        }),
        client.invalidateQueries({
          queryKey: ['project', projectId, 'customer-lifecycle'],
        }),
        client.invalidateQueries({
          predicate: ({ queryKey }) =>
            queryKey[0] === 'project' &&
            queryKey[1] === projectId &&
            queryKey.includes('message') &&
            queryKey.includes('logic'),
        }),
      ]);
    },
    onError: () =>
      client.invalidateQueries({ queryKey: businessKey(projectId) }),
    onSettled: selection.finishSaving,
  });

  return (
    <details
      className='border-t border-line pt-3'
      onSubmitCapture={(event) => {
        submitted.current = event.target as HTMLFormElement;
      }}
    >
      <summary className='cursor-pointer font-medium'>
        {t(`${k}.manual`)}
      </summary>
      <div className='mt-3 flex flex-col gap-3'>
        <p className='text-xs text-ink-muted'>{t(`${k}.instructions`)}</p>
        <Label name='record'>
          <select
            className={field}
            value={record ? recordKey(record) : ''}
            onChange={(event) => {
              setSelected(event.target.value);
              write.reset();
            }}
          >
            <option value=''>
              {t(`${k}.${period.accepts_new ? 'newLead' : 'selectLead'}`)}
            </option>
            {period.records.map((row) => (
              <option key={recordKey(row)} value={recordKey(row)}>
                {t(`${k}.sources.${row.lead.source}`)} · {row.lead.lead_id} ·{' '}
                {row.lead.date} ·{' '}
                {row.lead.record_kind === 'direct_order'
                  ? t(k + '.directOrder')
                  : t(k + '.qualifications.' + row.lead.qualification)}
              </option>
            ))}
          </select>
        </Label>
        {record && (
          <RecordHistory
            lead={record.lead}
            currency={period.context.currency}
            products={products}
          />
        )}
        {record && (
          <CustomerLinkEditor
            productId={productId ?? undefined}
            key={`${recordKey(record)}:${record.version}`}
            projectId={projectId}
            lead={record.lead}
            pending={write.isPending}
            save={write.mutate}
          />
        )}
        {record ? (
          <RecordForm
            key={`${recordKey(record)}:${record.version}`}
            lead={record.lead}
            products={products}
            pending={write.isPending}
            save={write.mutate}
          />
        ) : (
          period.accepts_new && (
            <NewLeadForm
              period={period}
              pending={write.isPending}
              save={write.mutate}
            />
          )
        )}
        {write.isError && (
          <Alert>{errorMessage(write.error, t('errors.generic'))}</Alert>
        )}
        {write.isSuccess && (
          <p role='status' className='text-xs'>
            {t(`${k}.saved`)}
          </p>
        )}
      </div>
    </details>
  );
}

function ReadOnlyEvents({
  period,
  products,
  productId,
}: {
  period: Period;
  products: ProductChoice[];
  productId: string | null;
}) {
  const { t } = useTranslation();
  const [picked, setPicked] = useState('');
  const records = period.records.filter(
    ({ lead }) =>
      !productId ||
      period.context.product_id === productId ||
      lead.orders.some((order) =>
        order.items?.some((item) => item.product_id === productId),
      ),
  );
  const record = records.find((row) => recordKey(row) === picked) ?? records[0];
  if (!record) return null;
  return (
    <details className='border-t border-line pt-3'>
      <summary className='cursor-pointer font-medium'>
        {t(k + '.eventHistory')}
      </summary>
      <div className='mt-3 space-y-3'>
        <Label name='record'>
          <select
            className={field}
            value={recordKey(record)}
            onChange={(event) => setPicked(event.target.value)}
          >
            {records.map((row) => (
              <option key={recordKey(row)} value={recordKey(row)}>
                {t(k + '.sources.' + row.lead.source)} · {row.lead.lead_id} ·{' '}
                {row.lead.date} ·{' '}
                {row.lead.record_kind === 'direct_order'
                  ? t(k + '.directOrder')
                  : t(k + '.qualifications.' + row.lead.qualification)}
              </option>
            ))}
          </select>
        </Label>
        <RecordHistory
          lead={record.lead}
          currency={period.context.currency}
          products={products}
        />
      </div>
    </details>
  );
}

function RecordHistory({
  lead,
  currency,
  products,
}: {
  lead: Lead;
  currency: string;
  products: ProductChoice[];
}) {
  const { t } = useTranslation();
  return (
    <ul className='space-y-2'>
      {lead.closed_without_sale && <li>{t(`${k}.closedOutcome`)}</li>}
      {lead.orders.map((order) => (
        <li key={order.id}>
          {t(`${k}.order`)} {order.id} · {order.date} ·{' '}
          {t(`${k}.statuses.${order.status}`)}
          <ul className='space-y-1 pl-4 text-xs text-ink-muted'>
            <li>
              {t(
                k +
                  (order.items_complete
                    ? '.itemsComplete'
                    : '.itemsIncomplete'),
              )}
            </li>
            {order.items?.map((item) => (
              <li key={item.id}>
                {item.id} ·{' '}
                {products.find((product) => product.id === item.product_id)
                  ?.name ?? item.product_id}{' '}
                · {fmt(item.quantity)} ·{' '}
                {item.amount == null ? '—' : fmt(item.amount)} {currency}
                {item.received != null && (
                  <>
                    {' '}
                    · {t(k + '.received')} {fmt(item.received)} {currency}
                  </>
                )}
              </li>
            ))}
            {order.payments.map((payment) => (
              <li key={payment.id}>
                {t(`${k}.payment`)} {payment.id} · {payment.date} ·{' '}
                {fmt(payment.amount)} {currency}
                {payment.refunds.map((refund) => (
                  <div className='pl-4' key={refund.id}>
                    {t(`${k}.refund`)} {refund.id} · {refund.date} ·{' '}
                    {fmt(refund.amount)} {currency}
                  </div>
                ))}
              </li>
            ))}
          </ul>
        </li>
      ))}
    </ul>
  );
}

type Action =
  | 'qualification'
  | 'order'
  | 'payment'
  | 'refund'
  | 'cost'
  | 'outcome'
  | 'item'
  | 'itemsComplete';
const ACTIONS: Action[] = [
  'qualification',
  'outcome',
  'order',
  'payment',
  'refund',
  'cost',
  'item',
  'itemsComplete',
];

function text(form: FormData, name: string) {
  return String(form.get(name) ?? '').trim();
}

function applyOperation(lead: Lead, action: Action, form: FormData): Lead {
  if (action === 'outcome')
    return { ...lead, closed_without_sale: text(form, 'outcome') === 'closed' };
  if (action === 'qualification') {
    const qualification = text(form, 'qualification') as Lead['qualification'];
    return {
      ...lead,
      qualification,
      closed_without_sale:
        qualification === 'qualified' && lead.closed_without_sale,
    };
  }
  const id = text(form, 'id');
  const date = text(form, 'date');
  const amount = text(form, 'amount');
  const orderId = text(form, 'order');
  const status = text(form, 'status') as Order['status'];
  if (action === 'order' && !orderId) {
    return {
      ...lead,
      closed_without_sale: false,
      orders: [...lead.orders, { id, date, status, payments: [], costs: {} }],
    };
  }
  const orders = lead.orders.map((order): Order => {
    if (order.id !== orderId) return order;
    switch (action) {
      case 'order':
        return { ...order, status };
      case 'item': {
        const item = {
          id,
          product_id: text(form, 'product'),
          quantity: text(form, 'quantity'),
          amount: amount || null,
          received: text(form, 'received') || null,
        };
        return {
          ...order,
          items: [
            ...(order.items ?? []).filter((before) => before.id !== id),
            item,
          ],
          items_complete: false,
        };
      }
      case 'itemsComplete':
        return { ...order, items_complete: text(form, 'complete') === 'yes' };
      case 'cost':
        return {
          ...order,
          costs: {
            ...order.costs,
            [text(form, 'category') as keyof Costs]: amount || null,
          },
        };
      case 'payment':
        return {
          ...order,
          status: order.status === 'cancelled' ? order.status : 'confirmed',
          payments: order.payments.some(
            (payment) =>
              payment.id === id &&
              payment.date === date &&
              payment.amount === amount,
          )
            ? order.payments
            : [...order.payments, { id, date, amount, refunds: [] }],
        };
      case 'refund':
        return {
          ...order,
          payments: order.payments.map((payment) =>
            payment.id === text(form, 'payment') &&
            !payment.refunds.some(
              (refund) =>
                refund.id === id &&
                refund.date === date &&
                refund.amount === amount,
            )
              ? {
                  ...payment,
                  refunds: [...payment.refunds, { id, date, amount }],
                }
              : payment,
          ),
        };
    }
  });
  return {
    ...lead,
    orders,
    closed_without_sale:
      lead.closed_without_sale &&
      orders.every((order) => order.status === 'cancelled'),
  };
}

const formGrid = 'grid items-end gap-3 sm:grid-cols-2';

function IdentityFields({ min, max }: { min: string; max?: string }) {
  const { t } = useTranslation();
  return (
    <>
      <Label name='externalId'>
        <input
          name='id'
          className={field}
          required
          maxLength={64}
          pattern={idPattern}
          aria-label={t(`${k}.externalId`)}
        />
      </Label>
      <Label name='date'>
        <input
          name='date'
          type='date'
          className={field}
          required
          min={min}
          max={max}
          aria-label={t(`${k}.date`)}
        />
      </Label>
    </>
  );
}

function QualificationField({ value }: { value?: Lead['qualification'] }) {
  const { t } = useTranslation();
  return (
    <Label name='qualification'>
      <select name='qualification' className={field} defaultValue={value}>
        {QUALIFICATIONS.map((status) => (
          <option key={status} value={status}>
            {t(`${k}.qualifications.${status}`)}
          </option>
        ))}
      </select>
    </Label>
  );
}

function SaveButton({ pending }: { pending: boolean }) {
  const { t } = useTranslation();
  return (
    <button
      className={`${btn} justify-self-start`}
      type='submit'
      disabled={pending}
    >
      {t(`${k}.save`)}
    </button>
  );
}

function NewLeadForm({
  period,
  pending,
  save,
}: {
  period: Period;
  pending: boolean;
  save: (lead: Lead) => void;
}) {
  const { t } = useTranslation();
  const [direct, setDirect] = useState(false);
  return (
    <form
      className={formGrid}
      onSubmit={(event) => {
        event.preventDefault();
        const form = new FormData(event.currentTarget);
        save({
          source: text(form, 'source') as Lead['source'],
          lead_id: text(form, 'id'),
          date: text(form, 'date'),
          record_kind: direct ? 'direct_order' : 'lead',
          qualification: direct
            ? 'unverified'
            : (text(form, 'qualification') as Lead['qualification']),
          orders: direct
            ? [
                {
                  id: text(form, 'id'),
                  date: text(form, 'date'),
                  status: 'awaiting_payment',
                  payments: [],
                  costs: {},
                },
              ]
            : [],
        });
      }}
    >
      <Label name='source'>
        <select className={field} name='source'>
          {SOURCES.map((source) => (
            <option key={source} value={source}>
              {t(`${k}.sources.${source}`)}
            </option>
          ))}
        </select>
      </Label>
      <IdentityFields
        min={period.context.period_start}
        max={period.context.period_end}
      />
      <Label name='recordKind'>
        <select
          className={field}
          value={direct ? 'direct' : 'lead'}
          onChange={(event) => setDirect(event.target.value === 'direct')}
        >
          <option value='lead'>{t(k + '.newLead')}</option>
          <option value='direct'>{t(k + '.directOrder')}</option>
        </select>
      </Label>
      {!direct && <QualificationField />}
      <label className='flex items-start gap-2 text-xs sm:col-span-2'>
        <input className='mt-0.5' type='checkbox' required />
        {t(`${k}.confirmLink`)}
      </label>
      <SaveButton pending={pending} />
    </form>
  );
}

function RecordForm({
  lead,
  products,
  pending,
  save,
}: {
  lead: Lead;
  products: ProductChoice[];
  pending: boolean;
  save: (lead: Lead) => void;
}) {
  const { t } = useTranslation();
  const [action, setAction] = useState<Action>(
    lead.record_kind === 'direct_order' ? 'order' : 'qualification',
  );
  const orders = lead.orders;
  const actions = ACTIONS.filter((operation) => {
    if (
      lead.record_kind === 'direct_order' &&
      (operation === 'qualification' || operation === 'outcome')
    )
      return false;
    if (operation === 'outcome')
      return (
        lead.qualification === 'qualified' &&
        lead.orders.every((order) => order.status === 'cancelled')
      );
    if (operation === 'refund')
      return orders.some((order) => order.payments.length > 0);
    if (
      operation === 'cost' ||
      operation === 'payment' ||
      operation === 'item' ||
      operation === 'itemsComplete'
    )
      return orders.length > 0;
    return true;
  });
  return (
    <form
      className={formGrid}
      onSubmit={(event) => {
        event.preventDefault();
        save(applyOperation(lead, action, new FormData(event.currentTarget)));
      }}
    >
      <Label name='operation'>
        <select
          className={field}
          value={action}
          onChange={(event) => setAction(event.target.value as Action)}
        >
          {actions.map((option) => (
            <option key={option} value={option}>
              {t(`${k}.actions.${option}`)}
            </option>
          ))}
        </select>
      </Label>
      {action === 'qualification' ? (
        <QualificationField value={lead.qualification} />
      ) : action === 'outcome' ? (
        <Label name='outcome'>
          <select
            name='outcome'
            className={field}
            defaultValue={lead.closed_without_sale ? 'closed' : 'pending'}
          >
            <option value='pending'>{t(`${k}.pendingOutcome`)}</option>
            <option value='closed'>{t(`${k}.closedOutcome`)}</option>
          </select>
        </Label>
      ) : (
        <OrderFields
          key={action}
          lead={lead}
          action={action}
          products={products}
        />
      )}
      <SaveButton pending={pending} />
    </form>
  );
}

function OrderFields({
  lead,
  action,
  products,
}: {
  lead: Lead;
  action: Exclude<Action, 'qualification' | 'outcome'>;
  products: ProductChoice[];
}) {
  const { t } = useTranslation();
  const [picked, setPicked] = useState('');
  const orders =
    action === 'refund'
      ? lead.orders.filter((order) => order.payments.length > 0)
      : lead.orders;
  const selected = orders.find((order) => order.id === picked);
  const target =
    action === 'order' && lead.record_kind !== 'direct_order'
      ? selected
      : (selected ?? orders[0]);
  return (
    <>
      <Label name='order'>
        <select
          name='order'
          className={field}
          value={target?.id ?? ''}
          onChange={(event) => setPicked(event.target.value)}
        >
          {action === 'order' && lead.record_kind !== 'direct_order' && (
            <option value=''>{t(`${k}.newOrder`)}</option>
          )}
          {orders.map((order) => (
            <option key={order.id} value={order.id}>
              {order.id}
            </option>
          ))}
        </select>
      </Label>
      <OrderOperation
        key={target?.id ?? 'new'}
        action={action}
        target={target}
        leadDate={lead.date}
        products={products}
      />
    </>
  );
}

function OrderOperation({
  action,
  target,
  leadDate,
  products,
}: {
  action: Exclude<Action, 'qualification' | 'outcome'>;
  target: Order | undefined;
  leadDate: string;
  products: ProductChoice[];
}) {
  const { t } = useTranslation();
  switch (action) {
    case 'item':
      return <ItemFields products={products} target={target} />;
    case 'itemsComplete':
      return (
        <Label name='itemsComplete'>
          <select
            name='complete'
            className={field}
            defaultValue={target?.items_complete ? 'yes' : 'no'}
          >
            <option value='no'>{t(k + '.itemsIncomplete')}</option>
            <option value='yes' disabled={!target?.items?.length}>
              {t(k + '.itemsComplete')}
            </option>
          </select>
        </Label>
      );
    case 'order':
      return (
        <>
          {!target && <IdentityFields min={leadDate} />}
          <Label name='orderStatus'>
            <select
              name='status'
              className={field}
              defaultValue={target?.status}
            >
              {STATUSES.filter(
                (status) =>
                  !target?.payments.length || status !== 'awaiting_payment',
              ).map((status) => (
                <option key={status} value={status}>
                  {t(`${k}.statuses.${status}`)}
                </option>
              ))}
            </select>
          </Label>
        </>
      );
    case 'cost':
      return (
        <>
          <Label name='category'>
            <select name='category' className={field}>
              {COSTS.map((category) => (
                <option key={category} value={category}>
                  {t(`${k}.costs.${category}`)}{' '}
                  {target?.costs[category] != null &&
                    `· ${fmt(target.costs[category])}`}
                </option>
              ))}
            </select>
          </Label>
          <AmountField />
        </>
      );
    case 'payment':
    case 'refund':
      return (
        <>
          {action === 'refund' && (
            <Label name='payment'>
              <select name='payment' className={field}>
                {target?.payments.map((payment) => (
                  <option key={payment.id} value={payment.id}>
                    {payment.id} · {payment.date}
                  </option>
                ))}
              </select>
            </Label>
          )}
          <IdentityFields min={target?.date ?? leadDate} />
          <AmountField required />
        </>
      );
  }
}

function ItemFields({
  products,
  target,
}: {
  products: ProductChoice[];
  target?: Order;
}) {
  const { t } = useTranslation();
  const [picked, setPicked] = useState('');
  const item = target?.items?.find((row) => row.id === picked);
  return (
    <>
      <Label name='item'>
        <select
          className={field}
          value={picked}
          onChange={(event) => setPicked(event.target.value)}
        >
          <option value=''>{t(k + '.newItem')}</option>
          {target?.items?.map((row) => (
            <option key={row.id} value={row.id}>
              {row.id}
            </option>
          ))}
        </select>
      </Label>
      <div key={picked} className='contents'>
        <Label name='externalId'>
          <input
            name='id'
            aria-label={t(k + '.externalId')}
            className={field}
            defaultValue={item?.id}
            pattern={idPattern}
            maxLength={64}
            required
            readOnly={!!item}
          />
        </Label>
        <Label name='soldProduct'>
          <select
            name='product'
            aria-label={t(k + '.soldProduct')}
            className={field}
            required
            defaultValue={item?.product_id ?? ''}
          >
            <option value='' disabled>
              {t(k + '.selectProduct')}
            </option>
            {products.map((product) => (
              <option key={product.id} value={product.id}>
                {product.name}
              </option>
            ))}
          </select>
        </Label>
        <Label name='quantity'>
          <input
            name='quantity'
            aria-label={t(k + '.quantity')}
            className={field}
            type='number'
            min='0.01'
            step='0.01'
            defaultValue={item?.quantity ?? '1'}
            required
          />
        </Label>
        <Label name='itemAmount'>
          <input
            name='amount'
            aria-label={t(k + '.itemAmount')}
            className={field}
            type='number'
            min='0'
            step='0.01'
            defaultValue={item?.amount ?? ''}
          />
        </Label>
        <Label name='itemReceived'>
          <input
            name='received'
            aria-label={t(k + '.itemReceived')}
            className={field}
            type='number'
            min='0'
            step='0.01'
            defaultValue={item?.received ?? ''}
          />
        </Label>
      </div>
    </>
  );
}

function AmountField({ required = false }: { required?: boolean }) {
  const { t } = useTranslation();
  return (
    <Label name='amount'>
      <input
        name='amount'
        type='number'
        className={field}
        required={required}
        min={required ? '0.01' : '0'}
        step='0.01'
        aria-label={t(`${k}.amount`)}
      />
    </Label>
  );
}
