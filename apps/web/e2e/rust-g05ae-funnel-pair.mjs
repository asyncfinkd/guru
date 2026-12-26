// G05Ae paired React/Rust verification of «Маркетинговая воронка 5A» of Gate 5.
// Environment and output as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import {
  ecommerceItems,
  seedProducts,
  seedProject,
} from './rust-g02-fixture.mjs';
import {
  UNPORTED,
  funnelFacts,
  measuredPlan,
  visits,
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
const panel = '#forecast-details-funnel';
const own = (seeded) => `/forecast/products/${seeded.first}`;
const choose = async ({ page }) => {
  const label = 'Свадебное платье';
  await page.getByLabel('Объект анализа').selectOption({ label });
  await page.locator('#summary').getByText(label).waitFor();
};
const metrika = (name) => (seeded) =>
  `/products/${seeded.first}/metrika/${name}`;
const items = answered(metrika('ecommerce-item'), (route) =>
  route.fulfill({
    json: ecommerceItems({ counter_id: visits().counter_id }),
  }),
);
/** Confirmed items, a plan with measured days and the visits' answer. */
const ecommerce = (handler) =>
  both(
    items,
    patched(own, withPlan(measuredPlan())),
    answered(metrika('ecommerce-visits'), handler),
  );
const report = (change) =>
  ecommerce((route) => route.fulfill({ json: visits(change) }));
const adjusted = patched(company + '/aladdin', (data) => {
  for (const stage of data.after.stages) {
    stage.missing = false;
    for (const [index, row] of stage.rows.entries())
      Object.assign(row, {
        change: [
          { kind: 'delta', value: 12.5 },
          { kind: 'delta', value: -3 },
          { kind: 'same' },
        ][index % 3],
        value: 1200.25 * (index + 1),
      });
  }
});

const scenarios = [
  { name: 'start' },
  { name: 'measured', before: patched(company, withPlan(measuredPlan())) },
  { name: 'facts', before: patched(company + '/funnel', funnelFacts) },
  { name: 'adjusted', before: adjusted },
  {
    name: 'confirmed',
    before: patched(company + '/aladdin', (data) => {
      for (const [index, item] of data.recommendations.entries())
        Object.assign(item, {
          can_confirm: index % 2 === 0,
          confirmed: index % 2 === 1,
        });
    }),
  },
  {
    name: 'loading',
    pending: true,
    before: answered(company + '/funnel', hold),
  },
  {
    name: 'error',
    before: answered(company + '/funnel', serverError),
    action: ({ page }) =>
      page.locator(panel).getByRole('alert').waitFor({ timeout: 30000 }),
  },
  {
    name: 'aladdin-loading',
    pending: true,
    before: answered(company + '/aladdin', hold),
  },
  {
    name: 'refused',
    before: both(
      patched(company + '/aladdin', (data) => {
        for (const item of data.recommendations) item.can_confirm = true;
      }),
      ({ page }) =>
        page.route('**/aladdin/confirm', (route) => serverError(route)),
    ),
    action: async ({ page }) => {
      const stage = page.locator(panel + ' li:has(button)').first();
      await stage.getByRole('button').click();
      await stage.getByText('Внутренняя ошибка.').waitFor();
    },
  },
  { name: 'product', products: true },
  { name: 'ecommerce-period', products: true, before: items },
  { name: 'ecommerce', products: true, before: report() },
  {
    name: 'ecommerce-sampled',
    products: true,
    before: report({ incomplete: true, sampled: true }),
  },
  {
    // Another confirmation while the visits were being read.
    name: 'ecommerce-changed',
    products: true,
    before: report({ item_ids: ['dress-1'] }),
  },
  {
    name: 'ecommerce-loading',
    products: true,
    pending: true,
    before: ecommerce(hold),
  },
  { name: 'ecommerce-error', products: true, before: ecommerce(serverError) },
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
      if (!/^(loading|error)$/.test(scenario.name))
        await opened.page.locator('#stage-advocate').waitFor();
      await scenario.action?.(opened);
      await blur(opened.page);
    },
  })),
});
