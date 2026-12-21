import {
  ApiError,
  type ProductTrafficReadiness,
  type ProductYandexIndexed,
  type ProductYandexResult,
  type ProductYandexService,
  type ProductYandexStatus,
  type ProductYandexMissing,
  type ProductYandexStep,
  type WebmasterPageResult,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { ProductDirectTracking } from './product-direct-tracking';
import { EcommerceItemConfirmation } from './ecommerce-evidence';
import { ProductMetrikaGoalDetails } from './product-metrika-goal-details';
import { ProductUtmControl } from './product-utm';
import { productTrafficQuery } from './product-services-model';
import { Pill, ReadinessGroupSummary } from './traffic-ui';

const k = 'traffic.productYandex';

/** «Яндекс · Продукт/Услуга» (legacy `gate2-yandex-product.js`): Метрика, Вебмастер and Директ of the chosen
 * product, each step confirmed against its sources. */
export function ProductYandexGroup({
  projectId,
  productId,
  productName,
  data,
}: {
  projectId: string;
  productId: string;
  productName: string;
  data: ProductTrafficReadiness;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const path = { id: projectId, product_id: productId };
  const save = (next: ProductTrafficReadiness) =>
    qc.setQueryData(productTrafficQuery(projectId, productId).queryKey, next);
  const review = useMutation({
    mutationFn: ({
      service,
      step,
      result,
    }: {
      service: string;
      step: string;
      result: ProductYandexResult;
    }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/{service_id}/steps/{step_id}',
          {
            params: { path: { ...path, service_id: service, step_id: step } },
            body: { result },
          },
        ),
      ),
    onSuccess: save,
  });
  const values = useMutation({
    mutationFn: (body: {
      main_action: string | null;
      indexed?: ProductYandexIndexed | null;
      checked_note: string | null;
    }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/values',
          {
            params: { path },
            body,
          },
        ),
      ),
    onSuccess: save,
  });
  const webmaster = useMutation({
    mutationFn: () =>
      unwrap(
        api.POST(
          '/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/webmaster-check',
          {
            params: { path },
          },
        ),
      ),
    onSuccess: save,
  });
  const directUtm = useMutation({
    mutationFn: () =>
      unwrap(
        api.POST(
          '/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/direct-utm-check',
          {
            params: { path },
          },
        ),
      ),
    onSuccess: save,
  });
  const recrawl = useMutation({
    mutationFn: (body: { action: 'send' | 'refresh'; url: string }) =>
      unwrap(
        api.POST(
          '/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/webmaster-recrawl',
          {
            params: { path },
            body,
          },
        ),
      ),
    onSuccess: save,
  });
  const y = data.yandex;
  const services = y.services.filter((s) => s.status !== 'not_needed');
  const current = {
    main_action: y.main_action || null,
    checked_note: y.checked_note || null,
  };
  const busy =
    review.isPending ||
    values.isPending ||
    webmaster.isPending ||
    directUtm.isPending ||
    recrawl.isPending;
  const error =
    review.error ?? values.error ?? webmaster.error ?? directUtm.error;

  return (
    <RememberedDetails
      preference='product-yandex'
      open
      className='rounded-xl border border-line bg-surface'
    >
      <ReadinessGroupSummary
        title={t(`${k}.title`)}
        services={services}
        description={t(`${k}.lead`)}
      />
      <div className='flex flex-col gap-3 border-t border-line px-3 py-3'>
        {error && <Alert>{errorMessage(error, t('errors.generic'))}</Alert>}
        {services.map((s) => (
          <ServiceBlock
            key={s.id}
            projectId={projectId}
            service={s}
            busy={busy}
            onReview={(step, result) =>
              review.mutate({ service: s.id, step, result })
            }
            sources={(step) => (
              <Sources
                projectId={projectId}
                productId={productId}
                productName={productName}
                service={s.id}
                step={step}
                data={data}
                webmasterPending={webmaster.isPending}
                onWebmasterCheck={() => webmaster.mutate()}
                recrawlControl={
                  s.id === 'product-yandex-webmaster' &&
                  s.status !== 'not_needed' && (
                    <WebmasterRecrawlControl
                      url={data.url}
                      task={y.webmaster_recrawl}
                      pending={recrawl.isPending}
                      disabled={busy}
                      error={
                        recrawl.variables?.url === data.url
                          ? recrawl.error
                          : null
                      }
                      onAction={(action) =>
                        recrawl.mutate({ action, url: data.url })
                      }
                    />
                  )
                }
                disabled={
                  values.isPending ||
                  directUtm.isPending ||
                  recrawl.isPending ||
                  s.status === 'not_needed'
                }
                directUrlCheck={
                  s.status !== 'not_needed' && (
                    <ProductUtmControl
                      url={data.url}
                      check={y.direct_utm_check}
                      pending={directUtm.isPending}
                      disabled={busy}
                      onCheck={() => directUtm.mutate()}
                    />
                  )
                }
                onValues={(patch) => values.mutate({ ...current, ...patch })}
              />
            )}
          />
        ))}
      </div>
    </RememberedDetails>
  );
}

