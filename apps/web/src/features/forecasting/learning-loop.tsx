import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import type {
  LearningDecision,
  LearningJournalEntry,
  LearningJournalInput,
  LearningKnowledgeRow,
  LearningLockView,
  LearningStep,
  LearningValueKind,
  ProductLearning,
} from '@guru/api-client';
import { unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import type { TFunction } from 'i18next';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Card, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { CampaignForecastCapture } from './campaign-forecast-lock';
import { date, fmt, kindOf, LINKS, rangeText } from './learning-format';
import { type ForecastScope, learningQuery } from './scope';

const k = 'forecasting.learning';
const inputCls =
  'w-full rounded-lg border border-line bg-surface px-2 py-1 text-sm';
const buttonCls =
  'rounded-lg border border-line bg-surface px-3 py-1 text-sm disabled:opacity-60';
const methodCls = 'text-sm text-ink-muted';

/** The journal fields in legacy order (`GLL_JOURNAL_FIELDS`). */
const JOURNAL: {
  key: keyof LearningJournalInput & keyof LearningJournalEntry;
  type: 'date' | 'number' | 'yesno' | 'text';
}[] = [
  { key: 'date', type: 'date' },
  { key: 'spend', type: 'number' },
  { key: 'launch_date', type: 'date' },
  { key: 'publications', type: 'number' },
  { key: 'moderation', type: 'yesno' },
  { key: 'goal_ok', type: 'yesno' },
  { key: 'test_lead_ok', type: 'yesno' },
  { key: 'impressions', type: 'number' },
  { key: 'clicks', type: 'number' },
  { key: 'leads', type: 'number' },
  { key: 'sales', type: 'number' },
  { key: 'revenue', type: 'number' },
  { key: 'bounce', type: 'number' },
  { key: 'external', type: 'text' },
  { key: 'note', type: 'text' },
];

/** Gate 5 «Цикл обучения» (docs/domain/02-gates-3-5.md «Цикл обучения · Продукт/Услуга»): kept per product; the
 * company view only says so. */
export function LearningLoop({ scope }: { scope: ForecastScope }) {
  const { t } = useTranslation();
  return (
    <Card id='learning-loop' className='flex flex-col gap-4 p-6'>
      <h2 className='text-lg font-semibold'>{t(`${k}.title`)}</h2>
      <CampaignForecastCapture scope={scope} />
      {scope.product && (
        <ProductLearningView
          projectId={scope.projectId}
          productId={scope.product.id}
        />
      )}
    </Card>
  );
}

function useLearningAction<B>(
  projectId: string,
  productId: string,
  send: (body: B) => Promise<ProductLearning>,
) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: send,
    onSuccess: (next: ProductLearning) =>
      qc.setQueryData(learningQuery(projectId, productId).queryKey, next),
  });
}

