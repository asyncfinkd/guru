// G05Ac behavior journey of «Цель и период» and «Исходные показатели» on the
// React reference and the Rust candidate against one isolated local API. The
// observed requests, bodies and values must be identical.
// - the period: a date saved on blur, the durations, own days, the same value
//   again, a refused and a held save, what is read again after each;
// - a field with typed text and the focus during a refresh;
// - an approved plan chosen, refused; the links and the metric of the goal;
// - a product with its own period, which the company's forecast follows.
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
import { UNPORTED, planContext } from './rust-g05-fixture.mjs';

const account = {
  email: `g05ac-journey-${randomUUID()}@example.com`,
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
    else if (/\/(forecast|market|sidebar)/.test(path) && !/learning/.test(path))
      reads.push(path);
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const goal = page.locator('#command-goal');
  const inputs = page.locator('#command-inputs');
  const panel = page.locator('#forecast-details-inputs');
  const object = page.getByLabel('Объект анализа', { exact: true });
  const date = goal.locator('input[type=date]');
  const days = goal.locator('input[max="550"]');
  const length = (name) => goal.getByRole('button', { name, exact: true });
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/forecasting');
    await goal.waitFor({ state: 'attached', timeout: 60000 });
    await page.addStyleTag({ content: `${UNPORTED} { display: none; }` });
    if (!(await panel.evaluate((node) => node.open)))
      await panel.locator(':scope > summary').click();
    await quiet();
  };
  const look = async () => ({
    text: [await panel.innerText(), await page.locator('#summary').innerText()],
    controls: await panel
      .locator('#command-goal, #command-inputs')
      .evaluateAll((nodes) =>
        nodes.flatMap((node) =>
          [...node.querySelectorAll('button, input, select')].map((control) => [
            control.ariaLabel || control.id || control.innerText,
            control.getAttribute('aria-pressed') ?? control.value,
            control.disabled,
            control.readOnly ?? null,
          ]),
        ),
      ),
    links: await panel
      .locator('a')
      .evaluateAll(
        (nodes, unported) =>
          nodes
            .filter((node) => !node.closest(unported))
            .map((node) => [node.innerText, node.getAttribute('href')]),
        UNPORTED,
      ),
    focus: await page.evaluate(
      () => document.activeElement.ariaLabel || document.activeElement.tagName,
    ),
  });
  const step = async (name, action) => {
    read();
    await action();
    await quiet();
    observed[name] = [await look(), read()];
  };
  const period = '**/forecast/**/period';
  const refuse = () =>
    page.route(
      period,
      (route) =>
        route.fulfill({
          status: 422,
          json: { error: { code: 'validation', message: 'Проверьте дату.' } },
        }),
      { times: 1 },
    );
  const leave = () => page.evaluate(() => document.activeElement.blur());

  await visit();
  observed.start = await look();
  await step('sameDate', async () => {
    await date.focus();
    await leave();
  });
  await step('date', async () => {
    await date.fill('2026-12-01');
    await leave();
  });
  await step('week', () => length('7 дн.').click());
  await step('own', () => length('Своя').click());
  await step('days', async () => {
    await days.fill('10');
    await leave();
  });
  await refuse();
  await step('refused', async () => {
    await days.fill('900');
    await leave();
  });
  await step('fortnight', () => length('14 дн.').click());

  // Held: every control waits; the answer is shown at once.
  let release;
  const held = new Promise((resolve) => (release = resolve));
  await page.route(
    period,
    async (route) => {
      await held;
      await route.continue();
    },
    { times: 1 },
  );
  await length('28 дн.').click();
  await page.waitForTimeout(300);
  observed.held = await look();
  await step('released', async () => release());

  // A refresh leaves the typed date and the focus.
  await step('typed', async () => {
    await length('Своя').click();
    await quiet();
    await days.fill('21');
    await page.clock.fastForward(60000);
    await page.evaluate(() => {
      window.dispatchEvent(new Event('focus'));
      window.dispatchEvent(new Event('visibilitychange'));
      document.dispatchEvent(new Event('visibilitychange'));
    });
  });
  await step('left', leave);

  // A product: the company's forecast sums the products' budgets.
  await step('product', async () => {
    await object.selectOption({ label: 'Свадебное платье' });
    await goal.waitFor({ state: 'attached' });
    if (!(await panel.evaluate((node) => node.open)))
      await panel.locator(':scope > summary').click();
  });
  await step('productDate', async () => {
    await date.fill('2026-12-01');
    await leave();
  });
  await step('productWeek', () => length('7 дн.').click());
  await step('companyAgain', () => object.selectOption({ label: 'Компания' }));

  // An approved plan: chosen and refused.
  await page.route(`**/api${root}/forecast/company`, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    planContext(json);
    await route.fulfill({ response, json });
  });
  await visit();
  observed.plan = await look();
  const plans = goal.locator('section select');
  observed.plans = await plans.evaluate((node) =>
    [...node.options].map((option) => option.text),
  );
  await refuse();
  await step('planRefused', () => plans.selectOption({ index: 2 }));
  await page.unroute(`**/api${root}/forecast/company`);

  // The metric of the company's goal is chosen in Gate 0.
  await visit();
  await goal.getByRole('link').last().click();
  await page.waitForURL(/gates\/starting-point/);
  await page.waitForFunction(
    () => document.activeElement?.dataset.field === 'metric',
    null,
    { timeout: 30000 },
  );
  await quiet();
  observed.metric = [
    new URL(page.url()).pathname,
    new URL(page.url()).hash,
    await page.evaluate(() => document.activeElement.dataset.field),
  ];
  assert.equal(await inputs.count(), 0);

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
  assert.equal(react.bodies[0][2].key, 'change');
  assert.match(react.refused[0].text[0], /Проверьте дату/);
  assert(react.held.controls.some(([, , disabled]) => disabled));
  assert.equal(react.typed[0].focus, 'Количество дней');
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G05Ac journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
