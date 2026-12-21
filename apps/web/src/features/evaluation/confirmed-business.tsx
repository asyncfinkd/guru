import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { businessFactHash, businessFactTarget } from './active-tool';
import { businessKey, businessPath, businessQuery } from './business-api';
import { fmt } from './import-api';

type Period = Schemas['BusinessPeriod'];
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

function periodKey(period: Period) {
  const { target } = period.context;
  return [
    target.campaign_id,
    target.placement,
    target.report_id,
    target.page_key,
  ].join(':');
}

function Label({ name, children }: { name: string; children: ReactNode }) {
  const { t } = useTranslation();
  return (
    <label className='flex min-w-0 flex-col gap-1 text-xs'>
      {t(`${k}.${name}`)}
      {children}
    </label>
  );
}

function businessSelection(
  periods: Period[],
  picked: string,
  productId: string | null,
  placement: 'yandex_search' | 'yandex_rsya' | undefined,
  editable: boolean,
  hash: string,
) {
  const requested = businessFactTarget(hash);
  const target =
    requested &&
    requested.tool === placement &&
    requested.productId === (productId ?? '')
      ? requested
      : null;
  const linked =
    target &&
    periods.find((period) => {
      const { target: source } = period.context;
      return (
        source.campaign_id === target.campaignId &&
        source.page_key === target.pageKey &&
        (!target.reportId || source.report_id === target.reportId)
      );
    });
  const targetId =
    editable && target
      ? businessFactHash(
          target.tool,
          productId,
          target.campaignId,
          target.pageKey,
          target.reportId ?? undefined,
        )
      : undefined;
  const current =
    periods.find((p) => periodKey(p) === picked) ??
    linked ??
    periods.find((p) => p.records.length > 0) ??
    periods[0];
  return {
    current,
    targetId,
    unavailable: editable && !!target && !linked && !picked,
  };
}

export function ConfirmedBusiness({
  projectId,
  productId,
  placement,
  editable = false,
}: {
  projectId: string;
  productId: string | null;
  placement?: 'yandex_search' | 'yandex_rsya';
  editable?: boolean;
}) {
  const { t } = useTranslation();
  const result = useQuery(businessQuery(projectId, productId));
  const [picked, setPicked] = useState('');
  const periods = (result.data ?? []).filter(
    (p) =>
      (!placement || p.context.target.placement === placement) &&
      (editable || p.records.length > 0),
  );
  const { current, targetId, unavailable } = businessSelection(
    periods,
    picked,
    productId,
    placement,
    editable,
    window.location.hash.slice(1),
  );
  if (result.isPending)
    return (
      <p id={targetId} role='status'>
        {t(`${k}.loading`)}
      </p>
    );
  if (result.isError)
    return <Alert>{errorMessage(result.error, t('errors.generic'))}</Alert>;
  if (!current)
    return (
      <p id={targetId} className='text-sm text-ink-muted'>
        {t(`${k}.${editable ? 'noPeriod' : 'noFacts'}`)}
      </p>
    );

  return (
    <section
      id={targetId}
      className='flex flex-col gap-3 text-sm'
      aria-label={t(`${k}.title`)}
    >
      {unavailable && (
        <p role='status' className='text-status-work'>
          {t(`${k}.linkedUnavailable`)}
        </p>
      )}
      <Label name='period'>
        <select
          className={`${field} w-full`}
          value={periodKey(current)}
          onChange={(event) => setPicked(event.target.value)}
        >
          {periods.map((p) => {
            const c = p.context;
            return (
              <option key={periodKey(p)} value={periodKey(p)}>
                {t(`evaluation.tools.${c.target.placement}.label`)} ·{' '}
                {c.campaign || c.external_campaign_id} · №{' '}
                {c.external_campaign_id} · {c.account_id} · {c.page_url} ·{' '}
                {c.period_start} — {c.period_end}
              </option>
            );
          })}
        </select>
      </Label>
      <p className='break-words text-xs text-ink-muted'>
        {current.context.attribution &&
          t(`${k}.attribution`, { value: current.context.attribution })}{' '}
        {t(`${k}.cohort`)}
      </p>
      <Outcomes period={current} />
      {editable && current.profit_basis && (
        <ProfitConfirmation
          key={current.profit_basis}
          projectId={projectId}
          productId={productId}
          period={current}
        />
      )}
      {editable && (
        <BusinessEditor
          key={periodKey(current)}
          projectId={projectId}
          productId={productId}
          period={current}
        />
      )}
    </section>
  );
}

