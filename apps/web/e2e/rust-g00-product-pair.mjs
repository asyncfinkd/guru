// G00b2 paired React/Rust verification of the Gate 0 «Продукт/Услуга» section
// in its states; see rust-g00-pair-runner.mjs. The company section has its own
// pairs, the shared gate header belongs to F05.2b4.
import {
  api,
  block,
  blur,
  hold,
  open,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { settleVisualPage } from './visual-browser.mjs';

/** A project with a catalog; `product` fills the selected product. */
async function seed(context, origin, scenario) {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  const project = await call('/projects', 'POST', { name: 'Ателье «Нить»' });
  const root = `/projects/${project.id}`;
  if (scenario.empty) return { root };
  const category = await call(root + '/categories', 'POST', {
    name: 'Платья',
  });
  const create = (name) =>
    call(root + '/products', 'POST', {
      name,
      primary_category_id: category.id,
    });
  const first = await create('Свадебное платье');
  const second = await create('Вечернее платье');
  if (scenario.unselected) return { root };
  await call(root + '/product-selection', 'PUT', {
    category_id: category.id,
    product_id: first.id,
    uncategorized: false,
  });
  const path = `${root}/products/${first.id}`;
  const other = `${root}/products/${second.id}`;
  const seeded = { root, path, other };
  if (!scenario.product) return seeded;

  for (const segment of [
    { name: 'Невесты', geography: 'Москва', unified: 'Невесты 25–35 лет' },
    { demographics: 'Подружки невесты', unified: 'Подруги 20–30 лет' },
    { name: 'Мамы' },
  ])
    await call(root + '/segments', 'POST', segment);
  await call(
    root + '/positioning',
    'PUT',
    {
      category: 'Ателье',
      key_difference: 'Примерка на дому',
      basis: '12 лет опыта',
      unified: null,
    },
    0,
  );
  const offer = async (collection, item, body) => {
    const created = await call(collection, 'POST');
    return call(`${item}/${created.id}`, 'PATCH', body, created.version);
  };
  await offer(root + '/offers', root + '/offers', {
    unified: 'Платье по фигуре за 7 дней',
    cta_primary: 'Записаться на примерку',
    cta_secondary: 'Посмотреть работы',
  });
  await offer(other + '/offers', root + '/product-offers', {
    unified: 'Вечернее платье за неделю',
    cta_primary: 'Заказать эскиз',
  });
  await offer(path + '/offers', root + '/product-offers', {
    rational: 'Две примерки бесплатно',
    unified: 'Свадебное платье за 10 дней',
    cta_primary: 'Записаться на примерку',
    cta_alternative: 'Написать нам',
  });
  await offer(path + '/offers', root + '/product-offers', {
    cta_primary: 'Рассчитать стоимость',
  });
  const jobs = [
    {
      situation: 'назначена дата свадьбы',
      desired_action: 'сшить платье по фигуре',
      result: 'чувствовать себя уверенно',
    },
    { situation: 'не подошло готовое платье' },
  ];
  for (const body of jobs) {
    const job = await call(path + '/jtbd', 'POST');
    await call(`${root}/jtbd/${job.id}`, 'PATCH', body, job.version);
  }
  await call(
    path + '/usp',
    'PUT',
    {
      client_gets: 'Платье по фигуре',
      client_change: null,
      uniqueness: 'Свои лекала',
      strength: null,
      unified: 'Садится с первой примерки',
    },
    0,
  );
  await call(other + '/keywords/import', 'POST', {
    mode: 'add',
    entries: [
      { value: 'свадебное платье', source: 'manual', status: 'confirmed' },
      { value: 'платье свадебное недорого', source: null, status: null },
    ],
  });
  await call(path + '/keywords/import', 'POST', {
    mode: 'add',
    entries: [
      { value: 'свадебное платье', source: 'manual', status: 'confirmed' },
      { value: 'пошив фаты', source: null, status: null },
    ],
  });
  if (scenario.goal !== null)
    await call(
      path + '/goal',
      'PUT',
      {
        metric: 'leads',
        mode: 'weekly',
        start: '2027-01-11',
        end: null,
        weeks: '12',
        budget: '120000',
        planned_sales: '20',
        target: '15',
        description: 'Заявка с телефоном',
        allowed_cost: '900',
        ...scenario.goal,
      },
      0,
    );
  return seeded;
}

/** One confirmed period of `/evaluation/business`. */
function businessPeriod(product_id, [placement, campaign, limit, gap]) {
  const id = '00000000-0000-4000-8000-000000000001';
  return {
    accepts_new: true,
    context: {
      account_id: '1',
      attribution: 'last',
      campaign,
      coverage: 'full',
      currency: 'RUB',
      external_campaign_id: '1',
      page_url: 'https://example.com',
      period_start: '2026-11-01',
      period_end: '2026-11-30',
      product_id,
      target: { campaign_id: id, page_key: campaign, placement, report_id: id },
      time_zone: 'Europe/Moscow',
      vat: 'included',
    },
    economics: {
      allowed_cpc: null,
      allowed_cpl: limit,
      approved_plan: null,
      approved_source: null,
      budget_risk: false,
      conversion: {
        multiple_orders: 1,
        paid: 12,
        pending: 3,
        qualified: 40,
        ratio: '0.3',
        unverified: 2,
      },
      cpa_difference: null,
      cpl_difference: null,
      goal_cpl_difference: gap,
      learning: null,
      over_limit: false,
      remaining_approved_budget: null,
      source: null,
    },
    metrics: {
      excluded_leads: 0,
      orders: null,
      paid_order_cost: null,
      paid_orders: null,
      payment_events: null,
      payments: null,
      qualified_cpl: null,
      qualified_leads: null,
      received: null,
      refund_events: null,
      refunds: null,
      unverified_leads: 0,
      verified_costs: null,
    },
    net_profit: null,
    period_costs: null,
    profit_basis: null,
    records: [],
    scope_sales: null,
    sold_products: {},
    spend: null,
  };
}

const section = (page) =>
  page
    .getByRole('heading', { level: 2, name: 'Продукт/Услуга', exact: true })
    .locator('xpath=../..');
const goal = (page) => block(page, 'product-goal');
const foundation = (page) => page.locator('#gate0-product-foundation');
const popover = (page) => page.locator('body > div .z-50, body > .z-50').last();
const product = async (page) => {
  await open(page, ['product']);
  return block(page, 'product');
};
const saved = (page, method, end) =>
  page.waitForResponse(
    (r) => r.request().method() === method && r.url().includes(end),
  );
const productBodies = [
  'goal',
  'foundation',
  'jtbd',
  'segments',
  'positioning',
  'usp',
  'offers',
  'keywords',
  'description',
];
const routeProduct = async ({ page, seeded }, handler) =>
  routeGets(
    page,
    seeded,
    productBodies.map(
      (key) => seeded.path.slice(seeded.root.length) + '/' + key,
    ),
    handler,
  );

const scenarios = [
  {
    name: 'gate-loading',
    empty: true,
    pending: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, ['/starting-point/status'], hold),
    ready: section,
    action: async () => {},
  },
  {
    name: 'gate-error',
    empty: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, ['/starting-point/status'], serverError),
    ready: (page) => page.locator('main [role="alert"]'),
    section: (page) => page.locator('main [role="alert"]'),
    action: async () => {},
  },
  {
    name: 'no-products',
    empty: true,
    action: async ({ page }) => {
      const body = await product(page);
      await body.getByText(/^Добавьте продукт/).waitFor();
    },
  },
  {
    name: 'not-selected',
    unselected: true,
    action: async ({ page }) => {
      const body = await product(page);
      await body.getByText(/^Выберите категорию и продукт/).waitFor();
    },
  },
  {
    name: 'product-loading',
    pending: true,
    before: (all) => routeProduct(all, hold),
    ready: goal,
    action: async ({ page }) => {
      await block(page, 'product').locator(':scope > summary').click();
      await page.waitForFunction(
        () =>
          document.querySelectorAll('#gate0-block-product [aria-busy="true"]')
            .length >= 6,
      );
    },
  },
  {
    name: 'product-load-error',
    before: (all) => routeProduct(all, serverError),
    ready: (page) => goal(page).getByRole('alert'),
    action: async ({ page }) => {
      await block(page, 'product').locator(':scope > summary').click();
      await page.waitForFunction(
        () => document.querySelectorAll('main [role="alert"]').length >= 9,
        undefined,
        { timeout: 30000 },
      );
    },
  },
  {
    name: 'product-empty',
    action: async ({ page }) => {
      await product(page);
      await foundation(page)
        .getByRole('button', { name: 'Показать подробности' })
        .click();
    },
  },
  {
    // Everything open, with a phrase that belongs to another product.
    name: 'product-filled',
    product: true,
    before: async ({ context, origin, seeded }) => {
      const { keywords } = await api(
        context,
        origin,
        seeded.path + '/keywords',
      );
      const other = seeded.other.split('/').at(-1);
      await api(
        context,
        origin,
        `${seeded.path}/keywords/${keywords[0].id}/owner`,
        'POST',
        { product_id: other },
      );
    },
    action: async ({ page }) => {
      const body = await product(page);
      await body.getByText('За другим продуктом').waitFor();
      const panel = foundation(page);
      await panel.getByRole('button', { name: 'Показать подробности' }).click();
      await panel.locator('summary').filter({ hasText: '№1' }).click();
      await panel
        .locator('summary')
        .filter({ hasText: 'Другие характеристики' })
        .first()
        .click();
    },
  },
  {
    // Own positioning copied from the company; one chosen segment; an approved
    // and then edited description.
    name: 'product-own',
    product: true,
    action: async ({ page }) => {
      const body = await product(page);
      await Promise.all([
        saved(page, 'PUT', '/positioning'),
        body.getByRole('button', { name: /^Переопределить/ }).click(),
      ]);
      const text = body.getByLabel('Итоговая формулировка');
      await Promise.all([
        saved(page, 'POST', '/description/approve'),
        body.getByRole('button', { name: /^Утвердить/ }).click(),
      ]);
      await text.fill('Платье, в котором хочется танцевать');
    },
  },
  {
    name: 'segment-popover',
    product: true,
    target: popover,
    floating: (page) =>
      page.getByRole('button', { name: 'Изменить выбор', exact: true }),
    action: async ({ page }) => {
      const body = await product(page);
      await body.getByRole('button', { name: 'Изменить выбор' }).click();
      await Promise.all([
        saved(page, 'PUT', '/segments'),
        popover(page).getByLabel('Мамы').click(),
      ]);
      await body.getByText(/^2 из 3/).waitFor();
    },
  },
  {
    name: 'keyword-popover',
    product: true,
    target: popover,
    floating: (page) =>
      page.getByRole('button', { name: /^Пересечения семантики/ }).first(),
    action: async ({ page }) => {
      const body = await product(page);
      await body
        .getByRole('button', { name: /^Пересечения семантики/ })
        .first()
        .click();
      await popover(page).getByRole('radio').nth(1).check();
    },
  },
  {
    name: 'cta-picker',
    product: true,
    action: async ({ page }) => {
      const body = await product(page);
      await body
        .getByRole('button', { name: /существующ/ })
        .first()
        .click();
      await page.getByRole('dialog').getByRole('searchbox').waitFor();
      await blur(page);
    },
  },
  {
    // No saved CTA matches the search.
    name: 'cta-picker-search',
    product: true,
    action: async ({ page }) => {
      const body = await product(page);
      await body
        .getByRole('button', { name: /существующ/ })
        .first()
        .click();
      await page.getByRole('dialog').getByRole('searchbox').fill('скидка');
      await blur(page);
    },
  },
  {
    // Too long texts in a JTBD, the УТП, an offer and the description.
    name: 'product-validation',
    product: true,
    action: async ({ page }) => {
      const body = await product(page);
      const long = 'о'.repeat(5001);
      for (const [label, method, end] of [
        ['В какой ситуации', 'PATCH', '/jtbd/'],
        ['Что получает клиент', 'PUT', '/usp'],
        ['Рациональное', 'PATCH', '/product-offers/'],
        ['Итоговая формулировка', 'PUT', '/description'],
      ]) {
        const field = body.getByLabel(label, { exact: true }).last();
        await field.fill(long);
        await Promise.all([saved(page, method, end), blur(page)]);
      }
    },
  },
  {
    // Another window changes the first JTBD, the first offer and the УТП, each
    // just before its edit here: a refresh would adopt the new version.
    name: 'product-conflict',
    product: true,
    action: async ({ page, context, origin, seeded }) => {
      const body = await product(page);
      const { root, path } = seeded;
      const text = 'Из другого окна';
      const call = (...args) => api(context, origin, ...args);
      for (const [label, list, item, method, change] of [
        ['В какой ситуации', '/jtbd', '/jtbd/', 'PATCH', { situation: text }],
        [
          'Рациональное',
          '/offers',
          '/product-offers/',
          'PATCH',
          { unified: text },
        ],
        ['Что получает клиент', '/usp', '', 'PUT', { unified: text }],
      ]) {
        await settleVisualPage(page);
        const data = await call(path + list);
        const current = item ? data[0] : data;
        await call(
          item ? root + item + current.id : path + list,
          method,
          change,
          current.version,
        );
        const alerts = await body.getByRole('alert').count();
        await body.getByLabel(label, { exact: true }).first().fill('Правка');
        // The refresh after this save must not overtake the next change.
        await Promise.all([
          ...['/jtbd', '/offers', '/usp'].map((end) =>
            saved(page, 'GET', path + end),
          ),
          blur(page),
        ]);
        await body.getByRole('alert').nth(alerts).waitFor();
      }
    },
  },
  {
    // Every save and «+ Добавить …» fails.
    name: 'product-failed',
    product: true,
    action: async ({ page, seeded }) => {
      const body = await product(page);
      await page.route('**/api' + seeded.root + '/**', (route) =>
        route.request().method() === 'GET'
          ? route.fallback()
          : serverError(route),
      );
      for (const label of ['Что получает клиент', 'Рациональное']) {
        await body.getByLabel(label, { exact: true }).first().fill('Правка');
        await blur(page);
      }
      await body.getByRole('button', { name: '+ Добавить JTBD' }).click();
      await body.getByRole('button', { name: '+ Добавить оффер' }).click();
      await body.getByRole('alert').nth(3).waitFor();
    },
  },
  {
    name: 'goal-empty',
    action: async ({ page }) => {
      await goal(page).getByText('Пока без плана').waitFor();
    },
  },
  {
    // Confirmed periods need a whole Gate 4 import, so both sides get the same
    // fixed ones: with a limit above the plan, and without a limit.
    name: 'goal-lead-limits',
    product: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, ['/evaluation/business'], (route) =>
        route.fulfill({
          json: [
            ['yandex_search', 'Платья · поиск', '900.5', '120.25'],
            ['vk_ads', 'Весна', null, '-35'],
            ['site', 'Лендинг', '1500', null],
          ].map((row) => businessPeriod(seeded.path.split('/').at(-1), row)),
        }),
      ),
    action: ({ page }) => goal(page).getByRole('link').nth(2).waitFor(),
  },
  {
    // A plan of money by dates with a note about the average price.
    name: 'goal-range',
    product: true,
    goal: {
      metric: 'sales',
      mode: 'range',
      end: '2027-03-01',
      weeks: null,
      target: '21',
      allowed_cost: '9000.5',
    },
    action: ({ page }) => goal(page).getByText('21 продажа').first().waitFor(),
  },
  {
    name: 'goal-problems',
    product: true,
    goal: { metric: 'revenue', target: '1000' },
    action: async ({ page }) => {
      const form = goal(page);
      for (const [label, value] of [
        [/^Минимум выручки/, '-1'],
        ['Длительность, недель', '1.5'],
        ['Бюджет на весь период, ₽', '-5'],
      ]) {
        await form.getByLabel(label).fill(value);
        await Promise.all([saved(page, 'PUT', '/goal'), blur(page)]);
      }
      await form.getByText('Черновик сохранён').waitFor();
      await form.locator('[aria-invalid="true"]').nth(2).waitFor();
    },
  },
  {
    // The API refuses more than two decimals.
    name: 'goal-validation',
    product: true,
    action: async ({ page }) => {
      const budget = goal(page).getByLabel('Бюджет на весь период, ₽');
      await budget.fill('10.555');
      await Promise.all([saved(page, 'PUT', '/goal'), blur(page)]);
      await goal(page).locator('[aria-invalid="true"]').waitFor();
    },
  },
  ...['draft', 'saved'].map((shown) => ({
    name: `goal-conflict-${shown}`,
    product: true,
    action: async ({ page, context, origin, seeded }) => {
      const form = goal(page);
      const path = seeded.path + '/goal';
      const current = await api(context, origin, path);
      await api(
        context,
        origin,
        path,
        'PUT',
        { metric: 'roi', mode: 'range', target: '140', start: '2027-02-01' },
        current.version,
      );
      await form.getByLabel('Бюджет на весь период, ₽').fill('99000');
      await blur(page);
      await form.getByRole('alert').waitFor();
      if (shown === 'saved')
        await form
          .getByRole('button', { name: 'Показать сохранённую версию' })
          .click();
    },
  })),
  {
    name: 'goal-failed',
    product: true,
    action: async ({ page, seeded }) => {
      await page.route('**/api' + seeded.path + '/goal', (route) =>
        route.request().method() === 'PUT'
          ? serverError(route)
          : route.fallback(),
      );
      await goal(page).getByLabel('Показатель').selectOption('roi');
      await goal(page).getByText('Не удалось сохранить').waitFor();
    },
  },
];

await runPairs({
  scenarios,
  seed,
  section,
  ready: (page) => block(page, 'product'),
});