function statusLabel(
  t: (k: string) => string,
  status: ProductYandexStatus,
  block: boolean,
) {
  return status === 'recheck'
    ? t(`${k}.${block ? 'needsAttention' : 'recheck'}`)
    : undefined;
}

function ServiceBlock({
  projectId,
  service,
  busy,
  onReview,
  sources,
}: {
  projectId: string;
  service: ProductYandexService;
  busy: boolean;
  onReview: (step: string, result: ProductYandexResult) => void;
  sources: (step: string) => ReactNode;
}) {
  const { t, i18n } = useTranslation();
  return (
    <RememberedDetails
      id={`g2-${service.id}`}
      open
      className='rounded-lg border border-line'
    >
      <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-3 px-4 py-3'>
        <span className='flex min-w-0 flex-1 basis-40 flex-col gap-1'>
          <span className='text-sm font-medium'>{service.title}</span>
          <small className='text-xs text-ink-muted'>{service.purpose}</small>
          <small className='text-xs text-ink-muted'>
            {t(`${k}.steps`, { done: service.done, total: service.total })}
          </small>
          <progress
            className='h-1 w-48 max-w-full overflow-hidden rounded [&::-webkit-progress-bar]:bg-line [&::-webkit-progress-value]:bg-ink'
            value={service.done}
            max={service.total}
            aria-label={t('traffic.progress')}
          />
        </span>
        <span className='ml-auto'>
          <Pill
            status={service.status}
            label={statusLabel(t, service.status, true)}
          />
        </span>
      </summary>
      <ol className='flex flex-col gap-2 border-t border-line px-4 py-3'>
        {service.steps.map((step, i) => (
          <Step
            key={step.id}
            projectId={projectId}
            service={service}
            step={step}
            number={i + 1}
            busy={busy}
            onReview={(r) => onReview(step.id, r)}
            sources={sources(step.id)}
            locale={i18n.language}
          />
        ))}
      </ol>
    </RememberedDetails>
  );
}

