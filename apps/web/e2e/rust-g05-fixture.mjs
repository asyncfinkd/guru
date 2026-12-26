// Shared fixture of the Gate 5 checks: answers of the API with a current plan,
// its recommendation and locked forecasts. They need an approved paid plan with
// imported facts, which a synthetic project does not have.

/** React blocks that the Leptos page does not have yet. */
export const UNPORTED = [
  '#forecast-evidence',
  '#command-recommendations',
  // «Подтверждённый бизнес» of Gate 4.
  '#command-inputs > details > :not(summary)',
  '#forecast-details-funnel > div',
  '#learning-loop',
].join(', ');

const id = (n) => `0198f000-0000-7000-8000-${String(n).padStart(12, '0')}`;
const CAMPAIGN = id(1);
const REPORT = id(2);

const basis = {
  attribution: 'Последний значимый переход',
  conversion: 'Заявка',
  coverage: 'Все кампании',
  currency: 'RUB',
  time_zone: 'Europe/Moscow',
  vat: 'с НДС',
};

/** The current forecast of an approved plan: `estimate` as the server answers. */
export const current = (estimate = {}, change = {}) => ({
  basis,
  budget_limit: '30000',
  budget_projection: null,
  campaign: {
    account: 'atelier',
    external_id: '7123456',
    id: CAMPAIGN,
    name: 'Свадебные платья · поиск',
  },
  checked_at: '2026-12-10T09:00:00Z',
  company_goal_id: null,
  economics: null,
  estimate: {
    actual: '4',
    bottleneck: 'none',
    comparable_intervals: 1,
    complete_through: '2026-12-08',
    days_left: 6,
    gap: '-1',
    projected: '11',
    range_high: null,
    range_low: null,
    remaining: '6',
    target: '10',
    ...estimate,
  },
  financial: null,
  funnel_measurements: [],
  historical_errors: [],
  lifecycle_advice: null,
  market: null,
  market_conflict: false,
  market_unit: null,
  missed_intervals: 0,
  page_key: 'fixed:home',
  page_url: 'https://atelier.example.com/',
  plan_version: id(3),
  report_ids: [REPORT],
  schedule: {
    budget: '30000',
    interval_days: 7,
    intervals: 2,
    metric: 'leads',
    minimum: '10',
    mode: 'range',
    period: { start: '2026-12-01', end: '2026-12-14' },
    total: '10',
    version: 1,
  },
  tool: 'yandex_search',
  ...change,
});

export const evidence = (kind, source, field = null) => ({
  certainty: 'confirmed',
  checked_on: null,
  field,
  group_id: null,
  items: [],
  kind,
  observation: null,
  scheduled_on: null,
  section: null,
  source,
});

export const format = (change = {}) => ({
  available_resource: true,
  certainty: 'hypothesis',
  evidence: null,
  reason: 'earlier_planned_publication',
  row: 'article',
  scheduled_on: '2026-12-12',
  selected: true,
  ...change,
});

/** `goal` of the scope and the current plan. */
export const withPlan = (plan) => (data) => {
  Object.assign(data.goal, {
    current: true,
    deadline: '2026-12-14',
    metric: 'leads',
    missing: [],
    target: '10',
    valid: true,
  });
  data.plan_context.current = plan;
};

/** The recommendation computed for the same plan. */
export const withPriority =
  (plan, kind, choice = {}) =>
  (data) => {
    Object.assign(data.forecast, { current: plan, metric: 'leads' });
    Object.assign(data.forecast.priority.choice, {
      kind,
      review_on: '2026-12-12',
      evidence: [],
      formats: [],
      decisive: null,
      ...choice,
    });
  };

const lock = (n, change = {}) => ({
  id: id(10 + n),
  locked_at: '2026-12-02T10:15:00Z',
  snapshot: {
    baseline_checked_at: '2026-11-30T08:00:00Z',
    baseline_period: { start: '2026-11-01', end: '2026-11-30' },
    baseline_report_id: REPORT,
    basis,
    budget: '30000',
    campaign_id: CAMPAIGN,
    campaign_name: 'Свадебные платья · поиск',
    goal: {
      company_goal_id: null,
      deadline: '2026-12-14',
      metric: 'leads',
      schedule: null,
      target: '10',
      version: 3,
    },
    order_economics: null,
    period: { start: '2026-12-01', end: '2026-12-14' },
    plan_approved_at: '2026-12-01T09:30:00Z',
    plan_id: id(3),
    scope: {
      account: 'atelier',
      campaign_id: '7123456',
      page_key: 'fixed:home',
      page_name: 'Главная',
      page_url: 'https://atelier.example.com/' + 'svadebnye-platya/'.repeat(4),
      product_id: null,
      source: 'direct',
      source_id: '7123456',
      tool: 'yandex_search',
    },
    values: [
      { metric: 'ad_impressions', unit: '', value: '12500' },
      { metric: 'paid_clicks', unit: '', value: '480' },
      { metric: 'ad_spend', unit: '₽', value: '29999.5' },
    ],
    ...change,
  },
});

/** Two locked forecasts, one without a goal. */
export const locks = () => [
  lock(1),
  lock(2, { goal: null, values: [], campaign_name: 'Вечерние платья · РСЯ' }),
];

