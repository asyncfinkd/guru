import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import {
  type GateDefinition,
  type MetrikaFields,
  type VkFields,
  type TrafficReadiness,
  type TrafficService,
  type TrafficServiceStep,
  type TrafficStepResult,
  type TrafficStepState,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useLocation } from '@tanstack/react-router';
import { Fragment, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { LazyDetails } from '../starting-point/lazy-details';
import {
  COMPANY_PAGE_TRAFFIC_ANCHOR,
  CompanyPageTraffic,
} from './company-page-traffic';
import { DomainBlock } from './domain-block';
import {
  DirectPassportEvidence,
  DirectPersonalAccessGuide,
} from './direct-passport-evidence';
import { LegalBlock } from './legal-block';
import { MarkdownGuide } from './markdown-guide';
import { trafficReadinessQuery } from './traffic-query';
import { ProductPicker } from '../starting-point/product-picker';
import { MetrikaField } from './metrika-field';
import { MetrikaPageGoals } from './metrika-page-goals';
import { MetrikaPrimaryGoal } from './metrika-primary-goal';
import { VkCatalogFields, VkField } from './vk-field';
import { ProductServices } from './product-services';
import { RelatedSettings } from './related-settings';
import { RSYA_GOAL_STEP_HASH, revealRsyaGoalStep } from './rsya-goal-step';
import { RetiredCards } from './retired-cards';
import { StepEditor, StepEditorProvider, StepFieldInputs } from './step-editor';
import { WebmasterBlock } from './webmaster-block';
import { metrikaAuditFact } from './webmaster-view';
import { GuideLink, Pill, ReadinessGroupSummary } from './traffic-ui';
import {
  currentStep,
  reviewButtons,
  sectionAnchor,
  stepAnchor,
  stepTitleAnchor,
  stepNumber,
  stepOffsets,
  stepTitle,
  vkGroup,
} from './traffic-view';
import { GateExports } from '../gates/gate-exports';
import { reveal } from '../gates/sidebar-anchors';

const k = 'traffic';

/** A step badge: «Требует проверки» when it waits for Gate 0. */
function StepPill({ state }: { state: TrafficStepState | 'not_needed' }) {
  const { t } = useTranslation();
  if (state === 'needs_check' || state === 'review')
    return (
      <span className='shrink-0 rounded-full border border-status-work/40 px-2 py-0.5 text-xs font-medium text-status-work'>
        {t(`${k}.needsCheck`)}
      </span>
    );
  return <Pill status={state} />;
}

/** Gate 2 «Готовность к трафику» (docs/domain/01-gates-0-2.md «Gate 2»): the company services in live order. */
export function Gate2Page({
  gate,
  projectId,
}: {
  gate: GateDefinition;
  projectId: string;
}) {
  const { t } = useTranslation();
  const query = useQuery(trafficReadinessQuery(projectId));
  const page = useRef<HTMLDivElement>(null);
  const hash = useLocation({ select: (location) => location.hash });
  useEffect(() => {
    if (hash === RSYA_GOAL_STEP_HASH && page.current)
      return revealRsyaGoalStep(page.current);
    if (hash.startsWith(COMPANY_PAGE_TRAFFIC_ANCHOR + '/')) {
      reveal({ id: COMPANY_PAGE_TRAFFIC_ANCHOR, parent: 'g2-group-yandex' });
      return;
    }
    if (/^(g2-|product-step-)[a-z0-9-]+$/.test(hash)) {
      const parent = /^g2-company-(webmaster|yandex)-?/.test(hash)
        ? 'g2-group-yandex'
        : undefined;
      reveal({ id: hash, parent });
    }
  }, [hash, projectId]);
  const data = query.data;
  const byId = (id: string) =>
    data?.services.find((s) => s.id === id && s.status !== 'not_needed');
  const google = ['company-ga4', 'company-gsc', 'company-google-ads']
    .map(byId)
    .filter((s): s is TrafficService => !!s);
  const vk = ['company-vk', 'company-vk-ads']
    .map(byId)
    .filter((s): s is TrafficService => !!s);
  const yandex = [
    'company-yandex-metrika',
    'company-yandex-business',
    'company-yandex-direct',
  ]
    .map(byId)
    .filter((s): s is TrafficService => !!s);

  return (
    <div ref={page} className='flex flex-col gap-10'>
      <header>
        <p className='text-sm font-medium text-ink-muted'>
          {t('gates.number', { n: gate.display_number })}
        </p>
        <h1 className='mt-1 text-2xl font-semibold'>{gate.title}</h1>
        <GateExports gate={gate} projectId={projectId} />
      </header>
      <section>
        <div className='mb-4'>
          <h2 className='text-lg font-semibold'>{t(`${k}.company`)}</h2>
          <p className='mt-1 text-sm text-ink-muted'>{t(`${k}.companyLead`)}</p>
          <p className='mt-3 text-sm font-medium'>{t(`${k}.foundation`)}</p>
        </div>
        {query.isPending && <Skeleton className='h-40' />}
        {query.isError && (
          <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
        )}
        {data && (
          <StepEditorProvider>
            <div className='flex flex-col gap-2'>
              <CompanySiteGroup projectId={projectId} data={data} />
              {(yandex.length > 0 ||
                data.webmaster.status !== 'not_needed') && (
                <YandexGroup
                  projectId={projectId}
                  data={data}
                  services={yandex}
                />
              )}
              {vk.length > 0 && (
                <VkGroup projectId={projectId} data={data} services={vk} />
              )}
              {['company-telegram-ads', 'company-meta-ads'].map((id) => {
                const s = byId(id);
                return (
                  s && (
                    <ServiceBlock
                      key={id}
                      projectId={projectId}
                      data={data}
                      service={s}
                    />
                  )
                );
              })}
              {google.length > 0 && (
                <GoogleGroup
                  projectId={projectId}
                  data={data}
                  services={google}
                />
              )}
              <RetiredCards projectId={projectId} />
            </div>
          </StepEditorProvider>
        )}
      </section>
      <section>
        <div className='mb-4'>
          <h2 className='text-lg font-semibold'>{t(`${k}.productScope`)}</h2>
          <p className='mt-1 text-sm text-ink-muted'>
            {t(`${k}.productScopeLead`)}
          </p>
        </div>
        <ProductPicker
          projectId={projectId}
          readiness={() => 'not_started'}
          suffix={() => ''}
        >
          {(selected) =>
            selected && (
              <div className='mt-2'>
                <ProductServices
                  key={selected.id}
                  projectId={projectId}
                  productId={selected.id}
                  name={selected.name}
                />
              </div>
            )
          }
        </ProductPicker>
      </section>
    </div>
  );
}

function CompanySiteGroup({
  projectId,
  data,
}: {
  projectId: string;
  data: TrafficReadiness;
}) {
  const { t } = useTranslation();
  const leads = data.services.find(
    (service) =>
      service.id === 'company-leads' && service.status !== 'not_needed',
  );
  const services = leads
    ? [data.domain, leads, data.legal]
    : [data.domain, data.legal];
  return (
    <RememberedDetails
      id='g2-group-company-site'
      scopeChildren={false}
      open
      className='rounded-xl border border-line bg-surface'
    >
      <ReadinessGroupSummary
        title={t(`${k}.companySite`)}
        services={services}
      />
      <div className='flex flex-col gap-2 border-t border-line px-3 py-3'>
        <DomainBlock
          projectId={projectId}
          domain={data.domain}
          title={t(`${k}.companyTitle`, { title: t(`${k}.domain.title`) })}
          pill={<Pill status={data.domain.status} />}
          related={data.related['company-domain']}
        />
        {leads && (
          <ServiceBlock projectId={projectId} data={data} service={leads} />
        )}
        <LegalBlock projectId={projectId} data={data} />
      </div>
    </RememberedDetails>
  );
}

/** The sub-groups of «Яндекс» in live order (legacy `G2Y_COMPANY_GROUPS`); «Поиск и карты» starts with
 * «Яндекс Вебмастер». */
const yandexGroups: [string, string[]][] = [
  ['metrika', ['company-yandex-metrika']],
  ['search', ['company-webmaster', 'company-yandex-business']],
  ['ads', ['company-yandex-direct']],
];

/** «Яндекс · Аналитика, поиск, карты и реклама» with «N из M разделов готово» over its four services. */
function YandexGroup({
  projectId,
  data,
  services,
}: {
  projectId: string;
  data: TrafficReadiness;
  services: TrafficService[];
}) {
  const { t } = useTranslation();
  return (
    <LazyDetails
      id='g2-group-yandex'
      storageKey={`${projectId}:traffic:yandex`}
      className='rounded-xl border border-line bg-surface'
      bodyClassName='flex flex-col gap-4 border-t border-line px-3 py-3'
      summary={
        <ReadinessGroupSummary
          title={t(`${k}.yandex.title`)}
          description={t(`${k}.yandex.lead`)}
          services={[...services, data.webmaster]}
        />
      }
    >
      {yandexGroups.map(([key, ids]) => {
        const items = services.filter((s) => ids.includes(s.id));
        const webmaster =
          ids.includes('company-webmaster') &&
          data.webmaster.status !== 'not_needed';
        return (
          (items.length > 0 || webmaster) && (
            <section key={key} className='flex flex-col gap-2'>
              <h4 className='px-2 text-sm font-semibold'>
                {t(`${k}.yandex.groups.${key}`)}
              </h4>
              {webmaster && (
                <WebmasterBlock
                  projectId={projectId}
                  service={data.webmaster}
                />
              )}
              {items.map((s) => (
                <ServiceBlock
                  key={s.id}
                  projectId={projectId}
                  data={data}
                  service={s}
                  readinessOnRight={
                    s.id === 'company-yandex-metrika' ||
                    s.id === 'company-yandex-direct'
                  }
                />
              ))}
              {items.some(
                (service) => service.id === 'company-yandex-direct',
              ) && (
                <LazyDetails
                  id={COMPANY_PAGE_TRAFFIC_ANCHOR}
                  className='rounded-lg border border-line'
                  bodyClassName='border-t border-line px-3 py-3'
                  summary={
                    <summary className='cursor-pointer px-3 py-2 text-sm font-medium'>
                      {t(`${k}.companyPageTraffic.title`)}
                    </summary>
                  }
                >
                  <CompanyPageTraffic projectId={projectId} />
                </LazyDetails>
              )}
            </section>
          )
        );
      })}
    </LazyDetails>
  );
}

/** «VK» (legacy `g2VkBlockHtml`): «Сообщество» and «Реклама», each a service of numbered sections. */
function VkGroup({
  projectId,
  data,
  services,
}: {
  projectId: string;
  data: TrafficReadiness;
  services: TrafficService[];
}) {
  const { t } = useTranslation();
  const g = vkGroup(services);
  return (
    <LazyDetails
      id='g2-group-vk'
      storageKey={`${projectId}:traffic:vk`}
      className='rounded-xl border border-line bg-surface'
      bodyClassName='flex flex-col gap-4 border-t border-line px-3 py-3'
      summary={
        <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-2 px-5 py-4'>
          <span className='flex flex-wrap items-center gap-2'>
            <span className='text-sm font-semibold'>{t(`${k}.vk.title`)}</span>
            <Pill status={g.status} />
          </span>
          <small className='text-xs text-ink-muted'>
            {t(`${k}.vk.steps`, { done: g.done, total: g.total })} ·{' '}
            {t(`${k}.vk.ready`, { done: g.ready, total: g.count })}
          </small>
        </summary>
      }
    >
      {services.map((s) => (
        <section key={s.id} className='flex flex-col gap-2'>
          <h4 className='px-2 text-sm font-semibold'>
            {t(`${k}.vk.groups.${s.id === 'company-vk' ? 'community' : 'ads'}`)}
          </h4>
          <ServiceBlock projectId={projectId} data={data} service={s} />
        </section>
      ))}
    </LazyDetails>
  );
}

function GoogleGroup({
  projectId,
  data,
  services,
}: {
  projectId: string;
  data: TrafficReadiness;
  services: TrafficService[];
}) {
  const { t } = useTranslation();
  const g = data.google;
  const summary = t(`${k}.google.ready`, {
    ready: g.ready,
    total: g.applicable,
  });
  return (
    <LazyDetails
      id='g2-group-google'
      storageKey={`${projectId}:traffic:google`}
      className='rounded-xl border border-line bg-surface'
      bodyClassName='flex flex-col gap-2 border-t border-line px-3 py-3'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-5 py-4'>
          <span className='flex items-center gap-2'>
            <span className='text-sm font-semibold'>Google</span>
            <Pill status={g.status} />
          </span>
          <small className='text-xs text-ink-muted'>{summary}</small>
        </summary>
      }
    >
      {services.map((s) => (
        <ServiceBlock
          key={s.id}
          projectId={projectId}
          data={data}
          service={s}
        />
      ))}
    </LazyDetails>
  );
}

