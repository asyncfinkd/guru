import { ConfirmedBusiness } from '../evaluation/confirmed-business';
import { LeadEconomicLimits } from '../evaluation/lead-economic-limits';
import {
  type CompanyForecast,
  type ForecastGoal,
  type ForecastPeriodKey,
  type ForecastProductCampaigns,
  type ForecastRegistryCampaign,
  type GoalMetric,
  type PassportPeriodLength,
  type PassportRange,
} from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure } from '../../components/disclosure';
import { Alert, Card, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { CompanyGoalMetricLink } from '../starting-point/company-goal-metric-link';
import { BaselineFacts } from './baseline-facts';
import { CompanyAladdinParts } from './company-aladdin';
import {
  ForecastPeriodSource,
  ForecastPlanProgress,
} from './forecast-plan-context';
import {
  aladdinQuery,
  campaignForecastKey,
  type ForecastScope,
  forecastQuery,
  learningQuery,
  setPeriod,
} from './scope';
import { TargetLink } from './target-link';
import { commandLinks, goalTarget } from './targets';

const k = 'forecasting';
const LENGTHS: PassportPeriodLength[] = ['7', '14', '28', 'custom'];
const MONEY: GoalMetric[] = ['cpl', 'cpa', 'revenue', 'profit'];
const fieldCls =
  'w-full rounded-lg border border-line bg-canvas px-3 py-2 text-sm text-ink disabled:opacity-100';

/** `YYYY-MM-DD` → `DD.MM.YYYY` (legacy `gsfV14Date`). */
function day(value: string | null | undefined, fallback: string) {
  return value && /^\d{4}-\d{2}-\d{2}$/.test(value)
    ? value.split('-').reverse().join('.')
    : fallback;
}

const amountFormatter = new Intl.NumberFormat('ru-RU', {
  maximumFractionDigits: 2,
});

/** ru-RU, up to two decimals, with the metric's unit (legacy `gsfV14Format`). */
function amount(metric: GoalMetric | null | undefined, value: string) {
  const text = amountFormatter.format(Number(value));
  return (
    text +
    (metric === 'roi' ? '%' : metric && MONEY.includes(metric) ? ' ₽' : '')
  );
}

/** Gate 5 «Цель и период» and «Исходные показатели» of the company or a product (docs/domain/02-gates-3-5.md «Цель
 * и период · Исходные показатели», «Прогноз · Продукт/Услуга»). Everything is read from the server; only the period
 * controls write. */
export function CompanyCommand({ scope }: { scope: ForecastScope }) {
  const { t } = useTranslation();
  const query = useQuery(forecastQuery(scope));
  if (query.isPending) return <Skeleton className='h-64' />;
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  const data = query.data;
  return (
    <Card id='forecast-plan' className='flex flex-col gap-6 p-6'>
      <section aria-label={t(`${k}.command`)} className='flex flex-col gap-6'>
        <GoalPart scope={scope} data={data} />
        <InputsPart scope={scope} data={data} />
        <CompanyAladdinParts
          scope={scope}
          current={data.plan_context.current}
        />
      </section>
    </Card>
  );
}

function Readout({
  label,
  value,
  hint,
  id,
  description,
}: {
  label: string;
  value: string;
  hint: string;
  id: string;
  description?: string;
}) {
  return (
    <label htmlFor={id} className='flex flex-1 flex-col gap-1 text-sm'>
      <span className='text-ink-muted'>{label}</span>
      <input
        id={id}
        type='number'
        readOnly
        value={value}
        placeholder={hint}
        aria-describedby={description ? `${id}-reason` : undefined}
        className={fieldCls}
      />
      {description && (
        <span id={`${id}-reason`} className='text-xs text-status-work'>
          {description}
        </span>
      )}
    </label>
  );
}

function GoalPart({
  scope,
  data,
}: {
  scope: ForecastScope;
  data: CompanyForecast;
}) {
  const { t } = useTranslation();
  const { goal, timing } = data;
  const companyMetricMissing = !scope.product && !goal.metric;
  const range = (r: PassportRange | null | undefined) =>
    r
      ? `${day(r.start, t(`${k}.period.undefined`))} – ${day(r.end, t(`${k}.period.undefined`))}`
      : t(`${k}.period.undefined`);
  return (
    <div id='command-goal' className='flex flex-col gap-4'>
      <div className='flex flex-wrap items-baseline gap-3'>
        <h2 className='text-lg font-semibold'>{t(`${k}.goal.title`)}</h2>
        <span className='text-sm text-ink-muted'>
          {t(`${k}.goal.${goal.valid ? 'valid' : 'invalid'}`)}
        </span>
      </div>
      <div className='flex flex-wrap gap-4'>
        <label className='flex flex-1 flex-col gap-1 text-sm'>
          <span className='text-ink-muted'>{t(`${k}.goal.goal`)}</span>
          <select
            disabled
            aria-label={t(`${k}.goal.goal`)}
            className={fieldCls}
          >
            <option>
              {goal.metric
                ? t(`${k}.goal.metric.${goal.metric}`)
                : t(
                    companyMetricMissing
                      ? 'startingPoint.goal.metricNotSelected'
                      : `${k}.goal.noMetric`,
                  )}
            </option>
          </select>
        </label>
        <Readout
          id='forecast-target'
          label={t(`${k}.goal.target`)}
          value={goal.target_readout ?? ''}
          hint={t(`${k}.goal.targetHint`)}
        />
      </div>
      <div className='flex flex-col gap-3 rounded-lg border border-line px-4 py-3'>
        <div className='flex flex-wrap items-baseline gap-3'>
          <span className='text-sm font-semibold'>
            {t(`${k}.period.label`)}
          </span>
          <span className='text-sm text-ink-muted'>
            {t(`passportMetrics.status.${timing.status}`)}
          </span>
        </div>
        <PeriodControls scope={scope} data={data} />
        <div className='flex flex-wrap gap-8 text-sm'>
          <div>
            <small className='block text-ink-muted'>
              {t(`${k}.period.before`)}
            </small>
            <b>{range(timing.before)}</b>
          </div>
          <div>
            <small className='block text-ink-muted'>
              {t(`${k}.period.after`)}
            </small>
            <b>{range(timing.after)}</b>
          </div>
        </div>
        {timing.planned ? (
          <div className='flex flex-col gap-1'>
            <div
              role='progressbar'
              aria-label={t(`${k}.period.track`)}
              aria-valuemin={0}
              aria-valuemax={timing.n}
              aria-valuenow={timing.elapsed}
              className='h-2 overflow-hidden rounded-full bg-canvas'
            >
              <span
                className='block h-full bg-status-ready'
                style={{ width: `${(timing.elapsed / timing.n) * 100}%` }}
              />
            </div>
            <span className='text-sm text-ink-muted'>
              {t(`${k}.period.elapsed`, {
                elapsed: timing.elapsed,
                n: timing.n,
              })}
            </span>
          </div>
        ) : (
          timing.why && (
            <span className='text-sm text-ink-muted'>
              {t(`passportMetrics.why.${timing.why}`)}
            </span>
          )
        )}
      </div>
      <p className='text-sm text-ink-muted'>
        <GoalNote
          goal={goal}
          lastDay={timing.planned ? timing.after?.end : undefined}
        />{' '}
        {companyMetricMissing ? (
          <CompanyGoalMetricLink projectId={scope.projectId} />
        ) : (
          <TargetLink
            projectId={scope.projectId}
            target={goalTarget(!!scope.product)}
            label={t(`${k}.goal.open`)}
          />
        )}
      </p>
    </div>
  );
}

/** «Сохранённая цель: …» or «Для проверки достижения цели укажите …». */
function GoalNote({
  goal,
  lastDay,
}: {
  goal: ForecastGoal;
  lastDay: string | undefined;
}) {
  const { t } = useTranslation();
  if (goal.valid && goal.target != null) {
    return (
      <>
        {t(`${k}.goal.saved`, {
          target: amount(goal.metric, goal.target),
          deadline: day(goal.deadline, t(`${k}.period.undefined`)),
        })}
        {!goal.current && t(`${k}.goal.checkDeadline`)}
      </>
    );
  }
  const fields = goal.missing.map((gap) =>
    t(`${k}.goal.gap.${gap}`, {
      date: day(lastDay, t(`${k}.period.undefined`)),
    }),
  );
  return (
    <>
      {t(`${k}.goal.need`, {
        fields: fields.join(', ') || t(`${k}.goal.needDates`),
      })}
    </>
  );
}

function useSetPeriod(scope: ForecastScope) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (body: { key: ForecastPeriodKey; value: string }) =>
      setPeriod(scope, body),
    onSuccess: (next: CompanyForecast) => {
      qc.setQueryData(forecastQuery(scope).queryKey, next);
      // The recommendations, their confirmations and the learning loop follow the period; the company budget sums
      // the products'.
      void qc.invalidateQueries({ queryKey: aladdinQuery(scope).queryKey });
      void qc.invalidateQueries({ queryKey: campaignForecastKey(scope) });
      if (scope.product) {
        void qc.invalidateQueries({
          queryKey: learningQuery(scope.projectId, scope.product.id).queryKey,
        });
        void qc.invalidateQueries({
          queryKey: forecastQuery({ ...scope, product: null }).queryKey,
        });
      }
    },
  });
}