function Step({
  projectId,
  service,
  step,
  number,
  busy,
  onReview,
  sources,
  locale,
}: {
  projectId: string;
  service: ProductYandexService;
  step: ProductYandexStep;
  number: number;
  busy: boolean;
  onReview: (r: ProductYandexResult) => void;
  sources: ReactNode;
  locale: string;
}) {
  const { t } = useTranslation();
  const notNeeded = step.status === 'not_needed';
  const saved = step.review;
  return (
    <li
      id={`g2-${service.id}-${step.id}`}
      className='flex flex-col gap-2 rounded-lg border border-line px-4 py-3'
    >
      <div className='flex items-start gap-3'>
        <span className='w-6 shrink-0 text-xs font-semibold text-ink-muted'>
          {number}
        </span>
        <div className='flex min-w-0 flex-1 flex-col gap-1'>
          <span className='text-sm font-medium'>{step.title}</span>
          <p className='text-sm text-ink-muted'>{step.what}</p>
        </div>
        <Pill status={step.status} label={statusLabel(t, step.status, false)} />
      </div>
      <RememberedDetails
        preference={`instructions:${step.id}`}
        className='text-sm'
      >
        <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
          {t('traffic.how')}
        </summary>
        <div className='mt-2 flex flex-col gap-2'>
          <p className='text-xs font-medium text-ink-muted'>
            {t(`${k}.where`)}
          </p>
          <ol className='list-decimal pl-5 text-sm'>
            {step.place.map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ol>
          <p className='text-xs font-medium text-ink-muted'>
            {t(`${k}.compare`)}
          </p>
          <ol className='list-decimal pl-5 text-sm'>
            {step.compare.map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ol>
          <p className='text-xs'>
            <a
              href={step.doc}
              target='_blank'
              rel='noopener noreferrer'
              className='underline underline-offset-2'
            >
              {t(`${k}.doc`)}
            </a>
            {service.extra_doc && (
              <>
                {' · '}
                <a
                  href={service.extra_doc.href}
                  target='_blank'
                  rel='noopener noreferrer'
                  className='underline underline-offset-2'
                >
                  {service.extra_doc.label} ↗
                </a>
              </>
            )}
          </p>
        </div>
      </RememberedDetails>
      {sources}
      {!notNeeded && (
        <>
          <div className='flex flex-wrap items-center gap-2'>
            {(saved?.from_lead_test
              ? (['failed'] as const)
              : (['passed', 'failed'] as const)
            ).map((r) => {
              const pressed = saved?.result === r && saved.current;
              return (
                <button
                  key={r}
                  type='button'
                  aria-pressed={pressed}
                  disabled={busy || (r === 'passed' && !step.can_confirm)}
                  onClick={() => onReview(r)}
                  className={`rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 ${
                    pressed
                      ? r === 'passed'
                        ? 'border-status-ready/40 text-status-ready'
                        : 'border-status-problem/40 text-status-problem'
                      : 'border-line'
                  }`}
                >
                  {t(`${k}.${r}`)}
                </button>
              );
            })}
            {saved?.current && (
              <span className='text-xs text-ink-muted'>
                {t(
                  saved.from_lead_test
                    ? `${k}.checkedLeadTest`
                    : `${k}.checked`,
                  {
                    date: new Date(saved.checked_at).toLocaleDateString(locale),
                  },
                )}
              </span>
            )}
          </div>
          {!step.can_confirm && (
            <MissingHint missing={step.missing} projectId={projectId} />
          )}
        </>
      )}
      {saved && !saved.current && (
        <p className='text-xs text-status-work'>{t(`${k}.stale`)}</p>
      )}
    </li>
  );
}

/** One source line (legacy `g2ypSourceHtml` `item`): the label, then the value as a link when it has one. */
function Source({
  label,
  value,
  href,
}: {
  label: string;
  value: string;
  href?: string;
}) {
  const { t } = useTranslation();
  const text = value || t(`${k}.unset`);
  return (
    <p className='flex flex-wrap gap-x-2 text-xs'>
      <span className='text-ink-muted'>{label}</span>
      {href ? (
        <a href={href} className='underline underline-offset-2'>
          {text} ↗
        </a>
      ) : (
        <strong>{text}</strong>
      )}
    </p>
  );
}

function WebmasterIssues({ page }: { page: WebmasterPageResult }) {
  const { t } = useTranslation();
  if (!page.issues.length) return null;
  return (
    <ul className='list-disc pl-4 text-xs'>
      {page.issues.map((issue) => (
        <li key={issue}>
          {t(`traffic.webmaster.issue.${issue}`, {
            code: page.code,
            rule: page.rule,
            defaultValue: t(`${k}.technical.issues.${issue}`, {
              defaultValue: t(`${k}.technical.unknown`),
            }),
          })}
        </li>
      ))}
    </ul>
  );
}

export function WebmasterRecrawlControl({
  url,
  task,
  pending,
  disabled,
  error,
  onAction,
}: {
  url: string;
  task: ProductTrafficReadiness['yandex']['webmaster_recrawl'];
  pending: boolean;
  disabled: boolean;
  error: unknown;
  onAction: (action: 'send' | 'refresh') => void;
}) {
  const { t } = useTranslation();
  const key = `${k}.recrawl`;
  const queued = task?.status === 'queued';
  const action = queued ? 'refresh' : 'send';
  const apiError = error instanceof ApiError ? error : null;
  const blockedPage =
    apiError?.code === 'recrawl_page_blocked'
      ? (
          apiError.body?.error.details as
            { page?: WebmasterPageResult } | undefined
        )?.page
      : undefined;
  const errorKey =
    apiError?.code === 'validation_failed' ? apiError.message : apiError?.code;
  return (
    <div className='flex flex-col gap-1 py-1'>
      {task && (
        <p role='status' className='text-xs'>
          {t(`${key}.status.${task.status}`)}
        </p>
      )}
      {!url && (
        <p className='text-xs text-ink-muted'>
          {t(`${key}.error.product_url_required`)}
        </p>
      )}
      <button
        type='button'
        className='self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50'
        disabled={disabled || pending || !url}
        onClick={() => onAction(action)}
      >
        {t(`${key}.${pending ? 'pending' : action}`)}
      </button>
      {!!error && (
        <Alert>
          {t(`${key}.error.${errorKey ?? 'fallback'}`, {
            defaultValue:
              apiError?.code === 'validation_failed' ||
              apiError?.code === 'busy'
                ? apiError.message
                : t(`${key}.error.fallback`),
          })}
          {blockedPage && <WebmasterIssues page={blockedPage} />}
        </Alert>
      )}
    </div>
  );
}

/** The source lines and fields of a step (legacy `g2ypSourceHtml`). */
export function Sources({
  projectId,
  productId,
  productName,
  service,
  step,
  data,
  webmasterPending,
  onWebmasterCheck,
  recrawlControl,
  directUrlCheck,
  disabled,
  onValues,
}: {
  projectId: string;
  productId: string;
  productName?: string;
  service: string;
  step: string;
  data: ProductTrafficReadiness;
  webmasterPending: boolean;
  onWebmasterCheck: () => void;
  recrawlControl?: ReactNode;
  directUrlCheck?: ReactNode;
  disabled: boolean;
  onValues: (patch: {
    main_action?: string | null;
    indexed?: ProductYandexIndexed | null;
    checked_note?: string | null;
  }) => void;
}) {
  const { t } = useTranslation();
  const y = data.yandex;
  const [action, setAction] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const status = (key: string) =>
    t(
      `${k}.status.${['ready', 'problem', 'in_progress', 'recheck', 'not_needed'].includes(key) ? key : 'not_started'}`,
    );
  const urlLabel = t(`${k}.url`);
  const url = data.url ? (
    <Source label={urlLabel} value={data.url} href={data.url} />
  ) : (
    <p className='flex flex-wrap gap-x-2 text-xs'>
      <span className='text-ink-muted'>{urlLabel}</span>
      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId, gateSlug: 'starting-point' }}
        className='underline underline-offset-2'
      >
        {t(`${k}.openPlatform`)}
      </Link>
    </p>
  );
  const counter = (
    <Source
      label={t(`${k}.counter`)}
      value={y.counter_id}
      href='#g2-company-yandex-metrika'
    />
  );
  const noGoal = t(`${k}.noGoal`);
  const input =
    'w-72 rounded-lg border border-line bg-surface px-2 py-1 text-sm';

  if (service === 'product-yandex-webmaster')
    return (
      <WebmasterStepSources
        url={url}
        y={y}
        data={data}
        disabled={disabled}
        onWebmasterCheck={onWebmasterCheck}
        webmasterPending={webmasterPending}
        recrawlControl={recrawlControl}
        input={input}
        onValues={onValues}
        note={note}
        setNote={setNote}
      />
    );
  if (service === 'product-yandex-direct')
    return (
      <div className='flex flex-col gap-1'>
        {url}
        {directUrlCheck}
        <Source
          label={t(`${k}.directAccount`)}
          value={status(y.direct_account)}
          href='#g2-company-yandex-direct'
        />
        {counter}
        <Source
          label={t(`${k}.productGoal`)}
          value={
            y.goal
              ? t(`${k}.goalOption`, {
                  name: y.goal.name || '—',
                  id: y.goal.id,
                })
              : noGoal
          }
          href='#g2-product-yandex-metrika-goal'
        />
        {y.services.some(
          (item) => item.id === service && item.status !== 'not_needed',
        ) && (
          <ProductDirectTracking
            contextKey={JSON.stringify([
              data.url,
              y.counter_id,
              y.goal?.id,
              y.goal?.counter,
              y.direct_account,
            ])}
            projectId={projectId}
            productId={productId}
            disabled={disabled}
          />
        )}
      </div>
    );
  if (step === 'counter')
    return (
      <div className='flex flex-col gap-1'>
        {url}
        {counter}
      </div>
    );
  if (step === 'goal')
    return (
      <div className='flex flex-col gap-1'>
        <label className='flex flex-col gap-1 text-xs'>
          <span className='text-ink-muted'>{t(`${k}.mainAction`)}</span>
          <input
            id='g2-product-yandex-main-action'
            className={input}
            value={action ?? y.main_action}
            placeholder={t(`${k}.mainActionPlaceholder`)}
            disabled={disabled}
            onChange={(e) => setAction(e.target.value)}
            onBlur={(e) => {
              if (e.currentTarget.value.trim() !== y.main_action)
                onValues({ main_action: e.currentTarget.value });
              setAction(null);
            }}
          />
        </label>
        <ProductGoal
          projectId={projectId}
          productId={productId}
          data={data}
          className={input}
        />
      </div>
    );
  return (
    <ConversionSources
      projectId={projectId}
      productId={productId}
      productName={productName ?? productId}
      data={data}
      disabled={disabled}
    />
  );
}