function ServiceBlock({
  projectId,
  data,
  service,
  readinessOnRight = false,
}: {
  projectId: string;
  data: TrafficReadiness;
  service: TrafficService;
  readinessOnRight?: boolean;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const notNeeded = service.status === 'not_needed';
  const mark = useMutation({
    mutationFn: ({
      step,
      result,
    }: {
      step: string;
      result: TrafficStepResult | null;
    }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/traffic-readiness/services/{service_id}/steps/{step_id}',
          {
            params: {
              path: { id: projectId, service_id: service.id, step_id: step },
            },
            body: { result },
          },
        ),
      ),
    onSuccess: (next) =>
      qc.setQueryData(trafficReadinessQuery(projectId).queryKey, next),
  });
  const current = currentStep(service);
  const offsets = stepOffsets(service);
  const title = t(`${k}.companyTitle`, { title: service.title });
  // «Изменить» → the step editor; «Готово» back (legacy `g2StepHeaderButton`).
  const [editing, setEditing] = useState(false);
  const readiness = (
    <Pill
      status={service.status}
      label={notNeeded ? service.not_needed_reason : undefined}
    />
  );

  return (
    <RememberedDetails
      id={`g2-${service.id}`}
      className={`rounded-xl border border-line bg-surface ${notNeeded ? 'opacity-70' : ''}`}
    >
      <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4'>
        <span
          className={`flex min-w-0 flex-1 flex-col gap-1 ${readinessOnRight ? 'basis-40' : ''}`}
        >
          <span className='flex flex-wrap items-center gap-2'>
            <span className='text-sm font-medium'>{title}</span>
            {!readinessOnRight && readiness}
          </span>
          <ServiceProgressText
            service={service}
            notNeeded={notNeeded}
            data={data}
          />
          <progress
            className='h-1 w-48 max-w-full overflow-hidden rounded [&::-webkit-progress-bar]:bg-line [&::-webkit-progress-value]:bg-ink'
            value={
              service.count_sections ? service.sections_ready : service.done
            }
            max={
              service.count_sections
                ? service.sections_total || 1
                : service.total
            }
            aria-label={t(`${k}.progress`)}
          />
        </span>
        <span className='ml-auto flex max-w-full flex-wrap items-center justify-end gap-x-5 gap-y-2'>
          {service.service_url && (
            <a
              href={service.service_url}
              target='_blank'
              rel='noopener noreferrer'
              className='text-xs font-medium text-ink underline-offset-2 hover:underline'
            >
              {service.open_label || t(`${k}.openService`)}
            </a>
          )}
          {service.editable && (
            <button
              type='button'
              className='text-sm font-semibold hover:underline'
              onClick={(e) => {
                e.preventDefault();
                setEditing((x) => !x);
                const card = e.currentTarget.closest('details');
                if (card) card.open = true;
              }}
            >
              {t(`${k}.editor.${editing ? 'done' : 'edit'}`)}
            </button>
          )}
          {readinessOnRight && readiness}
        </span>
      </summary>
      <ServiceDetails
        service={service}
        mark={mark}
        editing={editing}
        projectId={projectId}
        data={data}
        notNeeded={notNeeded}
        offsets={offsets}
        current={current}
      />
    </RememberedDetails>
  );
}