/** «Дата изменений», «Длительность» and «Дней» (legacy `gsfV14Command` period fields). */
function PeriodControls({
  scope,
  data,
}: {
  scope: ForecastScope;
  data: CompanyForecast;
}) {
  const { t } = useTranslation();
  const save = useSetPeriod(scope);
  const { settings } = data;
  const set = (key: ForecastPeriodKey, value: string) =>
    save.mutate({ key, value });
  const custom = settings.duration === 'custom';
  const days = custom ? settings.custom : (settings.duration ?? '');
  return (
    <div className='flex flex-col gap-2'>
      <div className='flex flex-wrap items-end gap-6'>
        <Field label={t(`${k}.period.change`)}>
          {/* Saved on blur: a date field reports valid partial years (0002…) while the year is being typed. */}
          <input
            key={settings.change}
            type='date'
            aria-label={t(`${k}.period.change`)}
            className='w-44 rounded-lg border border-line bg-surface px-2 py-1 text-sm'
            defaultValue={settings.change}
            disabled={save.isPending}
            onBlur={(e) =>
              e.target.value !== settings.change &&
              set('change', e.target.value)
            }
          />
        </Field>
        <div className='flex flex-col gap-1 text-xs'>
          <span className='text-ink-muted'>{t(`${k}.period.duration`)}</span>
          <div
            role='group'
            aria-label={t(`${k}.period.durationGroup`)}
            className='flex gap-1'
          >
            {LENGTHS.map((length) => (
              <button
                key={length}
                type='button'
                aria-pressed={settings.duration === length}
                disabled={save.isPending}
                onClick={() => set('duration', length)}
                className={`rounded-lg border px-3 py-1 text-sm ${
                  settings.duration === length
                    ? 'border-brand bg-brand-soft font-medium'
                    : 'border-line bg-surface'
                }`}
              >
                {length === 'custom'
                  ? t(`${k}.period.custom`)
                  : t(`${k}.period.days`, { n: length })}
              </button>
            ))}
          </div>
        </div>
        <Field label={t(`${k}.period.customDays`)}>
          <input
            key={`${settings.duration ?? ''}:${days}`}
            type='number'
            min={1}
            max={550}
            step={1}
            readOnly={!custom}
            disabled={save.isPending}
            aria-label={t(`${k}.period.customDaysLabel`)}
            defaultValue={days}
            className='w-24 rounded-lg border border-line bg-surface px-2 py-1 text-sm read-only:bg-canvas'
            onBlur={(e) =>
              custom &&
              e.target.value !== settings.custom &&
              set('custom', e.target.value)
            }
          />
        </Field>
      </div>
      <ForecastPeriodSource
        context={data.plan_context}
        selected={settings.plan_version_id}
        busy={save.isPending}
        onSelect={(value) => set('plan', value)}
      />
      {save.isError && (
        <span className='text-xs text-status-problem'>
          {errorMessage(save.error, t('errors.generic'))}
        </span>
      )}
    </div>
  );
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label className='flex flex-col gap-1 text-xs'>
      <span className='text-ink-muted'>{label}</span>
      {children}
    </label>
  );
}

