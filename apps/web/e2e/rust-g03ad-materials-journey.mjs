// G03Ad behavior journey of «Версии утверждённого креатива» on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical. Everything is saved
// for real; the goal and the segments of the recommendation are answered here.
// - without an approved creative nothing can be prepared;
// - a new version: the browser's own checks, formats that rewrite untouched
//   texts and keep changed ones, the stage by hand and by recommendation, the
//   instructions; refused, held and saved;
// - an event of the calendar: its texts and day, taken back, bound;
// - a saved version changed, in conflict, and with another creative;
// - the product's own versions.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import {
  control,
  creative,
  knownContext,
  routeMedia,
  seedMessage,
} from './rust-g03-fixture.mjs';

const account = {
  email: `g03ad-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка материалов',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await routeMedia(page);
  const { first, second } = await seedProducts(api, root);
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(root, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id')
        // The revision is the moment of this side's own save.
        .replaceAll(/"revision":"[^"]*"/g, '"revision":":time"'),
    );
  /** React leaves out what the Rust client sends as `null`. */
  const known = (value) =>
    value && typeof value === 'object' && !Array.isArray(value)
      ? Object.fromEntries(
          Object.entries(value)
            .filter(([, item]) => item !== null)
            .map(([key, item]) => [key, known(item)])
            .sort(([a], [b]) => (a < b ? -1 : 1)),
        )
      : value;
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, known(request.postDataJSON())]);
    // The others are read by blocks that the Leptos page does not have yet.
    else if (/plan\?|materials|sidebar/.test(path)) reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const MATERIALS = `**/api${root}/implementation/plan/materials`;
  const holdNext = async () => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      MATERIALS,
      async (route) => {
        if (route.request().method() === 'GET') return route.fallback();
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
      [...node.querySelectorAll('button, input, select, textarea')].map(
        (control) => [
          control.matches('select')
            ? [...control.options].map((option) => [
                option.text,
                option.disabled,
              ])
            : control.innerText,
          control.matches('select')
            ? control.selectedOptions[0]?.text
            : control.value,
          control.disabled,
        ],
      ),
    );
  const company = page.locator('#g4-company-materials');
  const product = page.locator('#g4-product-materials');
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/implementation');
    for (const scope of ['company', 'product']) {
      const plan = page.locator(`#g4-${scope}-plan`);
      await plan.locator('[data-plan-direction]').first().waitFor({
        state: 'attached',
        timeout: 60000,
      });
      if (!(await plan.evaluate((node) => node.open)))
        await plan.locator(':scope > summary').click();
      await page.locator(`#g4-${scope}-materials`).waitFor();
    }
    await quiet();
  };
  const alert = (scope) => scope.getByRole('alert').first().waitFor();

  await visit();
  observed.notReady = [await text(company), await text(product), read()];
  await seedMessage(api, root);
  await seedMessage(api, `${root}/products/${first}`);
  for (const [title, format, details] of [
    ['Показ коллекции', 'Карусель / подборка · ВКонтакте', 'Детали показа'],
    ['Фото с примерки', 'Фото / кейс · Telegram', ''],
    ['Старая запись', 'Что-то своё', ''],
  ])
    await api(root + '/calendar/events', 'POST', {
      title,
      format,
      details,
      date: '2026-12-30',
      type: 'content',
    });
  await page.route(MATERIALS, async (route) => {
    if (route.request().method() !== 'GET') return route.fallback();
    const response = await route.fetch();
    const json = await response.json();
    knownContext(json);
    await route.fulfill({ response, json });
  });
  await visit();
  observed.ready = [await text(company), await controls(company)];

  // A new version.
  const add = button(company, 'Подготовить материал');
  await add.click();
  const form = company.locator(':scope > form');
  const field = (name) => control(form, name);
  const format = field('Формат и площадка');
  observed.form = [await text(form), await controls(form)];
  await add.click();
  observed.hidden = await form.count();
  await add.click();
  await button(form, 'Сохранить версию и дату').click();
  observed.invalid = await form.evaluate((node) => [
    node.checkValidity(),
    document.activeElement.type,
  ]);
  observed.formats = [];
  for (const value of await format
    .locator('option')
    .evaluateAll((nodes) => nodes.map((node) => node.value))) {
    await format.selectOption(value);
    const steps = form.locator('details');
    observed.formats.push([
      value,
      await field('Заголовок').inputValue(),
      await field('Описание').inputValue(),
      await steps.evaluate((node) => {
        node.open = true;
        return [
          node.innerText,
          [...node.querySelectorAll('a')].map((link) => [
            link.getAttribute('href'),
            link.target,
          ]),
        ];
      }),
    ]);
  }
  await format.selectOption('short_video:vk_clips');
  await field('Призыв к действию').fill('Позвонить');
  await format.selectOption('carousel:vk');
  observed.kept = await controls(form);
  await field('Призыв к действию').fill(creative().call_to_action);
  await field('Заголовок').fill('Сошьём за три недели, две примерки включены');
  // The texts are those of the video again, but not of this format.
  await format.selectOption('case:telegram');
  observed.keptAgain = await controls(form);

  // The stage.
  await field('Целевой сегмент').selectOption({ label: 'Невесты' });
  await field('Условие целевой аудитории материала').selectOption(
    'new_audience',
  );
  observed.noAdvice = await text(form);
  const advice = [];
  for (const objective of ['learn', 'compare', 'repeat_or_feedback', 'order']) {
    await field('Цель версии материала').selectOption(objective);
    advice.push([await text(form), await controls(form)]);
  }
  observed.advice = advice;
  await field('Этап этой версии').selectOption('return');
  await field('Дата планирования').fill('2026-12-31');
  // The server does not know this segment.
  await button(form, 'Сохранить версию и дату').click();
  await alert(company);
  observed.refused = [await text(company), await controls(form)];
  await field('Целевой сегмент').selectOption('');
  const release = await holdNext();
  await button(form, 'Сохранить версию и дату').click();
  await page.waitForTimeout(300);
  observed.held = [await text(company), await controls(form)];
  read();
  release();
  await quiet();
  observed.saved = [await text(company), await form.count(), read()];

  // An event of the calendar.
  await add.click();
  const events = field('Связать существующее событие');
  const choose = async (title) =>
    events.selectOption(
      await events.locator('option', { hasText: title }).getAttribute('value'),
    );
  observed.events = await controls(form);
  await choose('Показ коллекции');
  observed.event = [await text(form), await controls(form)];
  await choose('Фото с примерки');
  observed.otherEvent = [await text(form), await controls(form)];
  await events.selectOption('');
  observed.eventBack = await controls(form);
  await choose('Показ коллекции');
  await button(form, 'Связать существующий материал').click();
  await quiet();
  observed.bound = [await text(company), await form.count(), read()];

  // A saved version.
  const card = company
    .locator('[id^=creative-material]')
    .filter({ hasText: '2026-12-31' });
  await card.locator(':scope > summary').click();
  const own = card.locator('form');
  observed.card = [await text(card), await controls(card)];
  await control(own, 'Заголовок').fill('Новый заголовок');
  await control(own, 'Формат и площадка').selectOption('short_video:vk_clips');
  await button(own, 'Сохранить версию и дату').click();
  await quiet();
  observed.changed = [
    await text(company),
    await controls(card),
    await card.evaluate((node) => node.open),
    read(),
  ];
  // Another window saves the same version first.
  const latest = (await api(root + '/implementation/plan/materials')).materials;
  const saved = latest.find((item) => item.date === '2026-12-31');
  await api(root + '/implementation/plan/materials', 'PUT', {
    ...saved,
    content: { ...saved.content, headline: 'Из другого окна' },
  });
  await control(own, 'Заголовок').fill('Опоздал');
  await button(own, 'Сохранить версию и дату').click();
  await alert(company);
  observed.conflict = [await text(company), await controls(card)];

  // Another approved creative.
  const view = await api(root + '/implementation/message/creative');
  await api(root + '/implementation/message/creative', 'PUT', {
    content: creative({ headline: 'Другое платье' }),
    expected_version: view.approved.id,
    source_revision: view.source_revision,
  });
  await visit();
  observed.stale = await text(company);
  await add.click();
  observed.newCreative = await controls(form);

  // The product.
  read();
  await button(product, 'Подготовить материал').click();
  const goods = product.locator(':scope > form');
  await control(goods, 'Дата планирования').fill('2027-01-05');
  await button(goods, 'Сохранить версию и дату').click();
  await quiet();
  observed.product = [await text(product), await controls(product), read()];
  await page
    .getByLabel('Для какого продукта фиксируем данные?')
    .selectOption({ label: 'Вечернее платье' });
  await quiet();
  await product.waitFor({ state: 'attached' });
  observed.otherProduct = await product.evaluate((node) => node.textContent);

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
  assert.equal(react.hidden, 0);
  assert.deepEqual(react.invalid, [false, 'date']);
  assert.ok(react.formats.length > 5);
  assert.equal(react.saved[1], 0);
  assert.equal(react.bound[1], 0);
  assert.match(react.stale, /Источники изменились/);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G03Ad journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
