// G05Ab behavior journey of the Gate 5 page on the React reference and the Rust
// candidate against one isolated local API. The observed requests, bodies and
// values must be identical.
// - «Объект анализа»: its products, the remembered object, the shared selection
//   (also refused), the remembered disclosures of each object;
// - the overview card: a refresh keeps its button and the focus, a refused one
//   shows its error, the next one brings the card back;
// - the links of the company and of a product, which select the product first;
// - a route fragment, the navigator's step of a product and a deleted product.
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
import {
  UNPORTED,
  current,
  evidence,
  locks,
  withPlan,
  withPriority,
} from './rust-g05-fixture.mjs';

const account = {
  email: `g05ab-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 5',
};
const browser = await chromium.launch();
const LABEL = 'Объект анализа';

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
    const path = new URL(request.url()).pathname.replace('/api' + root, '');
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, request.postDataJSON()]);
    // The learning loop and the market are read by blocks to come.
    else if (/\/forecast\/(?!.*learning)/.test(path)) reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const page5 = '/gates/forecasting';
  const main = page.locator('main');
  const summary = page.locator('#summary');
  const object = page.getByLabel(LABEL, { exact: true });
  const DECISIONS = '#forecast-details-decisions';
  const visit = async (hash = '') => {
    await page.goto('about:blank');
    await page.goto(origin + root + page5 + hash);
    await object.waitFor({ timeout: 60000 });
    await summary.waitFor();
    // React's blocks which the candidate does not have yet.
    await page.addStyleTag({ content: `${UNPORTED} { display: none; }` });
    await quiet();
  };
  const look = async () => ({
    text: await main.innerText(),
    object: await object.evaluate((node) => [
      node.selectedOptions[0].text,
      node.disabled,
    ]),
    open: await main
      .locator('section > details[open]')
      .evaluateAll((nodes) => nodes.map((node) => node.id)),
    links: await main
      .locator('a')
      .evaluateAll(
        (nodes, unported) =>
          nodes
            .filter((node) => !node.closest(unported))
            .map((node) => [
              node.innerText || node.textContent,
              node.getAttribute('href'),
              node.target,
            ]),
        UNPORTED,
      ),
    controls: await main
      .locator('#summary button, #history-panel button, #sources-panel button')
      .evaluateAll((nodes) => nodes.map((node) => node.innerText)),
  });
  const choose = async (label) => {
    await object.selectOption({ label });
    await quiet();
  };
  const refocus = async () => {
    await quiet();
    await page.clock.fastForward(60000);
    await page.evaluate(() => {
      window.dispatchEvent(new Event('focus'));
      window.dispatchEvent(new Event('visibilitychange'));
      document.dispatchEvent(new Event('visibilitychange'));
    });
    await quiet();
  };
  const place = () => {
    const url = new URL(page.url());
    return [url.pathname, url.hash];
  };

  // «Объект анализа».
  await visit();
  observed.start = [await look(), read()];
  observed.options = await object.evaluate((node) =>
    [...node.children].map((child) =>
      child.matches('optgroup')
        ? [child.label, [...child.children].map((option) => option.text)]
        : child.text,
    ),
  );
  await page.locator(DECISIONS + ' > summary').click();
  await quiet();
  observed.companyOpen = await look();
  await choose('Вечернее платье');
  observed.product = [await look(), read()];
  await page.locator('#forecast-details-inputs > summary').click();
  await quiet();
  await visit();
  observed.remembered = await look();
  await page.route(
    `**/api${root}/product-selection`,
    (route) =>
      route.request().method() === 'GET'
        ? route.fallback()
        : route.fulfill({
            status: 409,
            json: { error: { code: 'conflict', message: 'Данные изменены.' } },
          }),
    { times: 1 },
  );
  await choose('Подгонка по фигуре');
  observed.selectionRefused = await look();
  const count = bodies.length;
  await choose('Компания');
  observed.company = [await look(), bodies.length - count];

  // The card: a refresh keeps its controls, an error replaces the card.
  const plan = current({ gap: '3', projected: '7', bottleneck: 'pace' });
  let actual = '4';
  const patched = (path, change) =>
    page.route(`**/api${root}/forecast${path}`, async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      change(json);
      await route.fulfill({ response, json });
    });
  const shown = () => ({ ...plan, estimate: { ...plan.estimate, actual } });
  await patched(`/products/${first}`, (json) => withPlan(shown())(json));
  await patched(`/products/${first}/aladdin`, (json) =>
    withPriority(shown(), 'review_page_price', {
      decisive: 0,
      evidence: [evidence('price_mismatch', 'published_page', 'price')],
    })(json),
  );
  await page.route(`**/api${root}/forecast/campaign-locks*`, (route) =>
    route.fulfill({
      json: {
        block: 'select_plan',
        campaigns: [],
        candidate: null,
        locks: locks(),
      },
    }),
  );
  await choose('Свадебное платье');
  observed.plan = await look();
  const action = summary.getByRole('button');
  await action.focus();
  await action.evaluate((node) => {
    window.g05Action = node;
  });
  read();
  const same = () =>
    action.evaluate((node) => [
      node === window.g05Action,
      node === document.activeElement,
    ]);
  await refocus();
  observed.refreshed = [await look(), await same(), read()];
  // A changed fact: the recommendation of the old one goes until its own
  // refresh, so the action is a link for a moment and then a new button.
  actual = '5';
  await refocus();
  observed.changed = [await look(), await same(), read()];
  let refused = true;
  await page.route(`**/api${root}/forecast/products/${first}`, (route) =>
    refused
      ? route.fulfill({
          status: 403,
          json: { error: { code: 'forbidden', message: 'Нет доступа.' } },
        })
      : route.fallback(),
  );
  await refocus();
  // After the three retries.
  await main.getByRole('alert').waitFor({ timeout: 30000 });
  await quiet();
  observed.refused = await look();
  refused = false;
  await refocus();
  await summary.waitFor();
  await quiet();
  observed.recovered = await look();

  // Links: a product's block selects the product first.
  await action.click();
  await page.waitForURL(/gates\/analytics/);
  await quiet();
  observed.source = [place(), await api(root + '/product-selection')];
  await page.goBack();
  await summary.waitFor();
  await quiet();
  observed.back = [place(), await object.evaluate((node) => node.value)];
  await choose('Компания');
  await summary.getByRole('link').click();
  await page.waitForURL(/gates\/starting-point/);
  await quiet();
  observed.companySource = place();

  // A fragment opens the block that holds it.
  await visit('#sources-panel');
  await page.locator(`${DECISIONS}[open] #sources-panel`).waitFor();
  await page.waitForTimeout(1200);
  observed.fragment = [
    await look(),
    await page
      .locator('#sources-panel')
      .evaluate((node) => node.getBoundingClientRect().top < innerHeight),
  ];

  // The navigator's step of a product, from another gate and on this page.
  observed.navigator = [];
  const id = root.split('/').pop();
  const navigate = async (product, start) => {
    await page.evaluate(
      ([id, product]) =>
        localStorage.setItem(
          `guru.navigator.v1:${id}`,
          JSON.stringify({
            view: 'product',
            form: { direction: null, goal: null, level: null, productId: null },
            active: null,
            viewed: {},
            quick: { [`product:${product}`]: 'forecasting:forecast' },
            quickProductId: product,
          }),
        ),
      [id, product],
    );
    await page.goto('about:blank');
    await page.goto(origin + root + start);
    await page.locator('aside button.text-sm.font-semibold').click();
    await page.waitForURL('**' + page5 + '*');
    await page.waitForFunction(
      () => document.activeElement?.closest('#summary') != null,
    );
    await quiet();
    observed.navigator.push([
      place(),
      await object.evaluate((node) => node.selectedOptions[0].text),
      await summary.innerText(),
    ]);
  };
  await navigate(second, '/gates/reports');
  await navigate(first, page5);
  // It is not remembered: the page keeps the object chosen on it.
  await visit();
  observed.afterNavigator = (await look()).object;

  // A deleted product: the company again.
  await choose('Вечернее платье');
  await api(`${root}/products/${second}`, 'DELETE');
  await visit();
  observed.deleted = await look();

  // A failed catalog. React reads it again whenever its section mounts and never
  // leaves the loading state; the candidate shows the error and the company.
  if (origin === origins.rust) {
    let failed = 0;
    await page.route(`**/api${root}/catalog`, (route) => {
      failed += 1;
      return route.fulfill({
        status: 500,
        json: { error: { code: 'internal', message: 'Внутренняя ошибка.' } },
      });
    });
    await page.goto('about:blank');
    await page.goto(origin + root + page5);
    await main.getByRole('alert').waitFor({ timeout: 60000 });
    await summary.waitFor();
    await page.waitForTimeout(3000);
    assert.equal(
      await main.getByRole('alert').innerText(),
      'Внутренняя ошибка.',
    );
    assert.equal(await object.isDisabled(), true);
    assert.equal(failed, 4, 'the first read and its three retries');
  }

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
  assert.deepEqual(react.start[0].object, ['Компания', false]);
  assert.deepEqual(react.remembered.object, ['Вечернее платье', false]);
  assert.deepEqual(react.remembered.open, ['forecast-details-inputs']);
  assert.equal(react.company[1], 0);
  assert.deepEqual(react.refreshed[1], [true, true]);
  assert.match(react.refused.text, /Нет доступа/);
  assert.doesNotMatch(react.recovered.text, /Нет доступа/);
  assert.equal(react.source[1].product_id, ':first');
  assert.equal(react.fragment[1], true);
  assert.deepEqual(
    react.navigator.map((step) => step[1]),
    ['Вечернее платье', 'Свадебное платье'],
  );
  assert.equal(react.deleted.object[0], 'Компания');
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G05Ab journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
