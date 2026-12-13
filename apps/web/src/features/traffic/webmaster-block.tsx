import {
  type TrafficReadiness,
  type TrafficStepResult,
  type WebmasterPage,
  type WebmasterPageObservation,
  type WebmasterPageResult,
  type WebmasterService,
  type WebmasterStep,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { trafficReadinessQuery } from './traffic-query';
import { Pill } from './traffic-ui';
import { CompanyWebmasterRecrawl } from './webmaster-company-recrawl';
import {
  type Fact,
  METRIKA_CRAWL_HELP,
  WEBMASTER_URL,
  connectionView,
  issueFact,
  webmasterHistory,
  webmasterMarker,
  webmasterSettingUrl,
  webmasterStateKey,
  webmasterStepView,
} from './webmaster-view';

const k = 'traffic.webmaster';
const a = 'traffic.yandex.audit';
const API_ACCESS = new Set([
  'authorization_required',
  'authorization_revoked',
  'host_not_found',
  'host_not_verified',
  'permission_missing',
  'rate_limit',
]);
const btn =
  'rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50';
const link = 'text-xs font-medium underline underline-offset-2';

function revealWebmasterStep(stepId: string) {
  const block = document.getElementById('g2-company-webmaster');
  if (block instanceof HTMLDetailsElement) block.open = true;
  const row = document.getElementById(`g2-company-webmaster-${stepId}`);
  const section = row?.closest('details');
  if (section instanceof HTMLDetailsElement && section !== block)
    section.open = true;
  if (!row) return;
  row.scrollIntoView({ block: 'start' });
  row.setAttribute('tabindex', '-1');
  row.focus({ preventScroll: true });
}

/** «Проверить Вебмастер» / «Проверить Яндекс» (`audit`: the Webmaster API and the crawl) and «Проверить» of 2.1 /
 * 2.2 / 3.4 (`pages`: the crawl only); both answer the whole Gate 2 company state. */
function useWebmasterRun(projectId: string, kind: 'audit' | 'pages') {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: () =>
      unwrap(
        kind === 'audit'
          ? api.POST('/api/projects/{id}/traffic-readiness/webmaster/audit', {
              params: { path: { id: projectId } },
            })
          : api.POST('/api/projects/{id}/traffic-readiness/webmaster/pages', {
              params: { path: { id: projectId } },
            }),
      ),
    onSuccess: (next: TrafficReadiness) =>
      qc.setQueryData(trafficReadinessQuery(projectId).queryKey, next),
  });
}

const factText = (
  t: (key: string, o?: Record<string, unknown>) => string,
  f: Fact,
) => t(f.key, f.params);

/**
 * «Яндекс Вебмастер · Компания» (docs/domain/01-gates-0-2.md; legacy `gate2-webmaster-unified.js`): three sections.
 * 1.1 / 1.2 come from the Webmaster API read of the passport grant, else from the user's observation in the
 * service; 2.1, 2.2, 3.4 from the public crawl of the site («Проверить»).
 */
