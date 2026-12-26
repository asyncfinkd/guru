// G05Ae behavior journey of «Маркетинговая воронка 5A» on the React reference and
// the Rust candidate against one isolated local API. The observed requests,
// bodies and values must be identical.
// - the stages of an empty company and of one with a period;
// - a recommendation: refused, held, confirmed, and the focus after a refresh;
// - the Ecommerce visits of a product by traffic, their failure and the link to
//   the confirmation of its items.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import {
  installClock,
  openGate0,
  origins,
  register,
} from './rust-g00-gate0-page.mjs';
import { ecommerceItems, seedProducts } from './rust-g02-fixture.mjs';
import {
  UNPORTED,
  measuredPlan,
  visits,
  withPlan,
} from './rust-g05-fixture.mjs';

const account = {
  email: `g05ae-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 5',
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
    // The learning loop is read by a block to come.
    else if (
      /\/(forecast|ecommerce|lifecycle|sidebar)/.test(path) &&
      !/learning/.test(path)
    )
      reads.push(path);
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const panel = page.locator('#forecast-details-funnel');
  const openPanel = async () => {
    await panel.waitFor();
    if (!(await panel.evaluate((node) => node.open)))
      await panel.locator(':scope > summary').click();
  };
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/forecasting');
    await page.locator('#summary').waitFor({ timeout: 60000 });
    await page.addStyleTag({ content: `${UNPORTED} { display: none; }` });
    await openPanel();
    await page.locator('#stage-advocate').waitFor();
    await quiet();
  };
  const look = () =>
    panel.evaluate((node) => {
      const active = document.activeElement;
      return {
        text: node.innerText,
        links: [...node.querySelectorAll('a')].map((link) => [
          link.textContent,
          link.getAttribute('href'),
        ]),
        buttons: [...node.querySelectorAll('button')].map((button) => [
          button.textContent,
          button.ariaPressed,
          button.disabled,
        ]),
        values: [...node.querySelectorAll('select')].map(
          (select) => select.selectedOptions[0]?.text,
        ),
        focus: active.innerText.trim().slice(0, 40) + ' ' + active.tagName,
      };
    });
  const step = async (name, action) => {
    read();
    await action();
    await quiet();
    observed[name] = [await look(), read()];
  };
  const refresh = async () => {
    await page.clock.fastForward(60000);
    await page.evaluate(() => {
      window.dispatchEvent(new Event('focus'));
      window.dispatchEvent(new Event('visibilitychange'));
      document.dispatchEvent(new Event('visibilitychange'));
    });
  };
  const confirms = '**/aladdin/confirm';
  const enabled = panel.locator('li button:enabled');

  await visit();
  observed.start = await look();

  // A change of the period makes the recommendations of the first weeks.
  await api(root + '/forecast/company/period', 'PUT', {
    key: 'change',
    value: '2026-12-01',
  });
  await api(root + '/forecast/company/period', 'PUT', {
    key: 'duration',
    value: '14',
  });
  await visit();
  observed.planned = await look();

  // Whatever the server lets confirm; all others through patched answers.
  let state = [];
  const patch = (data) => {
    for (const item of data.recommendations)
      Object.assign(item, {
        can_confirm: !state.includes(item.id),
        confirmed: state.includes(item.id),
      });
    return data;
  };
  let last;
  await page.route(`**/api${root}/forecast/company/aladdin`, async (route) => {
    const response = await route.fetch();
    last = patch(await response.json());
    await route.fulfill({ response, json: last });
  });
  await visit();
  observed.offered = await look();
  await page.route(
    confirms,
    (route) =>
      route.fulfill({
        status: 422,
        json: { error: { code: 'validation', message: 'Уже изменилось.' } },
      }),
    { times: 1 },
  );
  await step('refused', () => enabled.first().click());
  let release;
  const held = new Promise((resolve) => (release = resolve));
  await page.route(
    confirms,
    async (route) => {
      await held;
      state = [route.request().postDataJSON().id];
      await route.fulfill({ json: patch(structuredClone(last)) });
    },
    { times: 1 },
  );
  await enabled.first().click();
  await page.waitForTimeout(300);
  observed.held = await look();
  await step('confirmed', async () => release());
  await enabled.first().focus();
  await step('refreshed', refresh);

  // A product with confirmed Ecommerce items: the traffic is a new read.
  const product = `**/api${root}/products/${first}/metrika`;
  const queries = [];
  await page.route(product + '/ecommerce-item', (route) =>
    route.request().method() === 'GET'
      ? route.fulfill({
          json: ecommerceItems({ counter_id: visits().counter_id }),
        })
      : route.fallback(),
  );
  await page.route(product + '/ecommerce-visits*', (route) => {
    const query = new URL(route.request().url()).searchParams;
    queries.push(Object.fromEntries([...query].sort()));
    if (query.get('traffic') === 'network')
      return route.fulfill({
        status: 502,
        json: { error: { code: 'upstream', message: 'Метрика не ответила.' } },
      });
    return route.fulfill({
      json: visits({
        detail_visits: query.get('traffic') === 'all' ? 900 : 70,
      }),
    });
  });
  await page.route(
    `**/api${root}/forecast/products/${first}`,
    async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      withPlan(measuredPlan())(json);
      await route.fulfill({ response, json });
    },
  );
  const object = page.getByLabel('Объект анализа', { exact: true });
  await step('product', async () => {
    await object.selectOption({ label: 'Свадебное платье' });
    await page.locator('#summary').getByText('Свадебное платье').waitFor();
    await openPanel();
    await page.locator('#stage-advocate').waitFor();
  });
  const traffic = panel.getByRole('combobox');
  await traffic.focus();
  await step('organic', () => traffic.selectOption('organic'));
  await step('network', () => traffic.selectOption('network'));
  await step('all', () => traffic.selectOption('all'));
  await step('productRefreshed', refresh);
  observed.queries = queries;

  // The confirmation of the items is on Gate 2 with the product selected.
  await panel
    .getByRole('link', { name: /Сверить ID/ })
    .first()
    .click();
  await page.waitForURL(/gates\/traffic-readiness/);
  await quiet();
  observed.binding = [
    new URL(page.url()).pathname,
    new URL(page.url()).hash,
    await page
      .locator('#g2-product-yandex-metrika-conversion')
      .evaluate((node) => node.checkVisibility()),
  ];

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
  assert.match(react.refused[0].text, /Уже изменилось/);
  assert(react.confirmed[0].buttons.some(([, pressed]) => pressed === 'true'));
  assert.match(react.refreshed[0].focus, /BUTTON/);
  assert.match(react.product[0].text, /900/);
  assert.match(react.network[0].text, /Метрика не ответила/);
  assert.equal(react.binding[2], true);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G05Ae journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
