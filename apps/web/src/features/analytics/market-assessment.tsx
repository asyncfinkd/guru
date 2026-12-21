import { type Schemas, unwrap } from '@guru/api-client';
import {
  useMutation,
  useQuery,
  useQueryClient,
  queryOptions,
} from '@tanstack/react-query';
import type { FormEvent } from 'react';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import { Alert, Button, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { fmt } from '../evaluation/import-api';
import { forecastQuery } from '../forecasting/scope';

type Assessment = Schemas['MarketAssessment'];
type Estimate = Schemas['MarketEstimate'];
type Scope = { projectId: string; productId?: string };
const endpoint = '/api/projects/{id}/market-assessment';
const k = 'market';
const contextFields = [
  'category',
  'segment',
  'geography',
  'service_conditions',
] as const;
const measures = ['tam', 'sam', 'capacity'] as const;
const units = ['orders', 'customers', 'revenue'] as const;
const inputClass = 'rounded border border-line bg-surface px-2 py-1 text-sm';
const params = ({ projectId, productId }: Scope) => ({
  path: { id: projectId },
  query: { product_id: productId },
});
const marketQuery = (scope: Scope) =>
  queryOptions({
    queryKey: [
      'project',
      scope.projectId,
      'market-assessment',
      scope.productId ?? null,
    ],
    queryFn: () => unwrap(api.GET(endpoint, { params: params(scope) })),
  });

function EstimateFields({
  name,
  estimate,
}: {
  name: string;
  estimate?: Estimate | null;
}) {
  const { t } = useTranslation();
  return (
    <fieldset className='grid gap-2 rounded border border-line p-3 sm:grid-cols-2'>
      <legend className='px-1 text-sm font-medium'>{t(`${k}.${name}`)}</legend>
      {(['low', 'high'] as const).map((field) => (
        <label key={field} className='flex flex-col gap-1 text-sm'>
          {t(`${k}.${field}`)}
          <input
            name={`${name}.${field}`}
            type='number'
            min='0'
            step='any'
            className={inputClass}
            defaultValue={estimate?.[field] ?? ''}
          />
        </label>
      ))}
      <label className='flex flex-col gap-1 text-sm'>
        {t(`${k}.source_date`)}
        <input
          type='date'
          name={`${name}.source_date`}
          className={inputClass}
          defaultValue={estimate?.source_date ?? ''}
        />
      </label>
      <label className='flex flex-col gap-1 text-sm'>
        {t(`${k}.evidence`)}
        <select
          name={`${name}.evidence`}
          className={inputClass}
          defaultValue={estimate?.evidence ?? 'hypothesis'}
        >
          <option value='hypothesis'>{t(`${k}.hypothesis`)}</option>
          <option value='fact'>{t(`${k}.fact`)}</option>
        </select>
      </label>
      <label className='flex flex-col gap-1 text-sm'>
        {t(`${k}.confidence`)}
        <select
          name={`${name}.confidence`}
          className={inputClass}
          defaultValue={estimate?.confidence ?? 'low'}
        >
          {(['low', 'medium', 'high'] as const).map((level) => (
            <option key={level} value={level}>
              {t(`${k}.confidence_${level}`)}
            </option>
          ))}
        </select>
      </label>
      {(['source', 'method', 'assumptions'] as const).map((field) => (
        <label
          key={field}
          className='flex flex-col gap-1 text-sm sm:col-span-2'
        >
          {t(`${k}.${field}`)}
          <input
            name={`${name}.${field}`}
            className={inputClass}
            defaultValue={estimate?.[field] ?? ''}
            maxLength={1000}
          />
        </label>
      ))}
    </fieldset>
  );
}

function readAssessment(form: FormData): Assessment {
  const get = (field: string) => String(form.get(field) ?? '').trim();
  const estimate = (name: string): Estimate | null => {
    const low = get(`${name}.low`);
    const high = get(`${name}.high`);
    if (!low && !high) return null;
    return {
      low,
      high,
      source: get(`${name}.source`),
      source_date: get(`${name}.source_date`),
      method: get(`${name}.method`),
      assumptions: get(`${name}.assumptions`),
      evidence: get(`${name}.evidence`) === 'fact' ? 'fact' : 'hypothesis',
      confidence: get(`${name}.confidence`) as Estimate['confidence'],
    };
  };
  return {
    category: get('category'),
    segment: get('segment'),
    geography: get('geography'),
    service_conditions: get('service_conditions'),
    start: get('start'),
    end: get('end'),
    unit: get('unit') as Assessment['unit'],
    forecast_matches_market: form.has('forecast_matches_market'),
    tam: estimate('tam'),
    sam: estimate('sam'),
    capacity: estimate('capacity'),
  };
}

function AssessmentForm({
  scope,
  initial,
}: {
  scope: Scope;
  initial?: Assessment | null;
}) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const save = useMutation({
    mutationFn: (body: Assessment) =>
      unwrap(api.PUT(endpoint, { params: params(scope), body })),
    onSuccess: (data) => {
      client.setQueryData(marketQuery(scope).queryKey, data);
      void client.invalidateQueries({
        queryKey: ['project', scope.projectId, 'forecast'],
      });
    },
  });
  const submit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    save.mutate(readAssessment(new FormData(event.currentTarget)));
  };
  return (
    <form onSubmit={submit} className='flex flex-col gap-3'>
      <p className='text-sm text-ink-muted'>{t(`${k}.help`)}</p>
      <div className='grid gap-2 sm:grid-cols-2'>
        {contextFields.map((field) => (
          <label key={field} className='flex flex-col gap-1 text-sm'>
            {t(`${k}.${field}`)}
            <input
              name={field}
              required
              className={inputClass}
              defaultValue={initial?.[field] ?? ''}
              maxLength={1000}
            />
          </label>
        ))}
        {(['start', 'end'] as const).map((field) => (
          <label key={field} className='flex flex-col gap-1 text-sm'>
            {t(`${k}.${field}`)}
            <input
              name={field}
              type='date'
              required
              className={inputClass}
              defaultValue={initial?.[field] ?? ''}
            />
          </label>
        ))}
        <label className='flex flex-col gap-1 text-sm'>
          {t(`${k}.unit`)}
          <select
            name='unit'
            className={inputClass}
            defaultValue={initial?.unit ?? 'orders'}
          >
            {units.map((unit) => (
              <option key={unit} value={unit}>
                {t(`${k}.${unit}`)}
              </option>
            ))}
          </select>
        </label>
      </div>
      {measures.map((name) => (
        <EstimateFields key={name} name={name} estimate={initial?.[name]} />
      ))}
      <label className='flex items-start gap-2 text-sm'>
        <input
          type='checkbox'
          name='forecast_matches_market'
          defaultChecked={initial?.forecast_matches_market}
        />
        {t(`${k}.match`)}
      </label>
      {save.isError && (
        <Alert>{errorMessage(save.error, t('errors.generic'))}</Alert>
      )}
      <div>
        <Button type='submit' disabled={save.isPending}>
          {t(`${k}.save`)}
        </Button>
        {save.isSuccess && (
          <span className='ml-2 text-xs text-ink-muted' role='status'>
            {t(`${k}.saved`)}
          </span>
        )}
      </div>
    </form>
  );
}