function ConversionSources({
  projectId,
  productId,
  productName,
  data,
  disabled,
}: {
  projectId: string;
  productId: string;
  productName: string;
  data: ProductTrafficReadiness;
  disabled: boolean;
}) {
  const { t, i18n } = useTranslation();
  const y = data.yandex;
  const step = y.services
    .find((service) => service.id === 'product-yandex-metrika')
    ?.steps.find((step) => step.id === 'conversion');
  const review =
    step?.status === 'ready' &&
    step.review?.current &&
    step.review.result === 'passed'
      ? step.review
      : null;
  const proof = review
    ? t(
        `${k}.${review.from_lead_test ? 'conversionLeadProof' : 'conversionManualProof'}`,
        {
          date: new Date(review.checked_at).toLocaleString(i18n.language),
        },
      )
    : t(
        `${k}.${step?.status === 'problem' ? 'conversionFailed' : 'conversionUnverified'}`,
      );
  return (
    <div className='flex flex-col gap-1'>
      <Source label={t(`${k}.conversionProduct`)} value={productName} />
      <Source
        label={t(`${k}.url`)}
        value={data.url}
        href={data.url || undefined}
      />
      <Source
        label={t(`${k}.counter`)}
        value={y.counter_id}
        href='#g2-company-yandex-metrika'
      />
      <Source
        label={t(`${k}.chosenGoal`)}
        value={
          y.goal
            ? t(`${k}.goalOption`, { name: y.goal.name || '—', id: y.goal.id })
            : t(`${k}.noGoal`)
        }
        href='#g2-product-yandex-metrika-goal'
      />
      <Source
        label={t(`${k}.conversionEvidence`)}
        value={proof}
        href={review?.from_lead_test ? '#g2-product-lead' : undefined}
      />
      <Source
        label={t(`${k}.leadTest`)}
        value={t(`${k}.${leadProofLabel(y)}`)}
        href='#g2-product-lead'
      />
      <EcommerceItemConfirmation
        key={productId}
        scope={{ projectId, productId }}
        disabled={disabled}
      />
    </div>
  );
}

