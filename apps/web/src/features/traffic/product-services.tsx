import {
  type ProductTrafficOutcome,
  type ProductTrafficReadiness,
  type ProductTrafficRoute,
  type ProductTrafficService,
  type ProductTrafficStep,
  type Schemas,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { reveal } from '../gates/sidebar-anchors';
import { PublishedContent } from './published-content';
import { ProductYandexGroup } from './product-yandex';
import { Pill, ReadinessGroupSummary } from './traffic-ui';
import { productHint, productNumbers } from './traffic-view';
import { productTrafficQuery } from './product-services-model';

const k = 'traffic.product';
type MetrikaProof = Schemas['ProductLeadMetrikaProof'];
type OutcomeInput = Schemas['ProductOutcomeInput'];

const routes: ProductTrafficRoute[] = ['website', 'messenger', 'lead_form'];

/** Gate 2 · Продукт/Услуга for the chosen product: «Готовность выбранного продукта», «Посадочная товара» and
 * «Сквозная проверка заявки» (legacy `gate2-product-services-step4.js`). */
export function ProductServices({
  projectId,
  productId,
  name,
}: {
  projectId: string;
  productId: string;
  name: string;
}) {
  const { t } = useTranslation();
  const query = useQuery(productTrafficQuery(projectId, productId));
  if (query.isPending) return <Skeleton className='h-32' />;
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  const data = query.data;
  const byId = (id: string) => data.services.find((s) => s.id === id);
  const landingServices = data.services.filter((service) =>
    ['product-landing', 'product-lead'].includes(service.id),
  );
  const vk = byId('product-vk');
  const showYandex = data.yandex.services.some(
    (service) => service.status !== 'not_needed',
  );
  return (
    <div className='flex flex-col gap-2'>
      <div className='flex flex-wrap items-baseline gap-2 px-1'>
        <span className='text-sm font-medium'>{t(`${k}.readiness`)}</span>
        <small className='text-xs text-ink-muted'>
          {t(`${k}.readyOf`, { done: data.ready, total: data.total })}
        </small>
      </div>
      <RememberedDetails
        id='g2-group-product-site'
        scopeChildren={false}
        open
        className='rounded-xl border border-line bg-surface'
      >
        <ReadinessGroupSummary
          title={t(`${k}.landingGroup`)}
          services={landingServices}
        />
        <div className='flex flex-col gap-2 border-t border-line px-3 py-3'>
          {landingServices.map((service) => (
            <ProductService
              key={service.id}
              projectId={projectId}
              productId={productId}
              name={name}
              data={data}
              service={service}
            />
          ))}
          <PublishedContent projectId={projectId} productId={productId} />
        </div>
      </RememberedDetails>
      {showYandex && (
        <ProductYandexGroup
          key={productId}
          projectId={projectId}
          productId={productId}
          productName={name}
          data={data}
        />
      )}
      {vk && vk.status !== 'not_needed' && (
        <ProductService
          projectId={projectId}
          productId={productId}
          name={name}
          data={data}
          service={vk}
        />
      )}
    </div>
  );
}

function ProductService({
  projectId,
  productId,
  name,
  data,
  service,
}: {
  projectId: string;
  productId: string;
  name: string;
  data: ProductTrafficReadiness;
  service: ProductTrafficService;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const key = productTrafficQuery(projectId, productId).queryKey;
  const path = { id: projectId, product_id: productId, service_id: service.id };
  const save = (next: ProductTrafficReadiness) => qc.setQueryData(key, next);
  const mark = useMutation({
    mutationFn: ({ step, done }: { step: string; done: boolean }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/steps/{step_id}',
          {
            params: { path: { ...path, step_id: step } },
            body: { done },
          },
        ),
      ),
    onSuccess: save,
  });
  const route = useMutation({
    mutationFn: (r: ProductTrafficRoute) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/route',
          {
            params: { path },
            body: { route: r },
          },
        ),
      ),
    onSuccess: save,
  });
  const outcome = useMutation({
    mutationFn: (body: OutcomeInput) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/outcome',
          {
            params: { path },
            body,
          },
        ),
      ),
    onSuccess: save,
  });
  const event = useMutation({
    mutationFn: (value: string) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/event',
          {
            params: { path },
            body: { event: value },
          },
        ),
      ),
    onSuccess: save,
  });
  const busy =
    mark.isPending || route.isPending || outcome.isPending || event.isPending;
  const error = mark.error ?? route.error ?? outcome.error ?? event.error;
  const notNeeded = service.status === 'not_needed';
  // The lead test reports its checklist (legacy `reportChecklistOutcome`): the hint and the status note.
  const lead = service.id === 'product-lead';
  const hint = lead ? productHint(service) : null;
  const numbers = productNumbers(service);

  return (
    <RememberedDetails
      id={`g2-${service.id}`}
      className={`rounded-xl border border-line bg-surface ${notNeeded ? 'opacity-70' : ''}`}
    >
      <ProductServiceSummary
        service={service}
        notNeeded={notNeeded}
        data={data}
      />
      <div className='flex flex-col gap-4 border-t border-line px-5 py-4'>
        {error && <Alert>{errorMessage(error, t('errors.generic'))}</Alert>}
        {service.sections.map((section) => (
          <section key={section.title} className='flex flex-col gap-2'>
            <h4 className='text-sm font-semibold'>{section.title}</h4>
            <ol className='flex flex-col gap-2'>
              {section.steps.map((step) => (
                <ProductStep
                  key={step.id}
                  projectId={projectId}
                  serviceId={service.id}
                  step={step}
                  number={numbers[step.id] ?? ''}
                  data={data}
                  route={service.route}
                  disabled={busy || notNeeded}
                  onMark={(done) => mark.mutate({ step: step.id, done })}
                  onRoute={(r) => route.mutate(r)}
                  onEvent={(value) => event.mutate(value)}
                />
              ))}
            </ol>
          </section>
        ))}
        {service.has_outcome && (
          <Outcome
            variant={lead ? 'lead' : 'vk'}
            service={service}
            name={name}
            productId={productId}
            data={data}
            disabled={busy || notNeeded}
            onOutcome={(body) => outcome.mutate(body)}
          />
        )}
        {hint && (
          <p className='text-xs text-ink-muted'>
            {t(`${k}.hint`, { number: hint.number, what: hint.what })}{' '}
            <a
              href={`#product-step-${service.id}-${hint.id}`}
              className='underline underline-offset-2'
            >
              {t(`${k}.openStep`, { number: hint.number })}
            </a>
          </p>
        )}
        {lead && (
          <p className='text-xs text-ink-muted'>{t(`${k}.statusNote`)}</p>
        )}
      </div>
    </RememberedDetails>
  );
}