export function MarketAssessmentBlock(scope: Scope) {
  const { t } = useTranslation();
  const query = useQuery(marketQuery(scope));
  return (
    <details
      id={`market-assessment-${scope.productId ?? 'company'}`}
      className='rounded-xl border border-line bg-surface p-4'
    >
      <summary className='cursor-pointer text-sm font-medium'>
        {t(`${k}.title`)}
      </summary>
      <div className='mt-3'>
        {query.isPending ? (
          <Skeleton className='h-12' />
        ) : query.isError ? (
          <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
        ) : (
          <AssessmentForm scope={scope} initial={query.data.assessment} />
        )}
      </div>
    </details>
  );
}

export function MarketForecastBoundary(scope: Scope) {
  const { t } = useTranslation();
  const query = useQuery(marketQuery(scope));
  const a = query.data?.assessment;
  const forecast = useQuery(
    forecastQuery({
      projectId: scope.projectId,
      product: scope.productId ? { id: scope.productId, name: '' } : null,
    }),
  );
  return (
    <section className='rounded-xl border border-line bg-surface p-4 text-sm'>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <h3 className='font-medium'>{t(`${k}.title`)}</h3>
        <Link
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId: scope.projectId, gateSlug: 'analytics' }}
          hash={`market-assessment-${scope.productId ?? 'company'}`}
          className='text-brand underline'
        >
          {t(`${k}.openSource`)}
        </Link>
      </div>
      {query.isPending ? (
        <Skeleton className='mt-2 h-12' />
      ) : query.isError ? (
        <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
      ) : (
        <div className='mt-2 flex flex-col gap-2'>
          {a && (
            <p className='text-ink-muted'>
              {a.category} · {a.segment} · {a.geography} · {a.start} – {a.end} ·{' '}
              {t(`${k}.${a.unit}`)}
            </p>
          )}
          <dl className='grid gap-2 sm:grid-cols-3'>
            {measures.map((name) => (
              <div key={name}>
                <dt className='text-ink-muted'>{t(`${k}.${name}`)}</dt>
                <dd>
                  {a?.[name] ? (
                    <>
                      <div>
                        {a[name].low === a[name].high
                          ? a[name].low
                          : `${a[name].low} – ${a[name].high}`}{' '}
                        · {t(`${k}.${a[name].evidence}`)}
                      </div>
                      <p className='mt-1 break-words text-xs text-ink-muted'>
                        {a[name].source} · {a[name].source_date}
                      </p>
                    </>
                  ) : (
                    t(`${k}.unknown`)
                  )}
                </dd>
              </div>
            ))}
          </dl>
          <MarketOutcome
            current={
              forecast.isFetching
                ? undefined
                : forecast.data?.plan_context?.current
            }
            assessment={a}
          />
        </div>
      )}
    </section>
  );
}