function leadProofLabel(yandex: ProductTrafficReadiness['yandex']) {
  if (!yandex.lead_passed) return 'leadNone';
  return yandex.lead_metrika?.goal_reached
    ? 'leadGoalProved'
    : 'leadGoalUnverified';
}

function WebmasterStepSources({
  url,
  y,
  data,
  disabled,
  onWebmasterCheck,
  webmasterPending,
  recrawlControl,
  input,
  onValues,
  note,
  setNote,
}: {
  url: import('react').JSX.Element;
  y: ProductTrafficReadiness['yandex'];
  data: ProductTrafficReadiness;
  disabled: boolean;
  onWebmasterCheck: () => void;
  webmasterPending: boolean;
  recrawlControl?: ReactNode;
  input: string;
  onValues: (patch: {
    main_action?: string | null;
    indexed?: ProductYandexIndexed | null;
    checked_note?: string | null;
  }) => void;
  note: string | null;
  setNote: import('react').Dispatch<
    import('react').SetStateAction<string | null>
  >;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-col gap-1'>
      {url}
      <p className='text-xs text-ink-muted'>
        {t(`${k}.technical.label`)}{' '}
        {t(`${k}.technical.${y.webmaster_technical?.result ?? 'not_checked'}`)}
      </p>
      {y.webmaster_technical && (
        <div className='text-ink-muted'>
          <WebmasterIssues page={y.webmaster_technical} />
        </div>
      )}
      {data.url &&
        !disabled &&
        (!y.webmaster_technical ||
          y.webmaster_technical.result === 'unknown') && (
          <button
            type='button'
            className='self-start rounded-lg border border-line px-3 py-1.5 text-xs'
            onClick={onWebmasterCheck}
            disabled={webmasterPending}
          >
            {t(`${k}.technical.${webmasterPending ? 'checking' : 'check'}`)}
          </button>
        )}
      {recrawlControl}

      {y.webmaster_index ? (
        <WebmasterIndexStatus index={y.webmaster_index} />
      ) : (
        <label className='flex flex-col gap-1 text-xs'>
          <span className='text-ink-muted'>{t(`${k}.indexed`)}</span>
          <select
            className={input}
            value={y.indexed ?? ''}
            disabled={disabled}
            onChange={(e) =>
              onValues({
                indexed: (e.target.value ||
                  null) as ProductYandexIndexed | null,
              })
            }
          >
            <option value=''>{t(`${k}.notChecked`)}</option>
            <option value='yes'>{t(`${k}.yes`)}</option>
            <option value='no'>{t(`${k}.no`)}</option>
          </select>
        </label>
      )}
      <label className='flex flex-col gap-1 text-xs'>
        <span className='text-ink-muted'>{t(`${k}.checkedNote`)}</span>
        <input
          className={input}
          value={note ?? y.checked_note}
          disabled={disabled}
          onChange={(e) => setNote(e.target.value)}
          onBlur={(e) => {
            if (e.currentTarget.value.trim() !== y.checked_note)
              onValues({ checked_note: e.currentTarget.value });
            setNote(null);
          }}
        />
      </label>
    </div>
  );
}