export function WebmasterBlock({
  projectId,
  service,
}: {
  projectId: string;
  service: WebmasterService;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const notNeeded = service.status === 'not_needed';
  const audit = useWebmasterRun(projectId, 'audit');
  const pages = useWebmasterRun(projectId, 'pages');
  const conn = connectionView(service.connection);
  const running = audit.isPending || pages.isPending;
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
          '/api/projects/{id}/traffic-readiness/webmaster/steps/{step_id}',
          {
            params: { path: { id: projectId, step_id: step } },
            body: { result },
          },
        ),
      ),
    onSuccess: (next) =>
      qc.setQueryData(trafficReadinessQuery(projectId).queryKey, next),
  });

  return (
    <RememberedDetails
      id='g2-company-webmaster'
      className={`rounded-xl border border-line bg-surface ${notNeeded ? 'opacity-70' : ''}`}
    >
      <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4'>
        <span className='flex min-w-0 flex-1 flex-col gap-1'>
          <span className='flex flex-wrap items-center gap-2'>
            <span className='text-sm font-medium'>{t(`${k}.title`)}</span>
            <Pill status={service.status} />
          </span>
          <small className='text-xs text-ink-muted'>
            {t(`${k}.steps`, { done: service.done, total: service.total })}
          </small>
          <progress
            className='h-1 w-48 overflow-hidden rounded [&::-webkit-progress-bar]:bg-line [&::-webkit-progress-value]:bg-ink'
            value={service.done}
            max={service.total}
            aria-label={t('traffic.progress')}
          />
        </span>
        <span className='flex flex-wrap items-center gap-3'>
          <small className='text-xs text-ink-muted' aria-live='polite'>
            {t(conn.label)}
          </small>
          {!conn.connected && (
            <Link
              to='/projects/$projectId/passport'
              params={{ projectId }}
              className={btn}
            >
              {t(`${k}.connection.connect`)}
            </Link>
          )}
        </span>
      </summary>
      <div className='flex flex-col gap-4 border-t border-line px-5 py-4'>
        <Connection
          projectId={projectId}
          service={service}
          busy={running}
          auditing={audit.isPending}
          onAudit={() => audit.mutate()}
        />
        {Object.entries({ mark, audit, pages }).map(
          ([action, m]) =>
            m.isError && (
              <Alert key={action}>
                {errorMessage(m.error, t('errors.generic'))}
              </Alert>
            ),
        )}
        {service.sections.map((section) => (
          <RememberedDetails
            preference={`webmaster-section:${section.number}`}
            key={section.number}
            open={section.number === '1'}
            className='rounded-lg border border-line'
          >
            <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-2 px-4 py-3'>
              <h4 className='text-sm font-semibold'>
                {section.number}. {t(`${k}.sections.${section.number}`)}
              </h4>
              <span className='flex items-center gap-2'>
                <small className='text-xs text-ink-muted'>
                  {t('traffic.sectionSteps', {
                    count: section.total,
                    done: section.done,
                  })}
                </small>
                <Pill status={section.status} />
              </span>
            </summary>
            <ol className='flex flex-col gap-2 border-t border-line px-4 py-3'>
              {section.steps.map((step) => (
                <StepItem
                  key={step.id}
                  projectId={projectId}
                  service={service}
                  step={step}
                  busy={mark.isPending}
                  checking={running}
                  onCheck={() => pages.mutate()}
                  onMark={(result) => mark.mutate({ step: step.id, result })}
                />
              ))}
            </ol>
          </RememberedDetails>
        ))}
        {!notNeeded && (
          <div>
            <Link
              to='/projects/$projectId/gates/$gateSlug'
              params={{ projectId, gateSlug: 'evaluation' }}
              className='inline-block rounded-lg border border-line px-3 py-1.5 text-sm'
            >
              {t(`${k}.monitoring`)}
            </Link>
          </div>
        )}
      </div>
    </RememberedDetails>
  );
}

/** «Подключение Яндекс Вебмастера» (legacy `g2wmOauthPanelHtml`): the passport grant, «Проверить Вебмастер» and
 * «Проверить подключение»; connecting and disconnecting live in the Паспорт проекта (a shared account). */
function ConnectionSummary({
  connection,
}: {
  connection: WebmasterService['connection'];
}) {
  const { t } = useTranslation();
  const c = `${k}.connection`;
  const v = connectionView(connection);
  return (
    <dl className='grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-xs'>
      <dt className='text-ink-muted'>{t(`${c}.yandexId`)}</dt>
      <dd>{t(v.auth)}</dd>
      <dt className='text-ink-muted'>{t(`${c}.siteData`)}</dt>
      <dd>{t(v.site)}</dd>
      {connection.resource && (
        <>
          <dt className='text-ink-muted'>{t(`${c}.siteLabel`)}</dt>
          <dd>{connection.resource.site}</dd>
        </>
      )}
    </dl>
  );
}