function InputsPart({
  scope,
  data,
}: {
  scope: ForecastScope;
  data: CompanyForecast;
}) {
  const { t } = useTranslation();
  const { inputs } = data;
  const links = commandLinks(!!scope.product, data.timing.planned);
  const selected = data.plan_context.plans.find(
    (plan) => plan.version === data.plan_context.active_plan_version,
  );
  return (
    <div id='command-inputs' className='flex flex-col gap-4'>
      <h2 className='text-lg font-semibold'>{t(`${k}.inputs.title`)}</h2>
      <div className='flex flex-wrap gap-4'>
        <Readout
          id='forecast-budget'
          label={t(`${k}.inputs.budget`)}
          value={inputs.budget ?? ''}
          hint={t(`${k}.inputs.budgetHint`)}
          description={
            data.plan_context.plan_budget_vat_mismatch
              ? t(`${k}.inputs.budgetVatMismatch`)
              : undefined
          }
        />
        <Readout
          id='forecast-cpl'
          label={t(`${k}.inputs.cpl`)}
          value={inputs.desired_cpl ?? ''}
          hint={t(`${k}.inputs.cplHint`)}
        />
        {scope.product && (
          <Readout
            id='forecast-economic-cpa'
            label={t('analytics.unitEconomics.order.allowed_cpa')}
            value={
              inputs.order_economics?.limits.allowed_cpa == null
                ? ''
                : String(inputs.order_economics.limits.allowed_cpa)
            }
            hint={t('analytics.unitEconomics.notSet')}
          />
        )}
      </div>
      {scope.product &&
        selected?.campaign &&
        (selected.tool === 'yandex_search' ||
          selected.tool === 'yandex_rsya') && (
          <LeadEconomicLimits
            projectId={scope.projectId}
            productId={scope.product.id}
            placement={selected.tool}
            campaignId={selected.campaign.id}
          />
        )}
      <div className='flex flex-col gap-1 text-sm text-ink-muted'>
        {inputs.product_campaigns ? (
          <ProductCampaignRegistry rows={inputs.product_campaigns} />
        ) : (
          <span>{t(`${k}.inputs.campaigns`, { n: inputs.campaigns })}</span>
        )}
        {inputs.search_groups && (
          <span>{t(`${k}.inputs.searchGroups`, inputs.search_groups)}</span>
        )}
        {inputs.calendar && (
          <span>{t(`${k}.inputs.calendar`, inputs.calendar)}</span>
        )}
        <span>
          {links.map((link, i) => (
            <span key={link.label}>
              {i > 0 && ' · '}
              <TargetLink
                projectId={scope.projectId}
                target={link.target}
                label={t(`${k}.inputs.${link.label}Link`)}
              />
            </span>
          ))}
        </span>
      </div>
      <ForecastPlanProgress
        context={data.plan_context}
        projectId={scope.projectId}
        productId={scope.product?.id}
      />
      <BaselineFacts projectId={scope.projectId} baseline={inputs.baseline} />
      <Disclosure preference='forecast-confirmed-business'>
        <summary className='cursor-pointer text-accent'>
          {t('evaluation.business.title')}
        </summary>
        <ConfirmedBusiness
          projectId={scope.projectId}
          productId={scope.product?.id ?? null}
        />
      </Disclosure>
    </div>
  );
}