function ServiceProgressText({
  service,
  notNeeded,
  data,
}: {
  service: TrafficService;
  notNeeded: boolean;
  data: TrafficReadiness;
}) {
  const { t } = useTranslation();
  return (
    <small className='text-xs text-ink-muted'>
      {service.count_sections ? (
        <>
          {t(`${k}.sectionsReady`, {
            done: service.sections_ready,
            total: service.sections_total,
          })}
          {service.sections_not_needed > 0 &&
            t(`${k}.sectionsNotNeeded`, {
              count: service.sections_not_needed,
            })}
        </>
      ) : (
        t(`${k}.${service.verified ? 'verifiedSteps' : 'steps'}`, {
          done: service.done,
          total: service.total,
        })
      )}
      {service.verified &&
        !notNeeded &&
        !data.crm &&
        ` · ${t(`${k}.crmMissing`)}`}
    </small>
  );
}

function ServiceDetails({
  service,
  mark,
  editing,
  projectId,
  data,
  notNeeded,
  offsets,
  current,
}: {
  service: TrafficService;
  mark: {
    isError: boolean;
    error: unknown;
    isPending: boolean;
    mutate: (input: { step: string; result: TrafficStepResult | null }) => void;
  };
  editing: boolean;
  projectId: string;
  data: TrafficReadiness;
  notNeeded: boolean;
  offsets: number[];
  current: string | null;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-col gap-4 border-t border-line px-5 py-4'>
      {service.notice && (
        <p className='text-xs text-ink-muted'>{service.notice}</p>
      )}
      {mark.isError && (
        <Alert>{errorMessage(mark.error, t('errors.generic'))}</Alert>
      )}
      {editing && (
        <StepEditor
          projectId={projectId}
          service={service}
          website={data.website}
          crm={data.crm}
        />
      )}
      {!editing &&
        service.sections.map((section, si) => (
          <section key={section.title || si} className='flex flex-col gap-2'>
            {!service.sectioned && section.title && (
              <h4 className='text-sm font-semibold'>{section.title}</h4>
            )}
            {service.sectioned && (
              <header
                id={sectionAnchor(service.id, si + 1)}
                className='flex flex-col gap-0.5'
              >
                <div className='flex flex-wrap items-center gap-2'>
                  <h4 className='text-sm font-semibold'>
                    {si + 1}. {section.title}
                  </h4>
                  <small className='text-xs text-ink-muted'>
                    {t(
                      `${k}.${section.steps.some((s) => s.needs_crm || s.ok_label) ? 'verifiedSectionSteps' : 'sectionSteps'}`,
                      { count: section.total, done: section.done },
                    )}
                  </small>
                  <Pill status={section.status} />
                </div>
                {section.purpose && (
                  <p className='text-xs text-ink-muted'>{section.purpose}</p>
                )}
              </header>
            )}
            {section.steps.some((s) => s.id === 'sync_admin') && (
              <VkCatalogFields
                projectId={projectId}
                values={data.vk}
                disabled={notNeeded}
              />
            )}
            {service.id === 'company-yandex-metrika' &&
              section.steps.some((s) => s.id === 's311') && (
                <MetrikaPrimaryGoal
                  projectId={projectId}
                  values={data.metrika}
                  disabled={notNeeded}
                />
              )}
            <ol className='flex flex-col gap-2'>
              {section.steps.map((step, i) => {
                const sub = section.subsections.find(
                  (x) => x.first_step === step.id,
                );
                return (
                  <Fragment key={step.id}>
                    {sub && (
                      <li className='mt-2'>
                        <h5 className='text-sm font-semibold'>{sub.title}</h5>
                      </li>
                    )}
                    <StepItem
                      service={service}
                      step={step}
                      number={stepNumber(
                        service.sectioned,
                        si,
                        service.sectioned ? i : (offsets[si] ?? 0) + i,
                        step.number,
                      )}
                      website={data.website}
                      crm={data.crm}
                      directPassport={data.direct_passport}
                      metrika={data.metrika}
                      webmaster={data.webmaster}
                      vk={data.vk}
                      projectId={projectId}
                      open={current === step.id}
                      disabled={notNeeded || mark.isPending}
                      onMark={(result) =>
                        mark.mutate({ step: step.id, result })
                      }
                    />
                  </Fragment>
                );
              })}
            </ol>
          </section>
        ))}
      {!editing && (
        <RelatedSettings
          projectId={projectId}
          rows={data.related[service.id]}
        />
      )}
    </div>
  );
}

