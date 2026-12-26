// Real Search, finance and confirmed efficiency destinations from the Navigator.
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedBusiness } from './rust-g04-business-fixture.mjs';
import { scopeOf } from './rust-g04-fixture.mjs';

const account = {
  email: `navigator-g04-${randomUUID()}@example.test`,
  password: randomUUID(),
  name: 'Проверка ссылок оценки',
};
const route = (changes) => ({
  view: 'route',
  form: { direction: null, goal: null, level: null, productId: null },
  active: null,
  viewed: {},
  quick: {},
  quickProductId: null,
  ...changes,
});

async function journey(browser, origin) {
  const { context, page, errors, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье подтверждённых результатов',
  );
  try {
    const { target, product } = await seedBusiness(api, root);
    const project = root.split('/').at(-1);
    const key = `guru.navigator.v1:${project}`;
    const evaluateUrl = origin + root + '/gates/evaluation';
    const focusInside = (selector) =>
      page.waitForFunction(
        (selector) => document.activeElement?.closest(selector) != null,
        selector,
      );
    await page.route(
      /\/api\/projects\/[^/]+\/navigator(\?|$)/,
      async (request) => {
        const response = await request.fetch();
        const json = await response.json();
        const direct = json.directions
          .flatMap((direction) => direction.goals)
          .find((goal) => goal.key === 'direct')?.product;
        if (direct) {
          for (const step of direct.steps) {
            if (step.state === 'open')
              Object.assign(step, { state: 'done', status: 'ready' });
          }
          Object.assign(direct, {
            complete: true,
            current: null,
            done: direct.total,
            percent: 100,
          });
        }
        await request.fulfill({ response, json });
      },
    );
    const go = async (choice, destination = evaluateUrl) => {
      await page.evaluate(
        ([key, choice]) => localStorage.setItem(key, JSON.stringify(choice)),
        [key, route(choice)],
      );
      await page.goto(origin + root + '/gates/unknown');
      await page.locator('aside button.text-sm.font-semibold').click();
      await page.waitForURL(destination);
    };
    const selectedProduct = () => api(root + '/product-selection');
    const catalog = await api(root + '/catalog');
    const alternate = catalog.products.find((item) => item.id !== product);
    assert(alternate);
    const selectAlternate = () =>
      api(root + '/product-selection', 'PUT', {
        category_id: alternate.primary_category_id,
        product_id: alternate.id,
        uncategorized: alternate.primary_category_id === null,
      });
    const company = 'section[data-gate-scope=company]';
    const own = 'section[data-gate-scope=product]';
    const search = `${own} [data-evaluation-tool=yandex_search]`;
    await selectAlternate();
    await page.goto(origin + root + '/gates/unknown');
    await go({
      active: { goal: 'direct', level: 'product', productId: product },
      viewed: { [`direct:product:${product}`]: 7 },
    });
    await focusInside(search);
    assert.equal((await selectedProduct()).product_id, product);
    const panel = page
      .locator(search)
      .locator('[data-evaluation-search-workspace] [data-search-panel=search]');
    const file = page.waitForEvent('filechooser');
    await panel.getByRole('button', { name: 'Загрузить XLSX' }).click();
    assert.equal(await (await file).element().getAttribute('accept'), '.xlsx');

    const finance = [];
    for (const [view, scope, productId] of [
      ['company', company, null],
      ['product', own, product],
    ]) {
      if (productId) await selectAlternate();
      const scopeKey = productId ? `product:${productId}` : 'company';
      await go({
        view,
        quick: { [scopeKey]: 'evaluation:finance' },
        quickProductId: productId,
      });
      await focusInside(scope);
      if (productId)
        assert.equal((await selectedProduct()).product_id, productId);

      // The quick route opens the scope. The report-fact address opens its
      // concrete finance disclosure and keeps the selected report identity.
      const hash = `g4-report-fact/yandex_search/${productId ?? 'company'}/finance`;
      await page.goto(evaluateUrl + '#' + hash);
      const disclosure = page.locator(`${scope} details[id="${hash}"][open]`);
      await disclosure.waitFor();
      const period = disclosure.locator(
        `[data-business-report-id="${target.report_id}"]`,
      );
      await period.waitFor();
      await quiet();
      const result = (await period.innerText()).replaceAll(
        target.report_id,
        ':report',
      );
      const leads = period.getByRole('link', {
        name: 'К заявкам',
        exact: true,
      });
      const link = await leads.getAttribute('href');
      assert(link?.startsWith('#'));
      await leads.click();
      const anchor = link.slice(1);
      const ledger = page.locator(
        `[id="${anchor}"][data-business-report-id="${target.report_id}"]`,
      );
      await ledger.waitFor();
      finance.push(result);
    }
    await go(
      {
        active: { goal: 'results', level: 'company', productId: null },
        viewed: { 'results:company': 2 },
      },
      origin + root + '/gates/reports',
    );
    const section = '#report-company-efficiency[open]';
    await focusInside(section);
    const efficiency = page
      .locator(section)
      .locator(`[data-business-report-id="${target.report_id}"]`);
    await efficiency.getByText('Подтверждённые проданные товары').waitFor();
    const history = efficiency.getByText(
      'Подтверждённые заявки, заказы, оплаты и возвраты',
      { exact: true },
    );
    await history.click();
    const records = history.locator('xpath=..');
    const picker = records.getByRole('combobox');
    const paid = picker.locator('option').filter({ hasText: 'fixture-paid' });
    await picker.selectOption({ label: await paid.innerText() });
    await records
      .getByText(/fixture-refund/)
      .first()
      .waitFor();
    const confirmedEfficiency = (await efficiency.innerText())
      .replaceAll(target.report_id, ':report')
      .replaceAll(product, ':product');
    assert.deepEqual(errors, [], origin);
    return { finance, confirmedEfficiency };
  } finally {
    await context.close();
  }
}

const browser = await chromium.launch();
try {
  await register(browser, account);
  const react = await journey(browser, origins.react);
  const rust = await journey(browser, origins.rust);
  assert.deepEqual(rust, react);
  console.log(
    'Search file chooser, company and product finance, lead ledgers and confirmed efficiency match.',
  );
} finally {
  await browser.close();
}