function ProductCampaignRegistry({ rows }: { rows: ForecastProductCampaigns }) {
  const { t } = useTranslation();
  const direct = rows.direct.length;
  const confirmedPage = rows.confirmed_page.length;
  return (
    <Disclosure preference='forecast-product-campaign-registry'>
      <summary className='cursor-pointer text-accent'>
        {t(`${k}.inputs.campaigns`, { n: direct + confirmedPage })}
        <span className='text-ink-muted'>
          {' · '}
          {t(`${k}.inputs.campaignBreakdown`, { direct, confirmedPage })}
        </span>
      </summary>
      <div className='mt-2 flex flex-col gap-3 pl-4'>
        {direct === 0 && confirmedPage === 0 && (
          <p>{t(`${k}.inputs.campaignEmpty`)}</p>
        )}
        {direct > 0 && (
          <CampaignRegistryGroup
            title={t(`${k}.inputs.campaignDirect`)}
            rows={rows.direct}
          />
        )}
        {confirmedPage > 0 && (
          <CampaignRegistryGroup
            title={t(`${k}.inputs.campaignPage`)}
            rows={rows.confirmed_page}
          />
        )}
      </div>
    </Disclosure>
  );
}

function CampaignRegistryGroup({
  title,
  rows,
}: {
  title: string;
  rows: ForecastRegistryCampaign[];
}) {
  const { t } = useTranslation();
  return (
    <section>
      <h3 className='font-medium text-ink'>{title}</h3>
      <ul className='mt-1 flex flex-col gap-1'>
        {rows.map((row) => {
          const placements = row.placements.map((tool) =>
            t(`evaluation.tools.${tool}.label`),
          );
          const identity = [
            row.name && row.name !== row.external_id ? row.name : '',
            row.external_id,
            row.account_id,
            ...placements,
          ].filter(Boolean);
          return (
            <li key={row.id ?? row.external_id}>{identity.join(' · ')}</li>
          );
        })}
      </ul>
    </section>
  );
}
