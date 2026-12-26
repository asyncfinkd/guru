// Shared fixture of the Gate 5 checks: answers of the API with a current plan,
// its recommendation and locked forecasts. They need an approved paid plan with
// imported facts, which a synthetic project does not have.

/** React blocks that the Leptos page does not have yet. */
export const UNPORTED = [
  // «Подтверждённый бизнес» of Gate 4.
  '#command-inputs > details > :not(summary)',
  '#stage-act > details > :not(summary)',
].join(', ');

export async function refuseAladdinWrite(page, path, control) {
  let release;
  const pending = new Promise((resolve) => (release = resolve));
  await page.route(
    path,
    async (route) => {
      await pending;
      await route.fulfill({
        status: 422,
        json: { error: { code: 'validation', message: 'Уже изменилось.' } },
      });
    },
    { times: 1 },
  );
  const button = await control.elementHandle();
  try {
    await control.click();
    // Let Chromium apply the disabled button's native focus transition before
    // the write returns. An immediate response can straddle a render frame.
    await page.waitForFunction(
      (node) => node.disabled && document.activeElement === document.body,
      button,
    );
  } finally {
    release();
    await button.dispose();
  }
}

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

/** A plan with every part of its evidence. */
export const fullPlan = (metric = 'roi') => {
  const limits = {
    allowed_cpa: 5200.5,
    break_even_cpa: 7100,
    costs_before_advertising: null,
    revenue: null,
    target_profit: null,
    units: null,
  };
  const source = {
    goal_cost: null,
    goal_cpa_difference: null,
    goal_end: null,
    goal_metric: null,
    goal_start: null,
    goal_version: 1,
    limits,
    model_version: 4,
    product_id: id(20),
  };
  const plan = current(
    { comparable_intervals: 3, range_low: '8', range_high: '12.5', gap: '2.5' },
    {
      budget_projection: '28500.75',
      economics: {
        allowed_cpc: null,
        allowed_cpl: '1300',
        approved_plan: null,
        approved_source: { ...source, model_version: 3 },
        budget_risk: false,
        conversion: {
          multiple_orders: 0,
          paid: 2,
          pending: 1,
          qualified: 4,
          ratio: null,
          unverified: 0,
        },
        cpa_difference: '-300',
        cpl_difference: '120.5',
        goal_cpl_difference: null,
        learning: null,
        over_limit: false,
        remaining_approved_budget: null,
        source,
      },
      financial: {
        actual_orders: '2',
        actual_profit: null,
        actual_revenue: '80000',
        actual_roi: null,
        currency: 'USD',
        projected_orders: null,
        projected_profit: null,
        projected_revenue: null,
        projected_roi: null,
      },
      historical_errors: [1, 2].map((n) => ({
        actual: String(8 + n),
        error: String(n - 1.5),
        forecast_id: id(30 + n),
        period: { start: '2026-11-01', end: '2026-11-14' },
        predicted: '9.5',
      })),
      lifecycle_advice: {
        followup: {
          channel: 'Рассылка',
          date: null,
          economic_goal: 'Повторная покупка',
          offer: 'Аксессуары',
          period: null,
          relationship: 'additional_offer',
          restriction: 'После примерки',
          trigger: 'Покупка платья',
        },
        kind: 'prepare_followup',
        review_on: '2026-12-20',
        sample_size: 14,
        segment_id: id(40),
        source: 'CRM',
      },
      market: {
        expected: '11',
        restriction: 'capacity',
        sam_share: { low: '0.9', high: '1.2' },
        tam_share: null,
      },
      market_conflict: true,
      missed_intervals: 1,
      report_ids: [REPORT, id(5)],
    },
  );
  plan.schedule.metric = metric;
  return plan;
};

/** The choice of a format with evidence of every form. */
export const fullChoice = () => ({
  alternatives: ['continue', 'adjust', 'add'].map((kind, index) => ({
    additional_ad_spend: index ? '5000' : null,
    kind,
    profit_change: null,
    projected_result: index ? '12.5' : null,
    reason: index ? 'unproven_effect' : 'conditional_forecast',
    review_on: '2026-12-12',
    selected: index === 1,
  })),
  decisive: 0,
  evidence: [
    {
      ...evidence('price_mismatch', 'published_page', 'price'),
      checked_on: '2026-12-08',
      items: ['45 000 ₽', ''],
    },
    {
      ...evidence('informational_demand', 'wordstat'),
      items: ['как выбрать свадебное платье'],
      observation: {
        count: 12400,
        period_end: '2026-11-30',
        period_start: '2026-11-01',
        phrase_key: 'как выбрать свадебное платье',
        query_type: 'Все устройства',
        received_on: '2026-12-01',
        region: 'Казань',
        source: 'wordstat',
      },
    },
    evidence('tool_unavailable', 'marketing', 'yandex_rsya'),
    {
      ...evidence('format_scheduled', 'article', 'article'),
      items: ['Как выбрать платье', 'Силуэты'],
      scheduled_on: '2026-12-12',
    },
  ],
  formats: [
    format({ evidence: 3 }),
    format({
      available_resource: null,
      certainty: 'unknown',
      reason: 'missing_resource',
      row: 'long_video',
      scheduled_on: null,
      selected: false,
    }),
  ],
  metric: 'cpl',
  remaining_budget: '12000.5',
});

