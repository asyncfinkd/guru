// G05Ab paired React/Rust verification of the Gate 5 page: «Объект анализа»,
// the overview card, the exports, «Прогноз и факт» and «Источники» of the
// company and a product. Environment and output as in rust-g00-pair-runner.mjs.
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
  current,
  evidence,
  format,
  locks,
  withPlan,
  withPriority,
} from './rust-g05-fixture.mjs';

const projects = new Map();
/** Choosing a product saves the shared selection: such a scenario has its own project. */
function seed(context, origin, { name, products = false }) {
  const key = products && name;
  if (!projects.has(key)) {
    const call = (path, method, data, version) =>
      api(context, origin, path, method, data, version);
    projects.set(
      key,
      seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
        if (!products) return seeded;
        const saved = await seedProducts(call, seeded.root);
        await call(seeded.root + '/products', 'POST', {
          name: 'Подгонка по фигуре',
        });
        return { ...seeded, ...saved };
      }),
    );
  }
  return projects.get(key);
}

const company = '/forecast/company';
const answered =
  (path, handler) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [path], handler);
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
/** The card of a plan with the recommendation for it. */
const shown = (plan, kind, choice) =>
  both(
    patched(company, withPlan(plan)),
    patched(company + '/aladdin', withPriority(plan, kind, choice)),
  );
const locked = answered('/forecast/campaign-locks', (route) =>
  route.fulfill({
    json: {
      block: 'select_plan',
      campaigns: [],
      candidate: null,
      locks: locks(),
    },
  }),
);
const openDecisions = async ({ page }) => {
  await page.locator('#forecast-details-decisions > summary').click();
  await page.locator('#sources-panel').waitFor();
};
const choose =
  (label) =>
  async ({ page }) => {
    await page.getByLabel('Объект анализа').selectOption({ label });
    await page.locator('#summary').getByText(label).waitFor();
  };
const alert = ({ page }) =>
  page.locator('main').getByRole('alert').first().waitFor({ timeout: 30000 });

const scenarios = [
  { name: 'start' },
  { name: 'loading', pending: true, before: answered(company, hold) },
  { name: 'load-error', before: answered(company, serverError), action: alert },
  {
    name: 'catalog-loading',
    pending: true,
    before: answered('/catalog', hold),
  },
  // A failed catalog cannot be captured: React then reads it again and again and
  // shows the error for a moment only. The journey checks the candidate's state.
  { name: 'ready', before: shown(current(), 'observe') },
  {
    name: 'behind',
    before: shown(
      current({ gap: '3.5', projected: '6.5', bottleneck: 'pace' }),
      'check_cause',
    ),
  },
  {
    name: 'limited',
    before: shown(current({ bottleneck: 'economics' }), 'review_cost'),
  },
  {
    name: 'missing-budget',
    before: shown(
      current({ gap: null, projected: null, bottleneck: 'missing_budget' }),
      'verify_budget',
    ),
  },
  {
    name: 'market-conflict',
    before: shown(current({}, { market_conflict: true }), 'review_market'),
  },
  {
    name: 'format',
    before: shown(
      current({ gap: '3', projected: '7', bottleneck: 'pace' }),
      'prepare_article',
      { formats: [format()] },
    ),
  },
  {
    name: 'evidence',
    before: shown(current(), 'review_page_price', {
      decisive: 0,
      evidence: [evidence('price_mismatch', 'published_page', 'price')],
    }),
  },
  {
    // A recommendation of another plan is not shown.
    name: 'outdated-priority',
    before: both(
      patched(company, withPlan(current())),
      patched(
        company + '/aladdin',
        withPriority(current({ actual: '3' }), 'check_cause'),
      ),
    ),
  },
  { name: 'decisions', action: openDecisions },
  { name: 'history', before: locked, action: openDecisions },
  {
    name: 'history-loading',
    pending: true,
    before: answered('/forecast/campaign-locks', hold),
    action: openDecisions,
  },
  {
    name: 'history-error',
    before: answered('/forecast/campaign-locks', serverError),
    action: async (all) => {
      await openDecisions(all);
      await all.page
        .locator('#history-panel')
        .getByRole('alert')
        .waitFor({ timeout: 30000 });
    },
  },
  {
    name: 'product',
    products: true,
    action: async (all) => {
      await choose('Свадебное платье')(all);
      await openDecisions(all);
    },
  },
  {
    name: 'uncategorized',
    products: true,
    action: choose('Подгонка по фигуре'),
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
      // Loaded, unless the scenario itself is about that.
      if (!/^(load|catalog)/.test(scenario.name))
        await opened.page.locator('#summary').waitFor();
      await scenario.action?.(opened);
      await blur(opened.page);
    },
  })),
});