function MarketOutcome({
  current,
  assessment,
}: {
  current?: Schemas['CurrentForecast'] | null;
  assessment?: Assessment | null;
}) {
  const { t } = useTranslation();
  if (!current) return <p>{t(k + '.awaitForecast')}</p>;
  const financial = current.financial;
  const market =
    current.market_unit === assessment?.unit ? current.market : null;
  const share = (value: Schemas['MarketShare'] | null | undefined) =>
    value ? fmt(value.low) + '–' + fmt(value.high) + '%' : t(k + '.unknown');
  return (
    <section className='space-y-2 border-t border-line pt-3'>
      <h4 className='font-medium'>{t(k + '.currentOutcome')}</h4>
      <dl className='grid gap-2 sm:grid-cols-3'>
        {(
          [
            ['orders', financial?.projected_orders, ''],
            ['revenue', financial?.projected_revenue, ' ₽'],
            ['profit', financial?.projected_profit, ' ₽'],
          ] as const
        ).map(([label, amount, unit]) => (
          <div key={label}>
            <dt className='text-xs text-ink-muted'>{t(k + '.' + label)}</dt>
            <dd>{amount == null ? t(k + '.unknown') : fmt(amount) + unit}</dd>
          </div>
        ))}
        <div>
          <dt className='text-xs text-ink-muted'>
            SOM ·{' '}
            {assessment ? t(k + '.' + assessment.unit) : t(k + '.unknown')}
          </dt>
          <dd>
            {market?.expected == null
              ? t(k + '.unknown')
              : fmt(market.expected)}
          </dd>
        </div>
        <div>
          <dt className='text-xs text-ink-muted'>SOM / SAM</dt>
          <dd>{share(market?.sam_share)}</dd>
        </div>
        <div>
          <dt className='text-xs text-ink-muted'>SOM / TAM</dt>
          <dd>{share(market?.tam_share)}</dd>
        </div>
      </dl>
      <p className='text-xs text-ink-muted'>{t(k + '.outcomeMethod')}</p>
      {!market && (
        <p className='text-xs text-ink-muted'>{t(k + '.incompatible')}</p>
      )}
    </section>
  );
}
