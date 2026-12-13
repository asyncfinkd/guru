import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import {
  type LegalJurisdiction,
  type LegalStep,
  type TrafficReadiness,
  type TrafficStepResult,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import {
  cardTitle,
  checkAnswer,
  jurisdictions,
  pageAction,
  pageResultKey,
  pendingLabel,
  testGate,
  toggleJurisdiction,
} from './legal-view';
import { RelatedSettings } from './related-settings';
import { trafficReadinessQuery } from './traffic-query';
import { GuideLink, Pill } from './traffic-ui';

const k = 'traffic.legal';
const btn = 'rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50';
const linkCls = 'text-xs font-medium underline underline-offset-2';
const at = (iso: string) => new Date(iso).toLocaleString('ru-RU');

/** How a step starts «Проверить страницы». */
type Run = {
  start: () => void;
  running: boolean;
  enabled: boolean;
  error: string;
};

/** «Страница в GURU: «<card>» в Gate 1» (legacy `g2LegalPageLink`): opens the card in the Gate 1 site audit. */
function Gate1CardLink({
  projectId,
  card,
}: {
  projectId: string;
  card: NonNullable<LegalStep['gate1_card']>;
}) {
  const { t } = useTranslation();
  return (
    <>
      {t(`${k}.inGuru`)}{' '}
      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId, gateSlug: 'analytics' }}
        hash={`site-audit-${card}`}
        className={linkCls}
      >
        {t(`${k}.inGate1`, {
          title: cardTitle(t(`analytics.siteAudit.cards.${card}`)),
        })}
      </Link>
    </>
  );
}

function Gate0Link({ projectId, label }: { projectId: string; label: string }) {
  return (
    <Link
      to='/projects/$projectId/gates/$gateSlug'
      params={{ projectId, gateSlug: 'starting-point' }}
      className={linkCls}
    >
      {label}
    </Link>
  );
}

