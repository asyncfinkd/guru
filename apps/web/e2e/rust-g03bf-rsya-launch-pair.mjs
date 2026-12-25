// G03Bf paired React/Rust verification of the step «Запуск» of «Яндекс Директ /
// РСЯ · Продукт/Услуга»: the campaign, the strategy with its checks, the
// excluded places, the plan with its approved version, the groups with their ads
// and the links to Direct. Environment and output as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { seedProducts, seedProject } from './rust-g02-fixture.mjs';
import {
  UNPORTED,
  adLinks,
  approvedRsya,
  control,
  filledLaunch,
  launchStatus,
  orderEconomics,
  seedPhrases,
  steadyClock,
} from './rust-g03-fixture.mjs';

/** Every changed answer is made here, so all captures share a project. */
let project;
const seed = (context, origin) => {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  project ??= seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
    const products = await seedProducts(call, seeded.root);
    await seedPhrases(call, seeded.root, products.first);
    const groups = `${seeded.root}/products/${products.first}/implementation/rsya/groups`;
    await call(groups, 'POST', { jtbd: 'primary' });
    await call(groups, 'POST', { jtbd: 'primary' });
    return { ...seeded, ...products };
  });
  return project;
};

/** The suggested start is the next Monday: every capture gets the same one. */
const patched =
  (change = () => {}) =>
  ({ page, seeded }) =>
    routeGets(
      page,
      seeded,
      [`/products/${seeded.first}/implementation/paid-tools`],
      async (route) => {
        const response = await route.fetch();
        const json = await response.json();
        json.rsya.launch.suggested_start = '2027-01-04';
        change(json.rsya, seeded.first);
        await route.fulfill({ response, json });
      },
    );
const both =
  (...steps) =>
  async (opened) => {
    for (const step of steps) await step(opened);
  };
const card = (page) => page.locator('#g4-product-direct-rsya');
const summary = (scope) => scope.locator(':scope > summary').click();
const none = () => {};
const details = (page, title) =>
  card(page)
    .locator('details')
    .filter({ has: page.locator(':scope > summary', { hasText: title }) })
    .first();
const form = (page) => card(page).locator('form').first();
const direct = ({ page }) =>
  page.route('**/implementation/direct-status/rsya', (route) =>
    route.fulfill({ json: launchStatus() }),
  );
const group = async ({ page }) => {
  await summary(details(page, /^Шаг 2 · Группа/));
};

const scenarios = [
  { name: 'launch-empty', before: patched(), action: none },
  { name: 'launch-filled', before: patched(filledLaunch), action: none },
  {
    name: 'direct',
    before: both(patched(filledLaunch), direct),
    action: none,
  },
  {
    name: 'strategy-open',
    before: patched(filledLaunch),
    action: async ({ page }) => {
      await summary(details(page, /^Как посчитано/));
      await summary(details(page, /^Проверка объёма конверсий/));
    },
  },
  {
    name: 'strategy-low',
    before: patched((rsya) => {
      filledLaunch(rsya);
      const { launch } = rsya;
      Object.assign(launch, { goal: '', goal_counter_mismatch: true });
      Object.assign(launch.panel, {
        budget_status: 'below_minimum',
        has_search: true,
        missing: [],
      });
      Object.assign(launch.volume, {
        tone: 'low',
        message: { kind: 'insufficient', count: 4 },
      });
    }),
    action: ({ page }) => summary(details(page, /^Проверка объёма конверсий/)),
  },
  {
    name: 'starter-places',
    before: patched(),
    action: ({ page }) =>
      card(page)
        .getByRole('button', { name: 'Показать стартовый список' })
        .click(),
  },
  { name: 'group-empty', before: patched(), action: group },
  { name: 'group-filled', before: patched(filledLaunch), action: group },
  {
    name: 'links',
    before: both(patched(filledLaunch), ({ page }) =>
      page.route('**/implementation/direct-ad-links/**', (route) =>
        route.fulfill({ json: adLinks() }),
      ),
    ),
    action: async (opened) => {
      await group(opened);
      await details(opened.page, /^Шаг 2 · Группа/)
        .getByRole('button', { name: 'Связь с объявлением Директа' })
        .click();
    },
  },
  {
    name: 'plan-approved',
    before: patched((rsya, product) => {
      filledLaunch(rsya);
      approvedRsya(rsya, product);
    }),
    action: none,
  },
  {
    name: 'plan-leads',
    before: patched((rsya, product) => {
      approvedRsya(rsya, product);
      rsya.plan.source.comparison = null;
      rsya.plan.source.order_economics = orderEconomics(product, {
        goal_metric: 'leads',
      });
    }),
    action: none,
  },
  {
    name: 'plan-invalid',
    before: patched(approvedRsya),
    action: async ({ page }) => {
      await control(form(page), 'Бюджет на весь период').fill('0');
      await control(form(page), 'Конец периода плана').fill('2027-02-10');
    },
  },
  {
    name: 'field-refused',
    before: both(patched(), ({ page }) =>
      page.route('**/implementation/rsya/field', serverError),
    ),
    action: async ({ page }) => {
      await control(card(page), 'География для всех групп').fill('Москва');
      await blur(page);
      await card(page).getByRole('alert').first().waitFor();
    },
  },
];

await runPairs({
  gate: 'implementation',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('#g4-product-plan'),
  section: card,
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      await steadyClock(opened.page);
      await scenario.before(opened);
    },
    action: async (opened) => {
      const { page } = opened;
      const plan = page.locator('#g4-product-plan');
      await summary(plan);
      await plan.locator('[data-plan-direction]').first().waitFor();
      const tools = page.locator('#g4-product-paid-tools');
      await summary(tools);
      await summary(tools.locator('details', { has: card(page) }).first());
      await card(page).waitFor();
      await summary(card(page));
      await card(page)
        .locator('section > button[aria-expanded]')
        .filter({ hasText: /^2\s*Запуск/ })
        .click();
      await form(page).waitFor();
      await scenario.action(opened);
      await blur(page);
    },
  })),
});