const pressedStyles: Record<TrafficStepResult, string> = {
  done: 'border-status-ready/40 text-status-ready',
  review: 'border-status-work/40 text-status-work',
  failed: 'border-status-problem/40 text-status-problem',
  not_needed: 'border-line text-ink-faint',
};

function StepItem({
  service,
  step,
  number,
  website,
  crm,
  directPassport,
  metrika,
  webmaster,
  vk,
  projectId,
  open,
  disabled,
  onMark,
}: {
  service: TrafficService;
  step: TrafficServiceStep;
  number: string;
  website: string;
  crm: string;
  directPassport: TrafficReadiness['direct_passport'];
  metrika: MetrikaFields;
  webmaster: TrafficReadiness['webmaster'];
  vk: VkFields;
  projectId: string;
  open: boolean;
  disabled: boolean;
  onMark: (result: TrafficStepResult | null) => void;
}) {
  const { t } = useTranslation();
  // The Markdown guide loads once «Как сделать» has been opened.
  const [shown, setShown] = useState(false);
  const notNeeded = service.status === 'not_needed';
  const directStep =
    service.id === 'company-yandex-direct' &&
    (step.id === 's11' || step.id === 's12');
  const personalDirect = directStep && step.id === 's12';
  const passportDecides =
    directStep && (personalDirect || directPassport.cabinet === 'confirmed');
  // A saved mark counts as pressed even while the step waits for Gate 0 («Требует проверки»).
  const done = !notNeeded && step.result === 'done';
  const state = notNeeded ? 'not_needed' : step.state;
  const plain = !service.sectioned;
  const title = stepTitle(step);
  const description = step.title ? step.what : '';
  const fallback = [
    ['where', step.where],
    ['check', step.check],
    ['troubleshooting', step.troubleshooting],
    ['reconciliation', step.reconciliation],
  ].filter(([, text]) => text);

  return (
    <li
      id={stepAnchor(service.id, step.id)}
      className='rounded-lg border border-line px-4 py-3'
    >
      <div className='flex items-start gap-3'>
        {plain ? (
          <input
            type='checkbox'
            className='mt-1'
            checked={done}
            disabled={disabled}
            aria-label={t(`${k}.stepLabel`, { n: number, title })}
            onChange={(e) => onMark(e.target.checked ? 'done' : null)}
          />
        ) : null}
        <span className='w-8 shrink-0 text-xs font-semibold text-ink-muted'>
          {number}
        </span>
        <div className='flex min-w-0 flex-1 flex-col gap-1'>
          <div
            id={stepTitleAnchor(service.id, step.id)}
            className='flex flex-wrap items-center justify-between gap-2'
          >
            <span className='text-sm font-medium'>{title}</span>
            {!plain && <StepPill state={state} />}
          </div>
          {description && (
            <p className='text-sm text-ink-muted'>{description}</p>
          )}
          {directStep && !notNeeded && (
            <DirectPassportEvidence
              projectId={projectId}
              evidence={directPassport}
              personal={personalDirect}
            />
          )}
          <RememberedDetails
            preference={`instructions:${step.id}`}
            open={open}
            className='text-sm'
            onToggle={(e) => e.currentTarget.open && setShown(true)}
          >
            <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
              {t(`${k}.how`)}
            </summary>
            <TrafficStepGuide
              personalDirect={personalDirect}
              notNeeded={notNeeded}
              directPassport={directPassport}
              step={step}
              shown={shown}
              open={open}
              service={service}
              projectId={projectId}
              website={website}
              fallback={fallback}
            />
          </RememberedDetails>
          <StepPrerequisites
            step={step}
            crm={crm}
            notNeeded={notNeeded}
            service={service}
            projectId={projectId}
            website={website}
          />
          <TrafficStepInputs
            projectId={projectId}
            service={service}
            step={step}
            notNeeded={notNeeded}
            metrika={metrika}
            webmaster={webmaster}
            vk={vk}
          />
          <TrafficStepOutcome
            plain={plain}
            step={step}
            notNeeded={notNeeded}
            disabled={disabled}
            onMark={onMark}
          />
          <TrafficStepReview
            plain={plain}
            step={step}
            passportDecides={passportDecides}
            notNeeded={notNeeded}
            disabled={disabled}
            onMark={onMark}
            done={done}
          />
        </div>
      </div>
    </li>
  );
}

