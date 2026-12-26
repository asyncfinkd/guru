// G04Ab paired React/Rust verification of the Gate 4 page: the tool groups of
// the company and a product, the product picker, the active tool and the export
// guide. Environment and output as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { seedProducts, seedProject } from './rust-g02-fixture.mjs';
import { UNPORTED, loaded, scopeOf } from './rust-g04-fixture.mjs';

const projects = new Map();
/** One project without products, one with a selected product. */
function seed(context, origin, { products = false }) {
  if (!projects.has(products)) {
    const call = (path, method, data, version) =>
      api(context, origin, path, method, data, version);
    projects.set(
      products,
      seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
        if (products) await seedProducts(call, seeded.root);
        return seeded;
      }),
    );
  }
  return projects.get(products);
}

const TOOLS = '/evaluation/tools';
const answered =
  (path, handler) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [path], handler);
const patched = (change) =>
  answered(TOOLS, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    change(json);
    await route.fulfill({ response, json });
  });
const none = (data) => {
  for (const catalog of [data.company, data.product])
    Object.assign(catalog, { groups: [], separate: [], first_tool: null });
};
const alert = ({ page }) =>
  page.locator('main').getByRole('alert').first().waitFor({ timeout: 30000 });
/** Opens the guide of a tool with every report and part of it. */
const guide = async (scope, tool) => {
  const panel = scope.card(tool).locator('[data-export-guide]');
  await panel.locator(':scope > summary').click();
  const reports = panel.locator('[data-export-report]');
  await reports.first().waitFor();
  for (const report of await reports.all())
    await report.locator(':scope > summary').click();
  // The parts of every report share their preferences.
  const parts = reports.first().locator('details > summary');
  for (const part of await parts.all()) await part.click();
};
const inside =
  (name, action) =>
  ({ page }) =>
    action(scopeOf(page, name));

const scenarios = [
  { name: 'start' },
  { name: 'products', products: true },
  {
    name: 'groups',
    before: patched(loaded('google_analytics', 'yandex_metrika', 'meta_ads')),
    action: inside('company', async (company) => {
      const platforms = company.scope.locator(
        '[data-evaluation-platform] > summary',
      );
      for (const platform of await platforms.all()) await platform.click();
      await company.direct.click();
    }),
  },
  {
    name: 'webmaster',
    action: inside('company', async (company) => {
      await company.platform('yandex').click();
      await company.tool('yandex_organic').click();
      await company
        .card('yandex_organic')
        .locator('li details > summary')
        .first()
        .click();
    }),
  },
  {
    name: 'guide-direct',
    action: inside('company', async (company) => {
      await company.platform('yandex').click();
      await company.direct.click();
      await company.tool('yandex_rsya').click();
      await guide(company, 'yandex_rsya');
    }),
  },
  {
    name: 'guide-unconfirmed',
    action: inside('company', async (company) => {
      await company.tool('review_collection').click();
      await guide(company, 'review_collection');
    }),
  },
  {
    name: 'guide-no-service',
    action: inside('company', async (company) => {
      await company.platform('retention').click();
      await company.tool('loyalty').click();
      await guide(company, 'loyalty');
    }),
  },
  {
    name: 'guide-product',
    products: true,
    before: patched(loaded('google_organic')),
    action: inside('product', async (product) => {
      await product.platform('google').click();
      await product.tool('google_organic').click();
      await guide(product, 'google_organic');
    }),
  },
  { name: 'tools-loading', pending: true, before: answered(TOOLS, hold) },
  {
    name: 'tools-error',
    before: answered(TOOLS, serverError),
    action: alert,
  },
  {
    name: 'no-tools',
    products: true,
    before: patched(none),
    ready: (page) => page.locator('[data-gate-scope=product] select'),
    action: async ({ page }) => {
      await page
        .locator('[data-gate-scope=company] .animate-pulse')
        .waitFor({ state: 'detached' });
    },
  },
  {
    name: 'catalog-loading',
    pending: true,
    before: answered('/catalog', hold),
  },
  {
    name: 'catalog-error',
    before: answered('/catalog', serverError),
    action: alert,
  },
];

await runPairs({
  gate: 'evaluation',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('main header').first(),
  section: (page) => page.locator('main header').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    action: async (opened) => {
      if (!scenario.pending && !scenario.ready)
        await opened.page
          .locator('[data-gate-scope=company]')
          .locator('details, [role=alert]')
          .or(opened.page.getByText('Выберите продукт или услугу.'))
          .first()
          .waitFor({ state: 'attached', timeout: 30000 });
      await scenario.action?.(opened);
      await blur(opened.page);
    },
  })),
});
