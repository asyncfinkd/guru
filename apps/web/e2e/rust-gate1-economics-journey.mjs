// G01C.2b: Unit Economics inside the Gate 1 page. The same steps run on React
// and on the Rust candidate against one isolated local API and every observation
// (requests, saved models, dialogs, alerts, routes, focus) must be equal.
// The saved product model feeds the actual Gate 4 finance and Gate 5 command readouts.
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';

import { seedBusiness } from './rust-g04-business-fixture.mjs';
import { localVisualOrigin } from './visual-browser.mjs';

const origins = {
  react: localVisualOrigin(
    process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5354',
  ).origin,
  rust: localVisualOrigin(
    process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5355',
  ).origin,
};
const MODEL = {
  materials: [{ id: 'm-1', name: 'Ткань', cost: '12000', qty: '40' }],
  product: {
    name: 'Импорт',
    individual: [{ id: 'i-1', name: 'Бирка', amount: '10,5' }],
  },
  pricing: { markup: '80', fees: '6', round: '10' },
};
const IMPORTS = {
  invalid: '{"materials": [',
  empty: '',
  array: '[]',
  nothing: 'null',
  text: '"model"',
  rowsNotList: '{"materials": 5}',
  noChanges: '{}',
  partial: JSON.stringify({ pricing: { fees: '5' } }),
  full: JSON.stringify(MODEL),
};

