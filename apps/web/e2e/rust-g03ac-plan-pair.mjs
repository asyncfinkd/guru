// G03Ac paired React/Rust verification of «Контент-план» of the company and the
// product: the period, the priorities, the progress, the directions with their
// activities, the docked tools and the tools guide. Environment and output as in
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
  COMPANY_ACTIVITIES,
  PRODUCT_ACTIVITIES,
  UNPORTED,
  routeMedia,
  seedActivities,
  seedMessage,
} from './rust-g03-fixture.mjs';

const COMPANY = '#g4-company-plan';
const PRODUCT = '#g4-product-plan';

/** Every write of a scenario is answered here, so all captures share a project. */
const projects = new Map();
function seed(context, origin, { filled = false }) {
  if (!projects.has(filled)) {
    const call = (path, method, data, version) =>
      api(context, origin, path, method, data, version);
    projects.set(
      filled,
      seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
        if (!filled) return seeded;
        const { root } = seeded;
        const products = await seedProducts(call, root);
        const product = `${root}/products/${products.first}`;
        await seedMessage(call, root);
        await seedMessage(call, product);
        const ids = await seedActivities(call, root, COMPANY_ACTIVITIES);
        await seedActivities(call, product, PRODUCT_ACTIVITIES);
        const dock = (group, row) =>
          call(root + '/implementation/plan/tools', 'PUT', {
            group,
            activity: ids[row],
          });
        await dock('loyalty', 'loyalty');
        await dock('pr', 'pr');
        return { ...seeded, ...products };
      }),
    );
  }
  return projects.get(filled);
}

const get =
  (path, handler) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, ['/implementation/' + path], handler);
const patched = (path, change) =>
  get(path, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    change(json, new URL(route.request().url()).searchParams.get('priority'));
    await route.fulfill({ response, json });
  });
const writes =
  (handler) =>
  ({ page }) =>
    page.route('**/api/projects/**', (route) =>
      route.request().method() === 'GET' ? route.fallback() : handler(route),
    );
const button = (scope, name) =>
  scope.getByRole('button', { name, exact: true }).first();

/** Open the plan of `scope`. */
const show = async (page, scope) => {
  const plan = page.locator(scope);
  if (!(await plan.evaluate((node) => node.open)))
    await plan.locator(':scope > summary').click();
  return plan;
};
const priority = (scope, name) => async (all) => {
  const plan = await show(all.page, scope);
  await button(plan, name).click();
  await plan
    .getByRole('button', { name, exact: true, pressed: true })
    .first()
    .waitFor();
  return plan;
};
const all = (scope) => priority(scope, 'Все форматы');
/** Everything in the plan opened, without the blocks that are not ported. */
const openAll = (scope) => async (opened) => {
  const plan = await all(scope)(opened);
  await plan.evaluate((node, unported) => {
    for (const details of node.querySelectorAll('details'))
      if (!details.closest(unported)) details.open = true;
  }, UNPORTED);
};
const alert = async (plan) =>
  plan.getByRole('alert').first().waitFor({ timeout: 30000 });

