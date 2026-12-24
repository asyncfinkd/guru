// G03Ae behavior journey of «Визуализация идей контент-плана» on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical. Everything is saved
// for real.
// - the week: chosen, held, the current one, both neighbours; a failed one;
// - the filter and the priorities of the plan;
// - the cards: dated by the list, to the bank, dragged and dropped, refused;
//   opened in the plan, also when the priority hides them;
// - the summary: a format shown in the plan, the remembered rules;
// - «К плану и календарю ↓», a prepared material and the article;
// - the product: its own week and the links of the paid placements.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import {
  UNPORTED,
  creative,
  filledPaid,
  routeMedia,
  seedWeek,
} from './rust-g03-fixture.mjs';

const account = {
  email: `g03ae-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка календаря',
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
  const days = await seedWeek(api, root, { first });
  const materials = root + '/implementation/plan/materials';
  const plan = await api(materials);
  await api(materials, 'PUT', {
    id: randomUUID(),
    creative_id: plan.creative.id,
    date: days[4],
    bind_existing: false,
    content: { ...creative(), row: 'carousel', platform: 'vk' },
  });
  const { articles } = await api(
    root + '/implementation/blog/articles',
    'POST',
  );
  await api(
    `${root}/implementation/blog/articles/${articles.at(-1).id}`,
    'PATCH',
    { op: 'field', field: 'title', value: 'Как выбрать фасон' },
  );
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
  const drags = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, request.postDataJSON()]);
    // The others are read by blocks that the Leptos page does not have yet.
    else if (/plan\?|visualization|materials|sidebar/.test(path))
      reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  await page.addInitScript((unported) => {
    document.addEventListener('DOMContentLoaded', () => {
      const style = document.createElement('style');
      style.textContent = `${unported} { display: none !important; }`;
      document.head.append(style);
    });
  }, UNPORTED);
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  const text = (scope) => scope.innerText();
  const controls = (scope) =>
    scope.evaluate((node) =>
      [...node.querySelectorAll('button, input, select')].map((control) => [
        control.ariaLabel ?? control.innerText,
        control.matches('select')
          ? [...control.options].map((option) => [option.text, option.selected])
          : (control.getAttribute('aria-pressed') ?? control.value),
      ]),
    );
  const focused = () =>
    page.evaluate(() => [
      document.activeElement.localName,
      document.activeElement.innerText,
    ]);
  await page.exposeFunction('dragged', (kind) => drags.push(kind));
  await page.addInitScript(() => {
    for (const kind of ['dragstart', 'drop', 'dragend'])
      addEventListener(kind, () => window.dragged(kind), true);
  });
  const viz = (scope) => page.locator(`#g4-${scope}-visualization`);
  const company = viz('company');
  const product = viz('product');
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/implementation');
    for (const scope of [company, product]) {
      await scope
        .locator('[data-viz-summary]')
        .waitFor({ state: 'attached', timeout: 60000 });
      if (!(await scope.evaluate((node) => node.open)))
        await scope.locator(':scope > summary').click();
    }
    await quiet();
  };
  const day = (scope, at) =>
    scope.locator('section[aria-label*="·"]').nth(at + 1);
  const bank = (scope) => scope.locator('section[aria-label*="·"]').first();
  const card = (scope, title) =>
    scope.locator('article').filter({ hasText: title }).first();

  /** By the edge of the card: its middle is the list of the days. The page
   * must not scroll during a drag, so the whole week is in view. */
  const drag = async (target) => {
    await bank(company).evaluate((node) =>
      node.parentElement.scrollIntoView({ block: 'center' }),
    );
    await card(company, 'Email-рассылка').dragTo(target, {
      sourcePosition: { x: 4, y: 4 },
      targetPosition: { x: 4, y: 4 },
    });
  };

  await visit();
  observed.start = [
    await text(company),
    await controls(company),
    await text(product),
    await controls(product),
    read(),
  ];

  // The week.
  let release;
  const held = new Promise((resolve) => {
    release = resolve;
  });
  const next = `**/implementation/plan/visualization?*week=*`;
  await page.route(
    next,
    async (route) => {
      await held;
      await route.continue();
    },
    { times: 1 },
  );
  await button(company, 'Следующая неделя').click();
  await page.waitForTimeout(300);
  observed.weekHeld = await text(company);
  release();
  await quiet();
  observed.nextWeek = [await text(company), await controls(company), read()];
  await button(company, 'Предыдущая неделя').click();
  await quiet();
  await button(company, 'Предыдущая неделя').click();
  await quiet();
  observed.previousWeek = [await text(company), read()];
  await button(company, 'Текущая неделя').click();
  await quiet();
  observed.today = [await text(company), read()];
  const field = company.locator('label').filter({ hasText: 'Неделя' });
  const list = field.locator('select');
  observed.listed = await list.count();
  if (observed.listed) {
    await list.selectOption({ index: 0 });
    await quiet();
    observed.firstWeek = [await text(company), await controls(company)];
    await button(company, 'Текущая неделя').click();
    await quiet();
  }
  // The next week is still known, the one after it is not.
  await button(company, 'Следующая неделя').click();
  await quiet();
  await page.route(next, (route) => route.fulfill({ status: 500, json: {} }));
  await button(company, 'Следующая неделя').click();
  await company.getByRole('alert').waitFor({ timeout: 30000 });
  observed.weekFailed = await text(company);
  await page.unroute(next);
  await visit();
  read();

  // The filter, and the priorities of the plan.
  observed.filters = [];
  for (const kind of ['Собственные', 'Платные', 'Внешние', 'Все']) {
    await button(company, kind).click();
    observed.filters.push([await text(company), await controls(company)]);
  }
  const plans = page.locator('#g4-company-plan');
  await plans.locator(':scope > summary').click();
  for (const name of [
    'Масштабирование',
    'Все форматы',
    'Обязательный минимум',
  ]) {
    await button(plans, name).click();
    await quiet();
    observed[name] = [await text(company), read()];
  }

  // The days of the cards.
  const email = card(company, 'Email-рассылка');
  await email.locator('select').selectOption('');
  await quiet();
  observed.banked = [
    await text(company),
    await controls(company),
    bodies.at(-1),
    read(),
  ];
  await email.locator('select').selectOption(days[5]);
  await quiet();
  observed.dated = [await text(company), bodies.at(-1)];
  await button(email, 'В банк').click();
  await quiet();
  observed.toBank = [await text(company), bodies.at(-1)];
  await drag(day(company, 6));
  await quiet();
  observed.dropped = [
    await text(company),
    await day(company, 6).getAttribute('class'),
    bodies.at(-1),
  ];
  drags.length = 0;
  const count = bodies.length;
  await drag(day(company, 6));
  await quiet();
  observed.sameDay = [bodies.length - count, drags.splice(0)];
  // An activity of the company does not belong to the plan of the product.
  // It is too far away for the mouse.
  const taken = await page.evaluate(
    ([card, own, other]) => {
      const dataTransfer = new DataTransfer();
      const fire = (node, type) => {
        const event = new DragEvent(type, {
          bubbles: true,
          cancelable: true,
          dataTransfer,
        });
        node.dispatchEvent(event);
        return event.defaultPrevented;
      };
      fire(card, 'dragstart');
      const taken = [fire(own, 'dragover'), fire(other, 'dragover')];
      fire(own, 'dragleave');
      return [...taken, [...dataTransfer.types]];
    },
    [
      await email.elementHandle(),
      await day(company, 1).elementHandle(),
      await day(product, 1).elementHandle(),
    ],
  );
  await quiet();
  observed.otherPlan = [bodies.length - count, taken];
  drags.length = 0;
  await drag(bank(company));
  await quiet();
  observed.droppedBank = [await text(company), bodies.at(-1)];
  await page.route(
    `**/api${root}/implementation/plan/activities/*`,
    (route) => route.fulfill({ status: 409, json: {} }),
    { times: 1 },
  );
  await email.locator('select').selectOption(days[5]);
  await quiet();
  observed.dateRefused = [await text(company), await controls(email)];
  const article = company
    .locator('article')
    .filter({ hasText: 'Как выбрать фасон' })
    .first();
  await article.locator('select').selectOption(days[2]);
  await quiet();
  observed.articleDated = [await text(company), bodies.at(-1), read()];

  // Opened in the plan; the base plan hides the letters.
  await button(email, 'Открыть').click();
  await quiet();
  await page.waitForTimeout(300);
  observed.hiddenOpened = [
    await focused(),
    await plans
      .locator('[aria-label="Уровень приоритетности"] [aria-pressed=true]')
      .evaluateAll((nodes) => nodes.map((node) => node.innerText)),
    read(),
  ];
  await button(card(company, 'PR / публикации'), 'Открыть').click();
  await page.waitForTimeout(200);
  observed.opened = await focused();
  await button(company, 'Открыть версию материала').click();
  await page.waitForTimeout(200);
  observed.material = await focused();

  // The summary.
  await button(company, 'PR / публикации').click();
  observed.marked = await plans
    .locator('[data-plan-row=pr]')
    .getAttribute('class');
  await page.waitForTimeout(1700);
  observed.unmarked = await plans
    .locator('[data-plan-row=pr]')
    .getAttribute('class');
  const rule = company.locator('[data-viz-summary] details').first();
  await rule.locator('summary').click();
  observed.rule = [
    await text(rule),
    await rule
      .locator('a')
      .evaluateAll((nodes) => nodes.map((node) => [node.href, node.target])),
  ];
  await company
    .locator('summary')
    .filter({ hasText: 'Темы без использования' })
    .click();
  // Both lists share one remembered choice, so the other one opens as well.
  await page.waitForTimeout(500);
  observed.unused = await text(company);
  await company.locator(':scope > summary').click();
  await button(plans, 'К плану и календарю ↓').click();
  await page.waitForTimeout(300);
  observed.fromPlan = await company.evaluate((node) => [
    node.open,
    Math.round(
      node.querySelector('[data-viz-summary]').getBoundingClientRect().top,
    ),
  ]);
  await company
    .getByRole('link', { name: 'Маркетинговый календарь событий' })
    .first()
    .click();
  observed.toCalendar = new URL(page.url()).hash;
  await visit();
  observed.reloaded = [
    await text(company),
    await company
      .locator('details[open] > summary')
      .evaluateAll((nodes) => nodes.map((node) => node.innerText)),
  ];

  // The product.
  const goods = card(product, 'Идея №1');
  await goods.locator('select').selectOption(days[0]);
  await quiet();
  await button(goods, 'Открыть').click();
  await quiet();
  await page.waitForTimeout(300);
  observed.product = [
    await text(product),
    await controls(product),
    await focused(),
    bodies.at(-1),
  ];
  await page.route(
    `**/api${root}/products/*/implementation/plan/visualization*`,
    async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      filledPaid(json);
      await route.fulfill({ response, json });
    },
  );
  await visit();
  await product
    .locator('summary')
    .filter({ hasText: 'незавершённых проверок' })
    .first()
    .click();
  observed.paid = [
    await text(product),
    await product
      .locator('a')
      .evaluateAll((nodes) =>
        nodes.map((node) => [node.innerText, node.getAttribute('href')]),
      ),
  ];
  await product
    .getByRole('link', { name: 'Яндекс Директ в Паспорте' })
    .first()
    .click();
  await page.waitForURL(/passport/);
  await quiet();
  observed.passport = [new URL(page.url()).pathname, new URL(page.url()).hash];

  observed.bodies = bodies;
  observed.writes = writes;
  observed.errors = errors;
  observed.drags = drags;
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
  assert.deepEqual(react.sameDay, [0, ['dragstart', 'drop', 'dragend']]);
  assert.deepEqual(react.otherPlan[1].slice(0, 2), [true, false]);
  assert.equal(react.droppedBank[1][2].scheduled_date, null);
  assert.match(react.articleDated[1][1], /plan\/articles/);
  assert.deepEqual(react.hiddenOpened[1], ['Все форматы']);
  assert.equal(react.hiddenOpened[0][0], 'summary');
  assert.equal(react.material[0], 'summary');
  assert.match(react.marked, /bg-brand-soft/);
  assert.doesNotMatch(react.unmarked, /bg-brand-soft/);
  assert.deepEqual(react.fromPlan[0], true);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G03Ae journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
