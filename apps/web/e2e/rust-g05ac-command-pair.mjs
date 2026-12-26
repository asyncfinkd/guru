// G05Ac paired React/Rust verification of «Цель и период», «Исходные
// показатели» and the market limits of Gate 5. Environment and output as in
// rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { seedProducts, seedProject } from './rust-g02-fixture.mjs';
import {
  UNPORTED,
  baseline,
  market,
  marketPlan,
  planContext,
  withPlan,
} from './rust-g05-fixture.mjs';

/** The object is chosen on the page and the choice is a write: one project each. */
const projects = new Map();
function seed(context, origin, { name, products = false }) {
  const key = products && name;
  if (!projects.has(key)) {
    const call = (path, method, data, version) =>
      api(context, origin, path, method, data, version);
    projects.set(
      key,
      seedProject(call, 'Ателье «Нить»').then(async (seeded) =>
        products
          ? { ...seeded, ...(await seedProducts(call, seeded.root)) }
          : seeded,
      ),
    );
  }
  return projects.get(key);
}

const company = '/forecast/company';
const answered =
  (path, handler) =>
  ({ page, seeded }) =>
    routeGets(
      page,
      seeded,
      [typeof path === 'string' ? path : path(seeded)],
      handler,
    );
const patched = (path, change) =>
  answered(path, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    change(json);
    await route.fulfill({ response, json });
  });
const both =
  (...steps) =>
  async (all) => {
    for (const step of steps) await step(all);
  };
const writes =
  (handler) =>
  ({ page }) =>
    page.route('**/forecast/company/period', (route) =>
      route.request().method() === 'GET' ? route.fallback() : handler(route),
    );
const panel = '#forecast-details-inputs';
const open = ({ page }) => page.locator(panel + ' > summary').click();
const own = (seeded) => `/forecast/products/${seeded.first}`;
const choose = async ({ page }) => {
  const label = 'Свадебное платье';
  await page.getByLabel('Объект анализа').selectOption({ label });
  await page.locator('#summary').getByText(label).waitFor();
};
const week = ({ page }) =>
  page
    .locator('#command-goal')
    .getByRole('button', { name: '7 дн.', exact: true });

const scenarios = [
  { name: 'start' },
  { name: 'planned', before: patched(company, planContext) },
  {
    // The period of the plan differs from the shown one; another currency.
    name: 'plan-mismatch',
    before: patched(company, (data) => {
      planContext(data);
      Object.assign(data.plan_context, {
        plan_period_matches: false,
        budget_pace: null,
        progress: [],
        progress_issue: 'goal_period_mismatch',
      });
      Object.assign(data.plan_context.plans[0], { budget: null, vat: '' });
    }),
  },
  {
    name: 'plan-currency',
    before: patched(company, (data) => {
      planContext(data);
      data.plan_context.budget_pace = null;
      data.plan_context.goal_schedule.interval_days = null;
      data.plan_context.plans[0].currency = 'USD';
    }),
  },
  {
    name: 'plan-unavailable',
    before: patched(company, (data) => {
      planContext(data);
      Object.assign(data.plan_context, {
        active_plan_version: null,
        selection_unavailable: true,
        progress_issue: 'no_approved_plan',
        progress: [],
        budget_pace: null,
        plan_period_matches: false,
      });
    }),
  },
  {
    name: 'goal',
    before: patched(company, (data) => {
      withPlan(null)(data);
      Object.assign(data.goal, {
        current: false,
        metric: 'revenue',
        target: '250000.5',
        target_readout: '250000.5',
      });
    }),
  },
  {
    name: 'baseline',
    before: patched(company, (data) => {
      data.inputs.baseline = baseline();
    }),
  },
  {
    name: 'baseline-campaign',
    before: patched(company, (data) => {
      data.inputs.baseline = baseline({
        cpl: null,
        status: 'paid_scope_unconfirmed',
      });
    }),
  },
  {
    name: 'baseline-empty',
    before: patched(company, (data) => {
      data.inputs.baseline = baseline({
        cpl: null,
        facts: [],
        status: 'no_facts',
      });
    }),
  },
  {
    name: 'market',
    before: both(
      answered('/market-assessment', (route) =>
        route.fulfill({ json: market }),
      ),
      patched(company, withPlan(marketPlan())),
    ),
  },
  {
    name: 'market-loading',
    pending: true,
    before: answered('/market-assessment', hold),
  },
  {
    name: 'market-error',
    before: answered('/market-assessment', serverError),
    action: ({ page }) =>
      page.locator(panel).getByRole('alert').waitFor({ timeout: 30000 }),
  },
  {
    name: 'saving',
    pending: true,
    before: writes(hold),
    action: async (all) => {
      await week(all).click();
      await all.page.waitForFunction(
        () => document.querySelector('#command-goal button').disabled,
      );
    },
  },
  {
    name: 'refused',
    before: writes(serverError),
    action: async (all) => {
      await week(all).click();
      await all.page
        .locator('#command-goal')
        .getByText('Внутренняя ошибка.')
        .waitFor();
    },
  },
  { name: 'product', products: true },
  {
    name: 'product-planned',
    products: true,
    before: patched(own, (data) => {
      planContext(data);
      Object.assign(data.inputs, {
        calendar: { planned: 4, done: 2 },
        search_groups: { fixed: 3, draft: 1 },
        product_campaigns: {
          direct: [
            {
              account_id: 'atelier',
              external_id: '7123456',
              id: null,
              name: 'Свадебные платья · поиск',
              placements: ['yandex_search', 'yandex_rsya'],
            },
          ],
          confirmed_page: [
            {
              account_id: 'atelier',
              external_id: '7123457',
              id: null,
              name: '7123457',
              placements: ['yandex_rsya'],
            },
          ],
        },
      });
    }),
    action: ({ page }) =>
      page
        .locator('#command-inputs summary')
        .filter({ hasText: 'ампани' })
        .first()
        .click(),
  },
];

await runPairs({
  gate: 'forecasting',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('main header'),
  section: (page) => page.locator('main header').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    action: async (opened) => {
      await opened.page.locator('#summary').waitFor();
      if (scenario.products) await choose(opened);
      await open(opened);
      await opened.page.locator('#command-inputs').waitFor();
      await scenario.action?.(opened);
      await blur(opened.page);
    },
  })),
});
