// G05Af behavior journey of «Цикл обучения» on the React reference and the Rust
// candidate against one isolated local API. The observed requests, bodies and
// values must be identical.
// - the forecast of an approved campaign: picked, refused, fixed;
// - a product's hypotheses: a wrong rate, typed text during a refresh, the lock;
// - the journal: an empty and a saved entry, a draft during a refresh;
// - the review of an ended period and the closed cycle.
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
  captured,
  locks,
  plannedProduct,
  reviewed,
} from './rust-g05-fixture.mjs';

const account = {
  email: `g05af-journey-${randomUUID()}@example.com`,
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
    else if (/\/(forecast|sidebar)/.test(path) && !/learning/.test(path))
      reads.push(path);
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const panel = page.locator('#forecast-details-decisions');
  const loop = page.locator('#learning-loop');
  const object = page.getByLabel('Объект анализа', { exact: true });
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
    await quiet();
  };
  const look = () =>
    loop.evaluate((node) => {
      const active = document.activeElement;
      return {
        text: node.innerText,
        open: [...node.querySelectorAll('details')].map((item) => item.open),
        buttons: [...node.querySelectorAll('button')].map((button) => [
          button.textContent,
          button.disabled,
        ]),
        values: [...node.querySelectorAll('input, select, textarea')].map(
          (field) => [
            field.ariaLabel ?? field.closest('label')?.innerText.split('\n')[0],
            field.value,
          ],
        ),
        focus: [active.tagName, active.ariaLabel, active.value ?? null],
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
  const button = (name) => loop.getByRole('button', { name, exact: true });
  const field = (name) => loop.getByLabel(name, { exact: true });

  // The company: a campaign forecast, refused and fixed.
  const campaign = `**/api${root}/forecast/campaign-locks*`;
  let saved = [];
  const picks = [];
  const refusal = {
    status: 409,
    json: { error: { code: 'conflict', message: 'План изменился.' } },
  };
  let refused = true;
  await page.route(campaign, async (route) => {
    if (route.request().method() === 'POST') {
      // Long enough for the browser to take the focus from the held button.
      await new Promise((resolve) => setTimeout(resolve, 300));
      if (refused) {
        refused = false;
        return route.fulfill(refusal);
      }
      saved = locks().slice(0, 1);
      return route.fulfill({ json: saved[0] });
    }
    const query = new URL(route.request().url()).searchParams;
    picks.push(query.get('campaign_id'));
    return route.fulfill({
      json: captured({
        ...(query.get('campaign_id')
          ? {}
          : { block: 'select_campaign', candidate: null }),
        locks: saved,
      }),
    });
  });
  await visit();
  observed.start = await look();
  const choice = loop.getByRole('combobox');
  await step('picked', () => choice.selectOption({ index: 1 }));
  await step('campaignRefused', () => loop.getByRole('button').click());
  await step('campaignFixed', () => loop.getByRole('button').click());
  observed.history = await page.locator('#history-panel').innerText();
  await step('unpicked', () => choice.selectOption({ index: 0 }));
  // The lock reads both views again at once, in no fixed order.
  observed.picks = picks.sort();
  await page.unroute(campaign);

  const learningPath = `/api${root}/forecast/products/${first}/learning`;
  const own = `**${learningPath}`;
  const withLockTime = (data) => {
    // Both projects make real writes, so their server-assigned timestamps can
    // fall in different seconds. Give the render comparison one lock time.
    for (const lock of data.locks) lock.locked_at = '2026-12-01T10:11:12Z';
    return data;
  };
  await page.route(
    (url) =>
      url.pathname === learningPath ||
      url.pathname.startsWith(`${learningPath}/`),
    async (route) => {
      const response = await route.fetch();
      return route.fulfill(
        response.ok()
          ? { response, json: withLockTime(await response.json()) }
          : { response },
      );
    },
  );

  // A product: its week and goal, then the hypotheses.
  await step('product', async () => {
    await object.selectOption({ label: 'Свадебное платье' });
    await page.locator('#summary').getByText('Свадебное платье').waitFor();
    await openPanel();
  });
  await plannedProduct(api, root, first);
  await visit();
  observed.planned = await look();
  const hypotheses = loop.locator('table input');
  await step('wrongRate', async () => {
    await hypotheses.nth(2).fill('250');
    await button('Зафиксировать прогноз до запуска').click();
  });
  await step('typed', async () => {
    await hypotheses.nth(0).fill('5 000');
    await hypotheses.nth(2).fill('2,5');
    await loop.locator('textarea').first().fill('Запустить поиск');
    await refresh();
  });
  await step('locked', () =>
    button('Зафиксировать прогноз до запуска').click(),
  );
  // The form closes with its first fixed forecast.
  await step('again', async () => {
    await loop.locator('details').first().locator(':scope > summary').click();
    await button('Зафиксировать прогноз до запуска').click();
  });

  // The journal of the fixed forecast.
  const cycle = loop.locator('details').nth(1);
  await cycle.locator(':scope > summary').click();
  await step('emptyEntry', () => button('Добавить запись').click());
  await step('entry', async () => {
    await field('Дата записи').fill('2026-12-08');
    await field('Клики').fill('295');
    await button('Добавить запись').click();
  });
  await step('draft', async () => {
    await field('Клики').fill('12');
    await refresh();
  });

  // The period has ended: the review, and the cycle closed.
  let closed = null;
  const finish = (data) => {
    reviewed({ kind: 'fix_link', link: 'ctr', stop_chance: null })(data);
    data.locks[0].closed = closed;
    return withLockTime(data);
  };
  await page.route(own, async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, json: finish(await response.json()) });
  });
  await page.route(own + '/*/close', async (route) => {
    const response = await route.fetch({
      url: route
        .request()
        .url()
        .replace(/\/learning\/.*/, '/learning'),
      method: 'GET',
      postData: '',
    });
    closed = {
      changed: route.request().postDataJSON().changed,
      closed_at: '2026-12-15T09:00:00Z',
    };
    await route.fulfill({ json: finish(await response.json()) });
  });
  await visit();
  observed.review = await look();
  await step('changed', async () => {
    await loop.locator('textarea').last().fill('Новый заголовок');
    await refresh();
  });
  await step('closed', () =>
    button('Закрыть цикл и сохранить в базу знаний').click(),
  );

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
  assert.match(react.campaignRefused[0].text, /План изменился/);
  assert.equal(react.campaignFixed[0].buttons.length, 0);
  assert.equal(react.typed[0].values[0][1], '5 000');
  assert.equal(react.typed[0].values[6][1], 'Запустить поиск');
  assert(react.locked[0].open.length > react.typed[0].open.length);
  assert.match(react.emptyEntry[0].text, /Зафиксирован 01\.12\.2026, 13:11:12/);
  assert(react.draft[0].values.some(([, value]) => value === '12'));
  assert(
    react.changed[0].values.some(([, value]) => value === 'Новый заголовок'),
  );
  assert.match(react.closed[0].text, /Новый заголовок/);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G05Af journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