function ProductServiceSummary({
  service,
  notNeeded,
  data,
}: {
  service: ProductTrafficService;
  notNeeded: boolean;
  data: ProductTrafficReadiness;
}) {
  const { t } = useTranslation();
  return (
    <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4'>
      <span className='flex min-w-0 flex-1 flex-col gap-1'>
        <span className='flex flex-wrap items-center gap-2'>
          <span className='text-sm font-medium'>
            {t(`${k}.title`, { title: service.title })}
          </span>
          <Pill
            status={service.status}
            label={notNeeded ? t(`${k}.notNeeded`) : undefined}
          />
        </span>
        <small className='text-xs text-ink-muted'>
          {t(`${k}.steps`, { done: service.done, total: service.total })}
        </small>
      </span>
      {data.url ? (
        <a
          href={data.url}
          target='_blank'
          rel='noopener noreferrer'
          className='text-xs font-medium text-ink underline-offset-2 hover:underline'
        >
          {t(`${k}.openRoute`)}
        </a>
      ) : (
        <small className='text-xs text-ink-muted'>{t(`${k}.noUrl`)}</small>
      )}
    </summary>
  );
}

function Gate0Link({ projectId, label }: { projectId: string; label: string }) {
  return (
    <Link
      to='/projects/$projectId/gates/$gateSlug'
      params={{ projectId, gateSlug: 'starting-point' }}
      className='text-xs underline underline-offset-2'
    >
      {label}
    </Link>
  );
}

