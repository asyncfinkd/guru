import type {
  ProductUnitEconomics,
  UnitBaseMaterial,
  UnitBudget,
  UnitExtraMaterial,
  UnitIndividual,
  UnitIssue,
  UnitLabor,
  UnitMaterial,
  UnitModel,
  UnitWork,
} from '@guru/api-client';

/** «Единица измерения» choices of a purchase (domain `UNITS`). */
export const UNITS = ['м', 'м²', 'кг', 'г', 'л', 'мл', 'шт.', 'уп.'] as const;
/** «Категория» of a period budget (domain `CATEGORIES`); the second is advertising. */
export const CATEGORIES = [
  'Производственные расходы',
  'Реклама и продажи',
  'Управление и администрация',
  'Другие расходы',
] as const;
export const ROUNDS = ['10', '50', '100', '500'] as const;

/** Legacy `money`: «1 234,50 ₽», or null for «Нет данных». */
export function money(v: number | null | undefined): string | null {
  if (v === null || v === undefined || !Number.isFinite(v)) return null;
  return `${v.toLocaleString('ru-RU', { minimumFractionDigits: 2, maximumFractionDigits: 2 })} ₽`;
}

/** Legacy `number`: up to two decimals, or null for «Нет данных». */
export function amount(v: number | null | undefined): string | null {
  if (v === null || v === undefined || !Number.isFinite(v)) return null;
  return v.toLocaleString('ru-RU', { maximumFractionDigits: 2 });
}

/** «2026-01-31» → «31.01.2026» (the goal dates of «1. План продаж»). */
export function goalDate(v: string | null | undefined): string | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(v ?? '');
  return m ? `${m[3]}.${m[2]}.${m[1]}` : null;
}

export type Translate = (
  key: string,
  options?: Record<string, unknown>,
) => string;

/** The text of a check: its label, and for a wrong number «: нужно …[, не больше N]». */
export function issueText(
  issue: UnitIssue,
  t: Translate,
  prefix: string,
): string {
  const label = t(`${prefix}.issue.${issue.code}`, { n: issue.number ?? '' });
  if (issue.positive === null || issue.positive === undefined) return label;
  const what = t(
    `${prefix}.issue.${issue.positive ? 'positive' : 'nonNegative'}`,
  );
  const max =
    issue.max === null || issue.max === undefined
      ? ''
      : t(`${prefix}.issue.max`, { max: issue.max });
  return `${label}: ${what}${max}`;
}

/** The first error of each input, by its path (legacy `errorsByField`). */
export function errorsByPath(errors: UnitIssue[]): Map<string, UnitIssue> {
  const map = new Map<string, UnitIssue>();
  for (const e of errors) if (e.path && !map.has(e.path)) map.set(e.path, e);
  return map;
}

/** «Расчёт готов» / «Исправьте ввод» / «Недостаточно данных». */
export function viewState(
  calc: ProductUnitEconomics['calc'],
): 'ready' | 'error' | 'empty' {
  if (calc.ready) return 'ready';
  return calc.errors.length ? 'error' : 'empty';
}

/** «Сохранена наценка N%. Это множитель F …» when the saved markup equals the price. */
export function markupFactor(
  model: FullModel,
): { markup: string; factor: string } | null {
  const markup = Number(String(model.pricing.markup).replace(',', '.'));
  if (!Number.isFinite(markup)) return null;
  return {
    markup: amount(markup) ?? '',
    factor: amount(1 + markup / 100) ?? '',
  };
}

let seq = 0;
const newId = (prefix: string) =>
  `${prefix}-${Date.now().toString(36)}-${(seq++).toString(36)}`;

export type RowKind =
  | 'materials'
  | 'labor'
  | 'budgets'
  | 'base_materials'
  | 'work'
  | 'extra_materials'
  | 'individual';

/** A new row as legacy `newRow` makes it. */
function newRow(kind: RowKind) {
  switch (kind) {
    case 'materials':
      return {
        id: newId('m'),
        name: '',
        cost: '',
        qty: '',
        unit: 'шт.',
        start: '',
        end: '',
      } satisfies UnitMaterial;
    case 'labor':
      return {
        id: newId('l'),
        name: '',
        cost: '',
        hours: '',
      } satisfies UnitLabor;
    case 'budgets':
      return {
        id: newId('b'),
        name: '',
        category: CATEGORIES[0],
        amount: '',
      } satisfies UnitBudget;
    case 'base_materials':
      return {
        id: newId('bm'),
        material_id: '',
        width: '',
        length: '',
        usage: '',
        usage_unit: 'шт.',
        loss: '0',
      } satisfies UnitBaseMaterial;
    case 'work':
      return { id: newId('w'), labor_id: '', hours: '' } satisfies UnitWork;
    case 'extra_materials':
      return {
        id: newId('em'),
        name: '',
        cost: '',
        qty: '',
        unit: 'шт.',
        usage: '',
        usage_unit: 'шт.',
        loss: '0',
      } satisfies UnitExtraMaterial;
    case 'individual':
      return { id: newId('i'), name: '', amount: '' } satisfies UnitIndividual;
  }
}

const PRODUCT_ROWS = new Set<RowKind>([
  'base_materials',
  'work',
  'extra_materials',
  'individual',
]);

/** The model with a new row of a kind (legacy `add`). */
export function addRow(model: FullModel, kind: RowKind): FullModel {
  return withRows(model, kind, (rows) => [...rows, newRow(kind)]);
}