function WebmasterIndexStatus({
  index,
}: {
  index: NonNullable<ProductTrafficReadiness['yandex']['webmaster_index']>;
}) {
  const { t, i18n } = useTranslation();
  const evidence = index.evidence;
  const reason = evidence?.exclusion_reason;
  return (
    <div className='flex flex-col gap-1 text-xs'>
      <span className='text-ink-muted'>{t(`${k}.indexed`)}</span>
      <strong>{t(`${k}.${evidence?.indexed ?? 'notChecked'}`)}</strong>
      {evidence && (
        <span className='text-ink-muted'>
          {t(`${k}.indexEvidence.checked`, {
            source: t(`${k}.indexEvidence.source.${evidence.source}`),
            date: new Date(evidence.checked_at).toLocaleString(i18n.language),
          })}
        </span>
      )}
      {reason && (
        <span>
          {t(`${k}.indexEvidence.reason.${reason}`, {
            defaultValue: t(`${k}.indexEvidence.reasonUnknown`, {
              code: reason,
            }),
          })}
        </span>
      )}
      {index.state === 'checking' && (
        <span>{t(`${k}.indexEvidence.checking`)}</span>
      )}
      {index.state === 'unconfirmed' && (
        <span>{t(`${k}.indexEvidence.unconfirmed`)}</span>
      )}
    </div>
  );
}