function landingEvidenceSource(
  serviceId: string,
  step: ProductTrafficStep,
  data: ProductTrafficReadiness,
  route: ProductTrafficRoute,
) {
  if (serviceId !== 'product-landing' || route !== 'website' || step.can_mark)
    return null;
  if (step.id === 'action') return 'g2-product-lead';
  if (
    step.id === 'meta' &&
    data.yandex.services.some(
      (service) =>
        service.id === 'product-yandex-webmaster' &&
        service.status !== 'not_needed',
    )
  )
    return 'g2-product-yandex-webmaster';
  return null;
}

function ProductStep({
  projectId,
  serviceId,
  step,
  number,
  data,
  route,
  disabled,
  onMark,
  onRoute,
  onEvent,
}: {
  projectId: string;
  serviceId: string;
  step: ProductTrafficStep;
  number: string;
  data: ProductTrafficReadiness;
  route: ProductTrafficRoute;
  disabled: boolean;
  onMark: (done: boolean) => void;
  onRoute: (r: ProductTrafficRoute) => void;
  onEvent: (value: string) => void;
}) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState<string | null>(null);
  const tech = step.technical;
  const evidenceSource = landingEvidenceSource(serviceId, step, data, route);
  const label = tech
    ? t(`${k}.manualLabel`, { n: Number(number), what: step.what })
    : t(`${k}.stepLabel`, { n: Number(number), what: step.what });
  return (
    <li
      id={`product-step-${serviceId}-${step.id}`}
      className='rounded-lg border border-line px-4 py-3'
    >
      <div className='flex items-start gap-3'>
        {!evidenceSource && (
          <input
            type='checkbox'
            className='mt-1'
            checked={step.marked}
            disabled={disabled || !step.can_mark}
            aria-label={label}
            onChange={(e) => onMark(e.target.checked)}
          />
        )}
        <span className='w-8 shrink-0 text-xs font-semibold text-ink-muted'>
          {number}
        </span>
        <div className='flex min-w-0 flex-1 flex-col gap-1'>
          {step.title ? (
            <>
              <p className='text-sm font-medium'>{step.title}</p>
              <p className='text-sm text-ink-muted'>{step.what}</p>
            </>
          ) : (
            <>
              {!tech && (
                <p className='text-xs font-medium text-ink-muted'>
                  {t(`${k}.what`)}
                </p>
              )}
              <p className='text-sm font-medium'>{step.what}</p>
            </>
          )}
          {evidenceSource && (
            <LandingEvidence step={step} source={evidenceSource} />
          )}
          {step.stale && (
            <p className='text-xs text-status-work'>{t(`${k}.stale`)}</p>
          )}
          {step.marked && !step.ready && (
            <p className='text-xs text-status-work'>{t(`${k}.invalid`)}</p>
          )}
          <ProductStepInputs
            tech={tech}
            data={data}
            step={step}
            route={route}
            disabled={disabled}
            onRoute={onRoute}
            projectId={projectId}
            draft={draft}
            setDraft={setDraft}
            onEvent={onEvent}
          />
          <RememberedDetails
            preference={`instructions:${step.id}`}
            className='text-sm'
          >
            <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
              {t('traffic.how')}
            </summary>
            <div className='mt-2 flex flex-col gap-2'>
              {tech ? (
                <>
                  <Part title={t(`${k}.guide.what`)} text={tech.purpose} />
                  <Part
                    title={t(`${k}.guide.whereCheck`)}
                    text={tech.where_text}
                  />
                  {tech.action && (
                    <External
                      href={tech.action.href}
                      label={tech.action.label}
                    />
                  )}
                  <Part title={t(`${k}.guide.check`)} text={step.how} />
                  <p className='text-sm'>{tech.reconciliation}</p>
                  <External
                    href={tech.reference.href}
                    label={tech.reference.label}
                  />
                </>
              ) : (
                <>
                  <Part title={t(`${k}.guide.where`)} text={step.where_} />
                  <Part title={t(`${k}.guide.how`)} text={step.how} />
                  {step.source_url && (
                    <External href={step.source_url} label={t(`${k}.help`)} />
                  )}
                </>
              )}
            </div>
          </RememberedDetails>
        </div>
      </div>
    </li>
  );
}

