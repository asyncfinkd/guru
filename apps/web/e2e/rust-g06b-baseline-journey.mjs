// G06b behavior journey of the Gate 6 page and «Точка отсчёта» on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical. Every snapshot is
// saved for real.
// - the company: no goal, a goal, a snapshot held, refused, repeated, unchanged
//   and its versions with their sources, also of an archived goal;
// - the links to the goal, its metric, Gate 2 and the passport;
// - what is remembered; the product's own report and another product's.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { companyGoal, productGoal, seedReport } from './rust-g06-fixture.mjs';

const account = {
  email: `g06b-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 6',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  const { first, second } = await seedReport(api, root);
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(origin, '')
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(root, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id')
        .replaceAll(/\d{4}-\d\d-\d\d \d\d:\d\d:\d\d UTC/g, ':time'),
    );
  const observed = {};
  let reads = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    // The sections are read by blocks that the Leptos page does not have yet.
    if (request.method() === 'GET' && /baseline|sidebar/.test(path))
      reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const company = page.locator('#report-baseline');
  const product = page.locator('#report-baseline-product');
  const text = (scope) => scope.innerText();
  const button = (scope) => scope.getByRole('button').last();
  const links = (scope) =>
    scope
      .locator('a')
      .evaluateAll((nodes) =>
        nodes.map((node) => [
          node.innerText,
          node.getAttribute('href'),
          node.checkVisibility(),
        ]),
      );
  const openDetails = (scope) =>
    scope.evaluate((node) =>
      [node, ...node.querySelectorAll('details')]
        .filter((details) => details.open)
        .map((details) => details.querySelector('summary').innerText),
    );
  const show = (scope, title, at = 0) =>
    scope
      .locator('summary')
      .filter({ hasText: title })
      .nth(at)
      .click({ position: { x: 5, y: 5 } });
  const DETAILS = 'Состав и источники снимка';
  const SOURCES = 'Источники ·';
  const VERSIONS = 'Последующие версии';
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/reports');
    await company.waitFor({ timeout: 60000 });
    await quiet();
  };
  const state = async (scope) => [
    await text(scope),
    await button(scope).innerText(),
    await button(scope).isDisabled(),
    await scope.getByRole('status').innerText(),
  ];

  await visit();
  observed.header = [
    await page.locator('main h1, main h2').allInnerTexts(),
    await page.locator('main h3').first().innerText(),
  ];
  observed.start = [
    await state(company),
    await state(product),
    await links(company),
    await links(product),
    read(),
  ];

  // Without a goal, then an unchanged one: nothing is saved twice.
  await button(company).click();
  await quiet();
  observed.bare = [await state(company), await links(company), read()];
  await button(company).click();
  await quiet();
  observed.unchanged = [await state(company), read()];

  // A goal, seen after the page is opened again.
  const goal = await api(root + '/goals', 'POST', companyGoal);
  await api(`${root}/products/${first}/goal`, 'PUT', productGoal, 0);
  await visit();
  observed.goal = [await state(company), await state(product)];
  read();

  // A snapshot refused, held and saved.
  const CAPTURE = '**/report/baseline/checkpoints*';
  await page.route(
    CAPTURE,
    (route) =>
      route.fulfill({
        status: 500,
        json: { error: { code: 'internal', message: 'Внутренняя ошибка.' } },
      }),
    { times: 1 },
  );
  await button(company).click();
  await quiet();
  observed.refused = [await state(company), read()];
  let release;
  const held = new Promise((resolve) => {
    release = resolve;
  });
  await page.route(
    CAPTURE,
    async (route) => {
      await held;
      await route.continue();
    },
    { times: 1 },
  );
  await button(company).click();
  await page.waitForTimeout(300);
  observed.held = await state(company);
  release();
  await quiet();
  observed.saved = [await state(company), read()];

  // The versions and the sources of a snapshot.
  await show(company, VERSIONS);
  observed.versions = [await text(company), await openDetails(company)];
  await show(company, DETAILS);
  await show(company, SOURCES);
  // One choice for all snapshots of a scope that share the enclosing block.
  observed.sources = [
    await text(company),
    await openDetails(company),
    await links(company),
  ];
  await show(company, DETAILS, 1);
  await show(company, SOURCES, 1);
  observed.versionSources = await openDetails(company);
  await api(`${root}/goals/${goal.id}/archive`, 'POST');
  await visit();
  observed.archived = [
    await text(company),
    await openDetails(company),
    await links(company),
  ];
  await api(`${root}/goals/${goal.id}/restore`, 'POST');

  // The product's own snapshot; another product has none.
  read();
  await button(product).click();
  await quiet();
  observed.product = [await state(product), await state(company), read()];
  await show(product, DETAILS);
  await show(product, SOURCES);
  observed.productSources = [await text(product), await links(product)];
  await page
    .getByRole('combobox', { name: /продукт|позици/i })
    .last()
    .selectOption({ label: 'Вечернее платье' });
  await quiet();
  observed.otherProduct = [await state(product), read()];

  // The links.
  const follow = async (link) => {
    await visit();
    await link().click();
    await page.waitForURL((url) => !url.pathname.endsWith('/gates/reports'));
    await quiet();
    // The target is opened and brought into view a little later.
    await page.waitForTimeout(1500);
    return page.evaluate(() => {
      const shown = [
        '#gate0-block-project-goal',
        '#passport-metrics-title',
        '#g2-company-domain',
      ]
        .map((selector) => document.querySelector(selector))
        .find(Boolean);
      const top = shown?.getBoundingClientRect().top;
      return [
        location.pathname + location.hash,
        shown?.id,
        shown?.open,
        top > -5 && top < innerHeight,
        document.activeElement.dataset.field ?? document.activeElement.tagName,
      ];
    });
  };
  const source = (scope, name) => () =>
    scope.getByRole('link', { name, exact: true }).filter({ visible: true });
  observed.passportLink = await follow(
    source(company, 'Показатели в Паспорте проекта →'),
  );
  observed.goalLink = await follow(() =>
    company.locator('a[href$="#gate0-block-project-goal"]:visible').last(),
  );
  observed.readinessLink = await follow(() =>
    company.locator('a[href$="/gates/traffic-readiness"]:visible').first(),
  );
  await api(
    `${root}/goals/${goal.id}`,
    'PATCH',
    { ...companyGoal, metric: null },
    (await api(root + '/goals')).active[0].version,
  );
  observed.metricLink = await follow(() =>
    company.locator('a[href$="#gate0-block-project-goal"]:visible').nth(-2),
  );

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
  if (process.env.GURU_JOURNEY_PRINT)
    console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.equal(react.held[2], true);
  assert.equal(react.refused[0][1], 'Повторить сохранение снимка');
  assert.match(react.unchanged[0][3], /те же данные/);
  assert.match(react.archived[0], /Источник недоступен/);
  assert.equal(react.metricLink[2], true);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log(
    `G06b journey: ${Object.keys(react).length} observations and ${react.writes.length} writes are identical.`,
  );
} finally {
  await browser.close();
}