function TrafficStepReview({
  plain,
  step,
  passportDecides,
  notNeeded,
  disabled,
  onMark,
  done,
}: {
  plain: boolean;
  step: TrafficServiceStep;
  passportDecides: boolean;
  notNeeded: boolean;
  disabled: boolean;
  onMark: (result: TrafficStepResult | null) => void;
  done: boolean;
}) {
  const { t } = useTranslation();
  return (
    <>
      {!plain && step.review !== 'none' && !passportDecides && (
        <div className='flex flex-wrap gap-2'>
          {reviewButtons(step).map((r) => {
            const pressed = !notNeeded && step.result === r;
            return (
              <button
                key={r}
                type='button'
                aria-pressed={pressed}
                disabled={
                  disabled || (r === 'done' && !pressed && !step.can_pass)
                }
                onClick={() => onMark(pressed ? null : r)}
                className={`rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 ${
                  pressed ? pressedStyles[r] : 'border-line'
                }`}
              >
                {t(
                  `${k}.review.${r === 'done' && step.review === 'confirm' ? 'confirm' : r}`,
                )}
              </button>
            );
          })}
        </div>
      )}
      {!plain && step.hint && !notNeeded && (
        <p className='text-xs text-status-work'>{step.hint}</p>
      )}
      {!plain && !step.ok_label && step.review === 'none' && (
        <div>
          <button
            type='button'
            aria-pressed={done}
            disabled={disabled}
            onClick={() => onMark(done ? null : 'done')}
            className={`rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 ${
              done ? 'border-status-ready/40 text-status-ready' : 'border-line'
            }`}
          >
            {t(`${k}.done`)}
          </button>
        </div>
      )}
    </>
  );
}

