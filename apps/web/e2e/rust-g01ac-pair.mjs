// G01Ac paired React/Rust verification of «Сравнение проектов · Компания».
// Complete Gate 1 pages without a product are compared; the React blocks which
// are not ported yet are hidden with `display: none`. Environment and output as
// in rust-g00-pair-runner.mjs.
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
  seedCompany,
  seedCompetitors,
  seedPhrases,
} from './rust-g01ac-fixture.mjs';

const COMPARISON = '/company-comparison';

async function seed(context, origin, scenario) {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  const seeded = await seedCompany(call, 'Ателье «Нить»');
  if (scenario.empty) return seeded;
  await seedPhrases(call, seeded);
  if (scenario.phrases) return seeded;
  seeded.ids = await seedCompetitors(call, seeded);
  return seeded;
}

const block = (page) => page.locator('#analytics-company-comparison');
const button = (within, name) =>
  within.getByRole('button', { name, exact: true });
const details = (page, title) =>
  block(page)
    .locator('details')
    .filter({ has: page.locator('summary', { hasText: title }) })
    .last();
const toggle = (page, title) =>
  details(page, title).locator(':scope > summary').click();
const open = async (page) => {
  await block(page).locator(':scope > summary').click();
  await block(page).getByRole('heading').first().waitFor();
};
const form = (page) => block(page).locator('form');
const openForm = async (page) => {
  await open(page);
  await button(block(page), '+ Конкурент').click();
};

const scenarios = [
  { name: 'empty', empty: true, action: ({ page }) => open(page) },
  { name: 'phrases-only', phrases: true, action: ({ page }) => open(page) },
  { name: 'collapsed', action: async () => {} },
  {
    name: 'loading',
    pending: true,
    before: ({ page, seeded }) => routeGets(page, seeded, [COMPARISON], hold),
    action: async ({ page }) => {
      await block(page).locator(':scope > summary').click();
    },
  },
  {
    name: 'load-error',
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [COMPARISON], serverError),
    action: async ({ page }) => {
      await block(page).locator(':scope > summary').click();
      await block(page).getByRole('alert').waitFor();
    },
  },
  {
    name: 'filled',
    action: async ({ page }) => {
      await open(page);
      await toggle(page, 'Что вставить в Яндекс');
      await toggle(page, 'Запросы без конкурентов');
    },
  },
  {
    name: 'expanded',
    action: async ({ page }) => {
      await open(page);
      await button(block(page), /^Ателье/)
        .first()
        .click();
      await details(page, 'Запросы и релевантность')
        .locator('section button', { hasText: 'пошив платья на заказ' })
        .click();
      for (const nth of [0, 2])
        await block(page)
          .getByRole('button', { name: /^Данные и запросы/ })
          .nth(nth)
          .click();
    },
  },
  {
    // Competitors without a type or texts exist in older data only.
    name: 'unclassified',
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [COMPARISON], async (route) => {
        const response = await route.fetch();
        const json = await response.json();
        const [first, second] = json.competitors;
        Object.assign(first, { kind: null, name: '', domain: '' });
        Object.assign(first, { site_domain: '', title: 'Без сайта' });
        second.kind = null;
        Object.assign(json.phrases[0].counts, { close: 0, unclassified: 2 });
        Object.assign(json.own, {
          geography: 'Москва',
          landing: 'https://atelie.example.com/',
          positioning: 'Первая строка\nВторая строка',
        });
        await route.fulfill({ response, json });
      }),
    action: async ({ page }) => {
      await open(page);
      await button(block(page), /^Обработано/).click();
      await button(block(page), /купить свадебное платье/)
        .first()
        .click();
      await details(page, 'Запросы и релевантность')
        .locator('section button', { hasText: 'купить свадебное платье' })
        .click();
    },
  },
  {
    name: 'filtered',
    action: async ({ page }) => {
      await open(page);
      await button(block(page), 'Близкий конкурент 2').click();
      await button(block(page), 'Конкурент').click();
      await button(block(page), 'Дальние').click();
      await button(block(page), 'Дальние ↓').click();
      await block(page).getByLabel('Запрос или компания').fill('ПЛАТЬ');
      await button(block(page), 'Близкие конкуренты · 2').click();
    },
  },
  {
    name: 'nothing-found',
    action: async ({ page }) => {
      await open(page);
      await block(page).getByLabel('Запрос или компания').fill('нет такого');
      await block(page).getByLabel('Конкурент или запрос').fill('нет такого');
      await button(block(page), 'Следующие конкуренты').click();
    },
  },
  {
    name: 'unrated-link',
    action: async ({ page }) => {
      await page.getByRole('button', { name: /^Без оценки/ }).click();
      await button(block(page), 'Не оценена 3').waitFor();
      await page.waitForTimeout(1200);
    },
  },
  {
    name: 'navigator',
    action: async ({ page }) => {
      await open(page);
      await block(page)
        .getByRole('button', { name: /^Обработано/ })
        .click();
    },
  },
  { name: 'form', action: ({ page }) => openForm(page) },
  {
    name: 'form-refused',
    action: async ({ page }) => {
      await openForm(page);
      await form(page).getByLabel('Домен', { exact: true }).fill('12345');
      await form(page).getByLabel('Заголовок в выдаче').fill('Число');
      await form(page).getByText('Дальний конкурент').click();
      await button(form(page), 'Добавить конкурента').click();
      await form(page).getByRole('alert').waitFor();
    },
  },
  {
    name: 'form-existing',
    action: async ({ page }) => {
      await openForm(page);
      await form(page)
        .getByLabel('Домен', { exact: true })
        .fill('https://www.novyi.ru/a');
      await button(block(page), 'Перейти к запросу').count();
    },
  },
  {
    name: 'blocked',
    action: async ({ page }) => {
      await open(page);
      await toggle(page, 'Запросы без конкурентов');
      await details(page, 'Запросы без конкурентов')
        .getByRole('button', { name: 'лекала' })
        .click();
      await block(page).getByRole('status').first().waitFor();
    },
  },
  {
    name: 'domain-refused',
    action: async ({ page }) => {
      await open(page);
      await block(page)
        .getByRole('button', { name: /^Данные и запросы/ })
        .first()
        .click();
      const domain = block(page).getByLabel('Домен', { exact: true });
      await domain.fill('не домен');
      await domain.blur();
      await block(page).getByRole('alert').waitFor();
    },
  },
];

await runPairs({
  gate: 'analytics',
  unported: UNPORTED,
  seed,
  ready: (page) => page.getByRole('button', { name: /^Без оценки|^$/ }).first(),
  section: block,
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    ready: ['loading', 'load-error'].includes(scenario.name)
      ? (page) => page.locator('#company-customer-lifecycle summary').first()
      : undefined,
    action: async (opened) => {
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
