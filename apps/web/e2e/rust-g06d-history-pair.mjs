// G06d paired React/Rust verification of «История развития» and «Действия
// календаря». Environment and output as in rust-g00-pair-runner.mjs.
import { api, blur, runPairs } from './rust-g00-pair-runner.mjs';
import {
  UNPORTED,
  fixTimes,
  seedCalendar,
  seedJournal,
  seedReport,
  seedSnapshots,
} from './rust-g06-fixture.mjs';

const history = (page, scope = 'company') =>
  page.locator(`#report-${scope}-history`);
const toggle = (scope, title) =>
  scope
    .locator('summary')
    .filter({ hasText: title })
    .first()
    .click({ position: { x: 5, y: 5 } });
const openBoth = async ({ page }) => {
  await toggle(history(page), 'История развития');
  await toggle(history(page, 'product'), 'История развития');
};

async function seed(context, origin, scenario) {
  const call = (...args) => api(context, origin, ...args);
  const project = await call('/projects', 'POST', { name: 'Ателье «Нить»' });
  const seeded = await seedReport(call, `/projects/${project.id}`);
  const { root, first } = seeded;
  if (scenario.full) {
    const goal = await seedSnapshots(call, seeded);
    await seedJournal(call, root);
    if (scenario.archived) {
      await call(`${root}/goals/${goal}/archive`, 'POST');
      const { sections } = await call(root + '/journal');
      const [{ id }] = sections.find(({ section }) => section === 'done').tasks;
      await call(`${root}/journal/tasks/${id}`, 'DELETE');
    }
  }
  if (scenario.calendar) await seedCalendar(call, root, first);
  return seeded;
}

const scenarios = [
  { name: 'new', action: openBoth },
  {
    name: 'none',
    before: ({ page }) =>
      page.route(/\/report(\?.*)?$/, async (route) => {
        const response = await route.fetch();
        const json = { ...(await response.json()), history: [] };
        return route.fulfill({ response, json });
      }),
    action: openBoth,
  },
  { name: 'closed', full: true },
  { name: 'full', full: true, action: openBoth },
  {
    name: 'earlier',
    full: true,
    archived: true,
    action: async ({ page }) => {
      await toggle(history(page), 'История развития');
      await toggle(history(page), 'Более ранние события');
    },
  },
  { name: 'calendar', calendar: true },
];

await runPairs({
  gate: 'reports',
  seed,
  unported: UNPORTED,
  ready: (page) => page.locator('#report-product-journal'),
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
