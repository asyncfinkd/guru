// Shared fixture of the Gate 5 checks: answers of the API with a current plan,
// its recommendation and locked forecasts. They need an approved paid plan with
// imported facts, which a synthetic project does not have.

/** React blocks that the Leptos page does not have yet. */
export const UNPORTED = [
  '#forecast-details-inputs > div',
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