function Connection({
  projectId,
  service,
  busy,
  auditing,
  onAudit,
}: {
  projectId: string;
  service: WebmasterService;
  busy: boolean;
  auditing: boolean;
  onAudit: () => void;
}) {
  const { t, i18n } = useTranslation();
  const qc = useQueryClient();
  const c = `${k}.connection`;
  const v = connectionView(service.connection);
  const check = useMutation({
    mutationFn: () =>
      unwrap(
        api.POST('/api/projects/{id}/yandex/{source}/check', {
          params: { path: { id: projectId, source: 'webmaster' } },
        }),
      ),
    onSettled: () =>
      Promise.all([
        qc.invalidateQueries({
          queryKey: trafficReadinessQuery(projectId).queryKey,
        }),
        qc.invalidateQueries({ queryKey: ['project', projectId, 'yandex'] }),
      ]),
  });
  const notNeeded = service.status === 'not_needed';
  const next = service.sections
    .flatMap((section) => section.steps)
    .find((step) => step.state !== 'ready' && step.state !== 'not_needed');
  const checkedAt = service.connection.checked_at
    ? new Date(service.connection.checked_at).toLocaleString(i18n.language)
    : '';
  return (
    <section
      className='flex flex-col gap-2 rounded-lg border border-line px-4 py-3'
      aria-labelledby='g2wm-oauth-title'
    >
      <header className='flex flex-wrap items-start justify-between gap-2'>
        <div>
          <h4 id='g2wm-oauth-title' className='text-sm font-semibold'>
            {t(`${c}.title`)}
          </h4>
          <p className='text-xs text-ink-muted' role='status'>
            {t(v.label)}
          </p>
        </div>
        <button
          type='button'
          disabled={busy || !service.site_target || notNeeded}
          className={`${btn} border-ink bg-ink text-surface`}
          onClick={onAudit}
        >
          {auditing ? t(`${c}.auditing`) : t(`${c}.audit`)}
        </button>
      </header>
      {!notNeeded && next && (
        <button
          type='button'
          className={`${btn} self-start`}
          onClick={() => revealWebmasterStep(next.id)}
        >
          {t(`${a}.open`, {
            number: next.number,
            title: t(`${k}.step.${next.id}.title`),
          })}
        </button>
      )}
      <ConnectionSummary connection={service.connection} />
      {check.isSuccess && checkedAt && (
        <p className='text-xs'>
          <strong>{t(`${c}.outcome`)}</strong> {t(v.label)}
          <br />
          {t(`${c}.source`, { source: 'Яндекс Вебмастер API', at: checkedAt })}
        </p>
      )}
      <div className='flex flex-wrap items-center gap-x-2 text-xs'>
        {service.api && (
          <span>
            {t(`${a}.api`, {
              at: new Date(service.api.checked_at).toLocaleString(
                i18n.language,
              ),
            })}
          </span>
        )}
        <a
          href={WEBMASTER_URL}
          target='_blank'
          rel='noopener noreferrer'
          className={link}
        >
          {t(`${a}.openService`)}
        </a>
      </div>
      {service.api?.error && (
        <p className='text-xs text-status-work'>
          {t(
            `${a}.access.${API_ACCESS.has(service.api.error) ? service.api.error : 'fallback'}`,
          )}
        </p>
      )}
      {check.isError && (
        <Alert>{errorMessage(check.error, t('errors.generic'))}</Alert>
      )}
      <div className='flex flex-wrap gap-2'>
        <Link
          to='/projects/$projectId/passport'
          params={{ projectId }}
          className={btn}
        >
          {t(`${c}.passport`)}
        </Link>
        <button
          type='button'
          disabled={
            check.isPending ||
            !service.site_target ||
            service.connection.state === 'not_connected'
          }
          className={btn}
          onClick={() => check.mutate()}
        >
          {t(`${c}.check`)}
        </button>
      </div>
    </section>
  );
}

