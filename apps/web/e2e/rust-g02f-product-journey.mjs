// G02f behavior journey of Gate 2 «Продукт/Услуга» on the React reference and
// the Rust candidate against one isolated local API. The observed requests,
// bodies, statuses and values must be identical. Everything is saved for real
// except the prepared proof of Metrika and the page read of the published site.
// - marks: held, refused and taken back; steps without an own mark and the link
//   to the block that proves them;
// - the route of each service; the VK event on blur, unchanged, refused, and a
//   field removed while focused;
// - the lead test: hint link, results, the proof of Metrika sent and renewed;
// - another product: its own data and remembered disclosures;
// - the published content of the product and its links to the source.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  comparison,
  leadMetrika,
  seedProducts,
  setProductPages,
  UNPORTED,
} from './rust-g02-fixture.mjs';

const account = {
  email: `g02f-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 2',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  const { first, second } = await seedProducts(api, root);
  /** Each side has its own ids. */
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(root, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id'),
    );
  /** The API reads no proof and `null` alike: React omits it, Rust does not. */
  const body = (request) => {
    const json = request.postDataJSON();
    return json?.outcome ? { metrika: null, ...json } : json;
  };
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const path = new URL(request.url()).pathname.replace('/api' + root, '');
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, body(request)]);
    // The product Yandex group reads the goals; it is ported in G02g.
    else if (path.endsWith('/metrika/goals')) return;
    else if (/readiness|sidebar/.test(path)) reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const traffic = `**/api${root}/products/${first}/traffic-readiness`;
  const service = (id) => `${traffic}/services/${id}`;
  const conflict = {
    status: 409,
    json: { error: { code: 'conflict', message: 'Данные изменены.' } },
  };
  const refuse = (url) =>
    page.route(url, (route) => route.fulfill(conflict), { times: 1 });
  /** The next request to `url`, held until the returned function runs. */
  const holdNext = async (url) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      url,
      async (route) => {
        await held;
        await route.continue();
      },
      { times: 1 },
    );
    return release;
  };
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  const text = (scope) => scope.innerText();
  const controls = (scope) =>
    scope.evaluate((node) =>
      [...node.querySelectorAll('button, input, select')].map((control) => [
        control.ariaLabel ||
          control.innerText ||
          control.closest('label')?.innerText,
        control.type === 'checkbox'
          ? control.checked
          : (control.getAttribute('aria-pressed') ?? control.value),
        control.disabled,
      ]),
    );
  const opened = () =>
    page.evaluate(
      (unported) =>
        [
          ...document.querySelectorAll(
            'main section:last-of-type details[open]',
          ),
        ]
          .filter((node) => !node.closest(unported))
          .map((node) => node.id || node.closest('li')?.id || node.innerText),
      UNPORTED,
    );
  const visit = async (hash = '') => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/traffic-readiness' + hash);
    await page.locator('#g2-product-landing').waitFor({ timeout: 60000 });
    await quiet();
  };
  const block = (id) => page.locator('#g2-' + id);
  const show = (id) =>
    block(id).locator(':scope > summary > span').first().click();
  const step = (id, name) => page.locator(`#product-step-${id}-${name}`);
  const mark = (id, name) =>
    step(id, name).locator('input[type=checkbox]').click();

  await visit();
  const [landing, lead, vk] = ['landing', 'lead', 'vk'].map((id) =>
    block('product-' + id),
  );
  await show('product-landing');
  await show('product-lead');
  await show('product-vk');
  observed.start = [
    await text(landing),
    await text(lead),
    await text(vk),
    await opened(),
    read(),
  ];

  // Marks.
  const mobile = step('product-landing', 'mobile');
  let release = await holdNext(service('product-landing') + '/steps/**');
  await mark('product-landing', 'mobile');
  await page.waitForTimeout(300);
  observed.markHeld = [await controls(landing), await controls(vk)];
  release();
  await quiet();
  observed.marked = [await text(landing), await controls(landing), read()];
  await refuse(service('product-landing') + '/steps/**');
  await mark('product-landing', 'mobile');
  await landing.getByRole('alert').waitFor();
  observed.markRefused = [await text(landing), await controls(mobile), read()];
  await mark('product-landing', 'mobile');
  await quiet();
  observed.unmarked = [await text(landing), await controls(mobile)];

  // A step that another block proves.
  const top = async (locator) => {
    // A smooth scroll: wait until it rests.
    const at = () =>
      locator.evaluate((node) => Math.round(node.getBoundingClientRect().top));
    for (let last; last !== (last = await at());)
      await page.waitForTimeout(300);
    return locator.evaluate((node) => [
      Math.round(node.getBoundingClientRect().top),
      node === document.activeElement,
      node.open,
    ]);
  };
  const evidence = step('product-landing', 'action').getByRole('button');
  await evidence.first().click();
  await page.waitForTimeout(1200);
  observed.proved = await top(lead);
  const openGuide = (scope) =>
    scope.locator('summary').filter({ hasText: 'Как сделать' }).click();
  await openGuide(step('product-landing', 'meta'));
  await openGuide(mobile);
  observed.guides = [
    await text(step('product-landing', 'meta')),
    await text(mobile),
  ];

  // The route.
  const route = step('product-landing', 'route').locator('select');
  await refuse(service('product-landing') + '/route');
  await route.selectOption('messenger');
  await landing.getByRole('alert').waitFor();
  observed.routeRefused = await route.inputValue();
  await route.selectOption('messenger');
  await quiet();
  observed.route = [await text(landing), await controls(landing)];
  await route.selectOption('website');
  await quiet();

  // «Событие VK».
  const event = step('product-vk', 'event').locator('input[type=text]');
  const before = bodies.length;
  await event.fill('  ');
  await event.blur();
  await quiet();
  observed.eventUnchanged = [await event.inputValue(), bodies.length - before];
  release = await holdNext(service('product-vk') + '/event');
  await event.fill(' purchase ');
  await event.blur();
  await page.waitForTimeout(300);
  observed.eventHeld = [await event.inputValue(), await event.isDisabled()];
  release();
  await quiet();
  observed.event = [await event.inputValue(), await text(vk)];
  await refuse(service('product-vk') + '/event');
  await event.fill('lead');
  await event.blur();
  await vk.getByRole('alert').waitFor();
  observed.eventRefused = [await event.inputValue(), await text(vk)];
  // The error of the event stays while a mark is saved.
  await mark('product-vk', 'event');
  await quiet();
  observed.errorKept = await vk.getByRole('alert').count();
  await button(step('product-vk', 'inherit'), 'ID не указан ↗').click();
  await page.waitForTimeout(1200);
  observed.pixel = await top(page.locator('#g2-company-vk-ads'));
  const outcome = (scope) =>
    scope.locator('section').filter({ hasText: 'Проверка результата' }).last();
  await outcome(vk).locator('summary').click();
  observed.vkGuide = await text(outcome(vk));
  await outcome(vk).locator('li a').nth(2).click();
  await page.waitForTimeout(1200);
  observed.vkLink = [
    new URL(page.url()).hash,
    await top(step('product-vk', 'install')),
  ];

  // The lead test counts only with the page of the product.
  await setProductPages(api, root, {
    [first]: 'https://atelier.example.com/wedding',
  });
  await visit();
  await lead
    .getByRole('link', { name: /^Открыть шаг|^Открыть/ })
    .last()
    .click();
  await page.waitForTimeout(1200);
  observed.hint = [new URL(page.url()).hash, await text(lead)];
  observed.incomplete = await controls(outcome(lead));
  await button(outcome(lead), 'Не работает').click();
  await quiet();
  observed.failed = await controls(outcome(lead));
  for (const name of ['open', 'action', 'receive', 'source', 'compare']) {
    await mark('product-lead', name);
    await quiet();
  }
  read();
  observed.complete = [await text(lead).then(undated), await controls(lead)];
  await button(outcome(lead), 'Работает').click();
  await quiet();
  observed.passed = [
    await text(lead).then(undated),
    await text(landing),
    read(),
  ];

  // The proof of Metrika belongs to its binding.
  let metrika = leadMetrika();
  await page.route(traffic, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    json.yandex.lead_metrika = metrika;
    json.yandex.counter_id = '104200300';
    await route.fulfill({ response, json });
  });
  const answers = [];
  await page.route(service('product-lead') + '/outcome', async (route) => {
    const { metrika: seen } = body(route.request());
    answers.push(seen);
    const json = await api(`${root}/products/${first}/traffic-readiness`);
    json.yandex.lead_metrika = seen ?? leadMetrika({ binding: 'b2' });
    await route.fulfill({ json });
  });
  await visit();
  const proof = lead.locator('fieldset');
  observed.proof = [await text(proof), await controls(outcome(lead))];
  await proof.locator('input').nth(1).click();
  observed.seen = await controls(proof);
  await button(outcome(lead), 'Не работает').click();
  await quiet();
  observed.renewed = await controls(proof);
  await proof.locator('input').nth(0).click();
  await button(outcome(lead), 'Работает').click();
  await quiet();
  await page.waitForTimeout(200);
  observed.proved2 = [await controls(proof), answers];
  metrika = null;

  // Another product: its own data, its own remembered disclosures.
  observed.remembered = await opened();
  read();
  const selection = await api(root + '/product-selection');
  await api(root + '/product-selection', 'PUT', {
    category_id: selection.category_id,
    product_id: second,
    uncategorized: false,
  });
  await visit();
  observed.second = [await opened(), await controls(landing), read()];
  await show('product-vk');
  const count = bodies.length;
  await step('product-vk', 'event').locator('input[type=text]').fill('half');
  await page
    .getByRole('link', { name: 'Паспорт проекта' })
    .first()
    .dispatchEvent('click');
  await page.waitForURL(/passport/);
  await quiet();
  observed.left = bodies.length - count;

  // The published content of the product.
  const CONTENT = `**/api${root}/traffic-readiness/page-content/${second}`;
  let shown = comparison(false);
  await page.route(CONTENT, (route) =>
    route.request().method() === 'GET'
      ? route.fulfill({ json: shown })
      : route.fallback(),
  );
  await visit();
  const content = page.locator('#g2-product-content-comparison');
  await content.locator('summary').first().click();
  await content.getByText('GURU: Каталог', { exact: true }).waitFor();
  observed.content = [await text(content), await controls(content)];
  shown = comparison(true);
  await page.route(CONTENT + '/**', (route) => route.fulfill({ json: shown }), {
    times: 1,
  });
  await page.route(CONTENT, (route) => route.fulfill({ json: shown }), {
    times: 1,
  });
  await button(content, 'Проверить сайт').click();
  await quiet();
  observed.checked = [await text(content), await controls(content)];
  await content.locator('li button').first().click();
  await page.waitForURL(/gates\/analytics/);
  await quiet();
  observed.source = new URL(page.url()).pathname;

  // A link to a step of the product.
  await visit('#product-step-product-lead-receive');
  await page.waitForTimeout(1500);
  observed.address = [
    await lead.evaluate((node) => node.open),
    (await top(step('product-lead', 'receive')))[1],
  ];

  observed.bodies = bodies;
  observed.writes = writes;
  observed.errors = errors;
  await context.close();
  return plain(observed);
}

/** Both sides save at their own second. */
function undated(text) {
  return text.replace(/\d{2}\.\d{2}\.\d{4}, \d{2}:\d{2}:\d{2}/g, ':at');
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.deepEqual(react.eventUnchanged, ['', 0]);
  assert.deepEqual(react.eventHeld, ['', true]);
  assert.equal(react.errorKept, 1);
  assert.equal(react.left, 0);
  assert.equal(react.address[0], true);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G02f journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