/** «Юридическая защита · Компания» (docs/domain/01-gates-0-2.md «Юридическая защита»). */
export function LegalBlock({
  projectId,
  data,
}: {
  projectId: string;
  data: TrafficReadiness;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const legal = data.legal;
  const onSuccess = (next: TrafficReadiness) =>
    qc.setQueryData(trafficReadinessQuery(projectId).queryKey, next);
  const scope = useMutation({
    mutationFn: (list: LegalJurisdiction[]) =>
      unwrap(
        api.PUT('/api/projects/{id}/traffic-readiness/legal/scope', {
          params: { path: { id: projectId } },
          body: { jurisdictions: list },
        }),
      ),
    onSuccess,
  });
  const mark = useMutation({
    mutationFn: ({
      step,
      result,
    }: {
      step: string;
      result: TrafficStepResult | null;
    }) =>
      unwrap(
        api.PUT('/api/projects/{id}/traffic-readiness/legal/steps/{step_id}', {
          params: { path: { id: projectId, step_id: step } },
          body: { result },
        }),
      ),
    onSuccess,
  });
  const [chips, setChips] = useState<LegalJurisdiction[]>(legal.jurisdictions);
  const selectedJurisdictions = new Set(chips);
  useEffect(() => setChips(legal.jurisdictions), [legal.jurisdictions]);
  const check = useMutation({
    mutationFn: () =>
      unwrap(
        api.POST('/api/projects/{id}/traffic-readiness/legal/check', {
          params: { path: { id: projectId } },
        }),
      ),
    onSuccess,
  });
  const busy = scope.isPending || mark.isPending || check.isPending;
  const gate = testGate(legal.sections);
  const error = scope.error ?? mark.error;
  const run: Run = {
    start: () => check.mutate(),
    running: check.isPending,
    enabled: legal.can_check && !busy,
    error: check.error ? errorMessage(check.error, t('errors.generic')) : '',
  };
  const title = t('traffic.companyTitle', { title: t(`${k}.title`) });

  const onChip = (j: LegalJurisdiction) => {
    const next = toggleJurisdiction(chips, j);
    setChips(next);
    // A confirmed choice follows every change; until then «Подтвердить» saves it.
    if (legal.explicit && next.length > 0) scope.mutate(next);
  };

  return (
    <RememberedDetails
      id='g2-company-safety'
      className='rounded-xl border border-line bg-surface'
    >
      <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4'>
        <span className='flex min-w-0 flex-1 flex-col gap-1'>
          <span className='flex flex-wrap items-center gap-2'>
            <span className='text-sm font-medium'>{title}</span>
            <Pill status={legal.status} />
          </span>
          <small className='text-xs text-ink-muted'>
            {t(`${k}.verifiedSteps`, { done: legal.done, total: legal.total })}
            {legal.policy_missing && (
              <>
                {' · '}
                <Gate0Link
                  projectId={projectId}
                  label={t(`${k}.policyField`)}
                />
              </>
            )}
          </small>
          <progress
            className='h-1 w-48 overflow-hidden rounded [&::-webkit-progress-bar]:bg-line [&::-webkit-progress-value]:bg-ink'
            value={legal.done}
            max={legal.total || 1}
            aria-label={t('traffic.progress')}
          />
        </span>
        {legal.privacy_url ? (
          <a
            href={legal.privacy_url}
            target='_blank'
            rel='noopener noreferrer'
            className='text-xs font-medium text-ink underline-offset-2 hover:underline'
          >
            {t(`${k}.openPolicy`)}
          </a>
        ) : (
          <span className='text-xs text-ink-muted'>{t(`${k}.noPolicy`)}</span>
        )}
      </summary>
      <div className='flex flex-col gap-4 border-t border-line px-5 py-4'>
        {error && <Alert>{errorMessage(error, t('errors.generic'))}</Alert>}
        <LegalJurisdictions
          selectedJurisdictions={selectedJurisdictions}
          busy={busy}
          onChip={onChip}
          legal={legal}
          onConfirm={() => scope.mutate(chips)}
          projectId={projectId}
        />
        <AiReview projectId={projectId} data={data} />
        <RememberedDetails
          preference='legal-block:LegalBlock:2'
          open
          className='flex flex-col gap-4'
        >
          <summary className='cursor-pointer text-sm font-medium'>
            {t(`${k}.allItems`, { done: legal.done, total: legal.total })}
          </summary>
          <div className='mt-3 flex flex-col gap-4'>
            {legal.sections.map((section, si) => (
              <section key={section.title} className='flex flex-col gap-2'>
                <header className='flex flex-wrap items-center gap-2'>
                  <h4 className='text-sm font-semibold'>
                    {si + 1}. {section.title}
                  </h4>
                  <small className='text-xs text-ink-muted'>
                    {t(
                      `traffic.${section.verified ? 'verifiedSectionSteps' : 'sectionSteps'}`,
                      {
                        count: section.total,
                        done: section.done,
                      },
                    )}
                  </small>
                  <Pill status={section.status} />
                </header>
                <ol className='flex flex-col gap-2'>
                  {section.steps.map((step, i) => (
                    <LegalStepItem
                      key={step.id}
                      step={step}
                      number={`${si + 1}.${i + 1}`}
                      projectId={projectId}
                      data={data}
                      disabled={busy}
                      run={run}
                      gate={gate}
                      onMark={(result) =>
                        mark.mutate({ step: step.id, result })
                      }
                    />
                  ))}
                </ol>
              </section>
            ))}
          </div>
        </RememberedDetails>
        <RelatedSettings
          projectId={projectId}
          rows={data.related['company-safety']}
        />
      </div>
    </RememberedDetails>
  );
}

function LegalJurisdictions({
  selectedJurisdictions,
  busy,
  onChip,
  legal,
  onConfirm,
  projectId,
}: {
  selectedJurisdictions: Set<LegalJurisdiction>;
  busy: boolean;
  onChip: (j: LegalJurisdiction) => void;
  legal: TrafficReadiness['legal'];
  onConfirm: () => void;
  projectId: string;
}) {
  const { t } = useTranslation();
  return (
    <section className='flex flex-col gap-2 rounded-lg border border-line px-4 py-3'>
      <fieldset className='flex flex-wrap items-center gap-2'>
        <legend className='mb-1 text-sm font-semibold'>
          {t(`${k}.scope`)}
        </legend>
        {jurisdictions.map((j) => (
          <label
            key={j}
            title={t(`${k}.laws.${j}`)}
            className='flex items-center gap-1.5 rounded-full border border-line px-3 py-1 text-xs'
          >
            <input
              type='checkbox'
              checked={selectedJurisdictions.has(j)}
              disabled={busy}
              onChange={() => onChip(j)}
            />
            {t(`${k}.jurisdictions.${j}`)}
          </label>
        ))}
        {!legal.explicit && (
          <button
            type='button'
            className={`${btn} border-line`}
            disabled={busy || selectedJurisdictions.size === 0}
            onClick={onConfirm}
          >
            {t(`${k}.confirm`)}
          </button>
        )}
      </fieldset>
      <p className='text-sm'>
        {legal.explicit
          ? `${legal.jurisdictions.map((j) => t(`${k}.laws.${j}`)).join('; ')}.`
          : t(`${k}.defaultScope`)}
      </p>
      {legal.pending_question && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.clarify`)}{' '}
          <Gate0Link
            projectId={projectId}
            label={t(
              `startingPoint.platform.questions.${legal.pending_question}.label`,
            )}
          />
        </p>
      )}
      {legal.agreement_label && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.agreement`, {
            label: t(
              `startingPoint.platform.labels.${legal.agreement_label === 'unknown' ? 'unknown_rules' : legal.agreement_label}`,
            ),
          })}{' '}
          <Gate0Link projectId={projectId} label={t(`${k}.agreementLink`)} />
        </p>
      )}
      {legal.hidden.length > 0 && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.hidden`, { names: legal.hidden.join(', ') })}
        </p>
      )}
    </section>
  );
}

/**
 * «Проверка сайта и документов · ИИ» (legacy `g2LegalReportHtml`): the panel with its state line and «Что проверяет
 * ИИ». The AI review itself is not ported, so «ИИ» stays disabled.
 */
function AiReview({
  projectId,
  data,
}: {
  projectId: string;
  data: TrafficReadiness;
}) {
  const { t } = useTranslation();
  const legal = data.legal;
  const status = !legal.site_https
    ? t(`${k}.ai.noSite`)
    : legal.checked_at
      ? t(`${k}.ai.lastCheck`, {
          at: new Date(legal.checked_at).toLocaleString('ru-RU'),
        })
      : t(`${k}.ai.start`);
  const laws = legal.jurisdictions.map((j) => t(`${k}.laws.${j}`)).join('; ');
  const lines = [
    legal.ai_documents.length
      ? t(`${k}.ai.documents`, { docs: legal.ai_documents.join(', '), laws })
      : '',
    t(`${k}.ai.forms`),
    t(`${k}.ai.cookies`),
    t(`${k}.ai.services`),
    legal.ai_duties.length
      ? t(`${k}.ai.duties`, { duties: legal.ai_duties.join('; ') })
      : '',
  ].filter(Boolean);
  return (
    <section className='flex flex-col gap-2 rounded-lg border border-line px-4 py-3'>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <h5 className='text-sm font-semibold'>{t(`${k}.ai.title`)}</h5>
        <button
          type='button'
          className={`${btn} border-line`}
          aria-label={t(`${k}.ai.runLabel`)}
          disabled
        >
          {t(`${k}.ai.run`)}
        </button>
      </div>
      <p className='text-sm' role='status'>
        {status}
      </p>
      {!legal.site_https && (
        <div>
          <Link
            to='/projects/$projectId/passport'
            params={{ projectId }}
            className={`${btn} inline-block border-line`}
          >
            {t(`${k}.ai.openSite`)}
          </Link>
        </div>
      )}
      <RememberedDetails preference='legal-block:AiReview' className='text-sm'>
        <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
          {t(`${k}.ai.what`)}
        </summary>
        <ul className='mt-2 flex list-disc flex-col gap-1 pl-5'>
          {lines.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
        <p className='mt-2 text-xs text-ink-muted'>{t(`${k}.ai.note`)}</p>
      </RememberedDetails>
    </section>
  );
}

function LegalStepItem({
  step,
  number,
  projectId,
  data,
  disabled,
  run,
  gate,
  onMark,
}: {
  step: LegalStep;
  number: string;
  projectId: string;
  data: TrafficReadiness;
  disabled: boolean;
  run: Run;
  gate: ReturnType<typeof testGate>;
  onMark: (result: TrafficStepResult | null) => void;
}) {
  const { t } = useTranslation();
  const pending = pendingLabel(step);
  const done = step.result === 'done';
  const doneButton = (
    <button
      type='button'
      aria-pressed={done}
      disabled={disabled}
      onClick={() => onMark(done ? null : 'done')}
      className={`${btn} ${done ? 'border-status-ready/40 text-status-ready' : 'border-line'}`}
    >
      {t('traffic.done')}
    </button>
  );
  const resultKey = pageResultKey(step);
  const action = pageAction(step);
  const page = step.page;
  const foundRequirements = new Set(page?.found);
  const markerNames = (list: string[]) =>
    list.map((m) => t(`${k}.markers.${m}`)).join(', ');
  const runButton = (label: string) => (
    <button
      type='button'
      disabled={!run.enabled}
      onClick={run.start}
      className={`${btn} border-line`}
    >
      {run.running ? t(`${k}.running`) : label}
    </button>
  );

  return (
    <li
      id={`g2-company-safety-${step.id}`}
      className='rounded-lg border border-line px-4 py-3'
    >
      <div className='flex items-start gap-3'>
        <span className='w-8 shrink-0 text-xs font-semibold text-ink-muted'>
          {number}
        </span>
        <div className='flex min-w-0 flex-1 flex-col gap-2'>
          <div className='flex flex-wrap items-center justify-between gap-2'>
            <span className='text-sm font-medium'>{step.title}</span>
            {step.state === 'needs_check' ? (
              <span className='shrink-0 rounded-full border border-status-work/40 px-2 py-0.5 text-xs font-medium text-status-work'>
                {t('traffic.needsCheck')}
              </span>
            ) : step.state === 'review' ||
              step.state === 'not_needed' ? null : (
              <Pill
                status={step.state}
                label={pending ? t(`${k}.${pending}`) : undefined}
              />
            )}
          </div>
          {step.what && <p className='text-sm text-ink-muted'>{step.what}</p>}
          <LegalStepGuide step={step} projectId={projectId} />

          <LegalStepChecklist
            step={step}
            data={data}
            doneButton={doneButton}
            projectId={projectId}
            done={done}
            disabled={disabled}
            gate={gate}
            onMark={onMark}
          />
          <LegalPageCheck
            step={step}
            projectId={projectId}
            resultKey={resultKey}
            markerNames={markerNames}
            action={action}
            runButton={runButton}
            run={run}
          />

          {step.requirements.length > 0 && (
            <LegalRequirements
              step={step}
              page={page}
              foundRequirements={foundRequirements}
              runButton={runButton}
              disabled={disabled}
              onMark={onMark}
            />
          )}
        </div>
      </div>
    </li>
  );
}

function LegalPageCheck({
  step,
  projectId,
  resultKey,
  markerNames,
  action,
  runButton,
  run,
}: {
  step: LegalStep;
  projectId: string;
  resultKey: ReturnType<typeof pageResultKey>;
  markerNames: (list: string[]) => string;
  action: ReturnType<typeof pageAction>;
  runButton: (label: string) => import('react').JSX.Element;
  run: Run;
}) {
  const { t } = useTranslation();
  return (
    <>
      {step.kind === 'page' && step.page && (
        <>
          <p className='text-xs text-ink-muted'>
            {step.gate1_card && (
              <>
                <Gate1CardLink projectId={projectId} card={step.gate1_card} />
                {' · '}
              </>
            )}
            {t(`${k}.address`)}{' '}
            <Gate0Link
              projectId={projectId}
              label={t(`${k}.urlField`, { name: step.page.name })}
            />
          </p>
          {resultKey && (
            <p className='text-sm'>
              {t(`${k}.states.${resultKey}`, {
                name: step.page.name,
                count: step.page.markers.length,
                code: step.page.check?.code ?? '',
                found: step.page.found.length,
                total: step.page.markers.length,
                missing: markerNames(step.page.missing),
              })}
            </p>
          )}
          {action === 'run' && (
            <div>{runButton(t(`${k}.actions.${step.page.state}`))}</div>
          )}
          {action === 'run' && run.error && (
            <p role='alert' className='text-xs text-status-problem'>
              {run.error}
            </p>
          )}
          {action === 'gate0' && (
            <div>
              <Gate0Link
                projectId={projectId}
                label={t(`${k}.actions.${step.page.state}`)}
              />
            </div>
          )}
          {action === 'open' && (
            <div>
              <a
                href={step.page.url}
                target='_blank'
                rel='noopener noreferrer'
                className={linkCls}
              >
                {t(`${k}.actions.${step.page.state}`)} ↗
              </a>
            </div>
          )}
        </>
      )}
      {step.kind === 'cookie' && step.gate1_card && (
        <p className='text-xs text-ink-muted'>
          <Gate1CardLink projectId={projectId} card={step.gate1_card} />
        </p>
      )}
      {step.kind === 'cookie' && <p className='text-sm'>{t(`${k}.cookie`)}</p>}
    </>
  );
}

function LegalStepChecklist({
  step,
  data,
  doneButton,
  projectId,
  done,
  disabled,
  gate,
  onMark,
}: {
  step: LegalStep;
  data: TrafficReadiness;
  doneButton: import('react').JSX.Element;
  projectId: string;
  done: boolean;
  disabled: boolean;
  gate: ReturnType<typeof testGate>;
  onMark: (result: TrafficStepResult | null) => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      {step.kind === 'scope' && (
        <p className='text-xs text-ink-muted'>{t(`${k}.scopeNote`)}</p>
      )}
      {step.kind === 'https' && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.httpsContext`)}{' '}
          <strong className='text-ink'>
            {t(`${k}.${step.state === 'ready' ? 'httpsDone' : 'httpsNotDone'}`)}
          </strong>
        </p>
      )}
      {step.kind === 'policy' && (
        <>
          <p className='text-xs text-ink-muted'>
            {t(`${k}.policyContext`)}{' '}
            {data.legal.privacy_url ? (
              <a
                href={data.legal.privacy_url}
                target='_blank'
                rel='noopener noreferrer'
                className='text-ink underline'
              >
                {data.legal.privacy_url}
              </a>
            ) : (
              <strong className='text-ink'>{t(`${k}.noPolicy`)}</strong>
            )}
          </p>
          <div>{doneButton}</div>
          {!data.legal.privacy_url && (
            <p className='text-xs text-status-work'>
              {t(`${k}.policyHint`)}{' '}
              <Gate0Link projectId={projectId} label={t(`${k}.policyField`)} />
            </p>
          )}
        </>
      )}
      {(step.kind === 'check' || step.kind === 'manual') && (
        <>
          {step.kind === 'manual' && (
            <p className='text-sm'>
              {t(`${k}.${done ? 'manualDone' : 'manualPending'}`)}
            </p>
          )}
          {step.kind === 'manual' && !done && step.action && (
            <div>
              <GuideLink
                link={step.action}
                serviceId='company-safety'
                projectId={projectId}
              />
            </div>
          )}
          <div>{doneButton}</div>
        </>
      )}
      {step.kind === 'result' && (
        <LegalResultReview
          data={data}
          step={step}
          disabled={disabled}
          gate={gate}
          onMark={onMark}
        />
      )}
    </>
  );
}