export function StepItem({
  projectId,
  service,
  step,
  busy,
  checking,
  onCheck,
  onMark,
}: {
  projectId: string;
  service: WebmasterService;
  step: WebmasterStep;
  busy: boolean;
  checking: boolean;
  onCheck: () => void;
  onMark: (result: TrafficStepResult | null) => void;
}) {
  const { t } = useTranslation();
  const view = webmasterStepView(step, service);
  const notNeeded = step.state === 'not_needed';
  const s = `${k}.step.${step.id}`;
  const pages = step.id === 's21';
  const canCheck = !notNeeded && service.site_target && !checking;
  const checkButton = (
    <button
      type='button'
      disabled={!canCheck}
      className={btn}
      onClick={onCheck}
    >
      {checking
        ? t(`${k}.checking`)
        : service.pages
          ? t(`${k}.recheck`)
          : t(`${k}.check`)}
    </button>
  );

  return (
    <li
      id={`g2-company-webmaster-${step.id}`}
      className='rounded-lg border border-line px-4 py-3'
    >
      <div className='flex items-start gap-3'>
        <span className='w-8 shrink-0 text-xs font-semibold text-ink-muted'>
          {step.number}
        </span>
        <span className='w-3 shrink-0 text-xs font-semibold' aria-hidden='true'>
          {webmasterMarker(step.state)}
        </span>
        <div className='flex min-w-0 flex-1 flex-col gap-2'>
          <div className='flex flex-wrap items-center justify-between gap-2'>
            <span className='text-sm font-medium'>{t(`${s}.title`)}</span>
            <span className='shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium'>
              {t(webmasterStateKey(step.state))}
            </span>
          </div>
          <p className='text-sm text-ink-muted'>{t(`${s}.what`)}</p>
          <WebmasterStepInstructions
            pages={pages}
            view={view}
            step={step}
            s={s}
          />
          <p className='text-sm'>
            <strong>{t(`${k}.current`, { label: t(view.labelKey) })}</strong>
          </p>
          {pages ? (
            <PageReport service={service} checkButton={checkButton} />
          ) : (
            <p className='text-sm'>
              {t(`${k}.result`, {
                text: view.facts.map((f) => factText(t, f)).join(''),
              })}
            </p>
          )}
          {!pages && view.primary && (
            <p className='text-sm'>
              {view.primary.url}: {factText(t, view.primary.fact)}
            </p>
          )}
          {!notNeeded && !pages && (
            <WebmasterStepActions
              view={view}
              step={step}
              checkButton={checkButton}
              s={s}
              busy={busy}
              onMark={onMark}
            />
          )}
          {pages && (
            <SuccessList
              pages={service.pages_current ? (service.pages?.pages ?? []) : []}
            />
          )}
          {step.id === 's34' && !notNeeded && (
            <CompanyWebmasterRecrawl
              key={`${projectId}:${service.connection.account?.id}:${service.connection.resource?.id}`}
              projectId={projectId}
              service={service}
              busy={checking}
            />
          )}
          <Details
            projectId={projectId}
            service={service}
            step={step}
            pages={service.unpublished}
          />
        </div>
      </div>
    </li>
  );
}

function WebmasterStepActions({
  view,
  step,
  checkButton,
  s,
  busy,
  onMark,
}: {
  view: import('./webmaster-view').WebmasterStepView;
  step: WebmasterStep;
  checkButton: import('react').JSX.Element;
  s: string;
  busy: boolean;
  onMark: (result: TrafficStepResult | null) => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      {view.action && <p className='text-sm'>{t(view.nextKey)}</p>}
      <div className='flex flex-wrap items-center gap-2'>
        {!step.manual && checkButton}
        {step.manual && (
          <a
            href={WEBMASTER_URL}
            target='_blank'
            rel='noopener noreferrer'
            className={link}
          >
            {t(`${k}.openWebmaster`)}
          </a>
        )}
      </div>
      {view.confirm && (
        <div className='flex flex-col items-start gap-2'>
          <p className='text-xs text-ink-muted'>
            {t(`${k}.criterion`, { text: t(`${s}.criterion`) })}
          </p>
          <button
            type='button'
            disabled={busy}
            className={btn}
            onClick={() => onMark('done')}
          >
            {t(`${k}.confirm`)}
          </button>
        </div>
      )}
      {view.reset && (
        <div>
          <button
            type='button'
            disabled={busy || step.state !== 'ready'}
            className={btn}
            onClick={() => onMark(null)}
          >
            {t(`${k}.reset`)}
          </button>
        </div>
      )}
      {step.manual && (
        <RememberedDetails
          preference={`webmaster-action:${step.id}`}
          className='text-sm'
        >
          <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
            {t(`${k}.observation.title`)}
          </summary>
          <p className='mt-2 text-xs text-ink-muted'>
            {t(`${k}.observation.lead`)}
          </p>
          <div className='mt-2 flex flex-wrap gap-2'>
            {(['failed', 'review'] as const).map((r) => (
              <button
                key={r}
                type='button'
                aria-pressed={step.result === r}
                disabled={busy}
                className={btn}
                onClick={() => onMark(r)}
              >
                {t(`${k}.observation.${r === 'failed' ? 'failed' : 'pending'}`)}
              </button>
            ))}
          </div>
        </RememberedDetails>
      )}
    </>
  );
}

