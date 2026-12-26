// Gates 4 plan links, fact and deviation cards, goal and landing evidence.
import assert from 'node:assert/strict';
import {
  api,
  blur,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { seedProducts, seedProject } from './rust-g02-fixture.mjs';
import { scopeOf, UNPORTED } from './rust-g04-fixture.mjs';

const unported = UNPORTED.split(', ')
  .filter((selector) => !selector.endsWith('section:has(> h4)'))
  .join(', ');
const id = (n) => `0198f000-0000-7000-8000-${String(n).padStart(12, '0')}`;
const FIXED = 'fixed:home';
const CABINET = 'mobile-test';
const COUNTER = '9001';
const DATE = '2026-12-10T09:30:00Z';
const PERIOD = { start: '2026-11-01', end: '2026-11-14' };
const PREVIOUS = { start: '2026-10-18', end: '2026-10-31' };
const scopePeriod = (period = PERIOD) => ({
  period_start: period.start,
  period_end: period.end,
});
const targetUrl = 'https://atelier.example.com/';
const selectedPlanKey = (product) => `master:${product}`;
let project;
const seed = (context, origin) => {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  project ??= seedProject(call, 'Ателье «Нить»').then(async (seeded) => ({
    ...seeded,
    ...(await seedProducts(call, seeded.root)),
  }));
  return project;
};

const row = (metric, plan, fact, absolute, relative) => ({
  metric,
  plan,
  fact,
  absolute,
  relative,
});
const rows = [
  row('spend', '2000.00', '2250.00', '250', '0.125'),
  row('clicks', '30', '36', '6', '0.2'),
  row('conversions', null, '4.5', null, null),
];
const selectedGoal = {
  cpa: '750',
  result: {
    attribution: 'Последний переход',
    conversions: '3',
    selection: {
      campaign: '9912345',
      counter_id: COUNTER,
      goal_id: '42',
      product_id: null,
      registry_campaign: id(1),
    },
  },
};
const imported = (own, planKey) => ({
  ...scopePeriod(),
  campaign: 'Свадебные платья · РСЯ',
  campaign_id: id(1),
  conversion_definition: 'Заявка на примерку',
  currency: 'RUB',
  direct_api: true,
  direct_gallery: null,
  dynamics: {
    ...scopePeriod(PREVIOUS),
    metrics: [{ metric: 'clicks', absolute: '6', relative: '0.2' }],
  },
  external_id: '9912345',
  finance: {
    cac: '2250',
    cpa: '500',
    drr: '0.225',
    gross: '7000',
    orders: '1',
    profit: '4750',
    revenue: '10000',
    roas: '4.4444',
    romi: '2.1111',
  },
  kind: 'paid',
  metrics: { spend: '2250.00', clicks: '36', conversions: '4.5' },
  plan_key: planKey,
  plan_reason: planKey ? 'mismatch' : 'no_link',
  product_id: own,
  requested_period_end: '2026-11-20',
  rows,
  selected_goal: selectedGoal,
  source: 'Директ',
  time_zone: 'Europe/Moscow',
});
const planLine = (product) => ({
  budget: '2000',
  campaign_name: 'Платья · План РСЯ',
  card: 'master',
  key: selectedPlanKey(product),
  launch_status: 'ready',
  product_id: product,
  tool: 'yandex_rsya',
});
const approvedRow = (product, version) => ({
  ...scopePeriod(),
  account_id: CABINET,
  campaign_id: id(1),
  campaign_name: 'Свадебные платья · РСЯ',
  currency: 'RUB',
  external_id: '9912345',
  landing_url: targetUrl,
  linked_version_id: version,
  metrics: rows.map((value) => ({
    ...value,
    reason: value.fact == null ? 'no_fact' : null,
  })),
  page_key: FIXED,
  plan_currency: 'RUB',
  product_id: product,
  report_id: id(2),
  source: 'Подтверждённый отчёт',
  versions: [{ ...scopePeriod(), approved_at: DATE, id: id(3) }],
});
const metrika = (key = FIXED, change = {}) => ({
  key,
  name: 'Страница ателье',
  url: targetUrl,
  fact: {
    ...PERIOD,
    checked_at: DATE,
    complete_through: PERIOD.end,
    counter_id: COUNTER,
    goal_id: '42',
    page_key: key,
    target_visits: 0,
    url: targetUrl,
    visitors: 468,
    visits: 512,
  },
  issue: null,
  ...change,
});
const counts = {
  clicks: 20,
  ctr: '8.5',
  impressions: 235,
  position: '7.3',
};
const organic = (key = FIXED) => ({
  ...PERIOD,
  checked_at: DATE,
  days: [
    { ...counts, date: PERIOD.start },
    {
      clicks: 0,
      ctr: null,
      date: '2026-11-02',
      impressions: 0,
      position: null,
    },
  ],
  device: '',
  expected_days: 14,
  host_id: 'https:atelier.example.com:443',
  key,
  location: '',
  name: 'Платья на заказ',
  queries: [
    {
      coverage: 'partial',
      key: 'evening-boutique',
      phrase: 'вечернее платье на заказ',
      status: 'other_page',
      target: {
        jtbd_id: null,
        jtbd_scope: null,
        key: 'evening-boutique',
        not_relevant: false,
        phrase: 'вечернее платье на заказ',
        relevance: 'high',
        semantic_key: 'evening-boutique',
        semantic_page: 'fixed:home',
        source_id: null,
        wordstat_frequency: '215',
      },
      urls: [
        {
          change: {
            clicks: '4',
            ctr_points: '0.7',
            impressions: '12',
            position: '-0.3',
          },
          current: {
            complete: true,
            covered_days: 14,
            period: PERIOD,
            totals: counts,
          },
          matches_page: false,
          previous: {
            complete: false,
            covered_days: 11,
            period: PREVIOUS,
            totals: counts,
          },
          url: 'https://atelier.example.com/catalog',
        },
      ],
    },
  ],
  query_exports: [{ queries: [], region: 'Казань' }],
  query_period: PERIOD,
  region: '',
  totals: counts,
  url: targetUrl,
});

const dataFixture =
  ({ metrikaOnly, organicOnly, refuse }) =>
  async ({ page, seeded }) => {
    let linked = null;
    let version = null;
    await routeGets(
      page,
      seeded,
      ['/evaluation/approved-comparisons'],
      (route) => route.fulfill({ json: [approvedRow(seeded.first, version)] }),
    );
    await routeGets(page, seeded, ['/evaluation/data'], async (route) => {
      const current = await route.fetch();
      const json = await current.json();
      const product = new URL(route.request().url()).searchParams.get(
        'product_id',
      );
      const key = product ? `product:${product}` : FIXED;
      if (metrikaOnly) {
        json.metrika_landings = [
          metrika(key),
          metrika('fixed:service', {
            fact: null,
            issue: {
              ...PERIOD,
              checked_at: DATE,
              counter_id: COUNTER,
              issue: 'incomplete',
              page_key: 'fixed:service',
              url: targetUrl,
            },
            url: `${targetUrl}service`,
          }),
        ];
      } else if (organicOnly) {
        json.webmaster_landings = [organic(key)];
      } else {
        const tool = {
          tool: 'yandex_rsya',
          imports: [],
          last_import_at: DATE,
          loaded: true,
          observations: [imported(seeded.first, linked)],
          totals: [
            {
              ...scopePeriod(),
              currency: 'RUB',
              metrics: [
                { metric: 'spend', value: '2250' },
                { metric: 'clicks', value: '36' },
              ],
              profit: '4750',
              revenue: '10000',
              romi: '2.1111',
            },
          ],
        };
        json.tools = [
          tool,
          ...json.tools.filter((data) => data.tool !== tool.tool),
        ];
        json.plans = [planLine(seeded.first)];
      }
      await route.fulfill({ response: current, json });
    });
    await page.route('**/evaluation/plan-links', async (route) => {
      const body = route.request().postDataJSON();
      assert.equal(body.campaign_id, id(1));
      assert.equal(body.tool, 'yandex_rsya');
      if (refuse) return serverError(route);
      if (body.approved_version_id) {
        assert.equal(body.approved_version_id, id(3));
        version = body.remove_approved ? null : body.approved_version_id;
      } else {
        assert.equal(body.plan_key, selectedPlanKey(seeded.first));
        linked = body.plan_key;
      }
      await route.fulfill({ status: 204 });
    });
  };

const ecommerceFixture = async ({ page, seeded }) => {
  await dataFixture({ metrikaOnly: true })({ page, seeded });
  await page.route('**/metrika/ecommerce-item', (route) =>
    route.fulfill({
      json: {
        confirmed_at: DATE,
        counter_id: COUNTER,
        item_id: null,
        items: ['dress1', 'dress2'].map((item_id) => ({
          confirmed_at: DATE,
          current: true,
          item_id,
          observed_names: ['Свадебное платье'],
          source_end: PERIOD.end,
          source_host: 'atelier.example.com',
          source_start: PERIOD.start,
        })),
      },
    }),
  );
  await page.route('**/metrika/ecommerce-visits?*', (route) => {
    const traffic = new URL(route.request().url()).searchParams.get('traffic');
    return route.fulfill({
      json: {
        ...PERIOD,
        cart_visits: traffic === 'network' ? 0 : 6,
        counter_id: COUNTER,
        detail_visits: traffic === 'network' ? 12 : 42,
        incomplete: traffic === 'network',
        item_id: null,
        item_ids: ['dress1', 'dress2'],
        purchase_visits: null,
        sampled: traffic === 'network',
        time_zone: 'Europe/Moscow',
      },
    });
  });
};

async function open({ page }, tool = 'yandex_rsya', name = 'company') {
  const own = scopeOf(page, name);
  if (tool !== 'yandex_metrika') await own.platform('yandex').click();
  if (tool === 'yandex_rsya') await own.direct.click();
  await own.tool(tool).click();
  const card = own.card(tool);
  await card.locator('section > h4').first().waitFor();
  return card;
}

const planSelector = (card) =>
  card.locator('[data-evaluation-plan] select').first();
const showPlan = async (card) => {
  await card.locator('[data-evaluation-plan] > summary').first().click();
};
const scenarios = [
  {
    name: 'ordinary-facts',
    before: dataFixture({}),
    action: async (all) => {
      const card = await open(all);
      await card.locator('[data-evaluation-fact]').first().waitFor();
      await card
        .locator('[data-evaluation-observation] details > summary')
        .first()
        .click();
      await card
        .locator('[data-evaluation-observation] details > summary')
        .last()
        .click();
    },
  },
  ...['linked', 'refused'].map((name) => ({
    name: `plan-${name}`,
    before: dataFixture({ refuse: name === 'refused' }),
    action: async (all) => {
      const card = await open(all);
      await card.locator('[data-evaluation-plan]').first().waitFor();
      await showPlan(card);
      await planSelector(card).selectOption(selectedPlanKey(all.seeded.first));
      if (name === 'linked')
        await all.page.waitForFunction(
          (expected) =>
            document.querySelector('[data-evaluation-plan] select')?.value ===
            expected,
          selectedPlanKey(all.seeded.first),
        );
      else await card.getByRole('alert').waitFor();
    },
  })),
  {
    name: 'approved-version',
    before: dataFixture({}),
    action: async (all) => {
      const card = await open(all);
      const selector = card.locator('[data-approved-comparisons] select');
      await selector.selectOption(id(3));
      await all.page.waitForFunction(
        (version) =>
          document.querySelector('[data-approved-comparisons] select')
            ?.value === version,
        id(3),
      );
    },
  },
  {
    name: 'metrika',
    before: dataFixture({ metrikaOnly: true }),
    action: async (all) => {
      const card = await open(all, 'yandex_metrika');
      await card.locator('[id*="fixed%3Ahome"]').waitFor();
    },
  },
  {
    name: 'ecommerce',
    before: ecommerceFixture,
    action: async (all) => {
      const card = await open(all, 'yandex_metrika', 'product');
      await card
        .locator('select:has(option[value=network])')
        .selectOption('network');
      await card.getByText('12', { exact: true }).waitFor();
    },
  },
  {
    name: 'webmaster',
    before: dataFixture({ organicOnly: true }),
    action: async (all) => {
      const card = await open(all, 'yandex_organic');
      const landed = card.locator('[id*="fixed%3Ahome"]').first();
      await landed.locator('details > summary').first().click();
      await landed.locator('details > summary').last().click();
    },
  },
];

await runPairs({
  gate: 'evaluation',
  unported,
  seed,
  ready: (page) => page.locator('main header').first(),
  section: (page) => page.locator('main header').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    async action(all) {
      await all.page.locator('[data-gate-scope=product] select').waitFor();
      await scenario.action(all);
      await blur(all.page);
    },
  })),
});
