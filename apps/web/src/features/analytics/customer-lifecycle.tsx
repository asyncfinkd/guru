import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type FormEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { Alert, Button, Card, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';

import {
  lifecycleEndpoint as endpoint,
  lifecycleParams as params,
  lifecycleQuery,
  type LifecycleScope as Scope,
} from './customer-lifecycle-query';
type Research = Schemas['LifecycleResearch'];
type Entry = Schemas['LifecycleEntry'];
type View = Schemas['LifecycleView'];
const k = 'lifecycle';
const field = 'rounded border border-line bg-surface px-2 py-1 text-sm';

function Field({
  name,
  value,
  type = 'text',
  required = false,
}: {
  name: string;
  value?: string | number | null;
  type?: string;
  required?: boolean;
}) {
  const { t } = useTranslation();
  return (
    <label className='flex flex-col gap-1 text-sm'>
      {t(`${k}.${name.split('.').at(-1)}`)}
      <input
        name={name}
        defaultValue={value ?? ''}
        type={type}
        required={required}
        min={
          type === 'number' &&
          name !== 'forecast.expected_contribution_per_order'
            ? 0
            : undefined
        }
        step={type === 'number' ? 'any' : undefined}
        className={field}
      />
    </label>
  );
}
function Choice({
  name,
  values,
  value,
}: {
  name: string;
  values: readonly string[];
  value?: string;
}) {
  const { t } = useTranslation();
  return (
    <label className='flex flex-col gap-1 text-sm'>
      {t(`${k}.${name.split('.').at(-1)}`)}
      <select name={name} defaultValue={value ?? values[0]} className={field}>
        {values.map((option) => (
          <option key={option} value={option}>
            {t(`${k}.${option}`)}
          </option>
        ))}
      </select>
    </label>
  );
}
const kinds = ['study', 'interview', 'order_history', 'hypothesis'] as const;
const confidence = ['low', 'medium', 'high'] as const;
const relationships = [
  'one_time',
  'periodic',
  'seasonal',
  'additional_offer',
  'maintenance',
  'subscription',
  'referral',
] as const;

function readResearch(
  form: FormData,
  actions: number,
  incomplete: string,
): Research {
  const get = (name: string) => String(form.get(name) ?? '').trim();
  const range = (name: string) => {
    const min = get(`${name}.min`);
    const max = get(`${name}.max`);
    if (Boolean(min) !== Boolean(max)) throw new Error(incomplete);
    return min && max ? { min: Number(min), max: Number(max) } : null;
  };
  if (
    Boolean(get('forecast.expected_orders')) !==
    Boolean(get('forecast.expected_net_revenue_per_order'))
  )
    throw new Error(incomplete);
  const forecast =
    get('forecast.expected_orders') &&
    get('forecast.expected_net_revenue_per_order')
      ? {
          expected_orders: get('forecast.expected_orders'),
          expected_net_revenue_per_order: get(
            'forecast.expected_net_revenue_per_order',
          ),
          expected_contribution_per_order:
            get('forecast.expected_contribution_per_order') || null,
          acquisition_cost: get('forecast.acquisition_cost') || null,
          followup_cost: get('forecast.followup_cost') || null,
          source: get('forecast.source'),
          source_date: get('forecast.source_date'),
          confidence: get('forecast.confidence') as Research['confidence'],
        }
      : null;
  return {
    segment_id: get('segment'),
    jtbd_id: get('jtbd') || null,
    trigger: get('trigger'),
    source: get('source'),
    source_date: get('source_date'),
    kind: get('kind') as Research['kind'],
    confidence: get('confidence') as Research['confidence'],
    need_to_purchase: range('need'),
    contact_to_purchase: range('contact'),
    accelerators: get('accelerators'),
    barriers: get('barriers'),
    season_or_deadline: get('season_or_deadline'),
    cohort_start: get('cohort_start'),
    cohort_end: get('cohort_end'),
    horizon_days: Number(get('horizon_days')),
    actions: Array.from({ length: actions }, (_, i) => ({
      relationship: get(
        `action${i}.relationship`,
      ) as Schemas['FollowUp']['relationship'],
      trigger: get(`action${i}.trigger`),
      period: range(`action${i}`),
      date: get(`action${i}.date`) || null,
      offer: get(`action${i}.offer`),
      channel: get(`action${i}.channel`),
      economic_goal: get(`action${i}.economic_goal`),
      restriction: get(`action${i}.restriction`),
    })),
    forecast,
  };
}

function ResearchForm({
  scope,
  data,
  entry,
}: {
  scope: Scope;
  data: View;
  entry?: Entry;
}) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const research = entry?.research;
  const [actions, setActions] = useState(research?.actions.length ?? 0);
  const mutation = useMutation({
    mutationFn: (form: FormData) =>
      unwrap(
        api.PUT(endpoint, {
          params: {
            ...params(scope),
            header: { 'If-Match': String(entry?.version ?? 0) },
          },
          body: readResearch(form, actions, t(`${k}.incomplete_form`)),
        }),
      ),
    onSuccess: async (next) => {
      client.setQueryData(lifecycleQuery(scope).queryKey, next);
      await Promise.all([
        client.invalidateQueries({
          queryKey: ['project', scope.projectId, 'forecast'],
        }),
        client.invalidateQueries({
          predicate: ({ queryKey }) =>
            queryKey[0] === 'project' &&
            queryKey[1] === scope.projectId &&
            queryKey.includes('message') &&
            queryKey.includes('logic'),
        }),
      ]);
    },
  });
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    mutation.mutate(new FormData(event.currentTarget));
  }
  return (
    <form
      onSubmit={submit}
      className='grid gap-3 rounded border border-line p-3 sm:grid-cols-2'
    >
      <label className='flex flex-col gap-1 text-sm'>
        {t(`${k}.segment`)}
        <select
          name='segment'
          className={field}
          defaultValue={research?.segment_id}
          required
          disabled={!!entry}
        >
          {data.segments.map((choice) => (
            <option key={choice.id} value={choice.id}>
              {choice.name}
              {choice.behavior && ` · ${choice.behavior}`}
            </option>
          ))}
        </select>
        {entry && (
          <input type='hidden' name='segment' value={research?.segment_id} />
        )}
      </label>
      {scope.productId && (
        <label className='flex flex-col gap-1 text-sm'>
          {t(`${k}.jtbd`)}
          <select
            name='jtbd'
            className={field}
            defaultValue={research?.jtbd_id ?? ''}
            disabled={!!entry}
          >
            <option value=''>{t(`${k}.any_job`)}</option>
            {data.jobs.map((choice) => (
              <option key={choice.id} value={choice.id}>
                {choice.name}
              </option>
            ))}
          </select>
          {entry && (
            <input type='hidden' name='jtbd' value={research?.jtbd_id ?? ''} />
          )}
        </label>
      )}
      <Field name='trigger' value={research?.trigger} required />
      <Field name='source' value={research?.source} required />
      <Field
        name='source_date'
        type='date'
        value={research?.source_date}
        required
      />
      <Choice
        name='kind'
        values={kinds}
        value={research?.kind ?? 'hypothesis'}
      />
      <Choice
        name='confidence'
        values={confidence}
        value={research?.confidence}
      />
      <Field name='accelerators' value={research?.accelerators} />
      <Field name='barriers' value={research?.barriers} />
      <Field name='season_or_deadline' value={research?.season_or_deadline} />
      {(['need', 'contact'] as const).map((name) => {
        const range =
          name === 'need'
            ? research?.need_to_purchase
            : research?.contact_to_purchase;
        return (
          <fieldset
            key={name}
            className='grid grid-cols-2 gap-2 rounded border border-line p-2'
          >
            <legend>{t(`${k}.${name}`)}</legend>
            <Field name={`${name}.min`} type='number' value={range?.min} />
            <Field name={`${name}.max`} type='number' value={range?.max} />
          </fieldset>
        );
      })}
      <Field
        name='cohort_start'
        type='date'
        value={research?.cohort_start}
        required
      />
      <Field
        name='cohort_end'
        type='date'
        value={research?.cohort_end}
        required
      />
      <Field
        name='horizon_days'
        type='number'
        value={research?.horizon_days}
        required
      />
      <fieldset className='grid gap-3 rounded border border-line p-3 sm:col-span-2 sm:grid-cols-2'>
        <legend>{t(`${k}.forecast`)}</legend>
        {(
          [
            'expected_orders',
            'expected_net_revenue_per_order',
            'expected_contribution_per_order',
            'acquisition_cost',
            'followup_cost',
          ] as const
        ).map((name) => (
          <Field
            key={name}
            name={`forecast.${name}`}
            type='number'
            value={research?.forecast?.[name]}
          />
        ))}
        <Field name='forecast.source' value={research?.forecast?.source} />
        <Field
          name='forecast.source_date'
          type='date'
          value={research?.forecast?.source_date}
        />
        <Choice
          name='forecast.confidence'
          values={confidence}
          value={research?.forecast?.confidence}
        />
      </fieldset>
      {Array.from({ length: actions }, (_, i) => {
        const action = research?.actions[i];
        return (
          <fieldset
            key={i}
            className='grid gap-2 rounded border border-line p-3 sm:col-span-2 sm:grid-cols-2'
          >
            <legend>
              {t(`${k}.followup`)} {i + 1}
            </legend>
            <Choice
              name={`action${i}.relationship`}
              values={relationships}
              value={action?.relationship}
            />
            <Field
              name={`action${i}.trigger`}
              value={action?.trigger}
              required
            />
            <Field
              name={`action${i}.min`}
              type='number'
              value={action?.period?.min}
            />
            <Field
              name={`action${i}.max`}
              type='number'
              value={action?.period?.max}
            />
            <Field name={`action${i}.date`} type='date' value={action?.date} />
            <Field name={`action${i}.offer`} value={action?.offer} required />
            <Field
              name={`action${i}.channel`}
              value={action?.channel}
              required
            />
            <Field
              name={`action${i}.economic_goal`}
              value={action?.economic_goal}
              required
            />
            <Field
              name={`action${i}.restriction`}
              value={action?.restriction}
              required
            />
          </fieldset>
        );
      })}
      <div className='flex flex-wrap gap-2 sm:col-span-2'>
        <Button
          type='button'
          disabled={actions >= 20}
          onClick={() => setActions((n) => n + 1)}
        >
          {t(`${k}.add_action`)}
        </Button>
        {actions > 0 && (
          <Button type='button' onClick={() => setActions((n) => n - 1)}>
            {t(`${k}.remove_action`)}
          </Button>
        )}
        <Button
          type='submit'
          disabled={mutation.isPending || !data.segments.length}
        >
          {t(`${k}.save`)}
        </Button>
      </div>
      {mutation.isError && (
        <Alert>{errorMessage(mutation.error, t('errors.generic'))}</Alert>
      )}
    </form>
  );
}