function ProfitConfirmation({
  projectId,
  productId,
  period,
}: {
  projectId: string;
  productId: string | null;
  period: Period;
}) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const confirm = useMutation({
    mutationFn: (costs: string) =>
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
    onSettled: () =>
      client.invalidateQueries({ queryKey: businessKey(projectId) }),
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
          confirm.mutate(
            text(new FormData(event.currentTarget), 'period_costs'),
          );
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

function Outcomes({ period }: { period: Period }) {
  const { t } = useTranslation();
  const { metrics: m, spend } = period;
  const includedCosts = COSTS.filter((category) =>
    period.records.some(
      ({ lead }) =>
        lead.qualification === 'qualified' &&
        lead.orders.some((order) => order.costs[category] != null),
    ),
  );
  const counts = [
    ['qualified_leads', m.qualified_leads],
    ['paid_orders', m.paid_orders],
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
      <dl className='grid grid-cols-2 gap-3 sm:grid-cols-3'>
        {counts.map(([label, value]) => (
          <div key={label}>
            <dt className='text-xs text-ink-muted'>{t(`${k}.${label}`)}</dt>
            <dd>{value == null ? '—' : fmt(String(value))}</dd>
          </div>
        ))}
        {money.map(([label, value]) => (
          <div key={label}>
            <dt className='text-xs text-ink-muted'>{t(`${k}.${label}`)}</dt>
            <dd>
              {value == null ? '—' : `${fmt(value)} ${period.context.currency}`}
            </dd>
          </div>
        ))}
      </dl>
      {period.economics && (
        <EconomicDiagnostic
          economics={period.economics}
          currency={period.context.currency}
        />
      )}
      {includedCosts.length > 0 && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.includedCosts`, {
            categories: includedCosts
              .map((category) => t(`${k}.costs.${category}`))
              .join(', '),
          })}
        </p>
      )}
      {period.net_profit == null && (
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
          <div key={key}>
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
}: {
  projectId: string;
  productId: string | null;
  period: Period;
}) {
  const { t } = useTranslation();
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
    onSuccess: async (saved) => {
      setSelected(recordKey(saved));
      await Promise.all([
        client.invalidateQueries({
          queryKey: ['project', projectId, 'evaluation'],
        }),
        client.invalidateQueries({
          queryKey: ['project', projectId, 'forecast'],
        }),
      ]);
    },
    onError: () =>
      client.invalidateQueries({ queryKey: businessKey(projectId) }),
  });

  return (
    <details className='border-t border-line pt-3'>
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
                {t(`${k}.qualifications.${row.lead.qualification}`)}
              </option>
            ))}
          </select>
        </Label>
        {record && (
          <RecordHistory
            lead={record.lead}
            currency={period.context.currency}
          />
        )}
        {record ? (
          <RecordForm
            key={`${recordKey(record)}:${record.version}`}
            lead={record.lead}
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

function RecordHistory({ lead, currency }: { lead: Lead; currency: string }) {
  const { t } = useTranslation();
  return (
    <ul className='space-y-2'>
      {lead.closed_without_sale && <li>{t(`${k}.closedOutcome`)}</li>}
      {lead.orders.map((order) => (
        <li key={order.id}>
          {t(`${k}.order`)} {order.id} · {order.date} ·{' '}
          {t(`${k}.statuses.${order.status}`)}
          <ul className='space-y-1 pl-4 text-xs text-ink-muted'>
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
  'qualification' | 'order' | 'payment' | 'refund' | 'cost' | 'outcome';
const ACTIONS: Action[] = [
  'qualification',
  'outcome',
  'order',
  'payment',
  'refund',
  'cost',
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
          qualification: text(form, 'qualification') as Lead['qualification'],
          orders: [],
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
      <QualificationField />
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
  pending,
  save,
}: {
  lead: Lead;
  pending: boolean;
  save: (lead: Lead) => void;
}) {
  const { t } = useTranslation();
  const [action, setAction] = useState<Action>('qualification');
  const orders = lead.orders;
  const actions = ACTIONS.filter((operation) => {
    if (operation === 'outcome')
      return (
        lead.qualification === 'qualified' &&
        lead.orders.every((order) => order.status === 'cancelled')
      );
    if (operation === 'refund')
      return orders.some((order) => order.payments.length > 0);
    if (operation === 'cost' || operation === 'payment')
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
        <OrderFields key={action} lead={lead} action={action} />
      )}
      <SaveButton pending={pending} />
    </form>
  );
}

function OrderFields({
  lead,
  action,
}: {
  lead: Lead;
  action: Exclude<Action, 'qualification' | 'outcome'>;
}) {
  const { t } = useTranslation();
  const [picked, setPicked] = useState('');
  const orders =
    action === 'refund'
      ? lead.orders.filter((order) => order.payments.length > 0)
      : lead.orders;
  const selected = orders.find((order) => order.id === picked);
  const target = action === 'order' ? selected : (selected ?? orders[0]);
  return (
    <>
      <Label name='order'>
        <select
          name='order'
          className={field}
          value={target?.id ?? ''}
          onChange={(event) => setPicked(event.target.value)}
        >
          {action === 'order' && <option value=''>{t(`${k}.newOrder`)}</option>}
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
      />
    </>
  );
}

function OrderOperation({
  action,
  target,
  leadDate,
}: {
  action: Exclude<Action, 'qualification' | 'outcome'>;
  target: Order | undefined;
  leadDate: string;
}) {
  const { t } = useTranslation();
  switch (action) {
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
