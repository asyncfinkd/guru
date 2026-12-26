// G05Ad behavior journey of «Прогноз Aladdin» and «Рекомендации Aladdin» on the
// React reference and the Rust candidate against one isolated local API. The
// observed requests, bodies and values must be identical.
// - the reset of the confirmations: saved, held, refused; what is read after it;
// - a recommended action: accepted, refused, linked to a recorded change;
// - open disclosures, a chosen change and the focus during a refresh;
// - a product with its own confirmations, and the failed read of the block.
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
  accepted,
  fullChoice,
  fullPlan,
  withPlan,
  withPriority,
} from './rust-g05-fixture.mjs';

const account = {
  email: `g05ad-journey-${randomUUID()}@example.com`,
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
    // The learning loop and «Подтверждённый бизнес» are read by blocks to come.
    else if (
      /\/(forecast|evaluation|sidebar)/.test(path) &&
      !/learning|evaluation\/business/.test(path)
    )
      reads.push(path);
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const panel = page.locator('#forecast-details-inputs');
  const evidence = page.locator('#forecast-evidence');
  const recommendations = page.locator('#command-recommendations');
  const reset = recommendations.getByRole('button').first();
  const openPanel = async () => {
    await page.locator('#command-goal').waitFor({ state: 'attached' });
    if (!(await panel.evaluate((node) => node.open)))
      await panel.locator(':scope > summary').click();
  };
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/forecasting');
    await page
      .locator('#command-goal')
      .waitFor({ state: 'attached', timeout: 60000 });
    await page.addStyleTag({ content: `${UNPORTED} { display: none; }` });
    await openPanel();
    await quiet();
  };
  const look = () =>
    page.evaluate(() => {
      const blocks = [
        ...document.querySelectorAll(
          '#forecast-evidence, #command-recommendations',
        ),
      ];
      const all = (selector) =>
        blocks.flatMap((block) => [...block.querySelectorAll(selector)]);
      const active = document.activeElement;
      return {
        text: blocks.map((block) => block.innerText),
        links: all('a').map((node) => [
          node.textContent,
          node.getAttribute('href'),
        ]),
        open: all('details').map((node) => node.open),
        buttons: all('button').map((node) => [node.textContent, node.disabled]),
        values: all('select').map((node) => [
          [...node.options].map((option) => option.text),
          node.selectedOptions[0]?.text,
        ]),
        focus: active.innerText.trim().slice(0, 40) + ' ' + active.tagName,
      };
    });
  const step = async (name, action) => {
    read();
    await action();
    await quiet();
    observed[name] = [await look(), read()];
  };
  const posts = '**/aladdin/*';
  const refuse = async (control) => {
    let release;
    const pending = new Promise((resolve) => (release = resolve));
    await page.route(
      posts,
      async (route) => {
        await pending;
        await route.fulfill({
          status: 422,
          json: { error: { code: 'validation', message: 'Уже изменилось.' } },
        });
      },
      { times: 1 },
    );
    const button = await control.elementHandle();
    try {
      await control.click();
      // Let Chromium apply the disabled button's native focus transition before
      // the write returns. An immediate response can straddle a render frame.
      await page.waitForFunction(
        (node) => node.disabled && document.activeElement === document.body,
        button,
      );
    } finally {
      release();
      await button.dispose();
    }
  };

  await visit();
  observed.start = await look();
  await step('reset', () => reset.click());
  await step('resetRefused', () => refuse(reset));
  let release;
  const held = new Promise((resolve) => (release = resolve));
  await page.route(
    posts,
    async (route) => {
      await held;
      await route.continue();
    },
    { times: 1 },
  );
  await reset.click();
  await page.waitForTimeout(300);
  observed.held = await look();
  await step('released', async () => release());

  // A product confirms on its own.
  const object = page.getByLabel('Объект анализа', { exact: true });
  await step('product', async () => {
    await object.selectOption({ label: 'Свадебное платье' });
    await page.locator('#summary').getByText('Свадебное платье').waitFor();
    await openPanel();
    await recommendations.waitFor();
  });
  await step('productReset', () => reset.click());
  await object.selectOption({ label: 'Компания' });
  await quiet();

  // A plan with a recommended action; the answers follow `state`.
  const plan = fullPlan('leads');
  const state = { accepted: false, history: accepted(), plan };
  const answer = (data) => {
    withPriority(state.plan, 'review_page_price', fullChoice())(data);
    Object.assign(data.forecast.priority, {
      accepted: state.accepted,
      can_confirm: !state.accepted,
      history: state.history,
      id: 'action-now',
    });
    return data;
  };
  let last;
  await page.route(`**/api${root}/forecast/company`, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    withPlan(state.plan)(json);
    await route.fulfill({ response, json });
  });
  await page.route(`**/api${root}/forecast/company/aladdin`, async (route) => {
    const response = await route.fetch();
    last = answer(await response.json());
    await route.fulfill({ response, json: last });
  });
  const confirmed = () =>
    page.route(
      posts,
      (route) => route.fulfill({ json: answer(structuredClone(last)) }),
      { times: 1 },
    );
  await visit();
  for (const summary of await evidence.locator('details > summary').all())
    await summary.click();
  observed.plan = await look();

  // A refresh keeps the disclosures, the choice and the focus. One with another
  // fact first removes the recommendation, so its part starts anew.
  const change = evidence.getByRole('combobox');
  await change.selectOption({ index: 2 });
  await change.focus();
  const refresh = async () => {
    await page.clock.fastForward(60000);
    await page.evaluate(() => {
      window.dispatchEvent(new Event('focus'));
      window.dispatchEvent(new Event('visibilitychange'));
      document.dispatchEvent(new Event('visibilitychange'));
    });
  };
  await step('refreshed', refresh);
  await step('otherFact', async () => {
    state.plan = {
      ...plan,
      estimate: { ...plan.estimate, actual: '5', remaining: '5' },
    };
    await refresh();
  });
  const accept = evidence.locator('div > button').first();
  await step('acceptRefused', () => refuse(accept));
  await confirmed();
  await step('accept', async () => {
    state.accepted = true;
    await accept.click();
  });
  const submit = evidence.locator('form button');
  await confirmed();
  await step('linked', async () => {
    const [row] = state.history.filter(
      (row) => row.available_iterations.length,
    );
    state.history = state.history.map((other) =>
      other === row
        ? {
            ...row,
            available_iterations: [],
            iteration: row.available_iterations[1],
          }
        : other,
    );
    // The accepted recommendation shows its journal closed again.
    const closed = evidence.locator('details:not([open]) > summary');
    while (await closed.count()) await closed.first().click();
    await change.selectOption({ index: 2 });
    await submit.click();
  });

  // The recommendation of another fact leaves; its failed read replaces both.
  await page.route(`**/api${root}/forecast/company/aladdin`, (route) =>
    route.fulfill({
      status: 500,
      json: { error: { code: 'internal', message: 'Нет ответа.' } },
    }),
  );
  await visit();
  await page
    .locator('#forecast-plan')
    .getByRole('alert')
    .waitFor({ timeout: 30000 });
  observed.failed = await page
    .locator('#forecast-plan [role=alert]')
    .innerText();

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
  assert.match(react.resetRefused[0].text[1], /Уже изменилось/);
  assert.match(react.resetRefused[0].focus, / BODY$/);
  assert(react.held.buttons.some(([, disabled]) => disabled));
  assert(react.refreshed[0].open.every(Boolean));
  assert.match(react.refreshed[0].values[0][1], /вариант 2/);
  assert.match(react.refreshed[0].focus, /SELECT/);
  assert.match(react.otherFact[0].focus, /BODY/);
  assert.match(react.acceptRefused[0].text[0], /Уже изменилось/);
  assert.match(react.acceptRefused[0].focus, / BODY$/);
  assert.equal(react.accept[0].values.length, 1);
  assert.equal(react.linked[0].values.length, 0);
  assert.equal(react.failed, 'Нет ответа.');
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G05Ad journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