function TrafficStepOutcome({
  plain,
  step,
  notNeeded,
  disabled,
  onMark,
}: {
  plain: boolean;
  step: TrafficServiceStep;
  notNeeded: boolean;
  disabled: boolean;
  onMark: (result: TrafficStepResult | null) => void;
}) {
  return (
    <>
      {!plain && step.ok_label && (
        <div className='flex flex-wrap gap-2'>
          {(['done', 'failed'] as const).map((r) => (
            <button
              key={r}
              type='button'
              aria-pressed={!notNeeded && step.result === r}
              disabled={disabled}
              onClick={() => onMark(step.result === r ? null : r)}
              className={`rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 ${
                !notNeeded && step.result === r
                  ? r === 'done'
                    ? 'border-status-ready/40 text-status-ready'
                    : 'border-status-problem/40 text-status-problem'
                  : 'border-line'
              }`}
            >
              {r === 'done' ? step.ok_label : step.fail_label}
            </button>
          ))}
        </div>
      )}
    </>
  );
}

function TrafficStepInputs({
  projectId,
  service,
  step,
  notNeeded,
  metrika,
  webmaster,
  vk,
}: {
  projectId: string;
  service: TrafficService;
  step: TrafficServiceStep;
  notNeeded: boolean;
  metrika: MetrikaFields;
  webmaster: TrafficReadiness['webmaster'];
  vk: VkFields;
}) {
  const { t } = useTranslation();
  const metrikaHtml = metrikaAuditFact(
    metrika.counter_id ?? '',
    webmaster.pages_current ? (webmaster.pages?.metrika_ids ?? null) : null,
  );
  return (
    <>
      <StepFieldInputs
        projectId={projectId}
        serviceId={service.id}
        step={step}
        disabled={notNeeded}
      />
      {step.field && (
        <MetrikaField
          projectId={projectId}
          field={step.field}
          values={metrika}
          disabled={notNeeded}
        />
      )}
      {service.id === 'company-yandex-metrika' &&
        step.id === 's332' &&
        !notNeeded && (
          <MetrikaPageGoals key={projectId} projectId={projectId} />
        )}
      {service.id === 'company-yandex-metrika' &&
        step.field === 'counter_check' &&
        webmaster.pages_current &&
        webmaster.pages && (
          <p className='text-xs text-ink-muted'>
            {t(`${k}.yandex.audit.metrikaHtmlLabel`)}{' '}
            {t(metrikaHtml.key, metrikaHtml.params)}
          </p>
        )}
      {step.vk_field && (
        <VkField
          projectId={projectId}
          field={step.vk_field}
          values={vk}
          disabled={notNeeded}
        />
      )}
    </>
  );
}