function LandingEvidence({
  step,
  source,
}: {
  step: ProductTrafficStep;
  source: string;
}) {
  const { t } = useTranslation();
  const key = `${k}.landingEvidence.${step.id}`;
  return (
    <div className='flex flex-wrap items-center gap-2 text-xs text-ink-muted'>
      <Pill status={step.ready ? 'ready' : 'recheck'} />
      <span>{t(`${key}.${step.ready ? 'ready' : 'missing'}`)}</span>
      <button
        type='button'
        className='font-medium underline underline-offset-2'
        onClick={() => reveal({ id: source })}
      >
        {t(`${key}.open`)}
      </button>
    </div>
  );
}

function ProductStepInputs({
  tech,
  data,
  step,
  route,
  disabled,
  onRoute,
  projectId,
  draft,
  setDraft,
  onEvent,
}: {
  tech: ProductTrafficStep['technical'];
  data: ProductTrafficReadiness;
  step: ProductTrafficStep;
  route: ProductTrafficRoute;
  disabled: boolean;
  onRoute: (r: ProductTrafficRoute) => void;
  projectId: string;
  draft: string | null;
  setDraft: import('react').Dispatch<
    import('react').SetStateAction<string | null>
  >;
  onEvent: (value: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      {tech && (
        <>
          <p className='text-xs text-ink-muted'>{t(`${k}.notChecked`)}</p>
          <p className='text-xs text-ink-muted'>{t(`${k}.techData`)}</p>
          {!data.url && (
            <p className='text-xs text-ink-muted'>{t(`${k}.noPages`)}</p>
          )}
        </>
      )}
      {step.extra === 'route' && (
        <label className='flex flex-col gap-1 text-xs'>
          <span className='text-ink-muted'>{t(`${k}.route`)}</span>
          <select
            className='w-56 rounded-lg border border-line bg-surface px-2 py-1 text-sm'
            value={route}
            disabled={disabled}
            onChange={(e) => onRoute(e.target.value as ProductTrafficRoute)}
          >
            {routes.map((r) => (
              <option key={r} value={r}>
                {t(`${k}.routes.${r}`)}
              </option>
            ))}
          </select>
        </label>
      )}
      {step.extra === 'url' && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.urlContext`)}{' '}
          {data.url ? (
            <a
              href={data.url}
              target='_blank'
              rel='noopener noreferrer'
              className='text-ink underline'
            >
              {data.url}
            </a>
          ) : (
            <>
              <strong className='text-ink'>{t(`${k}.noUrl`)}</strong>{' '}
              <Gate0Link projectId={projectId} label={t(`${k}.openPlatform`)} />
            </>
          )}
        </p>
      )}
      {step.extra === 'pixel' && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.pixelContext`)}{' '}
          <button
            type='button'
            onClick={() =>
              reveal({ id: 'g2-company-vk-ads', parent: 'g2-group-vk' })
            }
            className='text-ink underline underline-offset-2'
          >
            {data.pixel_id || t(`${k}.pixelNone`)} ↗
          </button>
        </p>
      )}
      {step.extra === 'event' && (
        <label className='flex flex-col gap-1 text-xs'>
          <span className='text-ink-muted'>{t(`${k}.event`)}</span>
          <input
            type='text'
            className='w-72 rounded-lg border border-line bg-surface px-2 py-1 text-sm'
            value={draft ?? data.vk_event}
            disabled={disabled}
            onChange={(e) => setDraft(e.target.value)}
            onBlur={(e) => {
              if (e.currentTarget.value.trim() !== data.vk_event)
                onEvent(e.currentTarget.value);
              setDraft(null);
            }}
          />
        </label>
      )}
      {step.extra === 'crm' && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.crmContext`)}{' '}
          <strong className='text-ink'>{data.crm || t(`${k}.crmNone`)}</strong>
        </p>
      )}
    </>
  );
}

function Part({ title, text }: { title: string; text: string }) {
  return (
    <div>
      <p className='text-xs font-medium text-ink-muted'>{title}</p>
      <p className='text-sm'>{text}</p>
    </div>
  );
}

function External({ href, label }: { href: string; label: string }) {
  return (
    <a
      href={href}
      target='_blank'
      rel='noopener noreferrer'
      className='text-xs underline underline-offset-2'
    >
      {label} ↗
    </a>
  );
}

/** «Проверка результата»: the lead test reports its checklist; «События VK Рекламы» confirms the configured event
 * (legacy `g2ResultVerificationParts`). */
function Outcome({
  variant,
  service,
  name,
  productId,
  data,
  disabled,
  onOutcome,
}: {
  variant: 'lead' | 'vk';
  service: ProductTrafficService;
  name: string;
  productId: string;
  data: ProductTrafficReadiness;
  disabled: boolean;
  onOutcome: (body: OutcomeInput) => void;
}) {
  const { t, i18n } = useTranslation();
  const saved = service.outcome;
  const route = t(`${k}.routeLower.${service.route}`);
  const metrika = variant === 'lead' ? data.yandex.lead_metrika : undefined;
  return (
    <section className='flex flex-col gap-2 rounded-lg border border-line px-4 py-3'>
      <h4 className='text-sm font-semibold'>{t(`${k}.outcome.title`)}</h4>
      <p className='text-sm'>
        {variant === 'vk' ? t(`${k}.vkOutcome.lead`) : t(`${k}.outcome.lead`)}
      </p>
      <p className='text-xs text-ink-muted'>
        {t(`${k}.outcome.context`, {
          name,
          id: productId,
          route,
          url: data.url || t(`${k}.outcome.noUrl`),
        })}
      </p>
      <RememberedDetails
        preference='product-services:Outcome'
        className='text-sm'
      >
        <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
          {t(`${k}.outcome.instructions`)}
        </summary>
        {variant === 'vk' ? (
          <VkInstructions service={service} data={data} />
        ) : (
          <div className='mt-2 flex flex-col gap-2'>
            <p className='text-sm'>{t(`${k}.outcome.caution`)}</p>
            <ul className='list-disc pl-5 text-sm'>
              <li>{t(`${k}.outcome.open`)}</li>
              <li>{t(`${k}.outcome.send`)}</li>
              <li>
                {t(`${k}.outcome.receiver`, {
                  crm: data.crm || t(`${k}.outcome.noCrm`),
                })}
              </li>
              <li>{t(`${k}.outcome.compare`)}</li>
            </ul>
            <p className='text-sm'>{t(`${k}.outcome.expected`)}</p>
            <ul className='list-disc pl-5 text-sm'>
              {(['works', 'broken', 'unknown', 'stale'] as const).map((x) => (
                <li key={x}>{t(`${k}.outcome.rules.${x}`)}</li>
              ))}
            </ul>
            <p className='text-xs text-ink-muted'>{t(`${k}.outcome.safety`)}</p>
          </div>
        )}
      </RememberedDetails>
      <OutcomeControls
        key={JSON.stringify(metrika)}
        metrika={metrika}
        scope={data.yandex}
        service={service}
        disabled={disabled}
        onOutcome={onOutcome}
      />
      <p className='text-xs text-ink-muted'>
        {!saved
          ? t(`${k}.outcome.never`)
          : !saved.current
            ? t(`${k}.${variant === 'vk' ? 'vkOutcome' : 'outcome'}.stale`)
            : t(`${k}.outcome.saved`, {
                result: t(`${k}.outcome.${saved.outcome}`),
                at: saved.at
                  ? new Date(saved.at).toLocaleString(i18n.language)
                  : '',
              })}
      </p>
    </section>
  );
}

function OutcomeControls({
  metrika,
  scope,
  service,
  disabled,
  onOutcome,
}: {
  metrika: MetrikaProof | null | undefined;
  scope: ProductTrafficReadiness['yandex'];
  service: ProductTrafficService;
  disabled: boolean;
  onOutcome: (body: OutcomeInput) => void;
}) {
  const { t } = useTranslation();
  const saved = service.outcome;
  const [goal, setGoal] = useState(metrika?.goal_reached ?? false);
  const [view, setView] = useState(metrika?.pageview ?? false);
  const submit = (result: ProductTrafficOutcome) => {
    const proof =
      result === 'passed' && metrika && (goal || view)
        ? { binding: metrika.binding, goal_reached: goal, pageview: view }
        : undefined;
    onOutcome({ outcome: result, metrika: proof });
  };
  return (
    <>
      {metrika && (
        <fieldset
          className='flex flex-col gap-2 text-xs'
          disabled={disabled || !service.complete}
        >
          <legend className='font-medium'>
            {t(`${k}.outcome.metrika.title`)}
          </legend>
          <p className='text-ink-muted'>
            {t(`${k}.outcome.metrika.context`, {
              counter: scope.counter_id,
              goal: scope.goal?.name,
              goalId: scope.goal?.id,
              action: scope.main_action,
            })}
          </p>
          <label className='flex items-start gap-2'>
            <input
              type='checkbox'
              checked={goal}
              onChange={(event) => setGoal(event.target.checked)}
            />
            {t(`${k}.outcome.metrika.goal`)}
          </label>
          <label className='flex items-start gap-2'>
            <input
              type='checkbox'
              checked={view}
              onChange={(event) => setView(event.target.checked)}
            />
            {t(`${k}.outcome.metrika.view`)}
          </label>
        </fieldset>
      )}
      <div className='flex flex-wrap gap-2'>
        {(['passed', 'failed'] as const).map((o) => {
          const pressed = saved?.outcome === o && saved.current;
          return (
            <button
              key={o}
              type='button'
              aria-pressed={pressed}
              disabled={disabled || (o === 'passed' && !service.complete)}
              onClick={() => submit(o)}
              className={`rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 ${
                pressed
                  ? o === 'passed'
                    ? 'border-status-ready/40 text-status-ready'
                    : 'border-status-problem/40 text-status-problem'
                  : 'border-line'
              }`}
            >
              {t(`${k}.outcome.${o}`)}
            </button>
          );
        })}
      </div>
    </>
  );
}

/** The «Где нажать / Как проверить» of the VK result (legacy `g2ResultVerificationParts` for `productVk`). */
function VkInstructions({
  service,
  data,
}: {
  service: ProductTrafficService;
  data: ProductTrafficReadiness;
}) {
  const { t } = useTranslation();
  const o = `${k}.vkOutcome`;
  const website = service.route === 'website';
  const steps = service.sections.flatMap((s) => s.steps);
  return (
    <div className='mt-2 flex flex-col gap-2'>
      <p className='text-sm'>{t(`${o}.caution`)}</p>
      <ol className='list-decimal pl-5 text-sm'>
        <li>{t(`${o}.open`)}</li>
        <li>
          {t(`${o}.cabinet`, {
            account: data.vk_account || t(`${o}.unset`),
            project: data.project_name || t(`${o}.noName`),
          })}
        </li>
        {website ? (
          <>
            <li>{t(`${o}.domain`, { site: data.site || t(`${o}.unset`) })}</li>
            <li>
              {t(`${o}.pixel`, { pixel: data.pixel_id || t(`${k}.pixelNone`) })}
            </li>
            <li>{t(`${o}.visit`)}</li>
          </>
        ) : (
          <li>{t(`${o}.noSite`)}</li>
        )}
        <li>{t(`${o}.guide`)}</li>
        <li>{t(`${o}.match`)}</li>
      </ol>
      <p className='text-sm'>{t(`${o}.refs`)}</p>
      <ul className='list-disc pl-5 text-sm'>
        {steps.map((s) => (
          <li key={s.id}>
            <a
              href={`#product-step-${service.id}-${s.id}`}
              className='underline underline-offset-2'
            >
              {s.what}
            </a>
          </li>
        ))}
      </ul>
      <p className='text-xs text-ink-muted'>{t(`${o}.safety`)}</p>
      <p className='flex flex-wrap gap-3'>
        <External
          href='https://help-ru.tilda.cc/vk-pixel'
          label={t(`${o}.tildaPixel`)}
        />
        <External
          href='https://help-ru.tilda.cc/statistics/mail-ru'
          label={t(`${o}.topMail`)}
        />
      </p>
      <p className='text-xs font-medium text-ink-muted'>{t(`${o}.check`)}</p>
      <p className='text-sm'>
        {t(`${o}.expected`, { event: data.vk_event || t(`${o}.noEvent`) })}
      </p>
      <ul className='list-disc pl-5 text-sm'>
        {(['works', 'broken'] as const).map((x) => (
          <li key={x}>{t(`${k}.outcome.rules.${x}`)}</li>
        ))}
      </ul>
    </div>
  );
}
