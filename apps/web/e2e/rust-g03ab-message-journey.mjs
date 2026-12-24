// G03Ab behavior journey of Gate 3 «Что мы доносим до клиента» on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical. Everything is saved
// for real except a changed price and a changed source.
// - the logic: read on its first open, its links and remembered disclosures;
// - the creative: the browser's own checks, held, refused, approved, changed
//   and changed back, an old formulation taken over;
// - the stages: buttons, dots and keys; a variant edited, empty, refused, held;
//   a choice made, refused and taken back; the price confirmed;
// - the product: its own message, and another product with new forms.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import { creative, routeMedia } from './rust-g03-fixture.mjs';

const account = {
  email: `g03ab-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 3',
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
        // The revision of the sources hashes the ids of this side's project.
        .replaceAll(/"source_revision":"[^"]*"/g, '"source_revision":":hash"'),
    );
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const path = new URL(request.url()).pathname.replace('/api' + root, '');
    if (request.method() !== 'GET') {
      // The API reads no version and `null` alike: React omits it.
      const body = request.postDataJSON();
      if (body?.content) body.expected_version ??= null;
      bodies.push([request.method(), path, body]);
    }
    // The plan is read by blocks that the Leptos page does not have yet.
    else if (/implementation\/message|sidebar/.test(path)) reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const message = (product) =>
    `**/api${root}${product ? '/products/' + product : ''}/implementation/message`;
  const refuse = (url) =>
    page.route(
      url,
      (route) =>
        route.request().method() === 'GET'
          ? route.fallback()
          : route.fulfill({
              status: 409,
              json: {
                error: { code: 'conflict', message: 'Данные изменены.' },
              },
            }),
      { times: 1 },
    );
  /** The next write to `url`, held until the returned function runs. */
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
      [...node.querySelectorAll('button, input, select, textarea')].map(
        (control) => [
          control.ariaLabel || control.name || control.innerText,
          control.getAttribute('aria-pressed') ?? control.value,
          control.disabled,
          !!control.closest('[inert]'),
        ],
      ),
    );
  const links = (scope) =>
    scope
      .locator('a')
      .evaluateAll((nodes) =>
        nodes.map((node) => [
          node.innerText,
          node.getAttribute('href'),
          node.ariaLabel,
          node.target,
        ]),
      );
  const openDetails = (scope) =>
    scope
      .locator('details[open] > summary')
      .evaluateAll((nodes) => nodes.map((node) => node.innerText));
  const company = page.locator('#g4-company-message');
  const product = page.locator('#g4-product-message');
  const visit = async (hash = '') => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/implementation' + hash);
    await company.locator('form').first().waitFor({ timeout: 60000 });
    await product.locator('form').first().waitFor({ timeout: 60000 });
    await quiet();
  };
  const show = (scope, title) =>
    scope
      .locator('summary')
      .filter({ hasText: title })
      .first()
      .click({ position: { x: 5, y: 5 } });
  const LOGIC = 'Логика формирования + Проверка и источники';
  const STAGES = 'Сохранённые варианты по этапам';

  await visit();
  observed.start = [
    await text(company),
    await text(product),
    await controls(company),
    await openDetails(page.locator('main')).then((open) =>
      open.filter((title) => title.startsWith('Что мы доносим')),
    ),
    read(),
  ];

  // The logic.
  await show(company, LOGIC);
  await quiet();
  observed.logic = [await text(company), read()];
  await show(company, LOGIC);
  await show(company, LOGIC);
  await quiet();
  observed.logicAgain = read();
  await show(company, 'Стратегическая основа');
  await show(company, 'Сверка с 10 вопросами маркетинга');
  observed.logicOpen = [await openDetails(company), await text(company)];
  observed.links = await links(company);
  await show(product, LOGIC);
  await quiet();
  await show(product, 'Стратегическая основа');
  await quiet();
  observed.productLogic = [await text(product), await links(product), read()];
  // The logic itself is not remembered, its parts are.
  await visit();
  observed.remembered = [await openDetails(company), read()];
  await show(company, LOGIC);
  await quiet();
  observed.rememberedParts = await openDetails(company);
  await show(company, LOGIC);
  read();

  // The creative.
  const form = company.locator('form').first();
  const approve = button(form, 'Утвердить этот креатив');
  const field = (name) => form.getByLabel(name, { exact: true });
  const valid = () =>
    form.evaluate((node) => [
      node.checkValidity(),
      document.activeElement.closest('label')?.innerText,
    ]);
  await approve.click();
  observed.invalid = [await valid(), bodies.length];
  const values = creative();
  await field('Заголовок').fill(values.headline);
  await field('Описание').fill(values.description);
  await field('Призыв к действию').fill(values.call_to_action);
  await field('Ссылка на готовое медиа').fill('ftp://media.example.com/a');
  observed.noLink = await links(form);
  await field('Ссылка на готовое медиа').fill(values.media_url);
  observed.link = await links(form);
  await field('Ссылка на посадочную страницу').fill(values.landing_url);
  await field('Тип медиа').selectOption('video');
  await field('Тип медиа').selectOption('photo');
  await refuse(message() + '/creative');
  await approve.click();
  await form.getByRole('alert').waitFor();
  observed.creativeRefused = [await text(form), await controls(form)];
  let release = await holdNext(message() + '/creative');
  read();
  await approve.click();
  await page.waitForTimeout(300);
  observed.creativeHeld = [await text(form), await controls(form)];
  release();
  await quiet();
  observed.approved = [
    await text(company),
    await controls(form),
    await form.locator('img').evaluate((node) => [node.src, node.alt]),
    read(),
  ];
  await field('Заголовок').fill('Другое платье');
  observed.changed = await approve.isDisabled();
  await field('Заголовок').fill(values.headline);
  observed.changedBack = await approve.isDisabled();

  // The stages.
  await show(company, STAGES);
  const stage = company.locator('#g4-company-message-discover');
  const region = stage.getByRole('region');
  observed.stages = [await text(company), await controls(stage)];
  await button(stage, 'Следующий вариант этапа «Знакомство»').click();
  observed.next = await controls(stage);
  await region.focus();
  const moves = [];
  for (const key of ['Home', 'ArrowLeft', 'ArrowRight', 'End', 'Tab']) {
    await page.keyboard.press(key);
    moves.push(
      await stage.locator('strong[aria-live]').innerText(),
      await page.evaluate(() => document.activeElement.innerText),
    );
  }
  observed.keys = moves;
  await button(stage, 'Вариант 1. Знакомство').click();
  await button(stage, 'Редактировать').click();
  const editor = stage.locator('form');
  const area = editor.locator('textarea');
  observed.editor = [
    await text(editor),
    await area.evaluate((node) => node === document.activeElement),
  ];
  const count = bodies.length;
  await area.fill('   ');
  await button(editor, 'Применить вариант').click();
  observed.empty = [bodies.length - count, await text(editor)];
  await area.fill('  Платья по меркам 🪡 ');
  observed.length = await text(editor);
  await refuse(message() + '/variant');
  await button(editor, 'Применить вариант').click();
  await editor.getByRole('alert').waitFor();
  observed.variantRefused = [await text(editor), await controls(editor)];
  release = await holdNext(message() + '/variant');
  read();
  await button(editor, 'Применить вариант').click();
  await page.waitForTimeout(300);
  observed.variantHeld = await controls(editor);
  release();
  await quiet();
  observed.variant = [await editor.count(), await text(stage), read()];
  // One editor at a time, also between the stages.
  await button(stage, 'Редактировать').click();
  observed.reopened = await area.inputValue();
  const consider = company.locator('#g4-company-message-consider');
  await button(consider, 'Редактировать').click();
  observed.oneEditor = [await editor.count(), await text(consider)];
  await button(consider, 'Закрыть').click();
  observed.closed = await consider.locator('form').count();

  await refuse(message() + '/choice');
  await button(stage, 'Выбрать').click();
  await stage.getByRole('alert').waitFor();
  observed.choiceRefused = [await text(stage), await controls(stage)];
  release = await holdNext(message() + '/choice');
  read();
  await button(stage, 'Выбрать').click();
  await page.waitForTimeout(300);
  observed.choiceHeld = await controls(stage);
  release();
  await quiet();
  observed.chosen = [await text(stage), await controls(stage), read()];
  await show(form, 'Использовать ранее выбранную формулировку');
  await button(form, 'Платья по меркам 🪡').click();
  observed.takenOver = [
    await field('Описание').inputValue(),
    await approve.isDisabled(),
  ];
  await approve.click();
  await quiet();
  observed.approvedAgain = [await text(company), await controls(form)];

  // A changed price and a changed source.
  await page.route(message(), async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    json.stages[0].price_review_required = true;
    await route.fulfill({ response, json });
  });
  await page.route(message() + '/creative', async (route) => {
    if (route.request().method() !== 'GET') return route.fallback();
    const response = await route.fetch();
    const json = await response.json();
    json.approved.stale = true;
    await route.fulfill({ response, json });
  });
  await visit();
  await show(company, STAGES);
  observed.outdated = [await text(company), await controls(form)];
  await button(stage, 'Текст сверен с ценой').click();
  await quiet();
  observed.priceConfirmed = await text(stage);
  await button(stage, 'Снять выбор').click();
  await quiet();
  observed.unchosen = [await text(company), await controls(stage)];
  await page.unroute(message());
  await page.unroute(message() + '/creative');

  // The product.
  const own = product.locator('form').first();
  await own.getByLabel('Заголовок', { exact: true }).fill('Черновик');
  await show(product, STAGES);
  const last = product.locator('#g4-product-message-return');
  await button(last, 'Редактировать').click();
  await last.locator('textarea').fill('Подгоним через год');
  await button(last, 'Применить вариант').click();
  await quiet();
  await button(last, 'Выбрать').click();
  await quiet();
  observed.product = [await text(product), await controls(product), read()];
  await page
    .locator('main select')
    .filter({ hasText: 'Вечернее платье' })
    .selectOption({ label: 'Вечернее платье' });
  await quiet();
  await product.locator('form').first().waitFor();
  observed.otherProduct = [await text(product), await controls(product)];
  await visit();
  observed.reloaded = [await text(company), await text(product)];

  // Links leave for the source.
  await product
    .getByRole('link', { name: 'Gate 0 · Оффер продукта ↗' })
    .click();
  await page.waitForURL(/gates\/starting-point/);
  await quiet();
  observed.left = [new URL(page.url()).pathname, new URL(page.url()).hash];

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
  assert.equal(react.invalid[1], 0);
  assert.deepEqual(react.logicAgain, []);
  assert.equal(react.editor[1], true);
  assert.equal(react.empty[0], 0);
  assert.equal(react.changed, false);
  assert.equal(react.changedBack, true);
  assert.equal(react.oneEditor[0], 0);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G03Ab journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
