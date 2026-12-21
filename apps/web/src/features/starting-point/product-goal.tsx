import { LeadEconomicLimits } from '../evaluation/lead-economic-limits';
import {
  type ProductGoal,
  type ProductGoalMetric,
  type ProductGoalMode,
  unwrap,
} from '@guru/api-client';
import {
  type QueryFilters,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import {
  Alert,
  Button,
  SelectField,
  Skeleton,
  TextAreaField,
  TextField,
} from '../../components/ui';
import { api, errorMessage, productGoalQuery } from '../../lib/api';
import {
  conflictDetails,
  decimalOrNull,
  orNull,
  useSerial,
} from '../../lib/autosave';
import { blockAnchor } from './company-foundation-model';
import { fieldError } from './field-error';

const METRICS: ProductGoalMetric[] = [
  'leads',
  'sales',
  'revenue',
  'profit',
  'roi',
];
const COUNT: ProductGoalMetric[] = ['leads', 'sales'];
const MONEY: ProductGoalMetric[] = ['revenue', 'profit'];
/** Debounce of typing before a save, as legacy's autosave. */
const SAVE_DELAY_MS = 600;

type Detail = {
  range: string;
  weekly: string;
  description: string;
  allowed_cost: string;
};
type Draft = {
  metric: ProductGoalMetric | '';
  mode: ProductGoalMode;
  start: string;
  end: string;
  weeks: string;
  budget: string;
  planned_sales: string;
  /** By metric key; "" = typed before any metric was chosen. */
  details: Record<string, Detail>;
};
type Note = 'idle' | 'saving' | 'saved' | 'draft' | 'error';

function savedNote(goal: ProductGoal): Note {
  if (goal.version === 0) return 'idle';
  return goal.plan.valid ? 'saved' : 'draft';
}

const s = (v?: string | null) => v ?? '';
const EMPTY: Detail = {
  range: '',
  weekly: '',
  description: '',
  allowed_cost: '',
};

function toDraft(g: ProductGoal): Draft {
  return {
    metric: g.metric ?? '',
    mode: g.mode,
    start: s(g.start),
    end: s(g.end),
    weeks: s(g.weeks),
    budget: s(g.budget),
    planned_sales: s(g.planned_sales),
    details: Object.fromEntries(
      g.details.map((d) => [
        d.metric ?? '',
        {
          range: s(d.range),
          weekly: s(d.weekly),
          description: s(d.description),
          allowed_cost: s(d.allowed_cost),
        },
      ]),
    ),
  };
}

/** The target is per 7 days: weekly mode, except «Окупаемость». */
const weeklySlot = (d: Draft) => d.mode === 'weekly' && d.metric !== 'roi';
const detailOf = (d: Draft) => d.details[d.metric] ?? EMPTY;
const slotOf = (d: Draft) => (weeklySlot(d) ? 'weekly' : 'range');

function bodyOf(d: Draft) {
  const det = detailOf(d);
  return {
    metric: d.metric || null,
    mode: d.mode,
    start: orNull(d.start),
    end: orNull(d.end),
    weeks: decimalOrNull(d.weeks),
    budget: decimalOrNull(d.budget),
    planned_sales: decimalOrNull(d.planned_sales),
    target: decimalOrNull(det[slotOf(d)]),
    description: orNull(det.description),
    allowed_cost: decimalOrNull(det.allowed_cost),
  };
}

const numbers = new Intl.NumberFormat('ru-RU', { maximumFractionDigits: 2 });
const dates = new Intl.DateTimeFormat('ru-RU', {
  day: '2-digit',
  month: '2-digit',
  year: 'numeric',
  timeZone: 'UTC',
});
const num = (v: string) => numbers.format(Number(v));
const day = (iso: string) => dates.format(new Date(`${iso}T00:00:00Z`));

/** Gate 0 «Бизнес-цель · Продукт/Услуга» for the selected product (docs/domain/01-gates-0-2.md). */
export function ProductGoalSection({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const query = useQuery(productGoalQuery(projectId, productId));
  return (
    <section
      id={blockAnchor('product-goal')}
      className='flex flex-col gap-4 rounded-xl border border-line bg-surface px-5 py-4'
      aria-label={t('startingPoint.productGoal.title')}
    >
      {query.isError ? (
        <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
      ) : query.data ? (
        <Editor
          key={JSON.stringify([projectId, productId])}
          projectId={projectId}
          productId={productId}
          initial={query.data}
        />
      ) : (
        <Skeleton className='h-40 w-full rounded-lg' />
      )}
    </section>
  );
}

function useProductGoalDraft(
  projectId: string,
  productId: string,
  initial: ProductGoal,
) {
  const queryClient = useQueryClient();
  const serial = useSerial();
  const [goal, setGoal] = useState(initial);
  const [draft, setDraftState] = useState<Draft>(() => toDraft(initial));
  const [note, setNote] = useState<Note>(() => savedNote(initial));
  const [error, setError] = useState<unknown>(null);
  const latest = useRef(initial);
  const conflicted = useRef(false);
  const draftRef = useRef(draft);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  const remember = (saved: ProductGoal) => {
    const changed = saved.version > latest.current.version;
    latest.current = saved;
    setGoal(saved);
    queryClient.setQueryData<ProductGoal>(
      productGoalQuery(projectId, productId).queryKey,
      (cached) => (!cached || cached.version <= saved.version ? saved : cached),
    );
    if (!changed) return;

    // Company forecasts also use individual product budgets.
    const dependents: QueryFilters = {
      queryKey: ['project', projectId],
      predicate: ({ queryKey: [, , feature, scope, id] }) => {
        switch (feature) {
          case 'forecast':
            return (
              scope === 'company' || (scope === 'product' && id === productId)
            );
          case 'unit-economics':
            return scope === undefined || scope === productId;
          case 'report':
            return (
              (scope === 'baseline' || scope === 'sections') && id === productId
            );
          default:
            return false;
        }
      },
    };
    void queryClient
      .cancelQueries(dependents)
      .then(() => queryClient.invalidateQueries(dependents));
  };

  const run = () =>
    void serial(async () => {
      if (conflicted.current) return;
      const submitted = draftRef.current;
      setError(null);
      try {
        const result = await unwrap(
          api.PUT('/api/projects/{id}/products/{product_id}/goal', {
            params: {
              path: { id: projectId, product_id: productId },
              header: { 'If-Match': String(latest.current.version) },
            },
            body: bodyOf(submitted),
          }),
        );
        remember(result);
        if (draftRef.current === submitted) setNote(savedNote(result));
      } catch (err) {
        const current = conflictDetails<ProductGoal>(err)?.current;
        if (current) {
          conflicted.current = true;
          clearTimeout(timer.current);
          timer.current = undefined;
          remember(current);
        }
        setError(err);
        setNote('error');
      }
    });

  // Send a pending edit when leaving the form within the app.
  useEffect(
    () => () => {
      if (timer.current !== undefined) {
        clearTimeout(timer.current);
        run();
      }
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [],
  );

  const update = (next: Draft, now = false) => {
    draftRef.current = next;
    setDraftState(next);
    if (conflicted.current) return;
    setNote('saving');
    clearTimeout(timer.current);
    if (now) {
      timer.current = undefined;
      run();
    } else {
      timer.current = setTimeout(() => {
        timer.current = undefined;
        run();
      }, SAVE_DELAY_MS);
    }
  };
  const flush = () => {
    if (timer.current === undefined) return;
    clearTimeout(timer.current);
    timer.current = undefined;
    run();
  };
  const set = (patch: Partial<Draft>, now = false) =>
    update({ ...draftRef.current, ...patch }, now);
  const setDetail = (patch: Partial<Detail>) => {
    const d = draftRef.current;
    set({
      details: { ...d.details, [d.metric]: { ...detailOf(d), ...patch } },
    });
  };
  const chooseMetric = (metric: ProductGoalMetric | '') => {
    const d = draftRef.current;
    const details = { ...d.details };
    if (metric && !details[metric] && d.metric === '' && details['']) {
      details[metric] = details[''];
      delete details[''];
    }
    set({ metric, details }, true);
  };

  const setTarget = (value: string) =>
    setDetail({ [slotOf(draftRef.current)]: value });

  const conflict = conflictDetails<ProductGoal>(error)?.current;
  const acceptSavedVersion = () => {
    if (!conflicted.current) return;
    conflicted.current = false;
    draftRef.current = toDraft(latest.current);
    setDraftState(draftRef.current);
    setError(null);
    setNote(savedNote(latest.current));
  };
  const saveDraftVersion = () => {
    if (!conflicted.current) return;
    conflicted.current = false;
    setNote('saving');
    run();
  };

  return {
    conflict,
    acceptSavedVersion,
    saveDraftVersion,
    goal,
    draft,
    note,
    error,
    flush,
    set,
    setDetail,
    chooseMetric,
    setTarget,
  };
}

function describeGoalTarget(
  draft: Draft,
  t: ReturnType<typeof useTranslation>['t'],
) {
  const k = 'startingPoint.productGoal';
  const metric = draft.metric;
  const kind = !metric
    ? 'none'
    : COUNT.includes(metric)
      ? 'count'
      : MONEY.includes(metric)
        ? 'money'
        : 'rate';
  const targetLabel = !metric
    ? t(`${k}.target.none`)
    : metric === 'roi'
      ? t(`${k}.target.roi`)
      : t(`${k}.target.${metric}`) +
        t(weeklySlot(draft) ? `${k}.target.perWeek` : `${k}.target.perPeriod`) +
        (kind === 'money' ? t(`${k}.target.rub`) : '');
  return { metric, kind, targetLabel };
}

function Editor({
  projectId,
  productId,
  initial,
}: {
  projectId: string;
  productId: string;
  initial: ProductGoal;
}) {
  const { t } = useTranslation();
  const k = 'startingPoint.productGoal';
  const {
    goal,
    draft: localDraft,
    note,
    error,
    conflict,
    acceptSavedVersion,
    saveDraftVersion,
    flush,
    set,
    setDetail,
    chooseMetric,
    setTarget,
  } = useProductGoalDraft(projectId, productId, initial);
  const [showSaved, setShowSaved] = useState(false);
  const previewSaved = !!conflict && showSaved;
  const draft = previewSaved ? toDraft(conflict) : localDraft;
  const { metric, kind, targetLabel } = describeGoalTarget(draft, t);
  const detail = detailOf(draft);
  const weekly = draft.mode === 'weekly';
  const problem = (field: string) => {
    if (conflict && !previewSaved) return undefined;
    const p = goal.plan.errors.find((e) => e.field === field);
    return (
      fieldError(error, field) ??
      (p ? t(`${k}.problems.${p.problem}`) : undefined)
    );
  };

  return (
    <>
      <header className='flex flex-wrap items-center justify-between gap-2'>
        <h2 className='text-sm font-semibold'>{t(`${k}.title`)}</h2>
        <span role='status' className='text-xs text-ink-muted'>
          {t(`${k}.state.${note === 'saving' ? 'saving' : note}`)}
        </span>
      </header>
      {conflict && (
        <Alert>
          <p>{t(`${k}.conflict.message`)}</p>
          <div className='mt-2 flex flex-wrap gap-2'>
            <Button
              variant='secondary'
              onClick={() => setShowSaved(!showSaved)}
            >
              {t(`${k}.conflict.${previewSaved ? 'showDraft' : 'showSaved'}`)}
            </Button>
            <Button
              variant='secondary'
              onClick={() => {
                setShowSaved(false);
                acceptSavedVersion();
              }}
            >
              {t(`${k}.conflict.useSaved`)}
            </Button>
            <Button
              onClick={() => {
                setShowSaved(false);
                saveDraftVersion();
              }}
            >
              {t(`${k}.conflict.saveDraft`)}
            </Button>
          </div>
        </Alert>
      )}
      <form
        noValidate
        onSubmit={(e) => {
          e.preventDefault();
          flush();
        }}
      >
        <fieldset className='flex min-w-0 flex-col gap-4' disabled={!!conflict}>
          <SelectField
            label={t(`${k}.fields.metric`)}
            value={metric}
            onChange={(e) =>
              chooseMetric(e.target.value as ProductGoalMetric | '')
            }
          >
            <option value=''>{t(`${k}.chooseMetric`)}</option>
            {METRICS.map((m) => (
              <option key={m} value={m}>
                {t(`${k}.metrics.${m}`)}
              </option>
            ))}
          </SelectField>
          <SelectField
            label={t(`${k}.fields.mode`)}
            value={draft.mode}
            onChange={(e) =>
              set({ mode: e.target.value as ProductGoalMode }, true)
            }
          >
            <option value='weekly'>{t(`${k}.modes.weekly`)}</option>
            <option value='range'>{t(`${k}.modes.range`)}</option>
          </SelectField>
          <TextField
            label={targetLabel}
            type='number'
            inputMode={kind === 'count' ? 'numeric' : 'decimal'}
            step={kind === 'count' ? 1 : 0.01}
            min={kind === 'rate' ? undefined : kind === 'count' ? 1 : 0}
            value={detail[slotOf(draft)]}
            error={problem('target')}
            onChange={(e) => setTarget(e.target.value)}
            onBlur={flush}
          />
          {metric && metric !== 'sales' && (
            <TextField
              label={t(`${k}.fields.plannedSales`)}
              hint={t(`${k}.plannedSalesHint`)}
              type='number'
              inputMode='numeric'
              min={1}
              step={1}
              value={draft.planned_sales}
              error={problem('planned_sales')}
              onChange={(e) => set({ planned_sales: e.target.value })}
              onBlur={flush}
            />
          )}
          <TextAreaField
            label={t(`${k}.fields.description`)}
            placeholder={t(`${k}.descriptionPlaceholder`)}
            value={detail.description}
            error={fieldError(error, 'description')}
            onChange={(e) => setDetail({ description: e.target.value })}
            onBlur={flush}
          />
          <TextField
            label={t(`${k}.fields.start`)}
            type='date'
            min='0001-01-01'
            max='9999-12-31'
            value={draft.start}
            onChange={(e) => set({ start: e.target.value }, true)}
          />
          {weekly ? (
            <TextField
              label={t(`${k}.fields.weeks`)}
              type='number'
              inputMode='numeric'
              min={1}
              step={1}
              value={draft.weeks}
              error={problem('weeks')}
              onChange={(e) => set({ weeks: e.target.value })}
              onBlur={flush}
            />
          ) : (
            <TextField
              label={t(`${k}.fields.end`)}
              type='date'
              min='0001-01-01'
              max='9999-12-31'
              value={draft.end}
              error={problem('end')}
              onChange={(e) => set({ end: e.target.value }, true)}
            />
          )}
          <TextField
            label={t(`${k}.fields.budget`)}
            type='number'
            inputMode='decimal'
            min={0}
            step={0.01}
            placeholder={t(`${k}.budgetPlaceholder`)}
            value={draft.budget}
            error={problem('budget')}
            onChange={(e) => set({ budget: e.target.value })}
            onBlur={flush}
          />
          <TextField
            label={t(`${k}.fields.allowedCost`)}
            type='number'
            inputMode='decimal'
            min={0}
            step={0.01}
            placeholder={t(`${k}.allowedCostPlaceholder`)}
            value={detail.allowed_cost}
            error={problem('allowed_cost')}
            onChange={(e) => setDetail({ allowed_cost: e.target.value })}
            onBlur={flush}
          />
        </fieldset>
      </form>
      <PlanSummary goal={goal} projectId={projectId} />
    </>
  );
}

/** «План на период» for the saved goal; every number comes from the API. */
function PlanSummary({
  goal,
  projectId,
}: {
  goal: ProductGoal;
  projectId: string;
}) {
  const { t } = useTranslation();
  const k = 'startingPoint.productGoal';
  const { plan, metric } = goal;
  const count = metric === 'leads' || metric === 'sales';
  const amount = (v: string, m: ProductGoalMetric | null | undefined) =>
    m === 'leads' || m === 'sales'
      ? t(`${k}.count.${m}`, { count: Number(v), value: num(v) })
      : m === 'roi'
        ? t(`${k}.rate`, { value: num(v) })
        : t(`${k}.money`, { value: num(v) });
  const money = (v: string) => t(`${k}.money`, { value: num(v) });
  const weeksError = plan.errors.find((e) => e.field === 'weeks');
  const unit = metric === 'sales' ? 'Sales' : 'Leads';
  return (
    <div className='flex flex-col gap-3'>
      <WeeklyPlanTargets
        k={k}
        plan={plan}
        amount={amount}
        metric={metric}
        goal={goal}
        weeksError={weeksError}
      />
      {count ? (
        <dl className='grid gap-2 text-sm sm:grid-cols-2'>
          <div>
            <dt className='text-xs text-ink-muted'>
              {t(`${k}.finance.cost${unit}`)}
            </dt>
            <dd>
              {plan.cost_per_result
                ? t(`${k}.finance.upTo`, { value: money(plan.cost_per_result) })
                : !plan.has_plan
                  ? t(`${k}.finance.needPlan`)
                  : t(`${k}.finance.needBudget`)}
            </dd>
          </div>
          <div>
            <dt className='text-xs text-ink-muted'>
              {t(`${k}.finance.limit`)}
            </dt>
            <dd>
              {metric === 'sales' &&
              goal.order_economics?.limits.allowed_cpa != null
                ? money(String(goal.order_economics.limits.allowed_cpa))
                : t(`${k}.finance.limit${unit}`)}
            </dd>
            <dd className='text-xs text-ink-muted'>
              {goal.order_economics?.limits.break_even_cpa != null &&
                metric === 'sales' &&
                t('analytics.unitEconomics.order.break_even_value', {
                  value: money(
                    String(goal.order_economics.limits.break_even_cpa),
                  ),
                })}
            </dd>
          </div>
        </dl>
      ) : null}
      {metric === 'leads' && (
        <LeadEconomicLimits projectId={projectId} productId={goal.product_id} />
      )}
      {plan.budget_need && goal.allowed_cost && (
        <p className='rounded-lg bg-canvas p-3 text-sm'>
          {t(`${k}.budgetNote`, {
            cost: money(goal.allowed_cost),
            need: money(plan.budget_need),
          })}
        </p>
      )}
      <p className='text-xs text-ink-muted'>{t(`${k}.hint`)}</p>
    </div>
  );
}

function WeeklyPlanTargets({
  k,
  plan,
  amount,
  metric,
  goal,
  weeksError,
}: {
  k: string;
  plan: ProductGoal['plan'];
  amount: (v: string, m: ProductGoalMetric | null | undefined) => string;
  metric: ProductGoalMetric | null | undefined;
  goal: ProductGoal;
  weeksError: ProductGoal['plan']['errors'][number] | undefined;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-col gap-1 rounded-lg bg-canvas p-3'>
      <h3 className='text-sm'>{t(`${k}.plan.title`)}</h3>
      <strong className='text-2xl font-semibold'>
        {plan.has_plan && plan.total
          ? amount(plan.total, metric)
          : t(`${k}.plan.none`)}
      </strong>
      <p className='text-sm'>
        {plan.has_plan && goal.start && plan.end
          ? `${day(goal.start)} – ${day(plan.end)}${t(plan.weekly_target ? `${k}.plan.everyWeek` : `${k}.plan.wholePeriod`)}`
          : plan.missing.length
            ? t(`${k}.plan.fill`, {
                fields: plan.missing
                  .map((m) => t(`${k}.plan.missing.${m}`))
                  .join(', '),
              })
            : weeksError
              ? t(`${k}.problems.${weeksError.problem}`)
              : ''}
      </p>
      {plan.weeks.length > 0 && plan.value && (
        <ul
          aria-label={t(`${k}.plan.weeks`)}
          className='mt-1 flex flex-col gap-0.5 text-xs'
        >
          {plan.weeks.map((w, i) => (
            <li key={w.from}>
              {plan.weeks_gap && i === plan.weeks.length - 1 && (
                <span className='block'>…</span>
              )}
              {day(w.from)} – {day(w.to)} ·{' '}
              <b>≥ {amount(plan.value!, metric)}</b>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