async function run(browser, side) {
  const origin = origins[side];
  const context = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    locale: 'ru-RU',
    timezoneId: 'Europe/Moscow',
  });
  const api = async (path, method = 'GET', data) => {
    const response = await context.request.fetch(`${origin}/api${path}`, {
      method,
      data,
      headers: method === 'PUT' ? { 'If-Match': '0' } : {},
    });
    assert(response.ok(), `${method} ${path}: ${await response.text()}`);
    return response.json();
  };
  await api('/auth/register', 'POST', {
    email: `gate1-${randomUUID()}@example.com`,
    name: 'Gate 1',
    password: randomUUID(),
  });
  const project = await api('/projects', 'POST', { name: 'Gate 1' });
  const root = `/projects/${project.id}`;
  const category = await api(`${root}/categories`, 'POST', { name: 'Сумки' });
  const products = {};
  for (const name of ['Сумка', 'Рюкзак'])
    products[name] = await api(`${root}/products`, 'POST', {
      name,
      primary_category_id: category.id,
      continuum: 'pure_product',
    });
  const select = (name) =>
    api(`${root}/product-selection`, 'PUT', {
      category_id: category.id,
      product_id: products[name].id,
      uncategorized: false,
    });
  await select('Сумка');

  // Ids differ between the two projects; names make observations comparable.
  const normal = (value) =>
    JSON.parse(
      Object.entries(products)
        .reduce(
          (text, [name, { id }]) => text.replaceAll(id, name),
          JSON.stringify(value) ?? 'null',
        )
        .replaceAll(project.id, 'PROJECT')
        .replaceAll(category.id, 'CATEGORY'),
    );
  const page = await context.newPage();
  const errors = [];
  const dialogs = [];
  const writes = [];
  const sidebarReads = [];
  let accept = true;
  page.on('pageerror', (error) => errors.push(error.message));
  page.on('dialog', async (dialog) => {
    dialogs.push(`${dialog.type()}: ${dialog.message()}`);
    await (accept ? dialog.accept() : dialog.dismiss());
  });
  page.on('request', (request) => {
    const path = new URL(request.url()).pathname;
    if (path.endsWith('/sidebar')) sidebarReads.push(path);
    if (request.method() === 'PUT') writes.push([path, request.postDataJSON()]);
  });
  // Rust sends the completed model, React only the given fields; the API fills
  // the same defaults, so the saved model is compared instead of the body.
  const written = () =>
    normal(writes.splice(0)).map(([path, body]) =>
      path.endsWith('/unit-economics') ? [path] : [path, body],
    );
  const block = page.locator('#unit-economics-block');
  const gate = (slug) => `${origin}${root}/gates/${slug}`;
  const analytics = async (hash = '') => {
    await page.goto('about:blank');
    await page.goto(gate('analytics') + hash);
    await block.getByText('5. Проверка, источники и сохранение').waitFor();
    await page.waitForLoadState('networkidle');
    writes.length = 0;
  };
  const picker = page.getByRole('combobox', { name: /^Для какого продукта/ });
  const calculator = (name) =>
    `${root}/products/${products[name].id}/unit-economics`;
  const quiet = async () => {
    await page.waitForTimeout(900);
    await page.waitForLoadState('networkidle');
  };
  // Run an action that saves the calculator and wait for the accepted save.
  const saved = async (action) => {
    await Promise.all([
      page.waitForResponse(
        (response) =>
          response.request().method() === 'PUT' &&
          response.url().endsWith('/unit-economics') &&
          response.ok(),
      ),
      action(),
    ]);
    await quiet();
  };
  const ACCEPTED = ['noChanges', 'partial', 'full'];
  const result = {};

  // ---- Picker: the calculator follows the shared selection. ----
  await analytics();
  const rowName = () =>
    block.locator('.bg-surface-muted .font-medium').first().innerText();
  result.picker = { before: await rowName() };
  await picker.selectOption(products['Рюкзак'].id);
  await page.waitForResponse(`**${calculator('Рюкзак')}`);
  await quiet();
  Object.assign(result.picker, {
    after: await rowName(),
    writes: written(),
    options: await picker.locator('option').allInnerTexts(),
  });
  await page.reload();
  await block.getByText('5. Проверка, источники и сохранение').waitFor();
  result.picker.reloaded = await rowName();

  // ---- Import: valid and rejected files. ----
  const input = block.locator('input[type=file]');
  result.imports = {};
  for (const [name, text] of Object.entries(IMPORTS)) {
    writes.length = 0;
    const choose = () =>
      input.setInputFiles({
        name: `${name}.json`,
        mimeType: 'application/json',
        buffer: Buffer.from(text),
      });
    if (ACCEPTED.includes(name)) await saved(choose);
    else {
      await choose();
      await block.locator('[role=alert]').waitFor();
      await quiet();
    }
    result.imports[name] = {
      // Which row list is wrong is told by the engine (React) or serde (Rust).
      alerts: (await block.locator('[role=alert]').allInnerTexts()).map(
        (alert) => (name === 'rowsNotList' ? alert.split(': ')[0] : alert),
      ),
      writes: written(),
      saved: (await api(calculator('Рюкзак'))).model,
      fields: await block
        .locator('input[type=number], input[type=text]')
        .evaluateAll((nodes) => nodes.map((node) => node.value)),
      cleared: await input.evaluate((node) => node.value),
    };
  }

  // ---- Reset: a dismissed question changes nothing. ----
  const reset = block.getByRole('button', { name: 'Сбросить', exact: false });
  accept = false;
  await reset.click();
  await quiet();
  result.dismissed = {
    writes: written(),
    saved: (await api(calculator('Рюкзак'))).model,
  };
  accept = true;
  await saved(() => reset.click());
  result.reset = {
    writes: written(),
    saved: (await api(calculator('Рюкзак'))).model,
    markup: await block
      .getByRole('spinbutton', { name: /Целевая наценка/ })
      .inputValue(),
  };

  // ---- Print. ----
  await page.evaluate(() => {
    window.prints = 0;
    window.print = () => window.prints++;
  });
  await block.getByRole('button', { name: /Печать|Распечатать/ }).click();
  result.prints = await page.evaluate(() => window.prints);
  await page.emulateMedia({ media: 'print' });
  result.printed = {
    tools: await reset.isVisible(),
    status: await block
      .getByText('Изменения сохраняются на сервере')
      .isVisible(),
    results: await block
      .getByText('5. Проверка, источники и сохранение')
      .isVisible(),
  };
  await page.emulateMedia({ media: null });

  // ---- Links to other gates. ----
  const arrived = async (id) => {
    await page.waitForFunction(
      (id) => {
        const element = document.getElementById(id);
        if (!element) return false;
        const { top } = element.getBoundingClientRect();
        // Sticky headers and the end of a page can keep it below the top.
        return top >= -1 && top < innerHeight && element.checkVisibility();
      },
      id,
      { timeout: 15000 },
    );
    await page.waitForTimeout(1200);
    return page.evaluate((id) => {
      const element = document.getElementById(id);
      const around = element.closest('details');
      return {
        focused:
          document.activeElement === element ||
          document.activeElement === element.querySelector(':scope > summary'),
        opened: around ? around.open : true,
        tabindex: element.getAttribute('tabindex'),
      };
    }, id);
  };
  const place = () =>
    normal(new URL(page.url()).pathname + new URL(page.url()).hash);
  const openLinks = async () => {
    if (!(await link('Gate 5 · Исходные показатели').isVisible()))
      await block.locator('details:not([open]) > summary').first().click();
    await link('Gate 5 · Исходные показатели').waitFor();
  };
  const link = (name) => block.getByRole('button', { name, exact: true });

  // «Показать все направления»: a link of another product selects it first.
  await select('Рюкзак');
  await analytics();
  await block.getByText('Показать все направления').click();
  const row = block.locator('.bg-surface-muted').filter({ hasText: 'Сумка' });
  await row.getByRole('button', { name: 'Открыть расчёт' }).click();
  await page.waitForLoadState('networkidle');
  const economicsModel = {
    ...MODEL,
    pricing: {
      ...MODEL.pricing,
      actual: '2000',
      order_units: '1',
      order_refunds: '0',
      target_order_profit: '300',
    },
  };
  await saved(() =>
    input.setInputFiles({
      name: 'confirmed-order.json',
      mimeType: 'application/json',
      buffer: Buffer.from(JSON.stringify(economicsModel)),
    }),
  );
  const { calc } = await api(calculator('Сумка'));
  const allowedCpa = calc.order_economics.allowed_cpa;
  assert.ok(Number.isFinite(allowedCpa) && allowedCpa > 0);
  const business = await seedBusiness(
    api,
    root,
    'yandex_search',
    false,
    products['Сумка'].id,
  );
  await openLinks();
  sidebarReads.length = 0;
  await link('Gate 5 · Исходные показатели').click();
  await page.waitForURL('**/gates/forecasting*');
  await page.waitForFunction(
    (expected) =>
      Number(document.querySelector('#forecast-economic-cpa')?.value) ===
      expected,
    allowedCpa,
  );
  result.forecast = {
    block: await arrived('command-inputs'),
    allowedCpa: Number(
      await page.locator('#forecast-economic-cpa').inputValue(),
    ),
    place: place(),
    writes: written(),
    selection: normal(await api(`${root}/product-selection`)),
    sidebar: sidebarReads.length > 0,
  };

  // The finance fact is inside the card of its tool, which opens first.
  await analytics();
  await openLinks();
  await link('Gate 4 · Яндекс Директ · Финансовая оценка').click();
  await page.waitForURL('**/gates/evaluation*');
  const direct = `g4-report-fact/yandex_search/${products['Сумка'].id}`;
  const finance = page.locator(`[id="${direct}/finance"]`);
  const cohort = finance.locator(
    `[data-business-report-id="${business.target.report_id}"]`,
  );
  const amount = async (container, name) => {
    const value = await container
      .getByText(name, { exact: true })
      .locator('xpath=..')
      .locator('dd')
      .innerText();
    return Number(
      value.replace('RUB', '').replace(/\s/g, '').replace(',', '.'),
    );
  };
  const diagnostics = (
    await api(root + '/evaluation/business?product_id=' + business.product)
  ).find(
    (period) => period.context.target.report_id === business.target.report_id,
  ).economics;
  assert.equal(Number(diagnostics.source.limits.allowed_cpa), allowedCpa);
  assert.equal(Number(diagnostics.allowed_cpl), allowedCpa / 2);
  result.finance = {
    block: await arrived(`${direct}/finance`),
    received: await amount(cohort, 'Получено за вычетом возвратов'),
    refunds: await amount(cohort, 'Подтверждённые возвраты'),
    card: await page.evaluate((id) => document.getElementById(id).open, direct),
    place: place(),
    writes: written(),
  };
  assert.equal(result.finance.received, 1400);
  assert.equal(result.finance.refunds, 100);
  const toLeads = cohort.getByRole('link', { name: 'К заявкам', exact: true });
  const href = await toLeads.getAttribute('href');
  assert(href?.startsWith('#'));
  await toLeads.click();
  const ledger = page.locator(
    `section[id="${href.slice(1)}"][data-business-report-id="${business.target.report_id}"]`,
  );
  result.economicLimits = {
    allowedCpa: await amount(ledger, 'Допустимый CPA'),
    allowedCpl: await amount(ledger, 'Допустимый CPL'),
  };
  assert.equal(
    result.economicLimits.allowedCpa,
    Math.round(allowedCpa * 100) / 100,
  );
  assert.equal(
    result.economicLimits.allowedCpl,
    Math.round(allowedCpa * 50) / 100,
  );
  // A missing fact falls back to its actual tool card.
  if (side === 'rust') {
    await page.goto(
      gate('evaluation') + '#' + direct + '/missing-fixture-fact',
    );
    await page.waitForFunction(
      (id) =>
        document.activeElement ===
        document.getElementById(id).querySelector('summary'),
      direct,
    );
    writes.length = 0;
  }

  // The gate opens even if the selection cannot be saved.
  const selectionPath = `**/api${root}/product-selection`;
  const onPut = (handler) => (route) =>
    route.request().method() === 'PUT' ? handler(route) : route.continue();
  await analytics();
  await openLinks();
  await page.route(
    selectionPath,
    onPut((route) => route.abort()),
  );
  await link('Gate 5 · Исходные показатели').click();
  await page.waitForURL('**/gates/forecasting*');
  result.failedSelection = { place: place(), writes: written() };
  await page.unroute(selectionPath);

  // A newer choice in the picker cancels the navigation.
  await analytics();
  await openLinks();
  let release;
  const held = new Promise((resolve) => (release = resolve));
  await page.route(
    selectionPath,
    onPut(async (route) => {
      await held;
      await route.continue();
    }),
  );
  await link('Gate 5 · Исходные показатели').click();
  await picker.selectOption(products['Рюкзак'].id);
  const newest = page.waitForResponse(
    (response) =>
      response.url().endsWith('/product-selection') &&
      response.request().method() === 'PUT' &&
      response.request().postDataJSON().product_id === products['Рюкзак'].id,
  );
  release();
  await newest;
  await quiet();
  result.newerChoice = {
    place: place(),
    writes: written(),
    selection: normal(await api(`${root}/product-selection`)),
  };
  await page.unroute(selectionPath);

  // ---- «Открыть бизнес-цель»: the Gate 0 jump fallback. ----
  await analytics();
  await block.getByRole('button', { name: 'Открыть бизнес-цель' }).click();
  await page.waitForURL('**/gates/starting-point*');
  const goal = await arrived('gate0-block-product-goal');
  result.goal = { place: place(), writes: written(), focused: goal.focused };
  result.goalOpen = await page
    .locator('#gate0-block-product-goal')
    .evaluate((node) => node.matches('details') === false || node.open);

  // ---- Route fragment: the block is scrolled to once it is on the page. ----
  await page.addInitScript(() => {
    window.scrolledTo = [];
    const scroll = Element.prototype.scrollIntoView;
    Element.prototype.scrollIntoView = function (options) {
      window.scrolledTo.push([this.id, options]);
      return scroll.call(this, options);
    };
  });
  await analytics('#unit-economics-block');
  await page.waitForFunction(() => window.scrolledTo.length > 0);
  result.fragment = await page.evaluate(() => window.scrolledTo);
  result.dialogs = dialogs;
  result.errors = errors;
  await context.close();
  return result;
}

const browser = await chromium.launch();
const observed = {};
try {
  const runs = await Promise.allSettled(
    Object.keys(origins).map(async (side) => {
      observed[side] = await run(browser, side);
    }),
  );
  for (const { reason } of runs) if (reason) throw reason;
} finally {
  await browser.close();
  console.log(JSON.stringify(observed, null, 2));
}
assert.deepEqual(observed.rust, observed.react);
assert.deepEqual(observed.react.errors, []);
assert.equal(observed.react.prints, 1);
assert.equal(observed.react.forecast.selection.product_id, 'Сумка');
assert.equal(observed.react.newerChoice.selection.product_id, 'Рюкзак');
console.log('Gate 1 Unit Economics behaviour is identical.');
