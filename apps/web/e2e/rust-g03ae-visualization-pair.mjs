// G03Ae paired React/Rust verification of «Визуализация идей контент-плана» of
// the company and the product: the summary, the paid placements, and the week
// with its bank, filter and cards. Environment and output as in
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
  filledPaid,
  routeMedia,
  seedWeek,
} from './rust-g03-fixture.mjs';

const VIZ = '/implementation/plan/visualization';

/** Every write of a scenario is answered here, so all captures share a project. */
const projects = new Map();
function seed(context, origin, { empty = false }) {
  if (!projects.has(empty)) {
    const call = (path, method, data, version) =>
      api(context, origin, path, method, data, version);
    projects.set(
      empty,
      seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
        const products = await seedProducts(call, seeded.root);
        if (!empty) await seedWeek(call, seeded.root, products);
        return { ...seeded, ...products };
      }),
    );
  }
  return projects.get(empty);
}

const block = (page, scope = 'company') =>
  page.locator(`#g4-${scope}-visualization`);
const get =
  (handler, scope = '') =>
  ({ page, seeded }) =>
    routeGets(
      page,
      seeded,
      [(scope && `/products/${seeded.first}`) + VIZ],
      handler,
    );
const patched = (change, scope) =>
  get(async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    change(json);
    await route.fulfill({ response, json });
  }, scope);
const button = (scope, name) =>
  scope.getByRole('button', { name, exact: true }).first();
const priority = (name) => async (opened) => {
  const { page } = opened;
  // The priority is chosen in the plan above.
  const plan = page.locator('#g4-company-plan');
  if (!(await plan.evaluate((node) => node.open)))
    await plan.locator(':scope > summary').click();
  await button(plan, name).click();
  await page.waitForTimeout(100);
};
const openAll =
  (scope) =>
  async ({ page }) => {
    await block(page, scope).evaluate((node) => {
      for (const details of node.querySelectorAll('details'))
        details.open = true;
    });
  };
const alert = ({ page }) =>
  block(page).getByRole('alert').first().waitFor({ timeout: 30000 });

const scenarios = [
  { name: 'closed', closed: true, action: () => {} },
  { name: 'empty', empty: true, action: () => {} },
  { name: 'loading', pending: true, before: get(hold), action: () => {} },
  { name: 'load-error', before: get(serverError), action: alert },
  { name: 'week', action: () => {} },
  { name: 'open', action: openAll('company') },
  { name: 'all', action: priority('Все форматы') },
  { name: 'scale', action: priority('Масштабирование') },
  {
    name: 'filter',
    action: async ({ page }) => {
      await button(block(page), 'Собственные').click();
    },
  },
  {
    name: 'filter-paid',
    action: async ({ page }) => {
      await button(block(page), 'Платные').click();
    },
  },
  {
    name: 'next-week',
    action: async ({ page }) => {
      await button(block(page), 'Следующая неделя').click();
    },
  },
  {
    name: 'other-week',
    before: patched((viz) => {
      const { week } = viz;
      Object.assign(week, { start: '2026-12-28', end: '2027-01-03' });
      week.coverage = { covered: 3, total: 9, campaign: 'by_placement' };
      week.options = [
        { start: '2026-11-30', end: '2026-12-06' },
        { start: '2026-12-07', end: '2026-12-13' },
        { start: '2026-12-28', end: '2027-01-03' },
      ];
      viz.coverage = { covered: 3, total: 9, campaign: 'by_placement' };
      viz.quarter = {
        quarter: 4,
        year: 2026,
        published: 7,
        target: 39,
        left: 32,
      };
      viz.unused_pairs = [];
      viz.stale_topics = [];
    }),
    action: openAll('company'),
  },
  {
    name: 'free-week',
    before: patched((viz) => {
      viz.week.options = null;
    }),
    action: () => {},
  },
  {
    name: 'cards',
    before: patched((viz) => {
      const [item] = viz.bank;
      viz.bank.push(
        { ...item, id: item.id.replace(/^./, 'f'), date: '2026-10-05' },
        {
          ...item,
          id: item.id.replace(/^./, 'e'),
          source: 'article',
          kind: 'owned',
          row: 'article',
          number: null,
          title: '',
        },
      );
      const [publication] = viz.days[1].publications;
      viz.days[1].publications.push({
        ...publication,
        id: publication.id.replace(/^./, 'f'),
        status: 'cancelled',
      });
      viz.days[1].prepared_ads = [
        {
          ...publication,
          id: publication.id.replace(/^./, 'e'),
          creative_material: true,
          status: 'working',
        },
      ];
    }),
    action: () => {},
  },
  { name: 'product', scope: 'product', action: () => {} },
  {
    name: 'product-paid',
    scope: 'product',
    before: patched(filledPaid, 'product'),
    action: openAll('product'),
  },
  {
    name: 'product-disabled',
    scope: 'product',
    before: patched((viz) => {
      filledPaid(viz);
      viz.product_paid.connection_error = 'invalid_scope';
      for (const placement of viz.product_paid.placements) {
        placement.disabled = true;
        placement.approved = null;
      }
    }, 'product'),
    action: () => {},
  },
];

await runPairs({
  gate: 'implementation',
  unported: UNPORTED,
  seed,
  ready: (page) => block(page),
  section: (page) => page.locator('main section').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      await routeMedia(opened.page);
      await scenario.before?.(opened);
    },
    ready: scenario.scope && ((page) => block(page, scenario.scope)),
    action: async (opened) => {
      const { page } = opened;
      const viz = block(page, scenario.scope);
      if (!scenario.closed) await viz.locator(':scope > summary').click();
      if (!scenario.name.startsWith('load'))
        await viz.locator('[data-viz-summary]').waitFor({ state: 'attached' });
      await page
        .locator('#g4-company-plan [data-plan-direction]')
        .first()
        .waitFor({ state: 'attached' });
      await scenario.action(opened);
      await blur(page);
    },
  })),
});
