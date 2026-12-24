// G01Af paired React/Rust verification of «Сравнение проектов · Продукт/Услуга».
// Complete Gate 1 pages with a selected product are compared; the React blocks
// which are not ported yet are hidden with `display: none`. Environment and
// output as in rust-g00-pair-runner.mjs.
import assert from 'node:assert/strict';
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { UNPORTED } from './rust-g01ab-fixture.mjs';
import {
  PHRASES,
  png,
  seedCompetitors,
  seedOwn,
  seedPhrases,
  seedProduct,
} from './rust-g01af-fixture.mjs';

async function seed(context, origin, scenario) {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  const upload = async (path, bytes) => {
    const response = await context.request.post(origin + '/api' + path, {
      data: bytes,
      headers: { 'Content-Type': 'application/octet-stream' },
    });
    assert(response.ok(), await response.text());
    return response.json();
  };
  const seeded = await seedProduct(call, 'Ателье «Нить»');
  if (scenario.empty) return seeded;
  await seedPhrases(call, seeded);
  if (scenario.phrases) return seeded;
  await seedOwn(call, upload, seeded);
  seeded.ids = await seedCompetitors(call, seeded);
  const { value } = await upload(
    `${seeded.root}/site-images?name=a.png`,
    png(50, 70, [30, 90, 160]),
  );
  await call(`${seeded.comparison}/competitors/${seeded.ids[0]}`, 'PATCH', {
    field: { key: 'image', value },
  });
  return seeded;
}

const block = (page) => page.locator('#product-comparison-block');
const lifecycle = (page) => page.locator('#product-customer-lifecycle');
const button = (page, name) =>
  block(page).getByRole('button', { name, exact: typeof name === 'string' });
const match = (page, seeded, index) =>
  page.locator(`#product-match-${seeded.ids[index]}`);
const open = async (page) => {
  await block(page).locator('summary').click();
  await block(page).getByRole('heading', { name: 'Сравнение' }).waitFor();
};
const form = (page) => block(page).locator('form');
const openForm = async (page) => {
  await open(page);
  await button(page, '+ Конкурент').click();
};
const criterion = (page, title) =>
  block(page).locator('button[aria-expanded]', { hasText: title });

const scenarios = [
  { name: 'empty', empty: true, action: ({ page }) => open(page) },
  { name: 'phrases-only', phrases: true, action: ({ page }) => open(page) },
  { name: 'collapsed', action: async () => {} },
  {
    name: 'loading',
    pending: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [seeded.comparisonPath], hold),
    action: async () => {},
  },
  {
    name: 'load-error',
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [seeded.comparisonPath], serverError),
    action: ({ page }) =>
      page
        .getByRole('alert')
        .filter({ hasText: 'Внутренняя ошибка.' })
        .waitFor({ timeout: 30000 }),
  },
  { name: 'filled', action: ({ page }) => open(page) },
  {
    name: 'expanded',
    action: async ({ page, seeded }) => {
      await open(page);
      await match(page, seeded, 0).getByText('Редактировать').click();
    },
  },
  {
    name: 'derived',
    action: async ({ page, seeded }) => {
      await open(page);
      await button(page, 'Следующие конкуренты').click();
      await match(page, seeded, 4).getByText('Редактировать').click();
    },
  },
  {
    name: 'last-page',
    action: async ({ page }) => {
      await open(page);
      const next = button(page, 'Следующие конкуренты');
      while (await next.isEnabled()) await next.click();
    },
  },
  {
    name: 'substitutes',
    action: async ({ page }) => {
      await open(page);
      await button(page, /^Заменители · /).click();
    },
  },
  {
    name: 'criteria',
    action: async ({ page }) => {
      await open(page);
      for (const title of [
        'Тот же регион',
        'Те же каналы продаж',
        'Закрывает задачу клиента',
        'Доставка надёжная и в срок',
      ])
        await criterion(page, title).click();
    },
  },
  {
    name: 'navigator',
    action: async ({ page }) => {
      await open(page);
      await button(page, /^Поисковые запросы/).click();
    },
  },
  {
    name: 'finished',
    action: async ({ page }) => {
      await open(page);
      await button(page, /^Поисковые запросы/).click();
      await block(page)
        .locator('button[aria-current]', { hasText: PHRASES[0] })
        .click();
    },
  },
  {
    name: 'queries',
    action: async ({ page }) => {
      await open(page);
      await button(page, /^Запросы и релевантность/).click();
      await button(page, 'Найдено конкурентов').click();
      await block(page)
        .locator('button[aria-expanded]', { hasText: /^купить.*Найдено/ })
        .click();
    },
  },
  {
    name: 'queries-empty',
    action: async ({ page }) => {
      await open(page);
      await button(page, /^Запросы и релевантность/).click();
      await button(page, 'Низкая 1').click();
      await block(page).getByLabel('Найти запрос').fill('фата');
    },
  },
  {
    name: 'menu',
    action: async ({ page, seeded }) => {
      await open(page);
      await match(page, seeded, 0).getByText('⋯').click();
    },
  },
  {
    name: 'delete',
    action: async ({ page, seeded }) => {
      await open(page);
      await match(page, seeded, 1).getByText('⋯').click();
      await page.getByRole('menuitem', { name: 'Удалить…' }).click();
    },
  },
  { name: 'form', action: ({ page }) => openForm(page) },
  {
    name: 'form-filled',
    action: async ({ page }) => {
      await openForm(page);
      const text = (label) => form(page).getByLabel(label, { exact: true });
      await text('Заголовок в выдаче').fill('Платья\nна заказ');
      await text('Домен').fill('novyi.ru');
      await text('Цена, ₽').first().fill('12 900,50 ₽');
      await form(page).getByText('Заменитель', { exact: true }).click();
      await form(page).getByText('Нет', { exact: true }).click();
      await button(page, '+ Добавить CTA').click();
      await text('CTA 2').fill('Купить');
      await form(page)
        .locator('input[type=file]')
        .setInputFiles({
          name: 'фото.png',
          mimeType: 'image/png',
          buffer: png(900, 700, [200, 160, 40]),
        });
      await form(page).getByText('Фото сохранено').waitFor();
    },
  },
  {
    name: 'form-known',
    action: async ({ page }) => {
      await openForm(page);
      await form(page).getByLabel('Домен').fill('https://company.example.com/');
    },
  },
  {
    name: 'form-refused',
    action: async ({ page }) => {
      await openForm(page);
      await form(page).getByLabel('Домен').fill('novyi.ru');
      await button(page, 'Добавить конкурента').click();
      await form(page).getByRole('alert').waitFor();
    },
  },
  {
    name: 'save-refused',
    action: async ({ page, seeded }) => {
      await open(page);
      await match(page, seeded, 2).getByText('Редактировать').click();
      const domain = match(page, seeded, 2).getByLabel('Домен').last();
      await domain.fill('не домен');
      await domain.blur();
      await block(page).getByRole('alert').waitFor();
    },
  },
];

await runPairs({
  gate: 'analytics',
  unported: UNPORTED,
  seed: async (...args) => {
    const seeded = await seed(...args);
    seeded.comparisonPath = seeded.comparison.slice(seeded.root.length);
    return seeded;
  },
  ready: block,
  section: lifecycle,
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    ready: ['loading', 'load-error'].includes(scenario.name)
      ? lifecycle
      : undefined,
    action: async (opened) => {
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
