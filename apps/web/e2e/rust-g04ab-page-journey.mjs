// G04Ab behavior journey of the Gate 4 page on the React reference and the Rust
// candidate against one isolated local API. The observed requests, bodies and
// values must be identical.
// - the active tool: opened, closed, another one, remembered after a reload;
// - the export guide: built when opened, its remembered parts, a refresh with
//   new states that keeps the guide and the focus;
// - the product picker: the shared selection (also refused and cleared) and the
//   own active tool of every product;
// - links to a tool, a fact, a linked change and a registry, which do not change
//   the choice; the link to Gate 2;
// - tools that cannot be read, and a deleted product.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import {
  installClock,
  openGate0,
  origins,
  register,
} from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import { UNPORTED, loaded, scopeOf } from './rust-g04-fixture.mjs';

const account = {
  email: `g04ab-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 4',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await installClock(page);
  const { first, second } = await seedProducts(api, root);
  await api(root + '/products', 'POST', { name: 'Подгонка по фигуре' });
  await api(root + '/product-selection', 'PUT', {
    category_id: null,
    product_id: null,
    uncategorized: false,
  });
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(root, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id'),
    );
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '');
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, request.postDataJSON()]);
    // The data of the active card is read by blocks to come.
    else if (/^\/(evaluation\/tools|sidebar|catalog|product-sel)/.test(path))
      reads.push(path + url.search);
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const main = page.locator('main');
  const company = scopeOf(page, 'company');
  const product = scopeOf(page, 'product');
  const picker = product.scope.locator('select').first();
  const visit = async (hash = '') => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/evaluation' + hash);
    await picker.waitFor({ timeout: 60000 });
    await page.addStyleTag({ content: `${UNPORTED} { display: none; }` });
    await quiet();
  };
  const look = () =>
    main.evaluate((node, unported) => {
      const shown = (selector) =>
        [...node.querySelectorAll(selector)].filter(
          (item) => !item.closest(unported),
        );
      const name = (item) =>
        [
          item.closest('[data-gate-scope]')?.dataset.gateScope,
          ...Object.entries(item.dataset).flat(),
          item.querySelector(':scope > summary')?.textContent.slice(0, 40),
        ].join(' ');
      const active = document.activeElement;
      return {
        text: node.innerText,
        open: shown('details[open]').map(name),
        active: shown('[data-active]').map((item) => item.id),
        links: shown('a').map((link) => [
          link.textContent,
          link.getAttribute('href'),
          link.target,
        ]),
        picked: [...node.querySelectorAll('[data-gate-scope=product] select')]
          .slice(0, 1)
          .map((select) => select.selectedOptions[0]?.text),
        focus: [active.tagName, active.innerText.trim().slice(0, 40)],
      };
    }, UNPORTED);
  /** The remembered choices of this browser. */
  const memory = () =>
    page.evaluate(() =>
      Object.entries(localStorage)
        .filter(([key]) => /active-tool/.test(key))
        .map(([key, value]) => [key.split('/').at(-1), JSON.parse(value)])
        .sort(([a], [b]) => (a < b ? -1 : 1)),
    );
  const step = async (name, action) => {
    read();
    await action();
    await quiet();
    observed[name] = [await look(), read(), await memory()];
  };
  const refresh = async () => {
    await page.clock.fastForward(60000);
    await page.evaluate(() => {
      window.dispatchEvent(new Event('focus'));
      window.dispatchEvent(new Event('visibilitychange'));
      document.dispatchEvent(new Event('visibilitychange'));
    });
  };

  await step('start', () => visit());
  observed.options = await picker.evaluate((node) =>
    [...node.children].map((child) =>
      child.matches('optgroup')
        ? [child.label, [...child.children].map((option) => option.text)]
        : child.text,
    ),
  );

  // The active tool of the company.
  await step('opened', () => company.tool('yandex_metrika').click());
  await step('closed', () => company.tool('yandex_metrika').click());
  await step('closedAfterReload', () => visit());
  await step('reopened', () => company.tool('yandex_metrika').click());
  await step('another', async () => {
    await company.platform('google').click();
    await company.tool('google_organic').click();
  });
  await step('anotherAfterReload', () => visit());

  // The export guide.
  const guide = company
    .card('google_organic')
    .locator('[data-export-guide] > summary');
  await step('guide', () => guide.click());
  const report = company.card('google_organic').locator('[data-export-report]');
  await step('report', async () => {
    await report.first().locator(':scope > summary').click();
    await report.first().locator('details > summary').nth(1).click();
  });
  await step('guideAfterReload', () => visit());
  await page.route(`**/api${root}/evaluation/tools*`, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    loaded('google_organic', 'yandex_metrika')(json);
    await route.fulfill({ response, json });
  });
  await step('refreshed', async () => {
    await report.nth(1).locator(':scope > summary').focus();
    await refresh();
  });
  await page.unroute(`**/api${root}/evaluation/tools*`);
  await step('away', () => company.tool('yandex_business').click());
  await step('back', () => company.tool('google_organic').click());

  // The product picker with the own active tool of every product.
  const choose = (label) => picker.selectOption({ label });
  await step('product', () => choose('Свадебное платье'));
  await step('productTool', async () => {
    await product.platform('yandex').click();
    await product.tool('yandex_organic').click();
  });
  await step('productClosed', () => product.tool('yandex_organic').click());
  await step('second', () => choose('Вечернее платье'));
  await step('secondTool', () => product.tool('yandex_metrika').click());
  await step('firstAgain', () => choose('Свадебное платье'));
  await step('productAfterReload', () => visit());
  await page.route('**/product-selection', (route) =>
    route.request().method() === 'PUT'
      ? route.fulfill({
          status: 409,
          json: { error: { code: 'conflict', message: 'Уже изменилось.' } },
        })
      : route.fallback(),
  );
  await step('refused', () => choose('Подгонка по фигуре'));
  await page.unroute('**/product-selection');
  await step('uncategorized', () => choose('Подгонка по фигуре'));
  await step('cleared', () => picker.selectOption(''));
  await step('companyTool', () => company.tool('yandex_metrika').click());

  // Links open a tool without changing the choice.
  const fact = '#g4-report-fact/';
  const settled = async (hash) => {
    await visit(hash);
    // The parent is opened 2 s after a target that never appears.
    await page.clock.fastForward(2500);
    await page.waitForTimeout(3500);
  };
  await step('linkRsya', () => settled(fact + 'yandex_rsya/company'));
  await step('linkFact', () =>
    settled(fact + 'yandex_organic/company/fixed%3Ahome'),
  );
  await step('linkIteration', () =>
    settled(`${fact}yandex_rsya/company/iteration/${randomUUID()}`),
  );
  await step('linkRegistry', () => settled('#g4-direct-ad-registry-company'));
  await step('linkOther', () =>
    settled(`${fact}yandex_rsya/${first}/fixed%3Ahome`),
  );
  await step('linkOtherChosen', async () => {
    await choose('Свадебное платье');
    await page.waitForTimeout(3500);
  });
  await step('linkLeft', () => product.tool('yandex_rsya').click());
  await step('linkSearch', () => settled(fact + 'yandex_search/company'));

  // «Вебмастер» leads to Gate 2.
  await visit(fact + 'yandex_organic/company');
  await step('monitoring', () =>
    company
      .card('yandex_organic')
      .locator('li details > summary')
      .first()
      .click(),
  );
  await company
    .card('yandex_organic')
    .getByRole('link', { name: 'Gate 2' })
    .click();
  await page.locator('#g2-company-webmaster').waitFor({ timeout: 30000 });
  const place = new URL(page.url());
  observed.gate2 = [place.pathname, place.hash];

  // Tools that cannot be read; a deleted product.
  await page.route(`**/api${root}/evaluation/tools*`, (route) =>
    new URL(route.request().url()).searchParams.has('product_id')
      ? route.fulfill({
          status: 500,
          json: { error: { code: 'internal', message: 'Нет ответа.' } },
        })
      : route.fallback(),
  );
  await step('failed', async () => {
    await visit();
    await main.getByRole('alert').first().waitFor({ timeout: 30000 });
  });
  await page.unroute(`**/api${root}/evaluation/tools*`);
  await step('recovered', refresh);
  await api(`${root}/products/${first}`, 'DELETE');
  await step('deleted', refresh);

  observed.bodies = bodies;
  observed.writes = writes;
  observed.errors = errors;
  await context.close();
  return plain(observed);
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.match(react.opened[0].open.join(), /evaluationTool yandex_metrika/);
  assert.doesNotMatch(react.closed[0].open.join(), /yandex_metrika/);
  assert.deepEqual(react.closedAfterReload[2], react.closed[2]);
  assert.match(react.anotherAfterReload[0].active.join(), /google_organic/);
  assert.match(react.guideAfterReload[0].open.join(), /exportReport/);
  assert.match(react.refreshed[0].text, /Загружено|загружен/i);
  assert.match(react.linkRsya[0].open.join(), /evaluationTool yandex_rsya/);
  assert.deepEqual(react.linkRsya[2], react.companyTool[2]);
  assert.match(react.failed[0].text, /Нет ответа\./);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G04Ab journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