function LegalStepGuide({
  step,
  projectId,
}: {
  step: LegalStep;
  projectId: string;
}) {
  const { t } = useTranslation();
  return (
    <RememberedDetails
      preference='legal-block:LegalStepGuide'
      className='text-sm'
    >
      <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
        {t('traffic.how')}
      </summary>
      <ol className='mt-2 flex list-decimal flex-col gap-1 pl-5'>
        {withListKeys(step.guide).map(({ item: part, key }) => (
          <li key={key}>
            {part.text}{' '}
            {part.links.map((l) => (
              <GuideLink
                key={l.label}
                link={l}
                serviceId='company-safety'
                projectId={projectId}
              />
            ))}
          </li>
        ))}
      </ol>
      {step.source_url && (
        <a
          href={step.source_url}
          target='_blank'
          rel='noopener noreferrer'
          className='mt-1 inline-block text-xs underline'
        >
          {t('traffic.help')}
        </a>
      )}
    </RememberedDetails>
  );
}

function LegalResultReview({
  data,
  step,
  disabled,
  gate,
  onMark,
}: {
  data: TrafficReadiness;
  step: LegalStep;
  disabled: boolean;
  gate: ReturnType<typeof testGate>;
  onMark: (result: TrafficStepResult | null) => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      <p className='text-xs text-ink-muted'>
        {t('traffic.siteContext')}{' '}
        {data.website ? (
          <a
            href={data.website}
            target='_blank'
            rel='noopener noreferrer'
            className='text-ink underline'
          >
            {data.website}
          </a>
        ) : (
          <strong className='text-ink'>{t('traffic.noUrl')}</strong>
        )}
      </p>
      <div className='flex flex-wrap gap-2'>
        {(['done', 'failed'] as const).map((r) => (
          <button
            key={r}
            type='button'
            aria-pressed={step.result === r}
            disabled={
              disabled ||
              (r === 'done' && step.result !== 'done' && !gate.canConfirm)
            }
            onClick={() => onMark(step.result === r ? null : r)}
            className={`${btn} ${
              step.result === r
                ? r === 'done'
                  ? 'border-status-ready/40 text-status-ready'
                  : 'border-status-problem/40 text-status-problem'
                : 'border-line'
            }`}
          >
            {t(`${k}.${r === 'done' ? 'works' : 'broken'}`)}
          </button>
        ))}
      </div>
      {gate.blocker && step.result !== 'done' && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.testHint`, {
            n: gate.blocker.number,
            title: gate.blocker.title,
            status: t(`${k}.blocker.${gate.blocker.label}`),
          })}{' '}
          <button
            type='button'
            className='underline underline-offset-2'
            onClick={() => {
              const el = document.getElementById(
                `g2-company-safety-${gate.blocker?.id}`,
              );
              el?.scrollIntoView({
                behavior: 'smooth',
                block: 'center',
              });
            }}
          >
            {t(`${k}.openStep`, { n: gate.blocker.number })}
          </button>
        </p>
      )}
      {!step.result && (
        <p className='text-xs text-ink-muted'>{t(`${k}.testPending`)}</p>
      )}
    </>
  );
}

function LegalRequirements({
  step,
  page,
  foundRequirements,
  runButton,
  disabled,
  onMark,
}: {
  step: LegalStep;
  page: LegalStep['page'];
  foundRequirements: ReadonlySet<
    NonNullable<LegalStep['page']>['found'][number]
  >;
  runButton: (label: string) => import('react').JSX.Element;
  disabled: boolean;
  onMark: (result: TrafficStepResult | null) => void;
}) {
  const { t } = useTranslation();
  return (
    <RememberedDetails
      preference='legal-block:LegalRequirements'
      className='text-sm'
    >
      <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
        {t(`${k}.details`)}
      </summary>
      <div className='mt-2 flex flex-col gap-2'>
        <h6 className='text-xs font-semibold'>{t(`${k}.requirements`)}</h6>
        <ul className='flex list-disc flex-col gap-1 pl-5'>
          {withListKeys(step.requirements).map(({ item: r, key }) => (
            <li key={key}>
              <strong>{t(`${k}.jurisdictions.${r.jurisdiction}`)}.</strong>{' '}
              {r.law}{' '}
              {r.source && (
                <a
                  href={r.source}
                  target='_blank'
                  rel='noopener noreferrer'
                  className={linkCls}
                >
                  {t(`${k}.source`)}
                </a>
              )}
            </li>
          ))}
        </ul>
        {step.kind === 'page' && step.page && (
          <>
            <h6 className='text-xs font-semibold'>{t(`${k}.pageCheck`)}</h6>
            <p>
              {t(`${k}.pageCheckLine`, {
                url: step.page.url || t(`${k}.noAddress`),
                checked: step.page.check
                  ? at(step.page.check.checked_at)
                  : t(`${k}.checkNever`),
                answer: t(`${k}.answer.${checkAnswer(step.page)}`, {
                  code: step.page.check?.code ?? '',
                }),
              })}
            </p>
            {step.page.markers.length > 0 && (
              <ul className='flex flex-col gap-0.5'>
                {step.page.markers.map((m) => (
                  <li key={m} data-found={page && foundRequirements.has(m)}>
                    {foundRequirements.has(m) ? '✓' : '—'}{' '}
                    {t(`${k}.markers.${m}`)}
                  </li>
                ))}
              </ul>
            )}
            <p className='text-xs text-ink-muted'>{t(`${k}.markerNote`)}</p>
            {step.page.url && step.page.same_host && (
              <div>{runButton(t(`${k}.rerun`))}</div>
            )}
            {step.page.can_confirm && (
              <div>
                <button
                  type='button'
                  disabled={disabled}
                  onClick={() => onMark(step.page?.manual ? null : 'done')}
                  className={`${btn} border-line`}
                >
                  {t(
                    `${k}.${step.page.manual ? 'unconfirm' : step.page.service_contract ? 'confirmContract' : 'confirmManual'}`,
                  )}
                </button>
              </div>
            )}
          </>
        )}
        {step.kind === 'manual' && step.check && (
          <>
            <h6 className='text-xs font-semibold'>{t(`${k}.whatToCheck`)}</h6>
            <p>{step.check}</p>
          </>
        )}
      </div>
    </RememberedDetails>
  );
}
