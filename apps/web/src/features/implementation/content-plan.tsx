import type {
  ContentPlan,
  PlanBaseAd,
  PlanBaseFormat,
  PlanPeriodUnit,
  PlanPriority,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { smallBtn } from './blog-parts';
import { CompanyBlogBlock } from './company-blog';
import { CompanyPaidTools } from './company-search';
import { CompanyToolsGuide, ToolGroup } from './company-tools';
import { companyToolsQuery } from './company-tools-model';
import { PlanDirection, pressed } from './content-plan-direction';
import {
  type PlanScope,
  contentPlanQuery,
  kp,
  periodParts,
  planAnchor,
  usePlanMutations,
} from './content-plan-query';
import { openVisualization } from './content-plan-reveal';
import { ProductPaidTools } from './product-paid-tools';

const PRIORITIES: PlanPriority[] = ['base', 'improve', 'scale', 'all'];
const UNITS: PlanPeriodUnit[] = ['week', 'month', 'quarter', 'year'];
const FORMATS: PlanBaseFormat[] = ['case', 'carousel'];
const ADS: PlanBaseAd[] = ['paid_search', 'paid_reach', 'none'];
const field = 'rounded-lg border border-line bg-surface px-2 py-1 text-sm';

/**
 * «Контент-план · Компания» «Единый план продвижения» (docs/domain/02-gates-3-5.md «Контент-план · Компания»): the
 * period, the priorities, the base composition, the progress, the three direction tables with their activities,
 * «Блог / SEO-статья · Инструменты реализации» under the plan and «Рекомендации по работе с инструментами». With a
 * `productId` it is «Контент-план · Продукт/Услуга» (docs «Контент-план · Продукт/Услуга»): the product's own plan,
 * paid activities only, without the company's tool groups.
 */
export function ContentPlanBlock({
  scope,
  priority,
  onPriority: setPriority,
}: {
  scope: PlanScope;
  priority: PlanPriority;
  onPriority: (p: PlanPriority) => void;
}) {
  const { t } = useTranslation();
  const { projectId, productId } = scope;
  const company = !productId;
  const anchor = planAnchor(scope);
  const query = useQuery(contentPlanQuery(scope, priority));
  const tools = useQuery({ ...companyToolsQuery(projectId), enabled: company });
  const mutations = usePlanMutations(scope);
  const [disclosed, setDisclosed] = useState(false);
  const plan = query.data;
  const groups = company ? (tools.data?.groups ?? []) : [];
  const article = groups.find((g) => g.group === 'article');
  const error = Object.values(mutations).find((m) => m.error)?.error;

  return (
    <RememberedDetails
      id={`${anchor}-plan`}
      onToggle={(event) => setDisclosed(event.currentTarget.open)}
      className='rounded-xl border border-line bg-surface'
    >
      <summary className='flex cursor-pointer flex-col px-5 py-4'>
        <span className='text-sm font-medium'>
          {t(`${kp}.${company ? 'title' : 'titleProduct'}`)}
        </span>
        <span className='text-xs text-ink-muted'>{t(`${kp}.subtitle`)}</span>
      </summary>
      <div className='flex flex-col gap-5 border-t border-line px-5 py-4 text-sm'>
        {query.isPending && <Skeleton className='h-40' />}
        {query.isError && (
          <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
        )}
        {plan && (
          <>
            <h4 className='font-semibold'>{t(`${kp}.heading`)}</h4>
            <PeriodBar
              key={plan.period.count}
              plan={plan}
              mutations={mutations}
            />
            <Priorities
              projectId={projectId}
              anchor={anchor}
              plan={plan}
              mutations={mutations}
              onPriority={setPriority}
            />
            <Progress plan={plan} />
            {error && <Alert>{errorMessage(error, t('errors.generic'))}</Alert>}
            {plan.directions.map((d) => (
              <PlanDirection
                key={d.direction}
                projectId={projectId}
                anchor={anchor}
                product={!company}
                direction={d}
                docks={plan.docks}
                groups={groups}
                mutations={mutations}
              />
            ))}
            {article && (
              <ToolGroup projectId={projectId} group={article} open>
                <CompanyBlogBlock projectId={projectId} />
              </ToolGroup>
            )}
            {priority === 'scale' && (
              <section className='flex flex-col items-start gap-2'>
                <h4 className='font-semibold'>{t(`${kp}.scaleNone`)}</h4>
                <p>{t(`${kp}.scaleNoneText`)}</p>
                <div className='flex flex-wrap gap-2'>
                  <Link
                    to='/projects/$projectId/gates/$gateSlug'
                    params={{ projectId, gateSlug: 'evaluation' }}
                    className={smallBtn}
                  >
                    {t(`${kp}.toEvaluation`)}
                  </Link>
                  <button
                    type='button'
                    className={smallBtn}
                    onClick={() => setPriority('all')}
                  >
                    {t(`${kp}.openAll`)}
                  </button>
                </div>
              </section>
            )}
          </>
        )}
        {company && <CompanyToolsGuide projectId={projectId} />}
        {company && (
          <CompanyPaidTools projectId={projectId} visible={disclosed} />
        )}
        {productId && (
          <ProductPaidTools projectId={projectId} productId={productId} />
        )}
      </div>
    </RememberedDetails>
  );
}

type Mutations = ReturnType<typeof usePlanMutations>;

function PeriodBar({
  plan,
  mutations,
}: {
  plan: ContentPlan;
  mutations: Mutations;
}) {
  const { t } = useTranslation();
  const { period } = mutations;
  const [count, setCount] = useState(String(plan.period.count));
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const parts = periodParts(plan.period.start, plan.period.end);
  const change = (value: string) => {
    setCount(value);
    clearTimeout(timer.current);
    const n = Number(value);
    if (value.trim() && Number.isInteger(n))
      timer.current = setTimeout(
        () => period.mutate({ count: n, unit: plan.period.unit }),
        400,
      );
  };
  return (
    <div className='flex flex-wrap items-end justify-between gap-4'>
      <div className='flex flex-col'>
        <strong>{t(`${kp}.period`)}</strong>
        <small className='text-ink-muted'>
          {t(`${kp}.${parts.same ? 'periodLabelSame' : 'periodLabel'}`, parts)}
        </small>
      </div>
      <div className='flex flex-wrap gap-3'>
        <label className='flex flex-col gap-1'>
          <span className='text-xs text-ink-muted'>{t(`${kp}.count`)}</span>
          <input
            className={`${field} w-24`}
            type='number'
            min={1}
            max={999}
            step={1}
            value={count}
            onChange={(e) => change(e.target.value)}
          />
        </label>
        <label className='flex flex-col gap-1'>
          <span className='text-xs text-ink-muted'>{t(`${kp}.unit`)}</span>
          <select
            className={field}
            value={plan.period.unit}
            onChange={(e) =>
              period.mutate({
                count: plan.period.count,
                unit: e.target.value as PlanPeriodUnit,
              })
            }
          >
            {UNITS.map((u) => (
              <option key={u} value={u}>
                {t(`${kp}.units.${u}`)}
              </option>
            ))}
          </select>
        </label>
      </div>
    </div>
  );
}

function Priorities({
  projectId,
  anchor,
  plan,
  mutations,
  onPriority,
}: {
  projectId: string;
  anchor: string;
  plan: ContentPlan;
  mutations: Mutations;
  onPriority: (p: PlanPriority) => void;
}) {
  const { t } = useTranslation();
  const { base } = mutations;
  const hint = t(`${kp}.hint.${plan.priority}`);
  return (
    <div className='flex flex-col gap-2'>
      <strong>{t(`${kp}.priorities`)}</strong>
      <div
        className='flex flex-wrap gap-2'
        role='group'
        aria-label={t(`${kp}.priorityGroup`)}
      >
        {PRIORITIES.map((p) => (
          <button
            key={p}
            type='button'
            aria-pressed={p === plan.priority}
            className={pressed}
            onClick={() => onPriority(p)}
          >
            {t(`${kp}.priority.${p}`)}
          </button>
        ))}
      </div>
      <div className='flex flex-wrap items-center gap-2'>
        {hint && <small className='text-ink-muted'>{hint}</small>}
        <button
          type='button'
          className={smallBtn}
          onClick={() => openVisualization(anchor)}
        >
          {t(`${kp}.toCalendar`)}
        </button>
      </div>
      <RememberedDetails
        preference='content-plan:Priorities'
        className='rounded-lg border border-line px-3 py-2'
      >
        <summary className='cursor-pointer'>{t(`${kp}.baseTitle`)}</summary>
        <div className='mt-2 flex flex-wrap gap-3'>
          <label className='flex flex-col gap-1'>
            <span className='text-xs text-ink-muted'>
              {t(`${kp}.baseFormat`)}
            </span>
            <select
              className={field}
              value={plan.base_format}
              onChange={(e) =>
                base.mutate({
                  format: e.target.value as PlanBaseFormat,
                  ad: plan.base_ad,
                })
              }
            >
              {FORMATS.map((f) => (
                <option key={f} value={f}>
                  {t(`${kp}.baseFormats.${f}`)}
                </option>
              ))}
            </select>
          </label>
          <label className='flex flex-col gap-1'>
            <span className='text-xs text-ink-muted'>{t(`${kp}.baseAd`)}</span>
            <select
              className={field}
              value={plan.base_ad}
              onChange={(e) =>
                base.mutate({
                  format: plan.base_format,
                  ad: e.target.value as PlanBaseAd,
                })
              }
            >
              {ADS.map((a) => (
                <option key={a} value={a}>
                  {t(`${kp}.baseAds.${a}`)}
                </option>
              ))}
            </select>
          </label>
        </div>
        <p className='mt-2 flex flex-wrap items-center gap-2'>
          <small className='text-ink-muted'>{t(`${kp}.baseNote`)}</small>
          <Link
            to='/projects/$projectId/gates/$gateSlug'
            params={{ projectId, gateSlug: 'traffic-readiness' }}
            className={smallBtn}
          >
            {t(`${kp}.readiness`)}
          </Link>
        </p>
      </RememberedDetails>
    </div>
  );
}

/** «Базовая норма: N публикаций за период» and the company / product lines (also in the visualization); a product
 * plan has the one line «Продукт / Услуга · 100%». */
export function Progress({ plan }: { plan: ContentPlan }) {
  const { t } = useTranslation();
  const { company, product } = plan.progress;
  const lines = company
    ? ([
        ['progressCompany', company],
        ['progressProduct', product],
      ] as const)
    : ([['progressProductOnly', product]] as const);
  return (
    <div
      className='flex flex-col gap-2'
      role='group'
      aria-label={t(`${kp}.progressLabel`)}
    >
      <strong>{t(`${kp}.progressTotal`, { n: plan.progress.total })}</strong>
      {lines.map(([label, line]) => (
        <div key={label} className='flex flex-wrap gap-x-4 gap-y-1'>
          <strong>{t(`${kp}.${label}`)}</strong>
          <span>
            {t(`${kp}.progressPlan`)} <b>{line.plan}</b>
          </span>
          <span>
            {t(`${kp}.progressCreated`)} <b>{line.created}</b>
          </span>
          <span>
            {t(`${kp}.progressDone`)} <b>{line.percent}%</b>
          </span>
          <span>
            {t(`${kp}.progressRemaining`)} <b>{line.remaining}</b>
          </span>
          <span>
            {t(`${kp}.progressPublished`)} <b>{line.published}</b>
          </span>
        </div>
      ))}
    </div>
  );
}