const scenarios = [
  { name: 'closed', action: () => {} },
  { name: 'start', action: ({ page }) => show(page, COMPANY) },
  {
    name: 'loading',
    pending: true,
    before: async (opened) => {
      await get('plan', hold)(opened);
      await get('tools', hold)(opened);
    },
    action: async ({ page }) => {
      const plan = await show(page, COMPANY);
      await plan.locator('#g4-company-tools > summary').click();
    },
  },
  {
    name: 'load-error',
    before: async (opened) => {
      await get('plan', serverError)(opened);
      await get('tools', serverError)(opened);
    },
    action: async ({ page }) => {
      const plan = await show(page, COMPANY);
      await plan.locator('#g4-company-tools > summary').click();
      await alert(plan);
      await alert(plan.locator('#g4-company-tools'));
    },
  },
  { name: 'all', action: all(COMPANY) },
  { name: 'improve', action: priority(COMPANY, 'Повышение эффективности') },
  { name: 'scale', action: priority(COMPANY, 'Масштабирование') },
  {
    name: 'priority-pending',
    pending: true,
    before: ({ page }) =>
      page.route('**/implementation/plan?priority=improve', hold),
    action: async ({ page }) => {
      const plan = await show(page, COMPANY);
      await button(plan, 'Повышение эффективности').click();
      await page.waitForFunction(
        () => document.querySelector('#g4-company-plan input').disabled,
      );
    },
  },
  {
    name: 'priority-error',
    before: ({ page }) =>
      page.route('**/implementation/plan?priority=improve', serverError),
    action: async ({ page }) => {
      const plan = await show(page, COMPANY);
      await button(plan, 'Повышение эффективности').click();
      await alert(plan);
    },
  },
  {
    name: 'topic',
    action: async (opened) => {
      const plan = await all(COMPANY)(opened);
      await button(plan, 'Тренд / реактивный контент').click();
      await button(plan, 'Инфоповод').click();
    },
  },
  {
    name: 'period-refused',
    before: writes(serverError),
    action: async ({ page }) => {
      const plan = await show(page, COMPANY);
      await plan.getByLabel('Количество').fill('3');
      await alert(plan);
    },
  },
  {
    name: 'period-months',
    before: patched('plan', (plan) =>
      Object.assign(plan.period, {
        count: 2,
        unit: 'month',
        start: '2026-12-15',
        end: '2027-02-14',
      }),
    ),
    action: ({ page }) => show(page, COMPANY),
  },
  { name: 'tools', action: openAll(COMPANY) },
  {
    name: 'tools-ready',
    before: patched('tools', ({ groups }) => {
      const tools = groups.flatMap((group) => group.tools);
      ['ready', 'not_started', 'not_needed'].forEach((status, i) => {
        tools[i].status = status;
      });
      tools[0].service = 'Pressfeed';
    }),
    action: openAll(COMPANY),
  },
  {
    name: 'tool-refused',
    filled: true,
    before: writes(serverError),
    action: async (opened) => {
      await openAll(COMPANY)(opened);
      await opened.page
        .locator(COMPANY)
        .getByLabel('Сервис', { exact: true })
        .first()
        .fill('Сервис ателье');
      await opened.page
        .locator(COMPANY + ' [aria-invalid="true"]')
        .first()
        .waitFor();
    },
  },
  { name: 'filled', filled: true, action: all(COMPANY) },
  {
    name: 'filled-base',
    filled: true,
    action: ({ page }) => show(page, COMPANY),
  },
  { name: 'filled-open', filled: true, action: openAll(COMPANY) },
  {
    name: 'filled-changed',
    filled: true,
    before: patched('plan', (plan) => {
      plan.progress.company.percent = 40;
      plan.progress.company.created = 2;
      plan.progress.company.published = 1;
      plan.directions[0].message = null;
      for (const { activities } of plan.directions)
        for (const activity of activities) {
          activity.creative_stale = true;
          activity.creative_id = null;
        }
    }),
    action: openAll(COMPANY),
  },
  {
    name: 'product',
    filled: true,
    action: async ({ page }) => show(page, PRODUCT),
  },
  { name: 'product-open', filled: true, action: openAll(PRODUCT) },
  {
    name: 'product-scale',
    filled: true,
    action: priority(PRODUCT, 'Масштабирование'),
  },
];

await runPairs({
  gate: 'implementation',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator(COMPANY),
  section: (page) => page.locator('main section').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      await routeMedia(opened.page);
      await scenario.before?.(opened);
    },
    ready: scenario.name.startsWith('product')
      ? (page) => page.locator(PRODUCT)
      : undefined,
    action: async (opened) => {
      const scope = scenario.name.startsWith('product') ? PRODUCT : COMPANY;
      if (!scenario.name.startsWith('load'))
        await opened.page
          .locator(scope + ' [data-plan-direction]')
          .first()
          .waitFor({ state: 'attached' });
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