const iteration = (n, change = {}) => ({
  after: `Заголовок страницы, вариант ${n}`,
  change_date: `2026-12-0${n}`,
  id: id(50 + n),
  outcome: '',
  status: 'checking',
  ...change,
});

/** Accepted actions: linked to a change, to be linked, and withdrawn. */
export const accepted = () =>
  [
    {
      iteration: iteration(3, { outcome: 'Заявок больше', status: 'worked' }),
    },
    { iteration: iteration(4) },
    { available_iterations: [iteration(1), iteration(2)] },
    { invalid_iteration: true, withdrawn_at: '2026-12-09T08:00:00Z' },
  ].map((change, index) => ({
    accepted_at: `2026-12-0${index + 2}T10:20:00Z`,
    available_iterations: [],
    goal_version: 2,
    id: `action-${index}`,
    invalid_iteration: false,
    iteration: null,
    kind: 'check_landing',
    period: { start: '2026-12-01', end: '2026-12-14' },
    plan_version: id(3),
    previous_actual: '4',
    previous_gap: index ? '2.5' : null,
    tool: 'yandex_search',
    withdrawn_at: null,
    ...change,
  }));

/** A landing page that search shows for the queries of another one. */
export const organicLanding = () => {
  const totals = (impressions) => ({
    clicks: 3,
    ctr: null,
    impressions,
    position: null,
  });
  const period = { start: '2026-11-01', end: '2026-11-30' };
  const url = (path, impressions) => ({
    change: null,
    current: {
      complete: true,
      covered_days: 30,
      period,
      totals: totals(impressions),
    },
    matches_page: false,
    previous: null,
    url: `https://atelier.example.com/${path}`,
  });
  const query = (key, status, urls) => ({
    coverage: null,
    key,
    phrase: key,
    status,
    target: null,
    urls,
  });
  return {
    checked_at: null,
    days: [],
    device: '',
    ...period,
    expected_days: 30,
    host_id: 'https:atelier.example.com:443',
    key: 'fixed:home',
    location: '',
    name: 'Главная',
    queries: [
      query('свадебные платья', 'several_pages', [
        url('dresses/', 210),
        url('sale/', 40),
        url('old/', 0),
      ]),
      query('ателье казань', 'expected_page', [url('', 90)]),
      query('платье на заказ', 'other_page', [url('blog/', 12)]),
    ],
    query_exports: [],
    query_period: null,
    region: '',
    totals: null,
    url: 'https://atelier.example.com/',
  };
};

/** Measured facts of the plan for the stages of the funnel. */
export function measuredPlan() {
  const fact = (metric, value, unit, change = {}) => ({
    checked_at: '2026-12-10T09:00:00Z',
    indirect: false,
    metric,
    period: { start: '2026-12-01', end: '2026-12-08' },
    previous: null,
    previous_period: null,
    unit,
    value,
    ...change,
  });
  const previous = (value) => ({
    previous: value,
    previous_period: { start: '2026-11-17', end: '2026-11-30' },
  });
  return current(
    {},
    {
      funnel_measurements: [
        fact('impressions', '12500', 'count', previous('9800')),
        fact('spend', '29999.5', 'rub'),
        fact('clicks', '480', 'count', { indirect: true }),
        fact('ctr', '3.84', 'percent', previous('4.1')),
        fact('leads', '4', 'count', previous('4')),
        fact('sales', '2', 'count', { indirect: true, ...previous('3') }),
      ],
    },
  );
}

/** Stage items with facts, and a stage without items. */
export function funnelFacts(data) {
  const [aware, appeal, ask, , advocate] = data.stages;
  for (const [index, entry] of aware.entries.entries())
    Object.assign(entry, {
      ready: index % 2 === 0,
      fact:
        index < 2
          ? {
              certainty: index ? 'conflict' : 'confirmed',
              items: ['Платья на заказ', 'Казань'],
            }
          : null,
    });
  appeal.complete = true;
  for (const entry of appeal.entries) entry.ready = true;
  ask.entries = [];
  advocate.complete = true;
}

