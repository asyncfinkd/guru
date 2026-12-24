// G03Ad paired React/Rust verification of «Версии утверждённого креатива» in the
// plans of the company and the product: the list, the new version with its
// context and instructions, events of the calendar and refused saves.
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
  control,
  filledMaterials,
  knownContext,
  routeMedia,
  seedMessage,
} from './rust-g03-fixture.mjs';

const MATERIALS = '/implementation/plan/materials';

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
        const { root } = seeded;
        const products = await seedProducts(call, root);
        await seedMessage(call, root);
        await seedMessage(call, `${root}/products/${products.first}`);
        for (const [title, format, details] of [
          [
            'Показ коллекции',
            'Карусель / подборка · ВКонтакте',
            'Детали показа',
          ],
          ['Старая запись', 'Что-то своё', ''],
        ])
          await call(root + '/calendar/events', 'POST', {
            title,
            format,
            details,
            date: '2026-12-30',
            type: 'content',
          });
        return { ...seeded, ...products };
      }),
    );
  }
  return projects.get(empty);
}

const get =
  (handler) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [MATERIALS], handler);
const patched = (change) =>
  get(async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    change(json);
    await route.fulfill({ response, json });
  });
const button = (scope, name) =>
  scope.getByRole('button', { name, exact: true }).first();
const section = (page, scope = 'company') =>
  page.locator(`#g4-${scope}-materials`);

const add = async ({ page }) => {
  await button(section(page), 'Подготовить материал').click();
  return section(page).locator('form').first();
};
const instructions = (scope) =>
  scope.locator('details > summary', { hasText: 'Что сделать' }).first();
const openAll = async ({ page }) => {
  await section(page).evaluate((node) => {
    for (const details of node.querySelectorAll('details')) details.open = true;
  });
};

const scenarios = [
  { name: 'not-ready', empty: true, action: () => {} },
  { name: 'loading', pending: true, before: get(hold), action: () => {} },
  {
    name: 'load-error',
    before: get(serverError),
    action: ({ page }) =>
      page
        .locator('#g4-company-plan')
        .getByRole('alert')
        .waitFor({ timeout: 30000 }),
  },
  { name: 'empty', action: () => {} },
  { name: 'form', action: add },
  {
    name: 'form-video',
    before: patched(knownContext),
    action: async (opened) => {
      const form = await add(opened);
      await control(form, 'Формат и площадка').selectOption(
        'short_video:vk_clips',
      );
      await control(form, 'Целевой сегмент').selectOption({ label: 'Невесты' });
      await control(form, 'Условие целевой аудитории материала').selectOption(
        'new_audience',
      );
      await control(form, 'Цель версии материала').selectOption('compare');
      await control(form, 'Дата планирования').fill('2026-12-31');
      await instructions(form).click();
    },
  },
  {
    name: 'form-event',
    action: async (opened) => {
      const form = await add(opened);
      const events = control(form, 'Связать существующее событие');
      const value = await events
        .locator('option', { hasText: 'Показ коллекции' })
        .getAttribute('value');
      await events.selectOption(value);
      await instructions(form).click();
    },
  },
  {
    name: 'saving',
    pending: true,
    before: ({ page }) =>
      page.route('**' + MATERIALS, (route) =>
        route.request().method() === 'GET' ? route.fallback() : hold(),
      ),
    action: async (opened) => {
      const form = await add(opened);
      await control(form, 'Дата планирования').fill('2026-12-31');
      await button(form, 'Сохранить версию и дату').click();
      await opened.page.waitForFunction(
        () =>
          document.querySelector('#g4-company-materials form [type=submit]')
            .disabled,
      );
    },
  },
  {
    name: 'refused',
    before: ({ page }) =>
      page.route('**' + MATERIALS, (route) =>
        route.request().method() === 'GET'
          ? route.fallback()
          : serverError(route),
      ),
    action: async (opened) => {
      const form = await add(opened);
      await control(form, 'Дата планирования').fill('2026-12-31');
      await button(form, 'Сохранить версию и дату').click();
      await section(opened.page).getByRole('alert').waitFor();
    },
  },
  { name: 'list', before: patched(filledMaterials), action: () => {} },
  { name: 'list-open', before: patched(filledMaterials), action: openAll },
  {
    name: 'list-outdated',
    before: patched((data) => {
      filledMaterials(data);
      data.creative.stale = true;
    }),
    action: openAll,
  },
  {
    name: 'product',
    scope: 'product',
    before: ({ page, seeded }) =>
      routeGets(
        page,
        seeded,
        [`/products/${seeded.first}${MATERIALS}`],
        async (route) => {
          const response = await route.fetch();
          const json = await response.json();
          filledMaterials(json);
          json.materials.length = 2;
          await route.fulfill({ response, json });
        },
      ),
    action: async ({ page }) => {
      await button(section(page, 'product'), 'Подготовить материал').click();
      await section(page, 'product')
        .locator('[id^=creative-material] > summary')
        .last()
        .click();
    },
  },
];

await runPairs({
  gate: 'implementation',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('#g4-company-plan'),
  section: (page) => page.locator('main section').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      await routeMedia(opened.page);
      await scenario.before?.(opened);
    },
    ready: scenario.scope && ((page) => page.locator('#g4-product-plan')),
    action: async (opened) => {
      const { page } = opened;
      const plan = page.locator(`#g4-${scenario.scope ?? 'company'}-plan`);
      await plan.locator(':scope > summary').click();
      await plan.locator('[data-plan-direction]').first().waitFor();
      if (!scenario.name.startsWith('load'))
        await section(page, scenario.scope).waitFor();
      await scenario.action(opened);
      await blur(page);
    },
  })),
});
