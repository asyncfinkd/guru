// G01Ae paired React/Rust verification of «Спрос, ценность, позиционирование ·
// Продукт/Услуга». Complete Gate 1 pages with a selected product are compared;
// the React blocks which are not ported yet are hidden with `display: none`.
// Environment and output as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { UNPORTED, seedChoices } from './rust-g01ab-fixture.mjs';
import {
  ANOMALY,
  FIRST,
  IMPORTED,
  SECOND,
  seedDemand,
  seedProduct,
} from './rust-g01ae-fixture.mjs';

async function seed(context, origin, scenario) {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  const seeded = await seedProduct(call, 'Ателье «Нить»');
  seeded.demandPath = `/products/${seeded.product}/demand`;
  if (scenario.empty) return seeded;
  if (scenario.untyped) {
    await seedChoices(call, seeded);
    await call(seeded.demand + '/phrases', 'POST', { value: FIRST });
    return seeded;
  }
  return seedDemand(call, seeded);
}

const block = (page) => page.locator('#product-demand-block');
const button = (page, name) =>
  block(page).getByRole('button', { name, exact: typeof name === 'string' });
const tab = (page, name) =>
  block(page)
    .getByRole('group', { name: 'Фильтр по JTBD' })
    .getByRole('button', { name })
    .click();
const row = (page, key) => block(page).locator(`[data-phrase="${key}"]`);
const source = async (page, key) => {
  await row(page, key).locator('button[aria-haspopup]').click();
  await page.getByRole('dialog', { name: 'Источник' }).waitFor();
};
const card = async (page) => {
  await block(page).getByText('Кандидаты из карточки · Gate 1').click();
  await button(page, 'Сгенерировать кандидатов').waitFor();
};
/** The columns to the right of the first screen. */
const right = (page, index = 0) =>
  block(page)
    .locator('section.overflow-x-auto')
    .nth(index)
    .evaluate((node) => node.scrollTo(node.scrollWidth, 0));

const scenarios = [
  { name: 'empty', empty: true, action: async () => {} },
  {
    name: 'untyped',
    untyped: true,
    action: ({ page }) => source(page, FIRST),
  },
  {
    name: 'loading',
    pending: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [seeded.demandPath], hold),
    action: async () => {},
  },
  {
    name: 'load-error',
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [seeded.demandPath], serverError),
    action: ({ page }) =>
      page
        .getByRole('alert')
        .filter({ hasText: 'Внутренняя ошибка.' })
        .waitFor({ timeout: 30000 }),
  },
  { name: 'filled', action: async () => {} },
  { name: 'filled-right', action: ({ page }) => right(page) },
  {
    name: 'collapsed',
    action: ({ page }) =>
      block(page).locator(':scope > details > summary').click(),
  },
  { name: 'primary', action: ({ page }) => tab(page, /^JTBD №1/) },
  { name: 'additional', action: ({ page }) => tab(page, /^JTBD №2/) },
  { name: 'additional-empty', action: ({ page }) => tab(page, /^JTBD №3/) },
  { name: 'outside', action: ({ page }) => tab(page, /^Вне JTBD/) },
  {
    name: 'narrowed',
    action: async ({ page }) => {
      await block(page).getByLabel('Фильтр по источнику').selectOption('page');
      await block(page).getByText('Только новые из импорта').click();
    },
  },
  {
    name: 'search-none',
    action: ({ page }) =>
      block(page).getByLabel('Поиск по фразам').fill('нет такой'),
  },
  {
    name: 'sorted',
    action: async ({ page }) => {
      await button(page, /^Сортировать Релевантность/).click();
      await button(page, /^Сортировать Релевантность/).click();
    },
  },
  { name: 'source', action: ({ page }) => source(page, IMPORTED) },
  {
    name: 'wordstat',
    action: ({ page }) =>
      row(page, SECOND)
        .getByRole('button', { name: 'Внести данные Wordstat' })
        .click(),
  },
  {
    name: 'moved',
    action: async ({ page }) => {
      await source(page, ANOMALY);
      await page.getByRole('radio', { name: 'JTBD №3' }).click();
      await block(page).getByText('перенесена.').waitFor();
      await page.keyboard.press('Escape');
    },
  },
  {
    name: 'unmatched',
    action: ({ page }) =>
      block(page)
        .getByText(/^Не сопоставлено/)
        .click(),
  },
  {
    name: 'adding',
    action: async ({ page }) => {
      await button(page, '+ Добавить запрос в анализ').click();
      await block(page).getByLabel('Новый запрос').fill('Платье напрокат');
    },
  },
  {
    name: 'save-refused',
    action: async ({ page, seeded }) => {
      await page.route(`**/api${seeded.demand}/**`, serverError);
      await row(page, FIRST).getByRole('combobox').selectOption('low');
      await block(page).getByRole('alert').waitFor();
    },
  },
  { name: 'card', action: ({ page }) => card(page) },
  {
    name: 'card-right',
    action: async ({ page }) => {
      await card(page);
      await right(page, 1);
    },
  },
  {
    name: 'card-overlaps',
    action: async ({ page }) => {
      await card(page);
      await button(page, /^Пересечения семантики/)
        .first()
        .click();
    },
  },
  {
    name: 'card-import',
    action: async ({ page }) => {
      await card(page);
      await block(page)
        .locator('#product-card-candidates input[type=file]')
        .setInputFiles({
          name: 'phrases.csv',
          mimeType: 'text/csv',
          buffer: Buffer.from('первая фраза\nвторая фраза\n'),
        });
      await page.getByRole('dialog').waitFor();
    },
  },
];

await runPairs({
  gate: 'analytics',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('#product-customer-lifecycle summary').first(),
  section: block,
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    action: async (opened) => {
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