export const visits = (change = {}) => ({
  cart_visits: 1240,
  counter_id: '12345678',
  detail_visits: 15300,
  end: '2026-12-08',
  incomplete: false,
  item_id: null,
  item_ids: ['dress-1', 'dress-2'],
  purchase_visits: null,
  sampled: false,
  start: '2026-12-01',
  time_zone: 'Europe/Moscow',
  ...change,
});

/** A product's own week with a lead goal: its forecast can be fixed. */
export async function plannedProduct(call, root, product, name) {
  const forecast = `${root}/forecast/products/${product}`;
  const set = (key, value) => call(forecast + '/period', 'PUT', { key, value });
  const { today } = await set('duration', '7');
  const { timing } = await set('change', today);
  await call(
    `${root}/products/${product}/goal`,
    'PUT',
    {
      metric: 'leads',
      start: timing.after.start,
      end: timing.after.end,
      target: '40',
      budget: '5000',
      allowed_cost: '300',
    },
    0,
  );
  return { name, product };
}

export const fixLearning = (call, root, product) =>
  call(`${root}/forecast/products/${product}/learning/lock`, 'POST', {
    decision_plan: 'Запустить поиск, затем РСЯ',
    hypotheses: ['5 000', '10 000', '2,5', '3', '', '900'],
  });

const rate = (mean) => ({
  a: 3,
  b: 97,
  k: 12,
  mean,
  n: 480,
  p10: mean / 2,
  p90: mean * 1.6,
  prior: 0.03,
  weight: 100,
});

/** A finished cycle with every kind of diagnosis step. */
export const reviewed =
  (decision, change = {}) =>
  (data) => {
    const [view] = data.locks;
    view.ended = true;
    view.facts = [4800, 9500, 0.031, 0.0045, null, 45000];
    view.journal = [
      {
        created_at: '2026-12-09T10:00:00Z',
        entry: {
          bounce: 41.5,
          clicks: 295,
          date: '2026-12-08',
          external: 'Праздники',
          goal_ok: 'yes',
          impressions: 9500,
          launch_date: '2026-12-02',
          leads: 2,
          moderation: 'no',
          note: 'Сменили заголовок',
          publications: 3,
          revenue: 45000,
          sales: 1,
          spend: 4800.5,
          test_lead_ok: null,
        },
        id: id(60),
      },
    ];
    const link = (name, status, value) => ({
      kind: 'link',
      high: 0.05,
      link: name,
      low: 0.02,
      status,
      value,
    });
    view.review = {
      decision,
      diagnosis: {
        broken_link: 'site_conversion',
        clicks_needed: 700,
        miss: 'link',
        outcome: 'miss',
        steps: [
          { kind: 'data', reason: 'confirmed', status: 'ok' },
          { kind: 'fact' },
          { kind: 'result', above: true },
          {
            kind: 'execution',
            budget: 5000,
            moderation_failed: false,
            spent: 2100,
            status: 'problem',
          },
          {
            kind: 'volume',
            chance: 0.42,
            clicks: 295,
            leads: 2,
            p: 0.03,
            status: 'problem',
          },
          { kind: 'bounce', bounce: 41.5 },
          link('ctr', 'ok', 0.031),
          link('site_conversion', 'problem', 0.0045),
          link('sale_conversion', 'nodata', null),
          { kind: 'external', status: 'unconfirmed', text: 'Праздники' },
        ],
      },
      fact: {
        clicks: 295,
        impressions: 9500,
        leads: 2,
        revenue: 45000,
        sales: 1,
        spend: 4800.5,
      },
      journal: view.journal[0].entry,
      update: {
        coverage: { hits: 2, total: 5 },
        rates: [
          { link: 'ctr', update: rate(0.031) },
          { link: 'site_conversion', update: rate(0.0087) },
        ],
        sources: { aladdin: 1, hypothesis: 2 },
      },
      ...change,
    };
    data.knowledge = [
      {
        calibration: 1.25,
        channel: 'Яндекс Директ',
        cycles: 3,
        hits: 2,
        misses: [
          { count: 2, miss: 'link' },
          { count: 1, miss: 'external' },
        ],
        niche: 'Свадебные платья',
        norms: { ctr: 0.031, sale_conversion: null, site_conversion: 0.0087 },
        total: 5,
        weights: { aladdin: 0.4, hypothesis: 0.6 },
      },
    ];
  };

/** The candidates of an approved plan with two campaigns. */
export const captured = (change = {}) => ({
  block: null,
  campaigns: [
    {
      account: 'atelier',
      external_id: '7123456',
      id: CAMPAIGN,
      name: 'Свадебные платья · поиск',
    },
    {
      account: 'atelier',
      external_id: '7123457',
      id: id(6),
      name: 'Вечерние платья · РСЯ',
    },
  ],
  candidate: { revision: 'r1', snapshot: lock(1).snapshot },
  locks: [],
  ...change,
});
