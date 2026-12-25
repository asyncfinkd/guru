// G06b paired React/Rust verification of the Gate 6 page with «Точка отсчёта».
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
  UNPORTED,
  capture,
  fixTimes,
  seedReport,
  seedSnapshots,
} from './rust-g06-fixture.mjs';

const BASELINE = ['/report/baseline'];
const company = (page) => page.locator('#report-baseline');
const product = (page) => page.locator('#report-baseline-product');
const show = async (scope, title) => {
  await scope
    .locator('summary')
    .filter({ hasText: title })
    .first()
    .click({ position: { x: 5, y: 5 } });
};
const DETAILS = 'Состав и источники снимка';

async function seed(context, origin, scenario) {
  const call = (...args) => api(context, origin, ...args);
  const project = await call('/projects', 'POST', { name: 'Ателье «Нить»' });
  const seeded = await seedReport(call, `/projects/${project.id}`);
  const { root } = seeded;
  if (scenario.unselected)
    await call(root + '/product-selection', 'PUT', {
      category_id: null,
      product_id: null,
      uncategorized: false,
    });
  if (scenario.bare) await capture(call, root);
  if (scenario.empty) return seeded;
  const goal = await seedSnapshots(call, seeded);
  if (scenario.archived) await call(`${root}/goals/${goal}/archive`, 'POST');
  return seeded;
}

const capturing = (handler) => (opened) =>
  opened.page.route('**/baseline/checkpoints*', handler);

const scenarios = [
  { name: 'empty-no-product', empty: true, unselected: true },
  { name: 'empty', empty: true },
  { name: 'bare', empty: true, bare: true },
  { name: 'filled' },
  {
    name: 'details',
    action: async ({ page }) => {
      await show(company(page), DETAILS);
      await show(company(page), 'Источники ·');
    },
  },
  {
    name: 'versions',
    action: async ({ page }) => {
      await show(company(page), 'Последующие версии');
      await show(company(page), DETAILS);
    },
  },
  {
    name: 'archived',
    archived: true,
    action: ({ page }) => show(company(page), DETAILS),
  },
  {
    name: 'closed',
    action: async ({ page }) => {
      await show(company(page), 'Точка отсчёта');
      await show(product(page), 'Точка отсчёта');
    },
  },
  {
    name: 'unchanged',
    action: async ({ page }) => {
      await product(page).getByRole('button').last().click();
      await product(page).getByText('содержит те же данные').waitFor();
    },
  },
  {
    name: 'capturing',
    pending: true,
    before: capturing(hold),
    action: ({ page }) => company(page).getByRole('button').last().click(),
  },
  {
    name: 'capture-failed',
    before: capturing(serverError),
    action: async ({ page }) => {
      await company(page).getByRole('button').last().click();
      await company(page).getByText('не подтверждено').waitFor();
    },
  },
  {
    name: 'loading',
    pending: true,
    before: ({ page, seeded }) => routeGets(page, seeded, BASELINE, hold),
  },
  {
    name: 'read-errors',
    before: ({ page, seeded }) =>
      routeGets(page, seeded, BASELINE, serverError),
  },
];

await runPairs({
  gate: 'reports',
  seed,
  unported: UNPORTED,
  ready: (page) => page.getByRole('combobox', { name: /категори/i }).first(),
  section: (page) => page.locator('main'),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      await fixTimes(opened.page);
      await scenario.before?.(opened);
    },
    action: async (opened) => {
      await scenario.action?.(opened);
      await blur(opened.page);
    },
  })),
});
