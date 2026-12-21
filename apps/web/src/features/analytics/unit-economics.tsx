import { LifecycleSummary } from './customer-lifecycle';
import { LeadEconomicLimits } from '../evaluation/lead-economic-limits';
import {
  Disclosure as RememberedDetails,
  useRememberedDisclosure,
} from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import {
  type ProductUnitEconomics,
  type UnitEconomics,
  type UnitEconomicsProduct,
  type UnitIssue,
  type UnitModel,
  type UnitRowResult,
  unwrap,
} from '@guru/api-client';
import { queryOptions, useQuery } from '@tanstack/react-query';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Card, Skeleton } from '../../components/ui';
import {
  api,
  errorMessage,
  meQuery,
  productFoundationQuery,
} from '../../lib/api';
import { reportFactHash } from '../evaluation/active-tool';
import { useOpenTarget } from '../navigator/use-open-target';
import { jump } from '../starting-point/company-foundation-model';
import { StatusPill } from '../starting-point/status-pill';
import { useUnitEconomicsAutosave } from './unit-economics-autosave';
import {
  addRow,
  amount,
  CATEGORIES,
  complete,
  csv,
  download,
  errorsByPath,
  type FullModel,
  goalDate,
  issueText,
  markupFactor,
  money,
  removeRow,
  ROUNDS,
  type RowKind,
  setPath,
  type Translate,
  UNITS,
  viewState,
} from './unit-economics-view';

const pk = 'analytics.unitEconomics';
const inputClass =
  'w-full rounded-lg border border-line bg-surface px-2 py-1.5 text-sm text-ink aria-[invalid=true]:border-status-problem';
const smallButton =
  'rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50';

const unitEconomicsQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'unit-economics'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/unit-economics', {
          params: { path: { id: projectId } },
        }),
      ),
  });

const productUnitEconomicsQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'unit-economics', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/unit-economics', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

/**
 * Gate 1 «Юнит-экономика · Продукт/Услуга» (docs/domain/01-gates-0-2.md «Юнит-экономика · Продукт/Услуга»):
 * the header over directions, the Brown calculator of a product and «Источники выбранного продукта».
 */