function DistributionBuckets({
  distribution: d,
  missing,
}: {
  distribution: Schemas['Distribution'];
  missing: string;
}) {
  const format = new Intl.NumberFormat('ru-RU', {
    style: 'percent',
    maximumFractionDigits: 2,
  });
  const share = (count: number) =>
    d.sample_size > 0
      ? `${count} (${format.format(count / d.sample_size)})`
      : missing;
  return (
    <dd className='text-xs text-ink-muted'>
      0: {share(d.same_day)} · 1–3: {share(d.days_1_to_3)} · 4–7:{' '}
      {share(d.days_4_to_7)} · 8–30: {share(d.days_8_to_30)} · 31+:{' '}
      {share(d.over_30)}
    </dd>
  );
}

type LifecycleStage = 'ask' | 'act' | 'advocate';

function Measurements({
  entry,
  stage,
  data,
}: {
  entry: Entry;
  stage?: LifecycleStage;
  data: View;
}) {
  const { t } = useTranslation();
  const missing = t(`${k}.unknown`);
  return (
    <div className='flex flex-col gap-2 text-sm'>
      <p className='font-medium'>
        {data.segments.find(
          (segment) => segment.id === entry.research.segment_id,
        )?.name ?? entry.research.segment_id}
        {entry.research.jtbd_id &&
          ` · ${data.jobs.find((job) => job.id === entry.research.jtbd_id)?.name ?? entry.research.jtbd_id}`}
      </p>
      <p>
        {entry.research.source} · {entry.research.source_date} ·{' '}
        {t(`${k}.${entry.research.kind}`)} ·{' '}
        {t(`${k}.${entry.research.confidence}`)}
      </p>
      {(!stage || stage === 'advocate') &&
        entry.research.actions.map((action) => (
          <p key={JSON.stringify(action)} className='text-xs'>
            {t(`${k}.${action.relationship}`)} · {action.trigger} ·{' '}
            {action.offer} · {action.channel} ·{' '}
            {action.date ??
              (action.period
                ? `${action.period.min}–${action.period.max} ${t(`${k}.days`)}`
                : missing)}{' '}
            · {action.economic_goal} · {action.restriction}
          </p>
        ))}
      {entry.measurements.length === 0 && (
        <p className='text-ink-muted'>{missing}</p>
      )}
      {entry.measurements.map((m) => (
        <div key={m.channel} className='rounded border border-line p-3'>
          <h4 className='font-medium'>
            {t(`evaluation.tools.${m.channel}.label`)} · {m.cohort_start} —{' '}
            {m.cohort_end}
          </h4>
          <p>
            {t(`${k}.linked`)} {m.linked_customers} · {t(`${k}.pending`)}{' '}
            {m.pending_customers} · {t(`${k}.incomplete`)}{' '}
            {m.incomplete_customers}
          </p>
          <dl className='grid gap-1 sm:grid-cols-2'>
            {(
              [
                'first_contact_to_lead',
                'first_contact_to_order',
                'first_contact_to_payment',
                'first_to_repeat',
              ] as const
            )
              .filter(
                (name) =>
                  !stage ||
                  (stage === 'ask' && name === 'first_contact_to_lead') ||
                  (stage === 'act' &&
                    (name === 'first_contact_to_order' ||
                      name === 'first_contact_to_payment')) ||
                  (stage === 'advocate' && name === 'first_to_repeat'),
              )
              .map((name) => {
                const d = m[name];
                return (
                  <div key={name}>
                    <dt>{t(`${k}.${name}`)}</dt>
                    <dd>
                      P50 {d.p50_days ?? missing} · P75 {d.p75_days ?? missing}{' '}
                      · N={d.sample_size}
                    </dd>
                    <DistributionBuckets distribution={d} missing={missing} />
                  </div>
                );
              })}
            {(
              [
                'contacts_per_customer',
                'repeat_rate',
                'historical_revenue_ltv',
                'historical_contribution_ltv',
              ] as const
            )
              .filter(
                (name) =>
                  !stage ||
                  (stage === 'ask'
                    ? name === 'contacts_per_customer'
                    : stage === 'advocate' && name !== 'contacts_per_customer'),
              )
              .map((name) => (
                <div key={name}>
                  <dt>{t(`${k}.${name}`)}</dt>
                  <dd>
                    {m[name] == null
                      ? missing
                      : name === 'repeat_rate'
                        ? new Intl.NumberFormat('ru-RU', {
                            style: 'percent',
                            maximumFractionDigits: 2,
                          }).format(Number(m[name]))
                        : name === 'contacts_per_customer'
                          ? `${m[name]} · N=${m.linked_customers}`
                          : name.startsWith('historical_') && m.currency
                            ? `${m[name]} ${m.currency}`
                            : m[name]}
                  </dd>
                </div>
              ))}
          </dl>
          <p>
            {t(`${k}.observed`)} {m.observed_customers} · {m.horizon_days}{' '}
            {t(`${k}.days`)}
          </p>
          <p className='text-xs text-ink-muted'>
            {m.source_labels.join(' · ')}
          </p>
        </div>
      ))}
      {(!stage || stage === 'advocate') && entry.forecast && (
        <p>
          {t(`${k}.forecast`)} ({entry.forecast.horizon_days} {t(`${k}.days`)}):{' '}
          {t(`${k}.expected_revenue`)} {entry.forecast.expected_revenue} ·{' '}
          {t(`${k}.expected_contribution`)}{' '}
          {entry.forecast.expected_contribution ?? missing}
        </p>
      )}
    </div>
  );
}
export function LifecycleResearchBlock(scope: Scope) {
  const { t } = useTranslation();
  const query = useQuery(lifecycleQuery(scope));
  return (
    <Card
      id={
        scope.productId
          ? 'product-customer-lifecycle'
          : 'company-customer-lifecycle'
      }
      className='flex flex-col gap-3 p-4'
    >
      <h3 className='font-semibold'>{t(`${k}.title`)}</h3>
      <p className='text-sm text-ink-muted'>{t(`${k}.explanation`)}</p>
      {query.isPending ? (
        <Skeleton className='h-24' />
      ) : query.isError ? (
        <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
      ) : (
        <>
          {query.data.entries.map((entry) => (
            <details
              key={`${entry.research.segment_id}:${entry.research.jtbd_id ?? ''}`}
              className='space-y-3'
            >
              <summary>
                {query.data.segments.find(
                  (s) => s.id === entry.research.segment_id,
                )?.name ?? entry.research.segment_id}{' '}
                · {entry.research.trigger}
              </summary>
              <ResearchForm
                key={entry.version}
                scope={scope}
                data={query.data}
                entry={entry}
              />
              <Measurements entry={entry} data={query.data} />
            </details>
          ))}
          <details>
            <summary>{t(`${k}.new_research`)}</summary>
            <ResearchForm
              key={query.data.entries.length}
              scope={scope}
              data={query.data}
            />
          </details>
        </>
      )}
    </Card>
  );
}
export function LifecycleSummary({
  stage,
  ...scope
}: Scope & { stage?: LifecycleStage }) {
  const { t } = useTranslation();
  const query = useQuery(lifecycleQuery(scope));
  if (query.isPending) return <Skeleton className='h-12' />;
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  return (
    <section className='flex flex-col gap-2 rounded border border-line p-3'>
      <h4 className='font-medium'>{t(`${k}.title`)}</h4>
      {query.data.entries.length ? (
        query.data.entries.map((entry) => (
          <Measurements
            key={`${entry.research.segment_id}:${entry.research.jtbd_id ?? ''}`}
            entry={entry}
            data={query.data}
            stage={stage}
          />
        ))
      ) : (
        <p className='text-sm text-ink-muted'>{t(`${k}.unknown`)}</p>
      )}
    </section>
  );
}
