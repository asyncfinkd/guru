// G05Af paired React/Rust verification of «Цикл обучения» of Gate 5 with the
// campaign forecast lock. Environment and output as in rust-g00-pair-runner.mjs.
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
  captured,
  fixLearning,
  locks,
  plannedProduct,
  reviewed,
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
      seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
        if (!products) return seeded;
        const own = await seedProducts(call, seeded.root);
        if (products !== 'empty')
          await plannedProduct(call, seeded.root, own.first);
        if (products === 'fixed')
          await fixLearning(call, seeded.root, own.first);
        return { ...seeded, ...own };
      }),
    );
  }
  return projects.get(key);
}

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
const panel = '#forecast-details-decisions';
const loop = '#learning-loop';
const learning = (seeded) => `/forecast/products/${seeded.first}/learning`;
const candidates = (change) =>
  answered('/forecast/campaign-locks', (route) =>
    route.fulfill({ json: captured(change) }),
  );
const choose = async ({ page }) => {
  const label = 'Свадебное платье';
  await page.getByLabel('Объект анализа').selectOption({ label });
  await page.locator('#summary').getByText(label).waitFor();
};
/** Opens every closed disclosure of the loop. */
const openAll = async ({ page }) => {
  const closed = page.locator(loop + ' details:not([open]) > summary');
  await page
    .locator(loop + ' details')
    .first()
    .waitFor();
  while (await closed.count()) await closed.first().click();
};
const review = (name, decision, change) => ({
  name,
  products: 'fixed',
  before: patched(learning, reviewed(decision, change)),
  action: openAll,
});
const fix = ({ page }) =>
  page.locator(loop).getByRole('button', { name: 'Зафиксировать' }).first();
const failed = (name) => ({
  name,
  products: 'planned',
  before: ({ page }) =>
    page.route('**/learning/lock', name === 'locking' ? hold : serverError),
});

const scenarios = [
  { name: 'start' },
  { name: 'candidate', before: candidates() },
  { name: 'fixed-campaign', before: candidates({ locks: locks() }) },
  {
    name: 'no-candidate',
    before: candidates({ block: 'select_campaign', candidate: null }),
  },
  {
    name: 'campaigns-loading',
    pending: true,
    before: answered('/forecast/campaign-locks', hold),
  },
  {
    name: 'campaigns-error',
    before: answered('/forecast/campaign-locks', serverError),
    action: ({ page }) =>
      page.locator(loop).getByRole('alert').waitFor({ timeout: 30000 }),
  },
  { name: 'product', products: 'empty', action: openAll },
  { name: 'planned', products: 'planned', action: openAll },
  { name: 'fixed', products: 'fixed', action: openAll },
  {
    name: 'learning-loading',
    products: 'empty',
    pending: true,
    before: answered(learning, hold),
  },
  {
    name: 'learning-error',
    products: 'empty',
    before: answered(learning, serverError),
    action: ({ page }) =>
      page.locator(loop).getByRole('alert').waitFor({ timeout: 30000 }),
  },
  {
    ...failed('locking'),
    pending: true,
    action: async (all) => {
      await fix(all).click();
      await fix(all).and(all.page.locator(':disabled')).waitFor();
    },
  },
  {
    ...failed('refused'),
    action: async (all) => {
      await fix(all).click();
      await all.page.locator(loop).getByRole('alert').waitFor();
    },
  },
  review('review-link', {
    kind: 'fix_link',
    link: 'site_conversion',
    stop_chance: 0.2,
  }),
  review(
    'review-stop',
    { allowed: 300, kind: 'stop', sales: false, stop_chance: 0.93 },
    {
      update: {
        coverage: { hits: 0, total: 0 },
        rates: [],
        sources: { aladdin: 0, hypothesis: 0 },
      },
    },
  ),
  review('review-volume', {
    clicks_needed: 700,
    kind: 'volume',
    more: 405,
    stop_chance: null,
  }),
  {
    ...review('closed'),
    before: patched(learning, (data) => {
      reviewed({ kind: 'scale', stop_chance: null })(data);
      data.locks[0].closed = {
        changed: 'Новый заголовок',
        closed_at: '2026-12-15T09:00:00Z',
      };
      data.locks[0].intact = false;
    }),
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
      await opened.page.locator(loop).waitFor();
      await scenario.action?.(opened);
      await blur(opened.page);
    },
  })),
});
