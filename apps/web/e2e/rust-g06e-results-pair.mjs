// G06e paired React/Rust verification of «Динамика результатов» and «План,
// прогноз и факт». Environment and output as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import {
  CHANGE,
  UNPORTED,
  fixTimes,
  routeResults,
  seedReport,
} from './rust-g06-fixture.mjs';

const TITLES = {
  dynamics: 'Динамика результатов',
  comparison: 'План, прогноз и факт',
};
const open = async (page, ...names) => {
  for (const scope of ['company', 'product'])
    for (const name of names)
      await page
        .locator(`#report-${scope}-${name} summary`)
        .filter({ hasText: TITLES[name] })
        .click({ position: { x: 5, y: 5 } });
};
const link = async (page) => {
  const section = page.locator('#report-company-comparison');
  await section.getByRole('combobox').selectOption(CHANGE);
  await section.getByRole('button', { name: 'Сохранить' }).click();
};
const answering = (handler) => (page) =>
  page.route('**/report/forecast-changes', handler);

async function seed(context, origin) {
  const call = (...args) => api(context, origin, ...args);
  const project = await call('/projects', 'POST', { name: 'Ателье «Нить»' });
  return seedReport(call, `/projects/${project.id}`);
}

const scenarios = [
  { name: 'none', act: (page) => open(page, 'dynamics', 'comparison') },
  { name: 'closed', results: true },
  { name: 'dynamics', results: true, act: (page) => open(page, 'dynamics') },
  {
    name: 'comparison',
    results: true,
    act: (page) => open(page, 'comparison'),
  },
  {
    name: 'linking',
    results: true,
    pending: true,
    before: answering(hold),
    act: async (page) => {
      await open(page, 'comparison');
      await link(page);
    },
  },
  {
    name: 'link-failed',
    results: true,
    before: answering(serverError),
    act: async (page) => {
      await open(page, 'comparison');
      await link(page);
      await page.locator('.text-status-problem').waitFor();
    },
  },
];

await runPairs({
  gate: 'reports',
  seed,
  unported: UNPORTED,
  ready: (page) => page.locator('#report-product-journal'),
  section: (page) => page.locator('main'),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async ({ page }) => {
      if (scenario.results) await routeResults(page);
      else await fixTimes(page);
      await scenario.before?.(page);
    },
    action: async ({ page }) => {
      await scenario.act?.(page);
      await blur(page);
    },
  })),
});