function ProductLearningView({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const query = useQuery(learningQuery(projectId, productId));
  if (query.isPending) return <Skeleton className='h-48' />;
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  const data = query.data;
  return (
    <>
      <p className={methodCls}>{t(`${k}.method`)}</p>
      <LockForm projectId={projectId} productId={productId} data={data} />
      {data.locks.length === 0 ? (
        <p className={methodCls}>{t(`${k}.noLocks`)}</p>
      ) : (
        data.locks.map((lock) => (
          <LockView
            key={lock.id}
            projectId={projectId}
            productId={productId}
            view={lock}
          />
        ))
      )}
      <Knowledge rows={data.knowledge} />
    </>
  );
}

/** «1. Фиксация до запуска» (legacy `gllSection` lock form). */
function LockForm({
  projectId,
  productId,
  data,
}: {
  projectId: string;
  productId: string;
  data: ProductLearning;
}) {
  const { t } = useTranslation();
  const none = t(`${k}.nodata`);
  const [hypotheses, setHypotheses] = useState(['', '', '', '', '', '']);
  const [plan, setPlan] = useState('');
  const lock = useLearningAction(
    projectId,
    productId,
    (body: { hypotheses: string[]; decision_plan: string }) =>
      unwrap(
        api.POST(
          '/api/projects/{id}/forecast/products/{product_id}/learning/lock',
          {
            params: { path: { id: projectId, product_id: productId } },
            body,
          },
        ),
      ),
  );
  const { forecast, goal } = data;
  const goalText =
    goal.valid && goal.target != null
      ? `${goal.metric ? t(`forecasting.goal.metric.${goal.metric}`) : ''} ${fmt(goal.target, 'count', none)}`.trim()
      : none;
  const period = data.period
    ? `${date(data.period.start, t(`${k}.undefined`))} – ${date(data.period.end, t(`${k}.undefined`))}`
    : t(`${k}.undefined`);
  return (
    <RememberedDetails
      preference='learning-loop:LockForm'
      open={data.locks.length === 0}
      className='rounded-lg border border-line px-4 py-3'
    >
      <summary className='cursor-pointer text-sm font-semibold'>
        {t(`${k}.lockStep`)}
      </summary>
      <div className='mt-3 flex flex-col gap-3'>
        <p className={methodCls}>
          {t(`${k}.lockNote`, {
            period,
            goal: goalText,
            factor:
              forecast.factor > 1
                ? t(`${k}.calibrated`, {
                    factor: fmt(forecast.factor, 'count', none),
                  })
                : '',
            niche: forecast.niche,
            channel: forecast.channel,
            hypothesis: fmt(forecast.weights.hypothesis, 'rate', none),
            aladdin: fmt(forecast.weights.aladdin, 'rate', none),
          })}
        </p>
        <div className='overflow-x-auto'>
          <table className='w-full text-left text-sm'>
            <thead className='text-ink-muted'>
              <tr>
                <th className='py-1 pr-3 font-medium'>{t(`${k}.link`)}</th>
                <th className='py-1 pr-3 font-medium'>{t(`${k}.stage`)}</th>
                <th className='py-1 pr-3 font-medium'>
                  {t(`${k}.hypothesis`)}
                </th>
                <th className='py-1 font-medium'>{t(`${k}.aladdin`)}</th>
              </tr>
            </thead>
            <tbody>
              {LINKS.map((row, i) => (
                <tr key={row.link} className='border-t border-line'>
                  <td className='py-1 pr-3'>{t(`${k}.links.${row.link}`)}</td>
                  <td className='py-1 pr-3'>
                    {row.stage ? t(`${k}.stages.${row.stage}`) : '—'}
                  </td>
                  <td className='py-1 pr-3'>
                    <input
                      inputMode='decimal'
                      className={inputCls}
                      aria-label={t(`${k}.hypothesisLabel`, {
                        link: t(`${k}.links.${row.link}`),
                        unit: row.kind === 'rate' ? ', %' : '',
                      })}
                      placeholder={t(`${k}.unit.${row.kind}`)}
                      value={hypotheses[i]}
                      onChange={(e) =>
                        setHypotheses(
                          hypotheses.map((v, j) =>
                            j === i ? e.target.value : v,
                          ),
                        )
                      }
                    />
                  </td>
                  <td className='py-1'>
                    {rangeText(forecast.chain[i], row.kind, none, (p50) =>
                      t(`${k}.noRange`, { p50 }),
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <label className='flex flex-col gap-1 text-sm'>
          <span className='text-ink-muted'>{t(`${k}.plan`)}</span>
          <textarea
            rows={2}
            className={inputCls}
            value={plan}
            onChange={(e) => setPlan(e.target.value)}
          />
        </label>
        <p className='flex flex-wrap items-center gap-3'>
          <button
            type='button'
            className={buttonCls}
            disabled={!!data.block || lock.isPending}
            onClick={() => lock.mutate({ hypotheses, decision_plan: plan })}
          >
            {t(`${k}.lock`)}
          </button>
          <span className={methodCls}>
            {t(`${k}.block.${data.block ?? 'none'}`)}
          </span>
        </p>
        <Outcome mutation={lock} success={t(`${k}.locked`)} />
      </div>
    </RememberedDetails>
  );
}

/** The result line of a write: the refusal, or the legacy success text. */
function Outcome({
  mutation,
  success,
}: {
  mutation: { isError: boolean; isSuccess: boolean; error: unknown };
  success: string;
}) {
  const { t } = useTranslation();
  if (mutation.isError)
    return (
      <p role='alert' className='text-xs text-status-problem'>
        {errorMessage(mutation.error, t('errors.generic'))}
      </p>
    );
  return mutation.isSuccess ? (
    <p role='status' className='text-xs text-status-ready'>
      {success}
    </p>
  ) : null;
}

function journalText(t: TFunction, entry: LearningJournalEntry) {
  return JOURNAL.filter(
    (f) => f.key !== 'date' && entry[f.key] != null && entry[f.key] !== '',
  )
    .map((f) => {
      const value = entry[f.key];
      const shown =
        f.type === 'yesno'
          ? t(`${k}.yesno.${value}`).toLowerCase()
          : String(value);
      return `${t(`${k}.journal.${f.key}`)} — ${shown}`;
    })
    .join('; ');
}

/** One fixed forecast (legacy `gllLockView`). */
function LockView({
  projectId,
  productId,
  view,
}: {
  projectId: string;
  productId: string;
  view: LearningLockView;
}) {
  const { t } = useTranslation();
  const none = t(`${k}.nodata`);
  const { lock, review } = view;
  const period = `${date(lock.period.start, t(`${k}.undefined`))} – ${date(lock.period.end, t(`${k}.undefined`))}`;
  const state = view.closed ? 'closed' : view.ended ? 'ended' : 'waiting';
  return (
    <RememberedDetails
      preference={`forecast-lock:${view.id}`}
      className='rounded-lg border border-line px-4 py-3'
    >
      <summary className='cursor-pointer text-sm'>
        <b>{t(`${k}.lockTitle`, { date: date(view.locked_at, none) })}</b>
        {t(`${k}.lockSummary`, {
          period,
          leads: rangeText(lock.derived.leads, 'count', none, (p50) =>
            t(`${k}.noRange`, { p50 }),
          ),
          state: t(`${k}.state.${state}`),
        })}
      </summary>
      <div className='mt-3 flex flex-col gap-3'>
        {!view.intact && <p className={methodCls}>{t(`${k}.tampered`)}</p>}
        <p className={methodCls}>
          {t(`${k}.lockedAt`, {
            at: new Date(view.locked_at).toLocaleString('ru-RU'),
            version: lock.model_version,
            niche: lock.niche,
            channel: lock.channel,
            plan: lock.decision_plan || '—',
          })}
        </p>
        <div className='overflow-x-auto'>
          <table className='w-full text-left text-sm'>
            <thead className='text-ink-muted'>
              <tr>
                <th className='py-1 pr-3 font-medium'>{t(`${k}.link`)}</th>
                <th className='py-1 pr-3 font-medium'>{t(`${k}.stage`)}</th>
                <th className='py-1 pr-3 font-medium'>
                  {t(`${k}.hypothesisShort`)}
                </th>
                <th className='py-1 pr-3 font-medium'>
                  {t(`${k}.aladdinRange`)}
                </th>
                <th className='py-1 font-medium'>{t(`${k}.fact`)}</th>
              </tr>
            </thead>
            <tbody>
              {LINKS.map((row, i) => {
                const item = lock.chain.find((c) => c.link === row.link);
                return (
                  <tr key={row.link} className='border-t border-line'>
                    <td className='py-1 pr-3'>{t(`${k}.links.${row.link}`)}</td>
                    <td className='py-1 pr-3'>
                      {row.stage ? t(`${k}.stages.${row.stage}`) : '—'}
                    </td>
                    <td className='py-1 pr-3'>
                      {fmt(item?.hypothesis, row.kind, '—')}
                    </td>
                    <td className='py-1 pr-3'>
                      {rangeText(item?.aladdin, row.kind, none, (p50) =>
                        t(`${k}.noRange`, { p50 }),
                      )}
                    </td>
                    <td className='py-1'>
                      {view.facts
                        ? fmt(view.facts[i], row.kind, none)
                        : t(`${k}.afterPeriod`)}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
        <h3 className='text-sm font-semibold'>{t(`${k}.journalStep`)}</h3>
        {view.journal.length === 0 ? (
          <p className={methodCls}>{t(`${k}.noEntries`)}</p>
        ) : (
          <ul className='flex list-disc flex-col gap-1 pl-5 text-sm'>
            {view.journal.map((item) => (
              <li key={item.id}>
                {date(item.entry.date ?? item.created_at, none)}:{' '}
                {journalText(t, item.entry)}
              </li>
            ))}
          </ul>
        )}
        {!view.closed && (
          <JournalForm
            projectId={projectId}
            productId={productId}
            lockId={view.id}
          />
        )}
        <h3 className='text-sm font-semibold'>{t(`${k}.reviewStep`)}</h3>
        {review ? (
          <ReviewPart projectId={projectId} productId={productId} view={view} />
        ) : (
          <p className={methodCls}>
            {t(`${k}.reviewLater`, { date: date(lock.period.end, none) })}
          </p>
        )}
      </div>
    </RememberedDetails>
  );
}

function JournalForm({
  projectId,
  productId,
  lockId,
}: {
  projectId: string;
  productId: string;
  lockId: string;
}) {
  const { t } = useTranslation();
  const empty = Object.fromEntries(JOURNAL.map((f) => [f.key, ''])) as Record<
    string,
    string
  >;
  const [values, setValues] = useState(empty);
  const add = useLearningAction(
    projectId,
    productId,
    (body: LearningJournalInput) =>
      unwrap(
        api.POST(
          '/api/projects/{id}/forecast/products/{product_id}/learning/{lock_id}/journal',
          {
            params: {
              path: { id: projectId, product_id: productId, lock_id: lockId },
            },
            body,
          },
        ),
      ),
  );
  const set = (key: string, value: string) =>
    setValues({ ...values, [key]: value });
  return (
    <div className='flex flex-col gap-2'>
      <div className='grid gap-2 sm:grid-cols-2'>
        {JOURNAL.map((f) => (
          <label key={f.key} className='flex flex-col gap-1 text-sm'>
            <span className='text-ink-muted'>{t(`${k}.journal.${f.key}`)}</span>
            {f.type === 'yesno' ? (
              <select
                className={inputCls}
                value={values[f.key]}
                onChange={(e) => set(f.key, e.target.value)}
              >
                <option value=''>{t(`${k}.yesno.unchecked`)}</option>
                <option value='yes'>{t(`${k}.yesno.yes`)}</option>
                <option value='no'>{t(`${k}.yesno.no`)}</option>
              </select>
            ) : (
              <input
                className={inputCls}
                type={f.type === 'date' ? 'date' : 'text'}
                inputMode={f.type === 'number' ? 'decimal' : undefined}
                value={values[f.key]}
                onChange={(e) => set(f.key, e.target.value)}
              />
            )}
          </label>
        ))}
      </div>
      <p>
        <button
          type='button'
          className={buttonCls}
          disabled={add.isPending}
          onClick={() =>
            add.mutate(values, { onSuccess: () => setValues(empty) })
          }
        >
          {t(`${k}.addEntry`)}
        </button>
      </p>
      <Outcome mutation={add} success={t(`${k}.entrySaved`)} />
    </div>
  );
}

const STATUS: Record<string, string> = {
  problem: 'problem',
  ok: 'ok',
  unconfirmed: 'unconfirmed',
  nodata: 'nodata',
};

/** A diagnosis step (legacy `gllDiagnose` steps). */
function stepText(
  t: TFunction,
  step: LearningStep,
  none: string,
): { title: string; status: string; text: string } {
  const s = `${k}.steps`;
  const link = (l: Parameters<typeof kindOf>[0]) => t(`${k}.links.${l}`);
  switch (step.kind) {
    case 'data':
      return {
        title: t(`${s}.data`),
        status: step.status,
        text: t(`${s}.dataReason.${step.reason}`),
      };
    case 'fact':
      return {
        title: t(`${s}.fact`),
        status: 'nodata',
        text: t(`${s}.factText`),
      };
    case 'result':
      return {
        title: t(`${s}.result`),
        status: 'ok',
        text: t(`${s}.${step.above ? 'above' : 'hit'}`),
      };
    case 'execution':
      return {
        title: t(`${s}.execution`),
        status: step.status,
        text: step.moderation_failed
          ? t(`${s}.moderation`)
          : step.status === 'problem'
            ? t(`${s}.underspent`, {
                spent: fmt(step.spent, 'money', none),
                budget: fmt(step.budget, 'money', none),
              })
            : step.spent != null
              ? t(`${s}.spent`, { spent: fmt(step.spent, 'money', none) })
              : t(`${s}.noSpend`),
      };
    case 'volume':
      if (step.status === 'nodata')
        return {
          title: t(`${s}.volume`),
          status: 'nodata',
          text: t(`${s}.volumeNodata`),
        };
      return {
        title: t(`${s}.volume`),
        status: step.status,
        text:
          step.status === 'problem'
            ? t(`${s}.volumeLow`, {
                p: fmt(step.p, 'rate', none),
                clicks: fmt(step.clicks, 'count', none),
                leads:
                  step.leads === 0
                    ? t(`${s}.zero`)
                    : t(`${s}.atMost`, { n: fmt(step.leads, 'count', none) }),
                chance: fmt(step.chance, 'rate', none),
              })
            : t(`${s}.volumeOk`, { chance: fmt(step.chance, 'rate', none) }),
      };
    case 'bounce':
      return {
        title: t(`${k}.stages.ask`),
        status: 'nodata',
        text:
          step.bounce != null
            ? t(`${s}.bounce`, { bounce: fmt(step.bounce / 100, 'rate', none) })
            : t(`${s}.bounceNodata`),
      };
    case 'link': {
      const kind: LearningValueKind = kindOf(step.link);
      const stage = LINKS.find((l) => l.link === step.link)?.stage;
      return {
        title: `${stage ? t(`${k}.stages.${stage}`) : ''} · ${link(step.link)}`,
        status: step.status,
        text:
          step.status === 'nodata'
            ? t(`${s}.linkNodata`)
            : step.status === 'problem'
              ? t(`${s}.linkLow`, {
                  link: link(step.link),
                  value: fmt(step.value, kind, none),
                  low: fmt(step.low, kind, none),
                  high: fmt(step.high, kind, none),
                })
              : t(`${s}.linkOk`, { value: fmt(step.value, kind, none) }),
      };
    }
    case 'external':
      return {
        title: t(`${s}.external`),
        status: step.status,
        text: step.text
          ? t(`${s}.externalFound`, { text: step.text })
          : t(`${s}.externalNone`),
      };
  }
}

/** «5. Решение» (legacy `gllDecision`). */
function decisionText(
  t: TFunction,
  d: LearningDecision,
  none: string,
): { title: string; text: string } {
  const s = `${k}.decision`;
  switch (d.kind) {
    case 'stop':
      return {
        title: t(`${s}.stop`),
        text: t(`${s}.stopText`, {
          what: t(`${s}.${d.sales ? 'sale' : 'lead'}`),
          allowed: fmt(d.allowed, 'money', none),
          chance: fmt(d.stop_chance, 'rate', none),
        }),
      };
    case 'scale':
      return { title: t(`${s}.scale`), text: t(`${s}.scaleText`) };
    case 'volume':
      return {
        title: t(`${s}.volume`),
        text:
          d.clicks_needed != null
            ? t(`${s}.volumeText`, {
                n: fmt(d.clicks_needed, 'count', none),
                more:
                  d.more != null
                    ? t(`${s}.more`, { n: fmt(d.more, 'count', none) })
                    : '',
              })
            : t(`${s}.volumeMore`),
      };
    case 'repeat':
      return { title: t(`${s}.volume`), text: t(`${s}.repeatText`) };
    case 'fix_measurement':
      return {
        title: t(`${s}.fixMeasurement`),
        text: t(`${s}.fixMeasurementText`),
      };
    case 'fix_execution':
      return {
        title: t(`${s}.fixExecution`),
        text: t(`${s}.fixExecutionText`),
      };
    case 'fix_link': {
      const stage = d.link ? LINKS.find((l) => l.link === d.link)?.stage : null;
      return {
        title: t(`${s}.fixLink`, {
          stage: stage ? t(`${k}.stages.${stage}`) : '',
        }),
        text: t(`${s}.fixLinkText`, {
          link: d.link ? t(`${k}.links.${d.link}`) : '',
        }),
      };
    }
    case 'nodata':
      return { title: t(`${s}.nodata`), text: t(`${s}.nodataText`) };
  }
}

/** «3–5. Разбор, обновление, решение» and «Закрыть цикл» (legacy `gllLockView` review). */
function ReviewPart({
  projectId,
  productId,
  view,
}: {
  projectId: string;
  productId: string;
  view: LearningLockView;
}) {
  const { t } = useTranslation();
  const none = t(`${k}.nodata`);
  const [changed, setChanged] = useState('');
  const close = useLearningAction(
    projectId,
    productId,
    (body: { changed: string }) =>
      unwrap(
        api.POST(
          '/api/projects/{id}/forecast/products/{product_id}/learning/{lock_id}/close',
          {
            params: {
              path: { id: projectId, product_id: productId, lock_id: view.id },
            },
            body,
          },
        ),
      ),
  );
  const review = view.review;
  if (!review) return null;
  const { diagnosis: d, update: u } = review;
  const decision = decisionText(t, review.decision, none);
  const rates = u.rates
    .map(({ link, update: r }) =>
      t(`${k}.rateUpdate`, {
        link: t(`${k}.links.${link}`),
        prior: fmt(r.prior, 'rate', none),
        weight: fmt(r.weight, 'count', none),
        k: fmt(r.k, 'count', none),
        n: fmt(r.n, 'count', none),
        mean: fmt(r.mean, 'rate', none),
        p10: fmt(r.p10, 'rate', none),
        p90: fmt(r.p90, 'rate', none),
      }),
    )
    .join('; ');
  const miss = d.miss
    ? t(`${k}.miss.${d.miss}`)
    : d.outcome === 'hit' || d.outcome === 'above'
      ? t(`${k}.noMiss`)
      : t(`${k}.missUnknown`);
  return (
    <div className='flex flex-col gap-2 text-sm'>
      <ol className='flex list-decimal flex-col gap-1 pl-5'>
        {withListKeys(d.steps).map(({ item: step, key }) => {
          const s = stepText(t, step, none);
          return (
            <li key={key}>
              <b>{s.title}</b> — {t(`${k}.status.${STATUS[s.status]}`)}.{' '}
              {s.text}
            </li>
          );
        })}
      </ol>
      <p>
        <b>{t(`${k}.missType`)}</b> {miss}
      </p>
      <p>
        <b>{t(`${k}.updateStep`)}</b> {rates || none}.{' '}
        {t(`${k}.coverage`, {
          hits: u.coverage.hits,
          total: u.coverage.total,
          hypothesis: u.sources.hypothesis,
          aladdin: u.sources.aladdin,
        })}
      </p>
      <p>
        <b>{t(`${k}.decisionStep`)}</b> {decision.title}. {decision.text}
      </p>
      {view.closed ? (
        <p className={methodCls}>
          {t(`${k}.closed`, {
            date: date(view.closed.closed_at, none),
            changed: view.closed.changed || '—',
          })}
        </p>
      ) : (
        <div className='flex flex-col gap-2'>
          <label className='flex flex-col gap-1'>
            <span className='text-ink-muted'>{t(`${k}.changed`)}</span>
            <textarea
              rows={2}
              className={inputCls}
              value={changed}
              onChange={(e) => setChanged(e.target.value)}
            />
          </label>
          <p>
            <button
              type='button'
              className={buttonCls}
              disabled={close.isPending}
              onClick={() => close.mutate({ changed })}
            >
              {t(`${k}.close`)}
            </button>
          </p>
          <Outcome mutation={close} success={t(`${k}.closedSaved`)} />
        </div>
      )}
    </div>
  );
}

/** «6. База знаний» (legacy `gllKnowledgeView`). */
function Knowledge({ rows }: { rows: LearningKnowledgeRow[] }) {
  const { t } = useTranslation();
  const none = t(`${k}.nodata`);
  const h = `${k}.knowledge`;
  return (
    <RememberedDetails
      preference='learning-loop:Knowledge'
      className='rounded-lg border border-line px-4 py-3'
    >
      <summary className='cursor-pointer text-sm font-semibold'>
        {t(`${h}.title`)}
      </summary>
      {rows.length === 0 ? (
        <p className={`mt-3 ${methodCls}`}>{t(`${h}.empty`)}</p>
      ) : (
        <div className='mt-3 flex flex-col gap-2'>
          <div className='overflow-x-auto'>
            <table className='w-full text-left text-sm'>
              <thead className='text-ink-muted'>
                <tr>
                  {[
                    'niche',
                    'cycles',
                    'hits',
                    'calibration',
                    'weights',
                    'ctr',
                    'site',
                    'sale',
                    'misses',
                  ].map((c) => (
                    <th key={c} className='py-1 pr-3 font-medium'>
                      {t(`${h}.${c}`)}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {rows.map((row) => (
                  <tr
                    key={`${row.niche}/${row.channel}`}
                    className='border-t border-line'
                  >
                    <td className='py-1 pr-3'>
                      {row.niche} / {row.channel}
                    </td>
                    <td className='py-1 pr-3'>{row.cycles}</td>
                    <td className='py-1 pr-3'>
                      {row.total
                        ? t(`${h}.hitsOf`, { hits: row.hits, total: row.total })
                        : none}
                    </td>
                    <td className='py-1 pr-3'>
                      ×{fmt(row.calibration, 'count', none)}
                    </td>
                    <td className='py-1 pr-3'>
                      {fmt(row.weights.hypothesis, 'rate', none)} /{' '}
                      {fmt(row.weights.aladdin, 'rate', none)}
                    </td>
                    <td className='py-1 pr-3'>
                      {fmt(row.norms.ctr, 'rate', none)}
                    </td>
                    <td className='py-1 pr-3'>
                      {fmt(row.norms.site_conversion, 'rate', none)}
                    </td>
                    <td className='py-1 pr-3'>
                      {fmt(row.norms.sale_conversion, 'rate', none)}
                    </td>
                    <td className='py-1'>
                      {row.misses
                        .map((m) => `${t(`${k}.miss.${m.miss}`)} — ${m.count}`)
                        .join(', ') || '—'}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className={methodCls}>{t(`${h}.note`)}</p>
        </div>
      )}
    </RememberedDetails>
  );
}