function WebmasterStepInstructions({
  pages,
  view,
  step,
  s,
}: {
  pages: boolean;
  view: import('./webmaster-view').WebmasterStepView;
  step: WebmasterStep;
  s: string;
}) {
  const { t } = useTranslation();
  return (
    <RememberedDetails
      preference={`webmaster-instructions:${step.id}`}
      className='text-sm'
    >
      <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
        {t('traffic.how')}
      </summary>
      <div className='mt-2 flex flex-col gap-2'>
        {pages ? (
          <ol className='list-decimal pl-5'>
            {(t(`${k}.how.pages`, { returnObjects: true }) as string[]).map(
              (line) => (
                <li key={line}>{line}</li>
              ),
            )}
          </ol>
        ) : view.action || !step.manual ? (
          <>
            <p>{t(`${k}.how.lead`)}</p>
            <h5 className='text-xs font-medium text-ink-muted'>
              {t(`${k}.how.where`)}
            </h5>
            <p>
              {step.manual
                ? t(`${s}.instruction`)
                : t(`${k}.how.autoInstruction`)}
            </p>
            <a
              href={step.manual ? WEBMASTER_URL : webmasterSettingUrl(step.id)}
              target='_blank'
              rel='noopener noreferrer'
              className={link}
            >
              {t(`${k}.how.openSetting`)}
            </a>
            {step.id === 's34' && (
              <>
                <p>{t(`${k}.how.metrikaCrawl`)}</p>
                <a
                  href={METRIKA_CRAWL_HELP}
                  target='_blank'
                  rel='noopener noreferrer'
                  className={link}
                >
                  {t(`${k}.how.metrikaCrawlHelp`)}
                </a>
              </>
            )}
            <h5 className='text-xs font-medium text-ink-muted'>
              {t(`${k}.how.reconciliation`)}
            </h5>
            <p>
              {t(
                `${k}.how.${step.manual ? 'manualReconciliation' : 'autoReconciliation'}`,
              )}
            </p>
          </>
        ) : (
          <p>{t(`${s}.instruction`)}</p>
        )}
      </div>
    </RememberedDetails>
  );
}

