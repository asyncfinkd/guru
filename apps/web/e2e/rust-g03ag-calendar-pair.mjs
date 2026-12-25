// G03Ag paired React/Rust verification of «Маркетинговый календарь событий».
// Environment and output as in rust-g00-pair-runner.mjs.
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
  labelled,
  routeClock,
  routeMedia,
  seedCalendar,
} from './rust-g03-fixture.mjs';

/** Every write of a scenario is answered here, so all captures share a project. */
const projects = new Map();
function seed(context, origin, { empty = false }) {
  if (!projects.has(empty)) {
    const call = (path, method, data, version) =>
      api(context, origin, path, method, data, version);
    projects.set(
      empty,
      seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
        if (empty) return seeded;
        const products = await seedProducts(call, seeded.root);
        const calendar = await seedCalendar(call, seeded.root, products);
        return { ...seeded, ...products, calendar };
      }),
    );
  }
  return projects.get(empty);
}

const block = (page) => page.locator('div:has(> [data-calendar-embedded])');
const get =
  (handler) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, ['/calendar'], handler);
const button = (page, name) =>
  block(page).getByRole('button', { name, exact: true }).first();
const choose =
  (label, value) =>
  async ({ page }) => {
    const read = page.waitForResponse((response) =>
      /\/calendar\?/.test(response.url()),
    );
    await labelled(block(page), label).selectOption(value);
    await read;
  };
const openAll = async ({ page }) => {
  await block(page).evaluate((node) => {
    for (const details of node.querySelectorAll('details')) details.open = true;
  });
};
const writes = (handler) => (opened) =>
  opened.page.route('**/calendar/**', (route) =>
    route.request().method() === 'GET' ? route.fallback() : handler(route),
  );
const create = async ({ page }) => {
  await button(page, 'Добавить публикацию').click();
  await page.waitForTimeout(100);
  await page.keyboard.type('Новая публикация');
  await button(page, 'Утвердить мероприятие').click();
};

const scenarios = [
  { name: 'empty', empty: true, action: () => {} },
  { name: 'empty-open', empty: true, action: openAll },
  { name: 'loading', pending: true, before: get(hold), action: () => {} },
  {
    name: 'load-error',
    before: get(serverError),
    action: ({ page }) =>
      block(page).getByRole('alert').first().waitFor({ timeout: 30000 }),
  },
  { name: 'events', action: () => {} },
  { name: 'open', action: openAll },
  { name: 'company', action: choose('Представление', 'company') },
  {
    name: 'product',
    action: async (opened) => {
      await choose('Представление', 'product')(opened);
      await openAll(opened);
    },
  },
  { name: 'tools', action: choose('Представление', 'tool') },
  { name: 'day', action: choose('Показать', 'day') },
  {
    name: 'next-quarter',
    action: async ({ page }) => {
      const read = page.waitForResponse((response) =>
        /\/calendar\?.*date=/.test(response.url()),
      );
      await button(page, 'Следующий квартал').click();
      await read;
    },
  },
  {
    name: 'publication',
    action: async ({ page }) => {
      await button(page, 'Добавить публикацию').click();
      await page.waitForTimeout(100);
    },
  },
  {
    name: 'refused',
    before: writes((route) =>
      route.fulfill({
        status: 409,
        json: { error: { code: 'conflict', message: 'Конфликт' } },
      }),
    ),
    action: async (opened) => {
      await create(opened);
      await block(opened.page).getByText('Событие изменилось.').waitFor();
    },
  },
  { name: 'saving', pending: true, before: writes(hold), action: create },
];

await runPairs({
  gate: 'implementation',
  unported: UNPORTED,
  seed,
  ready: block,
  section: (page) => page.locator('main section').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      await routeMedia(opened.page);
      await routeClock(opened.page);
      await scenario.before?.(opened);
    },
    action: async (opened) => {
      const { page } = opened;
      if (!scenario.name.startsWith('load'))
        await block(page).getByText('План периода').waitFor();
      await scenario.action(opened);
      await blur(page);
    },
  })),
});