/** Метрика step 2 «Существующая цель компании» (issue #4): the product goal is picked from the active goals of the
 * counter bound in the passport, independent of the company «Главная цель». A blocked list says why and where to go. */
function ProductGoal({
  projectId,
  productId,
  data,
  className,
}: {
  projectId: string;
  productId: string;
  data: ProductTrafficReadiness;
  className: string;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const goal = data.yandex.goal ?? null;
  const list = useQuery({
    queryKey: ['project', projectId, 'metrika-goals'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/traffic-readiness/metrika/goals', {
          params: { path: { id: projectId } },
        }),
      ),
    retry: false,
    staleTime: 60_000,
  });
  const save = useMutation({
    mutationFn: (goal_id: string) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/goal',
          {
            params: { path: { id: projectId, product_id: productId } },
            body: { goal_id },
          },
        ),
      ),
    onSuccess: (next) =>
      qc.setQueryData(productTrafficQuery(projectId, productId).queryKey, next),
  });
  const notConnected =
    list.error instanceof ApiError && list.error.status === 409;
  const goals = list.data?.goals ?? [];
  const counter = list.data?.counter ?? '';
  const selectedGoal =
    goal?.counter === counter ? goals.find((g) => g.id === goal.id) : undefined;
  const configuredCounter = data.yandex.counter_id.trim();
  const usable = list.isSuccess && goals.length > 0;
  const link = 'font-medium text-ink underline underline-offset-2';

  return (
    <div className='flex flex-col gap-1 text-xs'>
      <label className='flex flex-col gap-1'>
        <span className='text-ink-muted'>{t(`${k}.existingGoal`)}</span>
        <select
          id='g2-product-yandex-goal'
          data-rsya-goal-ready={!list.isPending}
          className={className}
          value={selectedGoal?.id ?? ''}
          disabled={!usable || save.isPending}
          onChange={(e) => save.mutate(e.target.value)}
        >
          <option value=''>{t(`${k}.chooseGoal`)}</option>
          {goals.map((g) => (
            <option key={g.id} value={g.id}>
              {t(`${k}.goalOption`, { name: g.name || '—', id: g.id })}
            </option>
          ))}
        </select>
      </label>
      {list.isSuccess &&
        selectedGoal &&
        (!configuredCounter || counter === configuredCounter) && (
          <ProductMetrikaGoalDetails goal={selectedGoal} counter={counter} />
        )}
      <ProductGoalMessages
        list={list}
        selectedGoal={selectedGoal}
        counter={counter}
        notConnected={notConnected}
        projectId={projectId}
        link={link}
        goals={goals}
        usable={usable}
        goal={goal}
        save={save}
      />
    </div>
  );
}