/** The model without a row (legacy `removeItem`). */
export function removeRow(
  model: FullModel,
  kind: RowKind,
  id: string,
): FullModel {
  return withRows(model, kind, (rows) => rows.filter((r) => r.id !== id));
}

type Rows = { id: string }[];
function withRows(
  model: FullModel,
  kind: RowKind,
  change: (rows: Rows) => Rows,
): FullModel {
  if (PRODUCT_ROWS.has(kind)) {
    const product = model.product as unknown as Record<string, Rows>;
    return {
      ...model,
      product: { ...model.product, [kind]: change(product[kind] ?? []) },
    };
  }
  const top = model as unknown as Record<string, Rows>;
  return { ...model, [kind]: change(top[kind] ?? []) };
}

/** Sets one text field of the model by a path such as `materials.0.cost` or `product.base_materials.1.usage`. */
export function setPath<M extends UnitModel>(
  model: M,
  path: string,
  value: string,
): M {
  const parts = path.split('.');
  const go = (node: unknown, i: number): unknown => {
    const key = parts[i] ?? '';
    if (Array.isArray(node)) {
      const at = Number(key);
      return node.map((x, j) =>
        j === at ? (i === parts.length - 1 ? value : go(x, i + 1)) : x,
      );
    }
    const obj = node as Record<string, unknown>;
    return {
      ...obj,
      [key]: i === parts.length - 1 ? value : go(obj[key], i + 1),
    };
  };
  return go(model, 0) as M;
}

/** Legacy `csv`: «Показатель;Значение» rows with a BOM, values quoted. */
export function csv(
  data: ProductUnitEconomics,
  t: Translate,
  prefix: string,
): string {
  const c = data.calc;
  const model = complete(data.model);
  const rows: [string, unknown][] = [
    ['name', model.product.name],
    ['from', data.plan.start ?? ''],
    ['to', data.plan.end ?? ''],
    ['days', c.period_days],
    ['volume', c.volume],
    ['totalBuy', c.total_buy],
    ['inventory', c.inventory],
    ['budgetTotal', c.budget_total],
    ['mainCost', c.main_cost],
    ['workCost', c.work_cost],
    ['budgetPer', c.budget_per],
    ['extraCost', c.extra_cost],
    ['individual', c.individual],
    ['quality', c.quality],
    ['full', c.full],
    ['markup', model.pricing.markup],
    ['markupMargin', c.markup_margin],
    ['breakEven', c.break_even],
    ['markupPrice', c.markup_price],
    ['recommended', c.recommended],
  ];
  const cell = (v: unknown) => `"${String(v ?? '').replaceAll('"', '""')}"`;
  return `\ufeff${t(`${prefix}.csv.header`)}\r\n${rows
    .map(([k, v]) => [t(`${prefix}.csv.${k}`), v].map(cell).join(';'))
    .join('\r\n')}`;
}

/** Saves a text file in the browser (legacy `download`). */
export function download(name: string, text: string, type: string) {
  const url = URL.createObjectURL(new Blob([text], { type }));
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  a.click();
  URL.revokeObjectURL(url);
}

type Full<T> = { [K in keyof T]-?: Exclude<T[K], undefined> };
type FullProduct = Omit<
  Full<UnitModel['product'] & object>,
  'base_materials' | 'work' | 'extra_materials' | 'individual'
> & {
  base_materials: Full<UnitBaseMaterial>[];
  work: Full<UnitWork>[];
  extra_materials: Full<UnitExtraMaterial>[];
  individual: Full<UnitIndividual>[];
};
/** The model with every field present (the server fills defaults; this mirrors it for the form). */
export type FullModel = {
  materials: Full<UnitMaterial>[];
  labor: Full<UnitLabor>[];
  budgets: Full<UnitBudget>[];
  product: FullProduct;
  pricing: Full<UnitModel['pricing'] & object>;
};

export function complete(model: UnitModel): FullModel {
  const p = model.product ?? {};
  return {
    materials: (model.materials ?? []).map(
      (x) => ({ ...newRow('materials'), ...x }) as Full<UnitMaterial>,
    ),
    labor: (model.labor ?? []).map(
      (x) => ({ ...newRow('labor'), ...x }) as Full<UnitLabor>,
    ),
    budgets: (model.budgets ?? []).map(
      (x) => ({ ...newRow('budgets'), ...x }) as Full<UnitBudget>,
    ),
    product: {
      name: p.name ?? '',
      type: p.type ?? 'product',
      quality_loss: p.quality_loss ?? '',
      base_materials: (p.base_materials ?? []).map(
        (x) =>
          ({ ...newRow('base_materials'), ...x }) as Full<UnitBaseMaterial>,
      ),
      work: (p.work ?? []).map(
        (x) => ({ ...newRow('work'), ...x }) as Full<UnitWork>,
      ),
      extra_materials: (p.extra_materials ?? []).map(
        (x) =>
          ({ ...newRow('extra_materials'), ...x }) as Full<UnitExtraMaterial>,
      ),
      individual: (p.individual ?? []).map(
        (x) => ({ ...newRow('individual'), ...x }) as Full<UnitIndividual>,
      ),
    },
    pricing: {
      markup: model.pricing?.markup ?? '',
      fees: model.pricing?.fees ?? '',
      round: model.pricing?.round ?? '100',
      actual: model.pricing?.actual ?? '',
      order_units: model.pricing?.order_units ?? '',
      order_revenue: model.pricing?.order_revenue ?? '',
      order_refunds: model.pricing?.order_refunds ?? '',
      target_order_profit: model.pricing?.target_order_profit ?? '',
    },
  };
}
