// G05Ad paired React/Rust verification of «Прогноз Aladdin» and «Рекомендации
// Aladdin» in the command panel of Gate 5. Environment and output as in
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
  accepted,
  current,
  fullChoice,
  fullPlan,
  organicLanding,
  withPlan,
  withPriority,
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
const aladdin = company + '/aladdin';
/** A plan with the recommendation computed for it. */
const shown = (plan, kind, choice, change = () => {}) =>
  both(
    patched(company, withPlan(plan)),
    patched(aladdin, (data) => {
      withPriority(plan, kind, choice)(data);
      change(data.forecast.priority, data);
    }),
  );
const writes =
  (handler) =>
  ({ page }) =>
    page.route('**/aladdin/*', (route) =>
      route.request().method() === 'POST' ? handler(route) : route.fallback(),
    );
const panel = '#forecast-details-inputs';
const own = (seeded) => `/forecast/products/${seeded.first}`;
const choose = async ({ page }) => {
  const label = 'Свадебное платье';
  await page.getByLabel('Объект анализа').selectOption({ label });
  await page.locator('#summary').getByText(label).waitFor();
};
/** Every disclosure of the forecast. */
const openAll = async ({ page }) => {
  const summaries = page.locator('#forecast-evidence details > summary');
  await summaries.first().waitFor();
  for (const summary of await summaries.all()) await summary.click();
};
const reset = ({ page }) =>
  page.locator('#command-recommendations').getByRole('button').first();
const adjusted = (after) =>
  patched(aladdin, (data) => {
    data.forecast.metric = 'leads';
    Object.assign(data.after, after);
  });

const scenarios = [
  { name: 'start', action: openAll },
  {
    name: 'plan',
    before: shown(current(), 'observe'),
    action: openAll,
  },
  {
    name: 'roi',
    before: shown(fullPlan(), 'review_market'),
    action: openAll,
  },
  {
    name: 'revenue',
    before: shown(fullPlan('revenue'), 'review_market', {}, (priority) => {
      priority.can_confirm = true;
    }),
    action: openAll,
  },
  {
    name: 'choice',
    before: shown(fullPlan('leads'), 'review_page_price', fullChoice()),
    action: openAll,
  },
  {
    // The lifecycle decided: its advice is not repeated.
    name: 'lifecycle',
    before: shown(fullPlan('leads'), 'review_lifecycle', {
      decisive: 0,
      evidence: [
        {
          ...fullChoice().evidence[1],
          kind: 'lifecycle_followup',
          source: 'lifecycle',
        },
      ],
    }),
    action: openAll,
  },
  {
    name: 'history',
    before: shown(current(), 'check_landing', {}, (priority) => {
      priority.accepted = true;
      priority.history = accepted();
    }),
    action: openAll,
  },
  {
    // Computed for another fact: only the forecast is shown.
    name: 'outdated',
    before: both(
      patched(company, withPlan(current())),
      patched(aladdin, withPriority(current({ actual: '3' }), 'check_cause')),
    ),
  },
  {
    name: 'below',
    before: adjusted({
      change: { kind: 'delta', value: -2.25 },
      status: 'below',
      unit: 'percent',
      value: 41.5,
    }),
  },
  {
    name: 'reachable',
    before: adjusted({
      change: { kind: 'delta', value: 1250.4 },
      status: 'reachable',
      unit: 'rub',
      value: 98000,
    }),
  },
  {
    name: 'organic',
    before: patched('/evaluation/data', (data) => {
      data.webmaster_landings = [organicLanding()];
    }),
  },
  { name: 'loading', pending: true, before: answered(aladdin, hold) },
  {
    name: 'error',
    before: answered(aladdin, serverError),
    action: ({ page }) =>
      page
        .locator('#forecast-plan')
        .getByRole('alert')
        .waitFor({ timeout: 30000 }),
  },
  {
    name: 'resetting',
    pending: true,
    before: writes(hold),
    action: async (all) => {
      await reset(all).click();
      await all.page.waitForFunction(
        () =>
          document.querySelector('#command-recommendations button').disabled,
      );
    },
  },
  {
    name: 'reset-refused',
    before: writes(serverError),
    action: async (all) => {
      await reset(all).click();
      await all.page
        .locator('#command-recommendations')
        .getByText('Внутренняя ошибка.')
        .waitFor();
    },
  },
  {
    name: 'accept-refused',
    before: both(
      shown(current(), 'check_landing', {}, (priority) => {
        priority.can_confirm = true;
      }),
      writes(serverError),
    ),
    action: async ({ page }) => {
      const block = page.locator('#forecast-evidence');
      await block
        .locator('section section button, section button')
        .first()
        .click();
      await block.getByRole('alert').waitFor();
    },
  },
  { name: 'product', products: true, action: openAll },
  {
    name: 'product-choice',
    products: true,
    before: both(
      patched(own, withPlan(fullPlan('leads'))),
      patched(
        (seeded) => own(seeded) + '/aladdin',
        withPriority(fullPlan('leads'), 'review_page_price', fullChoice()),
      ),
    ),
    action: openAll,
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
      await opened.page.locator(panel + ' > summary').click();
      await opened.page.locator('#command-inputs').waitFor();
      if (!/^(loading|error)$/.test(scenario.name))
        await opened.page.locator('#command-recommendations').waitFor();
      await scenario.action?.(opened);
      await blur(opened.page);
    },
  })),
});