/** Approved plans, the goal's schedule and the progress of its intervals. */
export function planContext(data) {
  const plan = (n, change) => ({
    approved_at: '2026-12-01T09:30:00Z',
    budget: '30000',
    campaign: {
      account: 'atelier',
      external_id: '7123456',
      id: CAMPAIGN,
      name: 'Свадебные платья · поиск',
    },
    currency: 'RUB',
    order_economics: null,
    page_key: 'fixed:home',
    page_name: 'Главная',
    page_url: 'https://atelier.example.com/',
    period: { start: '2026-12-01', end: '2026-12-14' },
    tool: 'yandex_search',
    vat: 'с НДС',
    version: id(n),
    ...change,
  });
  const interval = (index, start, end, change) => ({
    actual: '6',
    complete_through: end,
    completed_days: 7,
    current_daily: '0.86',
    days_left: 0,
    difference: '1',
    index,
    minimum: '5',
    period: { start, end },
    remaining: '0',
    required_daily: null,
    status: 'achieved',
    ...change,
  });
  data.settings = {
    change: '2026-12-01',
    custom: '14',
    duration: 'custom',
    plan_version_id: id(3),
  };
  data.timing = {
    before: { start: '2026-11-17', end: '2026-11-30' },
    after: { start: '2026-12-01', end: '2026-12-14' },
    elapsed: 9,
    n: 14,
    planned: true,
    remaining: 5,
    status: 'preliminary',
    why: null,
  };
  Object.assign(data.plan_context, {
    active_plan_version: id(3),
    budget_pace: {
      measured_cost: '2500',
      per_remaining_result: '1666.67',
      projected_shortfall: '5000',
      remaining: '-1200.5',
      spent: '31200.5',
    },
    goal_schedule: {
      budget: '30000',
      interval_days: 7,
      intervals: 2,
      metric: 'leads',
      minimum: '5',
      mode: 'weekly',
      period: { start: '2026-12-01', end: '2026-12-14' },
      total: '10',
      version: 3,
    },
    period_source: 'approved_plan',
    plan_budget: '30000',
    plan_budget_vat_mismatch: true,
    plan_period_matches: true,
    plans: [
      plan(3),
      plan(4, { tool: 'yandex_rsya', page_name: 'Каталог', campaign: null }),
    ],
    progress: [
      interval(0, '2026-12-01', '2026-12-07'),
      interval(1, '2026-12-08', '2026-12-14', {
        actual: '1',
        complete_through: '2026-12-09',
        days_left: 5,
        remaining: '4',
        required_daily: '0.8',
        status: 'in_progress',
      }),
    ],
    progress_issue: null,
    projected_result: '10.4',
    selection_unavailable: false,
    spend_complete_through: '2026-12-09',
  });
  Object.assign(data.inputs, { budget: '30000', desired_cpl: '2500' });
}

const fact = (source, tool, change = {}, metrics = []) => ({
  checked_at: '2026-12-01T08:00:00Z',
  complete_through: '2026-11-30',
  metrics,
  period: { start: '2026-11-17', end: '2026-11-30' },
  scope: {
    account: 'atelier',
    campaign_id: '7123456',
    page_key: 'fixed:home',
    page_name: 'Главная',
    page_url: 'https://atelier.example.com/',
    product_id: null,
    source,
    source_id: source,
    tool,
    ...change,
  },
  source_detail: 'Мастер отчётов',
});

/** Measured facts of the days before the change. */
export const baseline = (change = {}) => ({
  cpl: '2480.5',
  facts: [
    fact('direct', 'yandex_search', {}, [
      { metric: 'paid_clicks', previous: null, unit: 'клики', value: '1480' },
      { metric: 'ad_spend', previous: null, unit: '₽', value: '29765.55' },
    ]),
    fact('metrika', 'yandex_search', { campaign_id: null, account: null }, [
      { metric: 'entry_visits', previous: null, unit: 'визиты', value: '1312' },
    ]),
  ],
  period: { start: '2026-11-17', end: '2026-11-30' },
  status: 'comparable',
  ...change,
});

const measure = (low, high, change = {}) => ({
  assumptions: 'Невесты города',
  confidence: 'medium',
  evidence: 'hypothesis',
  high,
  low,
  method: 'Снизу вверх',
  source: 'ЗАГС, Росстат',
  source_date: '2026-10-01',
  ...change,
});

export const market = {
  assessment: {
    capacity: null,
    category: 'Свадебные платья',
    end: '2026-12-31',
    forecast_matches_market: true,
    geography: 'Казань',
    sam: measure('900', '1200'),
    segment: 'Невесты',
    service_conditions: 'Примерка в ателье',
    start: '2026-12-01',
    tam: measure('4000', '4000', { evidence: 'fact' }),
    unit: 'orders',
  },
};

/** What the same limits make of the current forecast. */
export const marketPlan = () =>
  current(
    {},
    {
      financial: {
        actual_orders: '2',
        actual_profit: null,
        actual_revenue: '80000',
        actual_roi: null,
        currency: 'RUB',
        projected_orders: '5.5',
        projected_profit: null,
        projected_revenue: '220000',
        projected_roi: null,
      },
      market: {
        expected: '5.5',
        restriction: null,
        sam_share: { low: '0.46', high: '0.61' },
        tam_share: { low: '0.14', high: '0.14' },
      },
      market_unit: 'orders',
    },
  );