/** «Детали проверки, источники и история». */
function Details({
  projectId,
  service,
  step,
  pages,
}: {
  projectId: string;
  service: WebmasterService;
  step: WebmasterStep;
  pages: WebmasterPage[];
}) {
  const { t, i18n } = useTranslation();
  const o = service.pages;
  const d = `${k}.details`;
  const pre = (
    <pre className='text-xs break-all whitespace-pre-wrap'>
      {webmasterHistory(step)}
    </pre>
  );
  return (
    <RememberedDetails preference='webmaster-block:Details' className='text-sm'>
      <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
        {t(`${d}.title`)}
      </summary>
      {step.id === 's21' ? (
        <div className='mt-2 flex flex-col gap-2'>
          {o ? (
            <>
              {!service.pages_current && <p>{t(`${d}.previousCheck`)}</p>}
              <p>
                {t(`${k}.pages.checked`, {
                  checked: o.coverage.checked,
                  total: o.coverage.total,
                  at: new Date(o.checked_at).toLocaleString(i18n.language),
                })}{' '}
                {t(
                  `${k}.pages.${o.coverage.complete ? 'complete' : 'partial'}`,
                )}
              </p>
              <UncheckedPages observation={o} />
            </>
          ) : (
            <p>{t(`${d}.pagesEmpty`)}</p>
          )}
          <ApiDiagnostics service={service} />
          {pre}
          <a
            href='https://yandex.ru/support/webmaster/ru/indexing-options/sitemap'
            target='_blank'
            rel='noopener noreferrer'
            className={link}
          >
            {t(`${d}.sitemap`)}
          </a>
        </div>
      ) : (
        <div className='mt-2 flex flex-col gap-2'>
          <p>{t(`${d}.sources`)}</p>
          <p>{t(`${d}.http`)}</p>
          {step.id === 's22' && <ApiSitemaps service={service} />}
          {o && !step.manual && (
            <CrawlFacts service={service} sitemap={step.id !== 's21'} />
          )}
          {pages.length > 0 && (
            <RememberedDetails preference='webmaster-block:Details:2'>
              <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
                {t(`${d}.unpublished`, { count: pages.length })}
              </summary>
              <div className='mt-2 flex flex-col gap-1'>
                {pages.map((p) => (
                  <p key={p.key}>
                    {p.name}{' '}
                    <Link
                      to='/projects/$projectId/gates/$gateSlug'
                      params={{ projectId, gateSlug: 'starting-point' }}
                      className={link}
                    >
                      {t(`${d}.openPlatform`)}
                    </Link>
                  </p>
                ))}
                <p>{t(`${d}.unpublishedNote`)}</p>
              </div>
            </RememberedDetails>
          )}
          <p>
            <a
              href='https://yandex.ru/dev/webmaster/doc/ru/'
              target='_blank'
              rel='noopener noreferrer'
              className={link}
            >
              {t(`${d}.api`)}
            </a>
            {' · '}
            <a
              href='https://help-ru.tilda.cc/search-engine'
              target='_blank'
              rel='noopener noreferrer'
              className={link}
            >
              {t(`${d}.tilda`)}
            </a>
          </p>
          <p>{t(`${d}.history`)}</p>
          {pre}
        </div>
      )}
    </RememberedDetails>
  );
}

/** Full Webmaster API diagnostics shown in 2.1 after removing the shared «Проверить Яндекс» panel. */
function ApiDiagnostics({ service }: { service: WebmasterService }) {
  const { t } = useTranslation();
  const diagnostic = service.api?.reports?.diagnostics;
  if (!diagnostic) return null;
  return (
    <RememberedDetails preference='webmaster-block:ApiDiagnostics'>
      <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
        {t(`${a}.diagnosticsTitle`)}
      </summary>
      <div className='mt-2 text-sm'>
        {diagnostic.status === 'data' ? (
          <>
            {diagnostic.issues.length > 0 ? (
              <ul className='list-disc pl-5'>
                {diagnostic.issues.map((issue) => (
                  <li key={issue.code}>
                    {t(`${a}.diagnostic.${issue.code}`, {
                      defaultValue: issue.code,
                    })}
                    {issue.severity ? ` · ${issue.severity}` : ''}
                  </li>
                ))}
              </ul>
            ) : (
              <p>{t(`${a}.diagnosticsClean`)}</p>
            )}
            {diagnostic.incomplete && <p>{t(`${a}.diagnosticsIncomplete`)}</p>}
          </>
        ) : (
          <p>{t(`${a}.diagnosticsUnavailable`)}</p>
        )}
      </div>
    </RememberedDetails>
  );
}

