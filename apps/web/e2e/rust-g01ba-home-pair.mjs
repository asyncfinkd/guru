// G01Ba paired React/Rust verification of «Структура сайта — аудит · Компания»
// with the card «Главная». Complete Gate 1 pages without a product are compared;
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
import {
  block,
  button,
  home,
  openHome,
  openSection,
  openSections,
  section,
  seedCompany,
  seedCtas,
  seedHome,
  servePictures,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const AUDIT = '/site-audit';

async function seed(context, origin, scenario) {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  const seeded = await seedCompany(call, 'Ателье «Нить»', scenario);
  if (scenario.ctas) await seedCtas(call, seeded);
  if (scenario.filled) await seedHome(call, seeded, scenario.fields);
  await scenario.more?.(call, seeded);
  return seeded;
}

const writes = (page, seeded, handler) =>
  page.route('**/api' + seeded.audit + '/**', (route) =>
    route.request().method() === 'GET' ? route.fallback() : handler(route),
  );
const card = (path, body) => (call, seeded) =>
  call(`${seeded.audit}/cards/home/${path}`, 'PUT', body);
const upload = (page, mimeType) =>
  home(page)
    .getByLabel('Загрузить изображение')
    .first()
    .setInputFiles({
      name: 'фото.png',
      mimeType,
      buffer: Buffer.from('не картинка'),
    });
const tilda = async (page, title) => {
  await button(section(page, title), 'Изменить коды Tilda').click();
  const dialog = page.locator('dialog[aria-labelledby^="tilda-"]');
  await dialog.waitFor();
  return dialog;
};

const scenarios = [
  { name: 'collapsed', action: async () => {} },
  {
    name: 'collapsed-excluded',
    more: card('decision', { decision: 'excluded' }),
    action: async () => {},
  },
  {
    name: 'loading',
    pending: true,
    before: ({ page, seeded }) => routeGets(page, seeded, [AUDIT], hold),
    action: ({ page }) => block(page).locator(':scope > summary').click(),
  },
  {
    name: 'load-error',
    before: ({ page, seeded }) => routeGets(page, seeded, [AUDIT], serverError),
    action: async ({ page }) => {
      await block(page).locator(':scope > summary').click();
      await block(page).getByRole('alert').waitFor({ timeout: 30000 });
    },
  },
  { name: 'empty', website: false, categories: 0 },
  {
    name: 'empty-sections',
    categories: 0,
    action: ({ page }) => openSections(page),
  },
  {
    name: 'filled',
    filled: true,
    ctas: true,
    before: ({ page }) => servePictures(page),
    action: ({ page }) => openSections(page),
  },
  {
    // Two lines are not three facts, and a broken picture shows none.
    name: 'free-facts',
    filled: true,
    fields: {
      about_facts: '12 лет\n5 мастеров',
      seo_title: 'Пошив платьев на заказ в Москве за семь дней — ателье «Нить»',
    },
    before: ({ page }) =>
      page.route('https://images.example.com/**', (route) =>
        route.fulfill({ status: 404, body: '' }),
      ),
    action: ({ page }) => openSections(page),
  },
  {
    name: 'not-needed',
    more: card('page-needed', { page_needed: 'not_needed' }),
  },
  {
    name: 'implemented',
    more: card('decision', { decision: 'implemented' }),
  },
  {
    name: 'cta-picker',
    ctas: true,
    filled: true,
    before: ({ page }) => servePictures(page),
    action: async ({ page }) => {
      const hero = await openSection(page, '1. Герой-экран');
      await hero.getByLabel('Основная кнопка').click();
      await page.locator('dialog[open]').waitFor();
    },
    keepFocus: true,
  },
  {
    name: 'cta-picker-empty',
    action: async ({ page }) => {
      const process = await openSection(page, '5. Процесс работы');
      await button(process, 'Выбрать CTA из стратегической основы').click();
      await page.locator('dialog[open]').waitFor();
    },
  },
  {
    name: 'image-link',
    filled: true,
    before: ({ page }) => servePictures(page),
    action: async ({ page }) => {
      const hero = await openSection(page, '1. Герой-экран');
      await hero.getByText('Вставить URL').click();
    },
  },
  {
    name: 'image-refused',
    action: async ({ page }) => {
      await upload(page, 'text/plain');
      await home(page).getByText('Выберите PNG').waitFor();
    },
  },
  {
    name: 'image-broken',
    action: async ({ page }) => {
      await upload(page, 'image/png');
      await home(page).getByRole('alert').waitFor();
    },
  },
  {
    name: 'write-failed',
    before: ({ page, seeded }) => writes(page, seeded, serverError),
    action: async ({ page }) => {
      const hero = await openSection(page, '1. Герой-экран');
      await hero.getByLabel('H1', { exact: true }).last().fill('Новый H1');
      await blur(page);
      await block(page).getByText('Внутренняя ошибка.').waitFor();
    },
  },
  {
    name: 'tilda',
    filled: true,
    before: ({ page }) => servePictures(page),
    action: ({ page }) => tilda(page, '1. Герой-экран'),
    floating: true,
  },
  {
    name: 'tilda-draft',
    action: async ({ page }) => {
      const dialog = await tilda(page, '7. Отзывы');
      await dialog.getByLabel('Код блока Tilda').first().fill('ST?');
      await blur(page);
      await dialog.getByRole('alert').waitFor();
    },
    floating: true,
  },
  {
    name: 'tilda-failed',
    before: ({ page, seeded }) => writes(page, seeded, serverError),
    action: async ({ page }) => {
      const dialog = await tilda(page, '4. Кейсы');
      await dialog.getByLabel('Код блока Tilda').fill('ST101');
      await blur(page);
      await dialog.getByRole('alert').waitFor();
    },
    floating: true,
  },
  {
    name: 'tilda-saving',
    pending: true,
    before: ({ page, seeded }) => writes(page, seeded, hold),
    action: async ({ page }) => {
      const dialog = await tilda(page, '6. Выгоды');
      await dialog.getByLabel('Код блока Tilda').fill('ST101');
      await blur(page);
      await dialog.getByText('Сохраняется…').waitFor();
    },
    floating: true,
  },
];

const CLOSED = ['collapsed', 'collapsed-excluded', 'loading', 'load-error'];
await runPairs({
  gate: 'analytics',
  unported: UNPORTED,
  seed,
  ready: (page) => block(page),
  section: (page) => page.locator('main section').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    // The dialog lies over the viewport.
    ...(scenario.floating && {
      target: (page) => page.locator('dialog[aria-labelledby^="tilda-"]'),
      floating: (page) => page.locator('dialog[aria-labelledby^="tilda-"]'),
    }),
    action: async (opened) => {
      if (!CLOSED.includes(scenario.name)) await openHome(opened.page);
      await scenario.action?.(opened);
      if (!scenario.keepFocus) await blur(opened.page);
    },
  })),
});