function StepPrerequisites({
  step,
  crm,
  notNeeded,
  service,
  projectId,
  website,
}: {
  step: TrafficServiceStep;
  crm: string;
  notNeeded: boolean;
  service: TrafficService;
  projectId: string;
  website: string;
}) {
  const { t } = useTranslation();
  return (
    <>
      {step.needs_crm && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.crmContext`)}{' '}
          <strong className='text-ink'>{crm || t(`${k}.crmNone`)}</strong>
        </p>
      )}
      {step.needs_crm && !crm && !notNeeded && (
        <p className='text-xs text-status-work'>
          {t(`${k}.crmHint`)}{' '}
          <GuideLink
            link={{
              label: t(`${k}.crmLink`),
              passport: false,
              gate0_marketing: true,
              gate0_platform: false,
              site_check: false,
            }}
            serviceId={service.id}
            projectId={projectId}
          />
        </p>
      )}
      {step.site_context && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.siteContext`)}{' '}
          {website ? (
            <a
              href={website}
              target='_blank'
              rel='noopener noreferrer'
              className='text-ink underline'
            >
              {website}
            </a>
          ) : (
            <strong className='text-ink'>{t(`${k}.noUrl`)}</strong>
          )}
        </p>
      )}
    </>
  );
}

function TrafficStepGuide({
  personalDirect,
  notNeeded,
  directPassport,
  step,
  shown,
  open,
  service,
  projectId,
  website,
  fallback,
}: {
  personalDirect: boolean;
  notNeeded: boolean;
  directPassport: TrafficReadiness['direct_passport'];
  step: TrafficServiceStep;
  shown: boolean;
  open: boolean;
  service: TrafficService;
  projectId: string;
  website: string;
  fallback: string[][];
}) {
  const { t } = useTranslation();
  return (
    <div className='mt-2 flex flex-col gap-2'>
      {personalDirect && !notNeeded ? (
        <DirectPersonalAccessGuide status={directPassport.personal} />
      ) : step.markdown ? (
        (shown || open) && (
          <MarkdownGuide
            serviceId={service.id}
            stepId={step.id}
            projectId={projectId}
            website={website}
          />
        )
      ) : step.guide.length > 0 ? (
        withListKeys(step.guide).map(({ item: part, key }) => (
          <p key={key} className='text-sm'>
            {part.text}{' '}
            {part.links.map((l) => (
              <GuideLink
                key={l.label}
                link={l}
                serviceId={service.id}
                projectId={projectId}
              />
            ))}
          </p>
        ))
      ) : (
        fallback.map(([key, text]) => (
          <div key={key}>
            <p className='text-xs font-medium text-ink-muted'>
              {t(`${k}.guide.${key}`)}
            </p>
            <p className='text-sm'>{text}</p>
          </div>
        ))
      )}
      {(step.source_url || step.links.length > 0) && (
        <p className='flex flex-wrap gap-x-3 gap-y-1'>
          {step.links.map((l) => (
            <GuideLink
              key={l.label}
              link={l}
              serviceId={service.id}
              projectId={projectId}
            />
          ))}
          {step.source_url && (
            <a
              href={step.source_url}
              target='_blank'
              rel='noopener noreferrer'
              className='text-xs underline underline-offset-2'
            >
              {t(`${k}.help`)}
            </a>
          )}
        </p>
      )}
    </div>
  );
}