/** The Webmaster API sitemap rows belong to 2.2; its diagnostics stay in 2.1. */
function ApiSitemaps({ service }: { service: WebmasterService }) {
  const { t, i18n } = useTranslation();
  const maps = service.api?.reports?.sitemaps;
  if (!maps) return null;
  return (
    <RememberedDetails preference='webmaster-block:ApiSitemaps'>
      <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
        {t(`${a}.sitemapsTitle`)}
      </summary>
      <div className='mt-2 text-sm'>
        {maps.status === 'data' ? (
          <>
            <p>
              {t(`${a}.sitemaps`, { count: maps.files.length })}
              {maps.incomplete ? t(`${a}.sitemapsIncomplete`) : ''}.
            </p>
            {maps.files.length > 0 && (
              <ul className='list-disc pl-5'>
                {maps.files.map((file) => (
                  <li key={file.url}>
                    {file.url} ·{' '}
                    {file.checked_at
                      ? t(`${a}.sitemapRead`, {
                          at: new Date(file.checked_at).toLocaleString(
                            i18n.language,
                          ),
                        })
                      : t(`${a}.sitemapUnread`)}
                    {file.errors == null
                      ? ''
                      : t(`${a}.sitemapErrors`, { count: file.errors })}
                  </li>
                ))}
              </ul>
            )}
          </>
        ) : (
          <p>{t(`${a}.sitemapsUnavailable`)}</p>
        )}
      </div>
    </RememberedDetails>
  );
}

/** 2.1 «Проверка доступности страниц»: «Доступно N из M», «Повторить проверку». */
function PageReport({
  service,
  checkButton,
}: {
  service: WebmasterService;
  checkButton: React.ReactNode;
}) {
  const { t } = useTranslation();
  const o = service.pages_current ? service.pages : null;
  const confirmed = o?.pages.filter((page) => page.result === 'failed') ?? [];
  return (
    <>
      {o ? (
        <div aria-live='polite' className='text-sm'>
          <p>
            {t(`${k}.pages.summary`, {
              available: o.coverage.available,
              total: o.coverage.total,
            })}{' '}
            <strong>
              {t(`${k}.pages.problems`, { count: o.coverage.problems })}
            </strong>
            {o.coverage.unknown > 0 && (
              <> {t(`${k}.pages.unknown`, { count: o.coverage.unknown })}</>
            )}
          </p>
        </div>
      ) : (
        <p className='text-sm'>
          {service.pages ? t(`${k}.fact.stale`) : t(`${k}.pagesLead`)}
        </p>
      )}
      <div>{checkButton}</div>
      {confirmed.length > 0 && (
        <section className='text-sm'>
          <p>{t(`${k}.pages.fix`)}</p>
          <h5 className='font-medium'>{t(`${k}.pages.coverage.confirmed`)}</h5>
          {confirmed.map((page) => (
            <PageProblem key={page.input} page={page} />
          ))}
        </section>
      )}
    </>
  );
}

function UncheckedPages({
  observation,
}: {
  observation: WebmasterPageObservation;
}) {
  const { t } = useTranslation();
  const { pages, pending, coverage } = observation;
  const inconclusive = pages.filter(
    (page) => page.result === 'unknown' && !page.not_started,
  );
  const deferred = pages.filter((page) => page.not_started);
  const queued = pending?.known_not_started ? pending.urls : [];
  const historic = pending?.known_not_started === false ? pending.urls : [];
  const missing = Math.max(
    0,
    coverage.total - pages.length - (pending?.urls.length ?? 0),
  );
  const label = `${k}.pages.coverage`;
  return (
    <>
      {inconclusive.length > 0 && (
        <section>
          <h5 className='font-medium'>{t(`${label}.inconclusive`)}</h5>
          <ul className='list-disc wrap-anywhere pl-5'>
            {inconclusive.map((page) => {
              const reasons = page.issues
                .map((code) => {
                  const fact = issueFact(page, code);
                  return t(fact.key, {
                    ...fact.params,
                    defaultValue: t(`${label}.unknownReason`),
                  });
                })
                .join(' ');
              return (
                <li key={page.input}>
                  <strong>{page.input}</strong>{' '}
                  {reasons || t(`${label}.unknownReason`)}
                </li>
              );
            })}
          </ul>
          <p>{t(`${label}.retry`)}</p>
        </section>
      )}
      {(queued.length > 0 || deferred.length > 0) && (
        <section>
          <h5 className='font-medium'>{t(`${label}.notStarted`)}</h5>
          {queued.length > 0 && <p>{t(`${label}.queued`)}</p>}
          <ul className='list-disc wrap-anywhere pl-5'>
            {queued.map((url) => (
              <li key={url}>{url}</li>
            ))}
            {deferred.map((page) => (
              <li key={page.input}>
                <strong>{page.input}</strong>{' '}
                {t(`${label}.budget.${page.not_started}`, {
                  defaultValue: t(`${label}.unknownReason`),
                })}
              </li>
            ))}
          </ul>
          <p>{t(`${label}.retry`)}</p>
        </section>
      )}
      {(historic.length > 0 || missing > 0) && (
        <section>
          <h5 className='font-medium'>{t(`${label}.historic`)}</h5>
          {historic.length > 0 && (
            <ul className='list-disc wrap-anywhere pl-5'>
              {historic.map((url) => (
                <li key={url}>{url}</li>
              ))}
            </ul>
          )}
          {missing > 0 && <p>{t(`${label}.missing`, { count: missing })}</p>}
          <p>{t(`${label}.retry`)}</p>
        </section>
      )}
    </>
  );
}