export function UnitEconomicsBlock({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const list = useQuery(unitEconomicsQuery(projectId));
  const [showAll, setShowAll] = useState(false);
  const [open, setOpen] = useRememberedDisclosure(
    'unit-economics-open-product',
    productId,
  );

  if (list.isError)
    return <Alert>{errorMessage(list.error, t('errors.generic'))}</Alert>;
  if (!list.data) return <Skeleton className='h-24 w-full rounded-xl' />;
  const data = list.data;
  const all = [
    ...data.directions.flatMap((d) => d.products),
    ...data.ungrouped,
  ];
  const selected = all.find((p) => p.id === productId);

  return (
    <Card className='p-0' id='unit-economics-block'>
      <RememberedDetails
        preference='unit-economics:UnitEconomicsBlock'
        className='group'
        open
      >
        <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4'>
          <span>
            <span className='block font-semibold'>{t(`${pk}.title`)}</span>
            <small className='text-xs text-ink-muted'>
              {t(`${pk}.progress`, {
                readyDirections: data.ready_directions,
                directions: data.directions.length,
                readyProducts: data.ready_products,
                products: data.products,
              })}
            </small>
          </span>
          <StatusPill status={data.status} />
        </summary>
        <div className='flex flex-col gap-4 border-t border-line px-5 py-4'>
          <label className='flex items-start gap-2 text-sm'>
            <input
              type='checkbox'
              className='mt-1'
              checked={showAll}
              onChange={(e) => setShowAll(e.target.checked)}
            />
            <span>
              <span className='block font-medium'>{t(`${pk}.showAll`)}</span>
              <small className='text-xs text-ink-muted'>
                {t(`${pk}.showAllHint`)}
              </small>
            </span>
          </label>
          {showAll ? (
            <Directions
              data={data}
              open={open}
              setOpen={setOpen}
              projectId={projectId}
            />
          ) : (
            selected && (
              <ProductRow
                product={selected}
                projectId={projectId}
                open
                onToggle={() => {}}
                fixed
              />
            )
          )}
          {selected && (
            <LifecycleSummary
              projectId={projectId}
              productId={productId}
              stage='advocate'
            />
          )}
        </div>
      </RememberedDetails>
    </Card>
  );
}

function Directions({
  data,
  open,
  setOpen,
  projectId,
}: {
  data: UnitEconomics;
  open: string;
  setOpen: (id: string) => void;
  projectId: string;
}) {
  const { t } = useTranslation();
  const groups = [
    ...data.directions.map((d) => ({
      id: d.id,
      name: d.name,
      status: d.status,
      products: d.products,
    })),
    ...(data.ungrouped.length
      ? [
          {
            id: '',
            name: t(`${pk}.noDirection`),
            status: null,
            products: data.ungrouped,
          },
        ]
      : []),
  ];
  return (
    <div className='flex flex-col gap-3'>
      {groups.map((g) => (
        <section
          key={g.id || 'ungrouped'}
          className='rounded-xl border border-line'
        >
          <header className='flex items-center justify-between gap-3 px-4 py-3'>
            <span className='text-sm font-semibold'>{g.name}</span>
            {g.status && <StatusPill status={g.status} />}
          </header>
          <div className='flex flex-col gap-2 border-t border-line px-4 py-3'>
            {g.products.length ? (
              g.products.map((p) => (
                <ProductRow
                  key={p.id}
                  product={p}
                  projectId={projectId}
                  open={open === p.id}
                  onToggle={() => setOpen(open === p.id ? '' : p.id)}
                />
              ))
            ) : (
              <p className='text-sm text-ink-muted'>{t(`${pk}.noProducts`)}</p>
            )}
          </div>
        </section>
      ))}
    </div>
  );
}

function ProductRow({
  product,
  projectId,
  open,
  onToggle,
  fixed = false,
}: {
  product: UnitEconomicsProduct;
  projectId: string;
  open: boolean;
  onToggle: () => void;
  fixed?: boolean;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-col gap-3'>
      <div className='flex flex-wrap items-center justify-between gap-3 rounded-lg bg-surface-muted px-3 py-2'>
        <span>
          <span className='block text-sm font-medium'>{product.name}</span>
          <small className='text-xs text-ink-muted'>
            {product.direction
              ? t(`${pk}.direction`, { name: product.direction })
              : t(`${pk}.noDirection`)}
          </small>
        </span>
        <span className='flex items-center gap-2'>
          <StatusPill status={product.status} />
          {!fixed && (
            <button type='button' className={smallButton} onClick={onToggle}>
              {open ? t(`${pk}.close`) : t(`${pk}.open`)}
            </button>
          )}
        </span>
      </div>
      {open && (
        <Calculator
          key={product.id}
          projectId={projectId}
          productId={product.id}
        />
      )}
    </div>
  );
}

function Calculator({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const user = useQuery(meQuery);
  const server = useQuery(productUnitEconomicsQuery(projectId, productId));
  if (server.isError || user.isError)
    return (
      <Alert>
        {errorMessage(server.error ?? user.error, t('errors.generic'))}
      </Alert>
    );
  if (!server.data || !user.data)
    return <Skeleton className='h-40 w-full rounded-xl' />;
  return (
    <CalculatorEditor
      key={user.data.id}
      userId={user.data.id}
      projectId={projectId}
      productId={productId}
      data={server.data}
    />
  );
}

function CalculatorEditor({
  userId,
  projectId,
  productId,
  data,
}: {
  userId: string;
  projectId: string;
  productId: string;
  data: ProductUnitEconomics;
}) {
  const { t } = useTranslation();
  const [importError, setImportError] = useState<string | null>(null);
  const save = useUnitEconomicsAutosave(userId, projectId, productId, data);
  const { model, change } = save;
  const set = (path: string, value: string, now = false) =>
    change(setPath(model, path, value), now);
  const add = (kind: RowKind) => change(addRow(model, kind), true);
  const remove = (kind: RowKind, id: string) =>
    change(removeRow(model, kind, id), true);

  const tr: Translate = (key, options) => t(key, options);
  const calc = data.calc;
  const errors = errorsByPath(calc.errors);
  const nodata = t(`${pk}.nodata`);
  const field = (
    path: string,
    label: string,
    hint: string,
    opts: FieldOpts = {},
  ) => (
    <Field
      key={path}
      label={label}
      hint={hint}
      error={
        errors.get(path)
          ? issueText(errors.get(path) as UnitIssue, tr, pk)
          : undefined
      }
      value={get(model, path)}
      onChange={(v) => set(path, v)}
      {...opts}
    />
  );
  const select = (
    path: string,
    label: string,
    hint: string,
    options: [string, string][],
    now = true,
  ) => (
    <label key={path} className='flex flex-col gap-1 text-sm'>
      <span className='font-medium'>{label}</span>
      <small className='text-xs text-ink-muted'>{hint}</small>
      <select
        className={inputClass}
        value={get(model, path)}
        onChange={(e) => set(path, e.target.value, now)}
      >
        {options.map(([v, l]) => (
          <option key={v} value={v}>
            {l}
          </option>
        ))}
      </select>
    </label>
  );
  const h = (key: string) => t(`${pk}.hints.${key}`);
  const unitOptions = (units: readonly string[]): [string, string][] =>
    units.map((u) => [u, u]);
  const p = model.product;
  const factor = markupFactor(model);
  const state = viewState(calc);

  const importJson = async (file: File) => {
    setImportError(null);
    try {
      const parsed = JSON.parse(await file.text()) as UnitModel;
      if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
        throw new Error(t(`${pk}.check.invalidImport`));
      }
      complete(parsed);
      change(parsed, true);
    } catch (e) {
      setImportError(
        t(`${pk}.check.importError`, {
          message: e instanceof Error ? e.message : String(e),
        }),
      );
    }
  };

  return (
    <div className='flex flex-col gap-4'>
      {importError && <Alert>{importError}</Alert>}
      {save.error && (
        <Alert>
          <p>
            {save.conflict
              ? t(`${pk}.check.saveConflict`)
              : errorMessage(save.error, t('errors.generic'))}
          </p>
          <button
            type='button'
            className={smallButton}
            onClick={save.conflict ? save.useSaved : save.retry}
          >
            {t(`${pk}.check.${save.conflict ? 'discardDraft' : 'retrySave'}`)}
          </button>
        </Alert>
      )}

      <EconomicsPlanFields
        data={data}
        nodata={nodata}
        field={field}
        select={select}
        calc={calc}
      />

      <Phase title={t(`${pk}.cost.title`)} note={t(`${pk}.cost.note`)}>
        <h3 className='text-sm font-semibold'>{t(`${pk}.cost.perUnit`)}</h3>
        {p.individual.map((x, i) => (
          <Line
            key={x.id}
            title={t(`${pk}.cost.individual`)}
            onRemove={() => remove('individual', x.id)}
          >
            <div className='grid gap-3 sm:grid-cols-2'>
              {field(
                `product.individual.${i}.name`,
                t(`${pk}.cost.name`),
                h('name'),
                { type: 'text' },
              )}
              {field(
                `product.individual.${i}.amount`,
                t(`${pk}.cost.individualAmount`),
                h('amount'),
              )}
            </div>
          </Line>
        ))}
        <AddButton onClick={() => add('individual')}>
          {t(`${pk}.cost.addIndividual`)}
        </AddButton>

        <DetailedCostInputs
          p={p}
          model={model}
          calc={calc}
          remove={remove}
          field={field}
          h={h}
          select={select}
          unitOptions={unitOptions}
          nodata={nodata}
          add={add}
        />

        <Sub
          title={t(`${pk}.cost.quality`)}
          summary={
            String(p.quality_loss ?? '').trim()
              ? (money(calc.quality) ?? nodata)
              : t(`${pk}.cost.qualityUnset`)
          }
        >
          <div className='max-w-sm'>
            {field(
              'product.quality_loss',
              t(`${pk}.cost.qualityLoss`),
              t(`${pk}.cost.qualityHint`),
            )}
          </div>
        </Sub>

        <OverheadCostFields
          model={model}
          calc={calc}
          nodata={nodata}
          remove={remove}
          field={field}
          h={h}
          select={select}
          add={add}
        />

        <Result
          label={t(`${pk}.cost.full`)}
          hint={
            calc.cost_gaps.length
              ? calc.cost_gaps.map((g) => issueText(g, tr, pk)).join(' · ')
              : t(`${pk}.cost.fullHint`)
          }
          value={money(calc.full) ?? nodata}
          strong
        />
        <Sub title={t(`${pk}.cost.breakdown`)}>
          <div className='grid gap-3 sm:grid-cols-3'>
            {(
              [
                ['mainCost', calc.main_cost],
                ['workCost', calc.work_cost],
                ['budgetPerTotal', calc.budget_per],
                ['extraTotal', calc.extra_cost],
                ['individualTotal', calc.individual],
                ['qualityTotal', calc.quality],
              ] as const
            ).map(([key, value]) => (
              <Result
                key={key}
                label={t(`${pk}.cost.${key}`)}
                hint={t(`${pk}.cost.${key}Hint`)}
                value={money(value) ?? nodata}
              />
            ))}
          </div>
        </Sub>
      </Phase>

      <EconomicsPriceFields
        field={field}
        calc={calc}
        factor={factor}
        select={select}
        nodata={nodata}
      />

      <EconomicsResults calc={calc} nodata={nodata} tr={tr} />

      <EconomicsValidation
        projectId={projectId}
        productId={productId}
        state={state}
        calc={calc}
        tr={tr}
        data={data}
        saveStatus={save.error ? 'unsaved' : save.saving ? 'saving' : 'saved'}
        model={model}
        importJson={importJson}
        reset={() => change({}, true)}
      />

      <Sources projectId={projectId} productId={productId} data={data} />
    </div>
  );
}

function OverheadCostFields({
  model,
  calc,
  nodata,
  remove,
  field,
  h,
  select,
  add,
}: {
  model: FullModel;
  calc: ProductUnitEconomics['calc'];
  nodata: string;
  remove: (kind: RowKind, id: string) => void;
  field: (
    path: string,
    label: string,
    hint: string,
    opts?: FieldOpts,
  ) => import('react').JSX.Element;
  h: (key: string) => string;
  select: (
    path: string,
    label: string,
    hint: string,
    options: [string, string][],
    now?: boolean,
  ) => import('react').JSX.Element;
  add: (kind: RowKind) => void;
}) {
  const { t } = useTranslation();
  return (
    <Sub
      title={t(`${pk}.cost.overhead`)}
      summary={
        model.budgets.length
          ? (money(calc.budget_total) ?? nodata)
          : t(`${pk}.cost.overheadNone`)
      }
    >
      <p className='text-xs text-ink-muted'>{t(`${pk}.cost.overheadHint`)}</p>
      {model.budgets.map((x, i) => (
        <Line
          key={x.id}
          title={t(`${pk}.cost.budgetCard`)}
          onRemove={() => remove('budgets', x.id)}
        >
          <div className='grid gap-3 sm:grid-cols-3'>
            {field(`budgets.${i}.name`, t(`${pk}.cost.name`), h('name'), {
              type: 'text',
            })}
            {select(
              `budgets.${i}.category`,
              t(`${pk}.cost.category`),
              t(`${pk}.cost.categoryHint`),
              CATEGORIES.map((c): [string, string] => [c, c]),
            )}
            {field(
              `budgets.${i}.amount`,
              t(`${pk}.cost.budgetAmount`),
              h('amount'),
            )}
          </div>
          <Result
            label={t(`${pk}.cost.budgetPer`, {
              name: x.name || x.category,
            })}
            hint={t(`${pk}.cost.budgetPerHint`)}
            value={money(calc.budgets[i]) ?? nodata}
          />
        </Line>
      ))}
      <AddButton onClick={() => add('budgets')}>
        {t(`${pk}.cost.addBudget`)}
      </AddButton>
      <Result
        label={t(`${pk}.cost.budgetTotal`)}
        hint={t(`${pk}.cost.budgetTotalHint`)}
        value={money(calc.budget_total) ?? nodata}
      />
    </Sub>
  );
}

function EconomicsDestinationLinks({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const open = useOpenTarget(projectId);
  const css = 'text-left font-medium text-brand underline underline-offset-2';
  const finance = reportFactHash('yandex_search', productId, 'finance');
  const direct = reportFactHash('yandex_search', productId);
  return (
    <div className='flex flex-col items-start gap-1 text-sm'>
      <p className='text-ink-muted'>{t(`${pk}.check.use2`)}</p>
      <button
        type='button'
        className={css}
        onClick={() =>
          void open({
            page: { gate: 'evaluation' },
            productId,
            parent: `#${CSS.escape(direct)}`,
            selector: `#${CSS.escape(finance)}`,
          })
        }
      >
        {t(`${pk}.check.financeLink`)}
      </button>
      <p className='text-ink-muted'>{t(`${pk}.check.use3`)}</p>
      <button
        type='button'
        className={css}
        onClick={() =>
          void open({
            page: { gate: 'forecasting' },
            productId,
            selector: '#command-inputs',
          })
        }
      >
        {t(`${pk}.check.forecastLink`)}
      </button>
    </div>
  );
}

function EconomicsValidation({
  projectId,
  productId,
  state,
  calc,
  tr,
  data,
  saveStatus,
  model,
  importJson,
  reset,
}: {
  projectId: string;
  productId: string;
  state: ReturnType<typeof viewState>;
  calc: ProductUnitEconomics['calc'];
  tr: Translate;
  data: ProductUnitEconomics;
  saveStatus: 'saving' | 'saved' | 'unsaved';
  model: FullModel;
  importJson: (file: File) => Promise<void>;
  reset: () => void;
}) {
  const { t } = useTranslation();
  return (
    <Phase title={t(`${pk}.check.title`)}>
      <span
        role='status'
        className={`w-fit rounded-full border px-2 py-0.5 text-xs font-medium ${
          state === 'ready'
            ? 'border-status-ready/40 text-status-ready'
            : state === 'error'
              ? 'border-status-problem/40 text-status-problem'
              : 'border-line text-ink-muted'
        }`}
      >
        {t(`${pk}.check.${state}`)}
      </span>
      {withListKeys(calc.errors).map(({ item: e, key }) => (
        <p
          key={key}
          role='alert'
          className='rounded-lg border border-status-problem/40 px-3 py-2 text-sm text-status-problem'
        >
          {issueText(e, tr, pk)}
        </p>
      ))}
      {calc.checklist.length ? (
        <>
          <p className='text-sm text-ink-muted'>
            {!data.plan.start || !data.plan.end || !data.plan.volume
              ? t(`${pk}.check.goalNote`)
              : ''}
            {t(`${pk}.check.need`)}
          </p>
          <ul className='list-disc pl-5 text-sm'>
            {withListKeys(calc.checklist).map(({ item: c, key }) => (
              <li key={key}>{issueText(c, tr, pk)}</li>
            ))}
          </ul>
        </>
      ) : (
        !calc.errors.length && (
          <p className='text-sm text-ink-muted'>
            {t(`${pk}.check.onlyEntered`)}
          </p>
        )
      )}
      <Sub title={t(`${pk}.check.use`)}>
        <p className='text-sm text-ink-muted'>{t(`${pk}.check.use1`)}</p>
        <EconomicsDestinationLinks
          projectId={projectId}
          productId={productId}
        />
      </Sub>
      <p role='status' className='text-xs text-ink-muted print:hidden'>
        {t(`${pk}.check.${saveStatus}`)}
      </p>
      <div className='print:hidden'>
        <h3 className='mb-2 text-sm font-semibold'>{t(`${pk}.check.tools`)}</h3>
        <div className='flex flex-wrap gap-2'>
          <button
            type='button'
            className={smallButton}
            onClick={() =>
              download(
                'price-calculator.json',
                JSON.stringify(model, null, 2),
                'application/json',
              )
            }
          >
            {t(`${pk}.check.exportJson`)}
          </button>
          <label className={`${smallButton} cursor-pointer`}>
            {t(`${pk}.check.importJson`)}
            <input
              type='file'
              accept='application/json,.json'
              className='hidden'
              onChange={(e) => {
                const file = e.target.files?.[0];
                e.target.value = '';
                if (file) void importJson(file);
              }}
            />
          </label>
          <button
            type='button'
            className={smallButton}
            onClick={() =>
              download(
                'price-calculator.csv',
                csv(data, tr, pk),
                'text/csv;charset=utf-8',
              )
            }
          >
            {t(`${pk}.check.exportCsv`)}
          </button>
          <button
            type='button'
            className={smallButton}
            onClick={() => window.print()}
          >
            {t(`${pk}.check.print`)}
          </button>
          <button
            type='button'
            className={`${smallButton} text-status-problem`}
            onClick={() => {
              if (!window.confirm(t(`${pk}.check.resetConfirm`))) return;
              reset();
            }}
          >
            {t(`${pk}.check.reset`)}
          </button>
        </div>
      </div>
    </Phase>
  );
}

function EconomicsResults({
  calc,
  nodata,
  tr,
}: {
  calc: ProductUnitEconomics['calc'];
  nodata: string;
  tr: Translate;
}) {
  const { t } = useTranslation();
  const fixedPrice = calc.fixed_price;

  const financeNote =
    calc.plan_profit !== null && calc.plan_profit !== undefined
      ? t(`${pk}.result.${fixedPrice ? 'planned' : 'plannedRecommended'}`, {
          price: money(calc.price) ?? nodata,
        })
      : calc.sale_gaps.length
        ? t(`${pk}.result.gaps`, {
            gaps: calc.sale_gaps.map((g) => issueText(g, tr, pk)).join(' · '),
          })
        : t(`${pk}.result.needPlan`);
  const status = calc.price_status;
  const statusText = t(`${pk}.result.status.${status.kind}`, {
    amount: 'amount' in status ? money(status.amount) : '',
  });

  return (
    <Phase title={t(`${pk}.result.title`)} note={financeNote}>
      <div className='grid gap-3 sm:grid-cols-3'>
        <Result
          label={t(`${pk}.result.revenue`)}
          hint={t(`${pk}.result.revenueHint`)}
          value={money(calc.plan_revenue) ?? nodata}
        />
        <Result
          label={t(`${pk}.result.profit`)}
          hint={t(`${pk}.result.profitHint`)}
          value={money(calc.plan_profit) ?? nodata}
        />
        <Result
          label={t(`${pk}.result.margin`)}
          hint={t(`${pk}.result.marginHint`)}
          value={
            calc.plan_margin === null || calc.plan_margin === undefined
              ? nodata
              : `${amount(calc.plan_margin)}%`
          }
        />
      </div>
      <p
        className={`rounded-lg border px-3 py-2 text-sm ${
          status.kind === 'below_break_even'
            ? 'border-status-problem/40 text-status-problem'
            : status.kind === 'covers'
              ? 'border-status-ready/40 text-status-ready'
              : 'border-line text-ink-muted'
        }`}
      >
        {statusText}
      </p>
    </Phase>
  );
}

function EconomicsPriceFields({
  field,
  calc,
  factor,
  select,
  nodata,
}: {
  field: (
    path: string,
    label: string,
    hint: string,
    opts?: FieldOpts,
  ) => import('react').JSX.Element;
  calc: ProductUnitEconomics['calc'];
  factor: ReturnType<typeof markupFactor>;
  select: (
    path: string,
    label: string,
    hint: string,
    options: [string, string][],
    now?: boolean,
  ) => import('react').JSX.Element;
  nodata: string;
}) {
  const { t } = useTranslation();
  return (
    <Phase title={t(`${pk}.price.title`)} note={t(`${pk}.price.note`)}>
      <div className='grid gap-3 sm:grid-cols-2'>
        {field(
          'pricing.markup',
          t(`${pk}.price.markup`),
          calc.markup_matches_price && factor
            ? t(`${pk}.price.markupSaved`, factor)
            : t(`${pk}.price.markupHint`),
        )}
        {field(
          'pricing.fees',
          t(`${pk}.price.fees`),
          t(`${pk}.price.feesHint`),
        )}
        {select(
          'pricing.round',
          t(`${pk}.price.round`),
          t(`${pk}.price.roundHint`),
          ROUNDS.map((r): [string, string] => [r, `${r} ₽`]),
        )}
        {field(
          'pricing.actual',
          t(`${pk}.price.actual`),
          t(`${pk}.price.actualHint`),
          {
            placeholder: t(`${pk}.price.actualPlaceholder`),
          },
        )}
      </div>
      <Sub title={t(`${pk}.order.title`)}>
        <div className='grid gap-3 sm:grid-cols-2'>
          {(
            [
              'order_units',
              'order_revenue',
              'order_refunds',
              'target_order_profit',
            ] as const
          ).map((key) =>
            field(
              `pricing.${key}`,
              t(`${pk}.order.${key}`),
              t(`${pk}.order.${key}Hint`),
            ),
          )}
          {(
            [
              'revenue',
              'costs_before_advertising',
              'break_even_cpa',
              'allowed_cpa',
            ] as const
          ).map((key) => (
            <Result
              key={key}
              label={t(`${pk}.order.${key}`)}
              hint={t(`${pk}.order.title`)}
              value={money(calc.order_economics[key]) ?? nodata}
            />
          ))}
        </div>
      </Sub>
      <div className='grid gap-3 sm:grid-cols-2'>
        <Result
          label={t(`${pk}.price.breakEven`)}
          hint={t(`${pk}.price.breakEvenHint`)}
          value={money(calc.break_even) ?? nodata}
        />
        <Result
          label={t(`${pk}.price.markupPrice`)}
          hint={t(`${pk}.price.markupPriceHint`)}
          value={money(calc.markup_price) ?? nodata}
        />
      </div>
      <Result
        label={t(`${pk}.price.recommended`)}
        hint={t(`${pk}.price.recommendedHint`)}
        value={money(calc.recommended) ?? nodata}
        strong
      />
    </Phase>
  );
}

function DetailedCostInputs({
  p,
  model,
  calc,
  remove,
  field,
  h,
  select,
  unitOptions,
  nodata,
  add,
}: {
  p: FullModel['product'];
  model: FullModel;
  calc: ProductUnitEconomics['calc'];
  remove: (kind: RowKind, id: string) => void;
  field: (
    path: string,
    label: string,
    hint: string,
    opts?: FieldOpts,
  ) => import('react').JSX.Element;
  h: (key: string) => string;
  select: (
    path: string,
    label: string,
    hint: string,
    options: [string, string][],
    now?: boolean,
  ) => import('react').JSX.Element;
  unitOptions: (units: readonly string[]) => [string, string][];
  nodata: string;
  add: (kind: RowKind) => void;
}) {
  const { t } = useTranslation();
  return (
    <Sub
      title={t(`${pk}.cost.detailed`)}
      summary={t(`${pk}.cost.detailedCount`, {
        count:
          p.base_materials.length + p.work.length + p.extra_materials.length,
      })}
    >
      <Group
        title={t(`${pk}.cost.materials`)}
        hint={t(`${pk}.cost.materialsHint`)}
      >
        {model.materials.map((m, i) => {
          const r = calc.materials[i];
          const name = m.name || String(i + 1);
          return (
            <Line
              key={m.id}
              title={t(`${pk}.cost.material`, { n: i + 1 })}
              onRemove={() => remove('materials', m.id)}
            >
              <div className='grid gap-3 sm:grid-cols-3'>
                {field(`materials.${i}.name`, t(`${pk}.cost.name`), h('name'), {
                  type: 'text',
                })}
                {field(
                  `materials.${i}.cost`,
                  t(`${pk}.cost.materialCost`),
                  h('cost'),
                )}
                {field(
                  `materials.${i}.qty`,
                  t(`${pk}.cost.materialQty`),
                  h('qty'),
                )}
                {select(
                  `materials.${i}.unit`,
                  t(`${pk}.cost.unit`),
                  h('unit'),
                  unitOptions(UNITS),
                )}
                {field(
                  `materials.${i}.start`,
                  t(`${pk}.cost.materialStart`, { unit: m.unit }),
                  h('start'),
                )}
                {field(
                  `materials.${i}.end`,
                  t(`${pk}.cost.materialEnd`, { unit: m.unit }),
                  h('end'),
                )}
              </div>
              <div className='grid gap-3 sm:grid-cols-2'>
                <Result
                  label={t(`${pk}.cost.unitCost`, { name })}
                  hint={t(`${pk}.cost.unitCostHint`)}
                  value={money(r?.unit_cost) ?? nodata}
                />
                <Result
                  label={t(`${pk}.cost.capital`, { name })}
                  hint={t(`${pk}.cost.capitalHint`)}
                  value={money(r?.capital) ?? nodata}
                />
              </div>
            </Line>
          );
        })}
        <AddButton onClick={() => add('materials')}>
          {t(`${pk}.cost.addMaterial`)}
        </AddButton>
      </Group>

      <Group title={t(`${pk}.cost.labor`)}>
        {model.labor.map((x, i) => (
          <Line
            key={x.id}
            title={t(`${pk}.cost.laborCard`)}
            onRemove={() => remove('labor', x.id)}
          >
            <div className='grid gap-3 sm:grid-cols-3'>
              {field(`labor.${i}.name`, t(`${pk}.cost.name`), h('name'), {
                type: 'text',
              })}
              {field(`labor.${i}.cost`, t(`${pk}.cost.laborCost`), h('cost'))}
              {field(
                `labor.${i}.hours`,
                t(`${pk}.cost.laborHours`),
                h('hours'),
              )}
            </div>
            <Result
              label={t(`${pk}.cost.hourCost`, {
                name: x.name || String(i + 1),
              })}
              hint={t(`${pk}.cost.hourCostHint`)}
              value={money(calc.labor[i]) ?? nodata}
            />
          </Line>
        ))}
        <AddButton onClick={() => add('labor')}>
          {t(`${pk}.cost.addLabor`)}
        </AddButton>
      </Group>

      <Group title={t(`${pk}.cost.base`)}>
        {p.base_materials.map((x, i) => {
          const r = calc.base[i];
          const path = `product.base_materials.${i}`;
          return (
            <Line
              key={x.id}
              title={t(`${pk}.cost.baseCard`)}
              onRemove={() => remove('base_materials', x.id)}
            >
              <div className='grid gap-3 sm:grid-cols-3'>
                {select(
                  `${path}.material_id`,
                  t(`${pk}.cost.pickMaterial`),
                  h('materialId'),
                  [
                    ['', t(`${pk}.cost.pickMaterialEmpty`)],
                    ...model.materials.map((m): [string, string] => [
                      m.id,
                      m.name || t(`${pk}.noName`),
                    ]),
                  ],
                )}
                {r?.area ? (
                  <>
                    {field(`${path}.width`, t(`${pk}.cost.width`), h('width'))}
                    {field(
                      `${path}.length`,
                      t(`${pk}.cost.length`),
                      h('length'),
                    )}
                  </>
                ) : (
                  <UsageCombo
                    field={field}
                    select={select}
                    qty={`${path}.usage`}
                    unit={`${path}.usage_unit`}
                    label={t(`${pk}.cost.usage`)}
                    result={r}
                    unitLabel={t(`${pk}.cost.unit`)}
                    h={h}
                  />
                )}
                {field(`${path}.loss`, t(`${pk}.cost.baseLoss`), h('loss'))}
              </div>
              <Result
                label={t(`${pk}.cost.baseValue`, { n: i + 1 })}
                hint={t(`${pk}.cost.baseValueHint`)}
                value={money(r?.value) ?? nodata}
              />
            </Line>
          );
        })}
        <AddButton onClick={() => add('base_materials')}>
          {t(`${pk}.cost.addBase`)}
        </AddButton>
      </Group>

      <Group title={t(`${pk}.cost.work`)}>
        {p.work.map((x, i) => (
          <Line
            key={x.id}
            title={t(`${pk}.cost.workCard`)}
            onRemove={() => remove('work', x.id)}
          >
            <div className='grid gap-3 sm:grid-cols-2'>
              {select(
                `product.work.${i}.labor_id`,
                t(`${pk}.cost.pickLabor`),
                h('laborId'),
                [
                  ['', t(`${pk}.cost.pickLaborEmpty`)],
                  ...model.labor.map((l): [string, string] => [
                    l.id,
                    l.name || t(`${pk}.noName`),
                  ]),
                ],
              )}
              {field(
                `product.work.${i}.hours`,
                t(`${pk}.cost.workHours`),
                h('hours'),
              )}
            </div>
            <Result
              label={t(`${pk}.cost.workValue`, { n: i + 1 })}
              hint={t(`${pk}.cost.workValueHint`)}
              value={money(calc.work[i]) ?? nodata}
            />
          </Line>
        ))}
        <AddButton onClick={() => add('work')}>
          {t(`${pk}.cost.addWork`)}
        </AddButton>
      </Group>

      <Group title={t(`${pk}.cost.extra`)}>
        {p.extra_materials.map((x, i) => {
          const r = calc.extra[i];
          const path = `product.extra_materials.${i}`;
          return (
            <Line
              key={x.id}
              title={t(`${pk}.cost.extraCard`)}
              onRemove={() => remove('extra_materials', x.id)}
            >
              <div className='grid gap-3 sm:grid-cols-3'>
                {field(`${path}.name`, t(`${pk}.cost.name`), h('name'), {
                  type: 'text',
                })}
                {field(`${path}.cost`, t(`${pk}.cost.extraCost`), h('cost'))}
                {field(`${path}.qty`, t(`${pk}.cost.extraQty`), h('qty'))}
                {select(
                  `${path}.unit`,
                  t(`${pk}.cost.unit`),
                  h('unit'),
                  unitOptions(UNITS),
                )}
                <UsageCombo
                  field={field}
                  select={select}
                  qty={`${path}.usage`}
                  unit={`${path}.usage_unit`}
                  label={t(`${pk}.cost.usage`)}
                  result={r}
                  unitLabel={t(`${pk}.cost.unit`)}
                  h={h}
                />
                {field(`${path}.loss`, t(`${pk}.cost.extraLoss`), h('loss'))}
              </div>
              <Result
                label={t(`${pk}.cost.extraValue`, { n: i + 1 })}
                hint={t(`${pk}.cost.baseValueHint`)}
                value={money(r?.value) ?? nodata}
              />
            </Line>
          );
        })}
        <AddButton onClick={() => add('extra_materials')}>
          {t(`${pk}.cost.addExtra`)}
        </AddButton>
      </Group>

      <div className='grid gap-3 sm:grid-cols-2'>
        <Result
          label={t(`${pk}.cost.totalBuy`)}
          hint={t(`${pk}.cost.totalBuyHint`)}
          value={money(calc.total_buy) ?? nodata}
        />
        <Result
          label={t(`${pk}.cost.inventory`)}
          hint={t(`${pk}.cost.inventoryHint`)}
          value={money(calc.inventory) ?? nodata}
        />
      </div>
    </Sub>
  );
}

function EconomicsPlanFields({
  data,
  nodata,
  field,
  select,
  calc,
}: {
  data: ProductUnitEconomics;
  nodata: string;
  field: (
    path: string,
    label: string,
    hint: string,
    opts?: FieldOpts,
  ) => import('react').JSX.Element;
  select: (
    path: string,
    label: string,
    hint: string,
    options: [string, string][],
    now?: boolean,
  ) => import('react').JSX.Element;
  calc: ProductUnitEconomics['calc'];
}) {
  const { t } = useTranslation();
  return (
    <Phase title={t(`${pk}.plan.title`)} note={t(`${pk}.plan.note`)}>
      <div className='grid gap-3 sm:grid-cols-3'>
        <Result
          label={t(`${pk}.plan.start`)}
          hint={t(`${pk}.plan.startHint`)}
          value={goalDate(data.plan.start) ?? nodata}
        />
        <Result
          label={t(`${pk}.plan.end`)}
          hint={t(`${pk}.plan.endHint`)}
          value={goalDate(data.plan.end) ?? nodata}
        />
        <Result
          label={t(`${pk}.plan.volume`)}
          hint={t(
            `${pk}.plan.${data.plan.sales ? 'volumeSales' : 'volumeOther'}`,
          )}
          value={amount(data.plan.volume) ?? nodata}
        />
      </div>
      <div>
        <button
          type='button'
          className={smallButton}
          onClick={() => jump('product-goal')}
        >
          {t(`${pk}.plan.openGoal`)}
        </button>
      </div>
      <Sub title={t(`${pk}.plan.settings`)}>
        <div className='grid gap-3 sm:grid-cols-3'>
          {field(
            'product.name',
            t(`${pk}.plan.name`),
            t(`${pk}.plan.nameHint`),
            { type: 'text' },
          )}
          {select(
            'product.type',
            t(`${pk}.plan.type`),
            t(`${pk}.plan.typeHint`),
            [
              ['product', t(`${pk}.plan.product`)],
              ['service', t(`${pk}.plan.service`)],
            ],
          )}
          <Result
            label={t(`${pk}.plan.annual`)}
            hint={t(`${pk}.plan.annualHint`)}
            value={amount(calc.annual) ?? nodata}
          />
        </div>
      </Sub>
    </Phase>
  );
}

/** «Источники выбранного продукта» under the calculator. */
function Sources({
  projectId,
  productId,
  data,
}: {
  projectId: string;
  productId: string;
  data: ProductUnitEconomics;
}) {
  const { t } = useTranslation();
  const foundation = useQuery(productFoundationQuery(projectId, productId));
  const f = foundation.data;
  const published = data.calc.published;
  const rows: [string, string | null | undefined][] = [
    ['cpa', money(data.calc.order_economics.allowed_cpa)],
    [
      'segment',
      f?.segments
        .map((s) => s.value)
        .filter(Boolean)
        .join('; '),
    ],
    [
      'jtbd',
      f?.jtbd
        .map((j) => j.text)
        .filter(Boolean)
        .join('; '),
    ],
    ['intent', f?.intent.value],
    ['card', data.card_price],
    ['aov', published ? amount(published.aov) : null],
    ['margin', published ? amount(published.margin_percent) : null],
  ];
  return (
    <section className='rounded-xl border border-line px-4 py-3'>
      <h3 className='mb-3 text-sm font-semibold'>{t(`${pk}.sources.title`)}</h3>
      <dl className='grid gap-3 sm:grid-cols-2'>
        {rows.map(([key, value]) => (
          <div key={key}>
            <dt className='text-sm font-medium'>{t(`${pk}.sources.${key}`)}</dt>
            <dd className='text-xs text-ink-muted'>
              {t(`${pk}.sources.${key}Hint`)}
            </dd>
            <dd className='text-sm'>
              {String(value ?? '').trim() || t(`${pk}.notSet`)}
            </dd>
          </div>
        ))}
      </dl>
      <LeadEconomicLimits projectId={projectId} productId={productId} />
    </section>
  );
}

type FieldOpts = { type?: 'text' | 'number'; placeholder?: string };

function get(model: FullModel, path: string): string {
  const value = path
    .split('.')
    .reduce<unknown>(
      (o, k) => (o as Record<string, unknown> | undefined)?.[k],
      model,
    );
  return value === null || value === undefined ? '' : String(value);
}

function Field({
  label,
  hint,
  error,
  value,
  onChange,
  type = 'number',
  placeholder,
}: {
  label: string;
  hint: string;
  error?: string;
  value: string;
  onChange: (v: string) => void;
  type?: 'text' | 'number';
  placeholder?: string;
}) {
  return (
    <label className='flex flex-col gap-1 text-sm'>
      <span className='font-medium'>{label}</span>
      <small
        className={`text-xs ${error ? 'text-status-problem' : 'text-ink-muted'}`}
      >
        {error ?? hint}
      </small>
      <input
        className={inputClass}
        type={type}
        {...(type === 'number'
          ? { min: 0, step: 'any', inputMode: 'decimal' as const }
          : {})}
        aria-invalid={Boolean(error)}
        placeholder={placeholder}
        value={value}
        onChange={(e) => onChange(e.target.value)}
      />
    </label>
  );
}

/** «Чистый расход на единицу» with its unit, limited to the purchase unit's group. */
function UsageCombo({
  field,
  select,
  qty,
  unit,
  label,
  result,
  unitLabel,
  h,
}: {
  field: (path: string, label: string, hint: string) => ReactNode;
  select: (
    path: string,
    label: string,
    hint: string,
    options: [string, string][],
  ) => ReactNode;
  qty: string;
  unit: string;
  label: string;
  result: UnitRowResult | undefined;
  unitLabel: string;
  h: (key: string) => string;
}) {
  const units = result?.usage_units.length ? result.usage_units : [...UNITS];
  return (
    <>
      {field(qty, label, h('usage'))}
      {select(
        unit,
        unitLabel,
        h('usageUnit'),
        units.map((u): [string, string] => [u, u]),
      )}
    </>
  );
}

function Phase({
  title,
  note,
  children,
}: {
  title: string;
  note?: string;
  children: ReactNode;
}) {
  return (
    <section className='flex flex-col gap-3 rounded-xl border border-line px-4 py-4'>
      <h2 className='text-base font-semibold'>{title}</h2>
      {note && <p className='text-sm text-ink-muted'>{note}</p>}
      {children}
    </section>
  );
}

function Sub({
  title,
  summary,
  children,
}: {
  title: string;
  summary?: string;
  children: ReactNode;
}) {
  return (
    <RememberedDetails
      preference='unit-economics:Sub'
      className='rounded-lg border border-line'
    >
      <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-2 px-3 py-2 text-sm font-semibold'>
        <span>{title}</span>
        {summary && (
          <span className='text-xs font-normal text-ink-muted'>{summary}</span>
        )}
      </summary>
      <div className='flex flex-col gap-3 border-t border-line px-3 py-3'>
        {children}
      </div>
    </RememberedDetails>
  );
}

function Group({
  title,
  hint,
  children,
}: {
  title: string;
  hint?: string;
  children: ReactNode;
}) {
  return (
    <div className='flex flex-col gap-2'>
      <h4 className='text-sm font-semibold'>{title}</h4>
      {hint && <p className='text-xs text-ink-muted'>{hint}</p>}
      {children}
    </div>
  );
}

function Line({
  title,
  onRemove,
  children,
}: {
  title: string;
  onRemove: () => void;
  children: ReactNode;
}) {
  const { t } = useTranslation();
  return (
    <article className='flex flex-col gap-3 rounded-lg border border-line px-3 py-3'>
      <div className='flex items-center justify-between gap-2'>
        <h4 className='text-sm font-medium'>{title}</h4>
        <button
          type='button'
          className={`${smallButton} text-status-problem`}
          onClick={onRemove}
        >
          {t(`${pk}.remove`)}
        </button>
      </div>
      {children}
    </article>
  );
}

function AddButton({
  onClick,
  children,
}: {
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button type='button' className={`${smallButton} w-fit`} onClick={onClick}>
      {children}
    </button>
  );
}

function Result({
  label,
  hint,
  value,
  strong = false,
}: {
  label: string;
  hint: string;
  value: string;
  strong?: boolean;
}) {
  return (
    <div className='flex flex-col gap-1 rounded-lg bg-surface-muted px-3 py-2'>
      <span className='text-sm font-medium'>{label}</span>
      <small className='text-xs text-ink-muted'>{hint}</small>
      <output
        className={strong ? 'text-lg font-semibold' : 'text-sm font-semibold'}
      >
        {value}
      </output>
    </div>
  );
}