function ProductGoalMessages({
  list,
  selectedGoal,
  counter,
  notConnected,
  projectId,
  link,
  goals,
  usable,
  goal,
  save,
}: {
  list: {
    isPending: boolean;
    isError: boolean;
    error: unknown;
    isSuccess: boolean;
    refetch: () => Promise<unknown>;
  };
  selectedGoal:
    import('@guru/api-client').MetrikaGoalList['goals'][number] | undefined;
  counter: string;
  notConnected: boolean;
  projectId: string;
  link: string;
  goals: { id: string; name: string }[];
  usable: boolean;
  goal: ProductTrafficReadiness['yandex']['goal'] | null;
  save: { isError: boolean; error: unknown };
}) {
  const { t } = useTranslation();
  return (
    <>
      {list.isPending && (
        <p className='text-ink-muted'>{t(`${k}.goal.loading`)}</p>
      )}
      {notConnected && (
        <p className='flex flex-wrap gap-x-2 text-status-work'>
          {t(`${k}.goal.notConnected`)}
          <Link
            to='/projects/$projectId/passport'
            params={{ projectId }}
            className={link}
          >
            {t(`${k}.goal.openPassport`)}
          </Link>
        </p>
      )}
      {list.isError && !notConnected && (
        <p className='flex flex-wrap gap-x-2 text-status-work'>
          {t(`${k}.goal.loadFailed`, {
            error: errorMessage(list.error, t('errors.generic')),
          })}
          <button
            type='button'
            className={link}
            onClick={() => void list.refetch()}
          >
            {t(`${k}.goal.retry`)}
          </button>
        </p>
      )}
      {list.isSuccess && goals.length === 0 && (
        <p className='flex flex-wrap gap-x-2 text-status-work'>
          {t(`${k}.goal.empty`, { counter })}
          <a
            href={`https://metrika.yandex.ru/goals?id=${encodeURIComponent(counter)}`}
            target='_blank'
            rel='noopener noreferrer'
            className={link}
          >
            {t(`${k}.goal.openMetrika`)}
          </a>
          <button
            type='button'
            className={link}
            onClick={() => void list.refetch()}
          >
            {t(`${k}.goal.reload`)}
          </button>
        </p>
      )}
      {usable && goal && !selectedGoal && (
        <p className='text-status-work'>
          {t(`${k}.goal.gone`, {
            name: goal.name || '—',
            id: goal.id,
            counter,
          })}
        </p>
      )}
      {usable && <p className='text-ink-muted'>{t(`${k}.goal.note`)}</p>}
      {save.isError && (
        <Alert>{errorMessage(save.error, t('errors.generic'))}</Alert>
      )}
    </>
  );
}

/** Where each missing source is fixed (issue #4: the hint names the reason and where to go). */
const MISSING_HREF: Record<ProductYandexMissing, string> = {
  url: '',
  counter_id: '#g2-company-yandex-metrika',
  counter_check: '#g2-company-yandex-metrika',
  main_action: '#g2-product-yandex-main-action',
  goal: '#g2-product-yandex-goal',
  goal_counter: '#g2-product-yandex-goal',
  lead_check: '#g2-product-lead',
};

/** Why «Подтвердить сверку» is not possible yet: each named reason with its place, else the general text. */
function MissingHint({
  missing,
  projectId,
}: {
  missing: ProductYandexMissing[];
  projectId: string;
}) {
  const { t } = useTranslation();
  if (missing.length === 0)
    return <p className='text-xs text-status-work'>{t(`${k}.missing`)}</p>;
  return (
    <ul className='flex flex-col gap-0.5 text-xs text-status-work'>
      {missing.map((m) => (
        <li key={m} className='flex flex-wrap gap-x-2'>
          {t(`${k}.missingReason.${m}`)}
          {m === 'url' ? (
            <Link
              to='/projects/$projectId/gates/$gateSlug'
              params={{ projectId, gateSlug: 'starting-point' }}
              className='font-medium text-ink underline underline-offset-2'
            >
              {t(`${k}.missingFix.${m}`)}
            </Link>
          ) : (
            <a
              href={MISSING_HREF[m]}
              className='font-medium text-ink underline underline-offset-2'
            >
              {t(`${k}.missingFix.${m}`)}
            </a>
          )}
        </li>
      ))}
    </ul>
  );
}