function PageProblem({ page }: { page: WebmasterPageResult }) {
  const { t } = useTranslation();
  return (
    <RememberedDetails
      preference={`page-problem:${page.input}`}
      className='text-sm'
    >
      <summary className='cursor-pointer'>
        <strong>{page.input}</strong> — HTTP{' '}
        {page.code ?? t(`${k}.pages.noCode`)}
      </summary>
      <ul className='mt-1 list-disc pl-5'>
        {page.issues.map((code) => (
          <li key={code}>{factText(t, issueFact(page, code))}</li>
        ))}
      </ul>
    </RememberedDetails>
  );
}

/** «Успешные результаты · N». */
function SuccessList({ pages }: { pages: WebmasterPageResult[] }) {
  const { t } = useTranslation();
  const ok = pages.filter((p) => p.result === 'passed');
  return (
    <RememberedDetails
      preference='webmaster-block:SuccessList'
      className='text-sm'
    >
      <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
        {t(`${k}.success`, { count: ok.length })}
      </summary>
      {ok.map((p) => (
        <p key={p.input}>
          {t(`${k}.pages.row`, { url: p.input, code: p.code ?? '' })}
        </p>
      ))}
    </RememberedDetails>
  );
}

/** The pages and Sitemap files of the latest crawl in «Детали проверки». */
function CrawlFacts({
  service,
  sitemap,
}: {
  service: WebmasterService;
  sitemap: boolean;
}) {
  const { t } = useTranslation();
  const o = service.pages;
  if (!o) return null;
  const mapText = (code: string) =>
    t(`${k}.mapIssue.${code}`, { defaultValue: t(`${k}.mapIssue.fallback`) });
  return (
    <div className='flex flex-col gap-1'>
      {sitemap && (
        <>
          <p>{t(`${k}.pages.files`, { count: o.sitemap.files.length })}</p>
          <ul className='list-disc pl-5'>
            {o.sitemap.files.map((f) => (
              <li key={f.input}>
                {f.error
                  ? t(`${k}.pages.fileError`, {
                      url: f.input,
                      error: mapText(f.error),
                    })
                  : t(`${k}.pages.file`, { url: f.url, entries: f.entries })}
              </li>
            ))}
            {o.sitemap.issues
              .filter(
                (i) =>
                  !o.sitemap.files.some(
                    (f) => f.input === i.url && f.error === i.code,
                  ),
              )
              .map((i) => (
                <li key={`${i.code}:${i.url}`}>
                  {i.url
                    ? t(`${k}.pages.mapIssue`, {
                        url: i.url,
                        text: mapText(i.code),
                      })
                    : mapText(i.code)}
                </li>
              ))}
          </ul>
        </>
      )}
      <ul className='list-disc pl-5'>
        {o.pages.map((p) => (
          <li key={p.input}>
            <strong>{p.input}</strong> → HTTP {p.code ?? t(`${k}.pages.noCode`)}
            , {p.result}
            {p.issues.map((code) => (
              <span key={code}>
                <br />
                {factText(t, issueFact(p, code))}
              </span>
            ))}
          </li>
        ))}
      </ul>
    </div>
  );
}
