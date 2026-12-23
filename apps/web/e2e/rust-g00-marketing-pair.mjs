// G00c paired React/Rust verification of the whole Gate 0 page with the
// marketing system in its states, a segment's portrait link and the keyword
// import of spreadsheets; see rust-g00-pair-runner.mjs.
import assert from 'node:assert/strict';
import {
  api,
  block,
  blur,
  hold,
  loaded,
  open,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';

const PATH = '/marketing-system';
const page_ = (n) => `00000000-0000-4000-8000-00000000000${n}`;

/** A project; with `filled`, a catalog and a saved marketing system. */
async function seed(context, origin, { filled, products }) {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  const project = await call('/projects', 'POST', { name: 'Ателье «Нить»' });
  const root = `/projects/${project.id}`;
  if (!filled && !products) return { root };
  const category = (name) => call(root + '/categories', 'POST', { name });
  const dresses = await category('Платья');
  const suits = await category('Костюмы');
  const product = (body) => call(root + '/products', 'POST', body);
  const first = await product({
    name: 'Свадебное платье',
    primary_category_id: dresses.id,
    additional_category_ids: [suits.id],
    continuum: 'product_with_service',
  });
  await product({ name: 'Брючный костюм', primary_category_id: suits.id });
  await product({ name: 'Ремонт одежды', continuum: 'pure_service' });
  await call(root + '/product-selection', 'PUT', {
    category_id: dresses.id,
    product_id: first.id,
    uncategorized: false,
  });
  if (!filled) return { root };
  const profile = await call(root + '/profile');
  await call(
    root + '/profile',
    'PUT',
    {
      niche: 'Пошив одежды',
      website: 'https://example.com',
      geography: null,
      description: null,
      timezone: profile.timezone,
    },
    profile.version,
  );
  const system = await call(root + PATH);
  const status = ['works', 'needs_improvement', 'broken', 'missing'];
  const custom = (n, body) => ({
    id: page_(n),
    group: 'commercial',
    category_id: null,
    url: '',
    ...body,
  });
  await call(
    root + PATH,
    'PUT',
    {
      platform: {
        hub_name: 'Все изделия',
        fixed: {
          catalog: 'https://example.com/catalog',
          contacts: 'https://example.com/contacts',
          blog: '',
        },
        categories: { [dresses.id]: 'https://example.com/platya' },
        products: { [first.id]: 'https://example.com/platya/svadebnoe' },
        pages: [
          custom(1, { name: 'Акции', page_type: 'landing' }),
          custom(2, {
            name: 'Фата',
            page_type: 'product',
            category_id: dresses.id,
            url: 'https://example.com/fata',
          }),
          custom(3, { name: 'Аксессуары', page_type: 'category' }),
          custom(4, { name: '', page_type: 'other' }),
          custom(5, {
            name: 'Отзывы',
            page_type: 'landing',
            group: 'conversion',
          }),
        ],
        legal: {
          processes_personal_data: true,
          data_basis: 'consent',
          tracking_consent: true,
          audience: 'mixed',
          sale_type: 'shipped_goods_services',
          distance_goods: true,
          contract: 'public',
          site_functions: 'ugc',
          site_rules_placement: 'offer',
        },
        intents: {
          'fixed:about': { primary: 'commercial', secondary: ['navigational'] },
        },
      },
      infra: [
        ...system.infra.map((row, i) => ({
          key: row.key,
          name: null,
          status: i < 4 ? status[i] : i > 9 ? 'not_needed' : null,
          comment: row.key === 'crm' ? 'Битрикс24' : i ? null : 'Счётчик 1',
        })),
        { key: null, name: 'Чат-бот', status: 'works', comment: null },
      ],
      channels: [
        ...system.channels.map((row, i) => ({
          key: row.key,
          status: i === 0 ? 'works' : i > 5 ? 'not_needed' : null,
        })),
        {
          key: null,
          channel: 'Партнёры',
          platform: 'Салоны',
          kind: 'Рекомендации',
          materials: null,
          status: 'needs_improvement',
        },
      ],
    },
    system.version,
  );
  return { root };
}

const marketing = (page) => block(page, 'marketing-system');
const section = (page) =>
  page
    .getByRole('heading', { level: 2, name: 'Компания', exact: true })
    .locator('xpath=../..');
/** A press without a mouse button: each open intent panel closes on a
 * `mousedown` outside itself, and all of them open together. */
const press = async (locator) => {
  await locator.focus();
  await locator.press('Enter');
};
const intents = (page) =>
  marketing(page).getByRole('button', { name: /^Интент страницы/ });
const panel = (page, name) => page.getByRole('dialog', { name, exact: true });
const answered = (page, path, method = 'PUT') =>
  page.waitForResponse(
    (r) => r.request().method() === method && r.url().endsWith(path),
  );

async function chooseBook(page, key, name) {
  await block(page, key)
    .locator('input[type="file"]')
    .setInputFiles(new URL(`./fixtures/${name}`, import.meta.url).pathname);
  await page.getByRole('dialog').waitFor();
}

const pendingBody = {
  pending: true,
  action: async ({ page }) => {
    const details = marketing(page);
    await details.locator(':scope > summary').click();
    await details.locator(':scope > div > *').first().waitFor();
  },
};

const scenarios = [
  {
    name: 'marketing-loading',
    before: ({ page, seeded }) => routeGets(page, seeded, [PATH], hold),
    ...pendingBody,
  },
  {
    name: 'marketing-load-error',
    before: ({ page, seeded }) => routeGets(page, seeded, [PATH], serverError),
    action: async ({ page }) => {
      await open(page, ['marketing-system']);
      await marketing(page).getByRole('alert').waitFor({ timeout: 60000 });
    },
  },
  {
    // The catalog and the profile have not arrived.
    name: 'marketing-catalog-loading',
    filled: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, ['/catalog', '/profile'], hold),
    ...pendingBody,
    action: async ({ page }) => {
      await pendingBody.action({ page });
      await marketing(page).getByText('Чат-бот').waitFor();
    },
  },
  {
    name: 'marketing-empty',
    action: ({ page }) => open(page, ['marketing-system']),
  },
  {
    name: 'marketing-filled',
    filled: true,
    action: ({ page }) => open(page, ['marketing-system']),
  },
  {
    // The legal questions, a help text and both lists of unused tools.
    name: 'marketing-details',
    filled: true,
    action: async ({ page }) => {
      await open(page, ['marketing-system']);
      const body = marketing(page);
      await body.getByText(/^Условия проекта заполнены/).click();
      await body
        .getByRole('button', { name: /^Когда нужна страница «Доставка/ })
        .click();
      const unused = body.getByText(/^Неиспользуемые инструменты/);
      if (!(await unused.first().evaluate((e) => e.parentElement.open)))
        await unused.first().click();
      await body.getByText('Публичная оферта').first().waitFor();
    },
  },
  {
    name: 'marketing-questions-empty',
    action: async ({ page }) => {
      await open(page, ['marketing-system']);
      await marketing(page)
        .getByText(/^Условия проекта заполнены/)
        .click();
    },
  },
  {
    // React opens every intent panel at once: they share one preference.
    name: 'intent-panels',
    filled: true,
    target: (page) => page.locator('body'),
    floating: (page) => intents(page).first(),
    action: async ({ page }) => {
      await open(page, ['marketing-system']);
      await intents(page).first().click();
      await panel(page, 'Главная страница').waitFor();
    },
  },
  {
    // The hand-chosen intent offers «Вернуть автоопределение».
    name: 'intent-edit',
    filled: true,
    target: (page) => panel(page, 'О нас / история бренда'),
    action: async ({ page }) => {
      await open(page, ['marketing-system']);
      await press(intents(page).first());
      const about = panel(page, 'О нас / история бренда');
      await about
        .getByRole('button', { name: 'Вернуть автоопределение' })
        .waitFor();
      await press(about.getByRole('button', { name: 'Изменить' }));
      await about.getByRole('combobox').waitFor();
      await blur(page);
    },
  },
  {
    name: 'marketing-saved',
    filled: true,
    action: async ({ page, seeded }) => {
      await open(page, ['marketing-system']);
      const body = marketing(page);
      await Promise.all([
        answered(page, seeded.root + PATH),
        body
          .getByLabel('Статус: Яндекс Метрика')
          .selectOption({ label: 'Не требуется' }),
      ]);
      await body
        .getByRole('table')
        .filter({ has: page.getByLabel('Статус: CRM') })
        .getByLabel('Статус: Яндекс Метрика')
        .waitFor({ state: 'detached' });
      await body.getByLabel('Название страницы').nth(3).fill('Новая коллекция');
      await Promise.all([answered(page, seeded.root + PATH), blur(page)]);
      await Promise.all([
        answered(page, seeded.root + PATH),
        body
          .getByRole('button', {
            name: 'Сформировать SEO-адрес страницы «Новая коллекция»',
          })
          .click(),
      ]);
      await blur(page);
    },
  },
  {
    name: 'marketing-conflict',
    filled: true,
    action: async ({ page, context, origin, seeded }) => {
      await open(page, ['marketing-system']);
      const body = marketing(page);
      const system = await api(context, origin, seeded.root + PATH);
      const { legal_model, page_intents, ...platform } = system.platform;
      assert(legal_model && page_intents);
      await api(
        context,
        origin,
        seeded.root + PATH,
        'PUT',
        {
          platform: { ...platform, hub_name: 'Из другого окна', pages: [] },
          infra: system.infra.map((row) => ({
            key: row.key,
            name: row.key ? null : row.name,
            status: 'works',
            comment: row.comment,
          })),
          channels: [],
        },
        system.version,
      );
      await body.getByPlaceholder('Система приёма заявок').fill('Моя правка');
      await blur(page);
      await body.getByText(/Данные изменили в другом окне/).waitFor();
    },
  },
  {
    // The rejected text stays.
    name: 'marketing-invalid',
    filled: true,
    action: async ({ page }) => {
      await open(page, ['marketing-system']);
      const body = marketing(page);
      await body.getByLabel('Название канала').fill('к'.repeat(201));
      await blur(page);
      await body.getByRole('alert').waitFor();
    },
  },
  {
    name: 'marketing-failed',
    filled: true,
    action: async ({ page, seeded }) => {
      await page.route('**/api' + seeded.root + PATH, (route) =>
        route.request().method() === 'PUT' ? route.abort() : route.fallback(),
      );
      await open(page, ['marketing-system']);
      const body = marketing(page);
      await body
        .getByRole('button', { name: '+ Добавить страницу' })
        .first()
        .click();
      await body
        .getByRole('button', { name: '+ Добавить канал', exact: true })
        .click();
      await body.getByRole('alert').waitFor();
      await blur(page);
    },
  },
  {
    // One segment has a Gate 1 portrait, the other has none.
    name: 'segment-portrait',
    action: async ({ page, context, origin, seeded }) => {
      const call = (path, data) =>
        api(context, origin, seeded.root + path, 'POST', data);
      const segment = await call('/segments', { name: 'Невесты' });
      await call('/segments', { name: 'Мамы' });
      await call('/target-audience/segments', {
        company_segment_id: segment.id,
      });
      await open(page, ['segmentation']);
      await page
        .getByRole('button', { name: 'Открыть связанный портрет' })
        .waitFor();
    },
  },
  {
    name: 'keyword-import-xlsx',
    target: (page) => page.getByRole('dialog'),
    action: async ({ page }) => {
      await open(page, ['keyword-foundation']);
      await chooseBook(page, 'keyword-foundation', 'g00-keywords.xlsx');
    },
  },
  {
    name: 'product-keyword-import-xls',
    products: true,
    target: (page) => page.getByRole('dialog'),
    action: async ({ page }) => {
      await open(page, ['product']);
      await loaded(page);
      await chooseBook(page, 'product', 'g00-keywords.xls');
    },
  },
];

await runPairs({
  scenarios,
  seed,
  section,
  ready: (page) => section(page).getByText('Стратегическая основа · Компания'),
});
