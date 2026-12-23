// G01Ab behavior journey of Gate 1 «Объём рынка» and «Период принятия решения
// и жизненный цикл клиента» on the React reference and the Rust candidate
// against one isolated local API. Requests with their bodies, statuses, texts,
// focus and form values must be identical.
// - native validation, refusals of the API and of the form, version conflict;
// - saves, their status, typing during a save, the form after a new version;
// - text, focus and opened blocks through a refresh, values changed in another
//   window, a failed read;
// - the reads which a save causes, company and product kept apart;
// - a save in flight while leaving the gate, a direct link to the block;
// - another product chosen while its forms hold unsaved text.
// One difference is expected: values that the typed Rust request cannot hold
// are refused without a request. `refusal` keeps those requests apart.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  ASSESSMENT,
  estimate,
  research,
  seedChoices,
} from './rust-g01ab-fixture.mjs';

const account = {
  email: `g01ab-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 1',
};
const browser = await chromium.launch();

const RESEARCH = {
  trigger: '  Сезон ',
  source: 'Опрос',
  source_date: '2026-11-01',
  cohort_start: '2026-10-01',
  cohort_end: '2026-10-31',
  horizon_days: '60',
};
const FOLLOW_UP = {
  trigger: 'Выдача',
  offer: 'Химчистка',
  channel: 'Звонок',
  economic_goal: 'Выручка',
  restriction: 'Раз в месяц',
};

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  const observed = {};
  const category = await api(root + '/categories', 'POST', { name: 'Платья' });
  const create = (name) =>
    api(root + '/products', 'POST', { name, primary_category_id: category.id });
  const first = (await create('Свадебное платье')).id;
  const second = (await create('Вечернее платье')).id;
  const select = (id) =>
    api(root + '/product-selection', 'PUT', {
      category_id: category.id,
      product_id: id,
      uncategorized: false,
    });
  await select(first);
  const { segments, job } = await seedChoices(api, { root, product: first });
  const names = new Map([
    [root.split('/')[2], 'project'],
    [category.id, 'category'],
    [first, 'first'],
    [second, 'second'],
    [segments[0], 'brides'],
    [segments[1], 'mothers'],
    [job, 'job'],
  ]);
  const named = (text) =>
    [...names].reduce((all, [id, name]) => all.replaceAll(id, name), text);

  const bodies = [];
  const reads = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    if (!url.pathname.startsWith('/api' + root)) return;
    if (request.method() === 'PUT')
      bodies.push({
        url: named(url.pathname + url.search),
        body: JSON.parse(named(request.postData())),
      });
    else if (request.method() === 'GET')
      reads.push(named(url.pathname + url.search));
  });
  /** The reads which this step causes. */
  const readsOf = async (step) => {
    const from = reads.length;
    await step();
    await quiet();
    return reads.slice(from).sort();
  };
  const refusals = [];
  const refusal = async (step) => {
    await quiet();
    const from = [writes.length, bodies.length];
    await step();
    await quiet();
    refusals.push(writes.splice(from[0]).map(({ status }) => status));
    bodies.splice(from[1]);
  };
  const holdPut = async (path) => {
    let release;
    let arrived;
    const held = new Promise((resolve) => (release = resolve));
    const reached = new Promise((resolve) => (arrived = resolve));
    let holding = true;
    await page.route(`**/api${root}${path}*`, async (route) => {
      if (!holding || route.request().method() !== 'PUT')
        return route.fallback();
      holding = false;
      arrived();
      await held;
      return route.continue();
    });
    return { release, reached };
  };
  /** Come back to the window after the data has become stale. */
  const refocus = async () => {
    await page.clock.fastForward(60000);
    await page.evaluate(() => {
      window.dispatchEvent(new Event('focus'));
      window.dispatchEvent(new Event('visibilitychange'));
      document.dispatchEvent(new Event('visibilitychange'));
    });
    await quiet();
  };

  const MARKET = '/market-assessment';
  const LIFECYCLE = '/customer-lifecycle';
  const url = origin + root + '/gates/analytics';
  const market = (scope = 'company') =>
    page.locator(`#market-assessment-${scope}`);
  const lifecycle = (scope = 'company') =>
    page.locator(`#${scope}-customer-lifecycle`);
  const entry = (index, scope) =>
    lifecycle(scope).locator(':scope > details').nth(index);
  const added = (scope) => lifecycle(scope).locator(':scope > details').last();
  const input = (within, name) =>
    within.locator(`[name="${name}"]:not([type=hidden])`);
  const fill = async (within, values) => {
    for (const [name, value] of Object.entries(values)) {
      const field = input(within, name);
      if (await field.evaluate((e) => e.matches('select')))
        await field.selectOption(value);
      else await field.fill(value);
    }
  };
  const press = (within, name) =>
    within.getByRole('button', { name, exact: true }).click();
  const save = async (within) => {
    await within.locator('button[type=submit]').click();
    await quiet();
  };
  const alerts = (within) => within.getByRole('alert').allInnerTexts();
  const status = (within) => within.getByRole('status').allInnerTexts();
  const values = async (within) =>
    JSON.parse(
      named(
        JSON.stringify(
          await within
            .locator('form [name]')
            .evaluateAll((all) =>
              all.map((e) => [
                e.name,
                e.type,
                e.type === 'checkbox' ? e.checked : e.value,
                e.disabled,
                e.required,
                ['min', 'max', 'step', 'maxlength'].map((a) =>
                  e.getAttribute(a),
                ),
              ]),
            ),
        ),
      ),
    );
  const focus = () =>
    page.evaluate(() => [
      document.activeElement?.name,
      document.activeElement?.value,
      document.activeElement?.selectionStart,
    ]);
  const mark = (within) =>
    within.locator('form').evaluate((form) => (window.g01abForm = form));
  const same = (within) =>
    within.locator('form').evaluate((form) => form === window.g01abForm);
  const open = (details) => details.locator(':scope > summary').click();

  await page.clock.install();
  // A direct link opens the block.
  await page.goto(url + '#market-assessment-company');
  await lifecycle().locator('summary').first().waitFor({ timeout: 60000 });
  await quiet();
  observed.linked = await market().evaluate((d) => d.open);
  await page.goto(origin + root);
  await quiet();
  await page.goto(url);
  await lifecycle().locator('summary').first().waitFor({ timeout: 60000 });
  await quiet();
  if (!(await market().evaluate((d) => d.open))) await open(market());

  // Market assessment: native validation, both kinds of refusal, a save.
  observed.marketEmpty = await values(market());
  await save(market());
  observed.marketRequired = await focus();
  await fill(market(), {
    category: ' Платья ',
    segment: 'Невесты',
    geography: 'Москва',
    service_conditions: 'Доставка',
    start: '2026-12-31',
    end: '2026-12-01',
    'tam.low': '5',
  });
  await refusal(() => save(market()));
  observed.marketNoDate = await alerts(market());
  await fill(market(), {
    end: '2027-01-31',
    'tam.high': '4',
    'tam.source_date': '2026-11-01',
    'tam.source': 'Росстат',
    'tam.method': 'Подсчёт',
    'tam.assumptions': 'Нет',
  });
  await save(market());
  observed.marketRefused = [await alerts(market()), await status(market())];
  await fill(market(), {
    unit: 'revenue',
    'tam.high': '7.50',
    'tam.evidence': 'fact',
    'tam.confidence': 'high',
  });
  await input(market(), 'forecast_matches_market').check();
  await mark(market());
  const held = await holdPut(MARKET);
  await market().locator('button[type=submit]').click();
  await held.reached;
  observed.marketSaving = [
    await market().locator('button').isDisabled(),
    await alerts(market()),
  ];
  // Typed while the save is under way.
  await input(market(), 'geography').click();
  await page.keyboard.press('End');
  await page.keyboard.type(' и область');
  observed.marketSaveReads = await readsOf(async () => held.release());
  observed.marketSaved = {
    focus: await focus(),
    status: await status(market()),
    values: await values(market()),
    same: await same(market()),
  };

  // Another window: typed values stay, a field that was never filled follows.
  await api(root + MARKET, 'PUT', {
    ...ASSESSMENT,
    forecast_matches_market: false,
    tam: null,
    sam: estimate('0', '5'),
    capacity: estimate('3', '4'),
  });
  await refocus();
  observed.marketElsewhere = {
    focus: await focus(),
    values: await values(market()),
    same: await same(market()),
    status: await status(market()),
  };

  // Company research: options, required fields, half-filled pairs.
  await open(added());
  observed.researchEmpty = await values(added());
  observed.options = named(
    JSON.stringify(
      await lifecycle('product')
        .locator('option')
        .evaluateAll((all) => all.map((e) => [e.value, e.textContent])),
    ),
  );
  await save(added());
  observed.researchRequired = await focus();
  await fill(added(), { ...RESEARCH, 'need.min': '3' });
  await save(added());
  observed.researchHalf = await alerts(added());
  await fill(added(), { 'need.min': '', 'forecast.expected_orders': '2' });
  await save(added());
  observed.researchHalfForecast = await alerts(added());
  await fill(added(), { 'forecast.expected_orders': '', horizon_days: '1.5' });
  await refusal(() => save(added()));
  observed.researchFraction = await alerts(added());
  await fill(added(), { horizon_days: '60', cohort_end: '2026-09-01' });
  await save(added());
  observed.researchRefused = await alerts(added());

  // Follow-ups keep their text when others are added or removed.
  await fill(added(), { cohort_end: '2026-10-31' });
  await press(added(), 'Добавить сценарий');
  await press(added(), 'Добавить сценарий');
  for (const [name, value] of Object.entries(FOLLOW_UP))
    await fill(added(), { [`action0.${name}`]: value });
  await fill(added(), {
    'action0.relationship': 'seasonal',
    'action0.min': '1',
    'action0.max': '30',
    'action1.trigger': 'Лишний',
  });
  await press(added(), 'Удалить последний сценарий');
  await press(added(), 'Добавить сценарий');
  observed.followUpAgain = await input(added(), 'action1.trigger').inputValue();
  await press(added(), 'Удалить последний сценарий');
  await fill(added(), { segment: segments[1], barriers: 'Цена' });
  await mark(added());
  await refocus();
  observed.researchKept = [await same(added()), await values(added())];
  observed.researchSaveReads = await readsOf(() => save(added()));
  observed.researchSaved = {
    texts: await lifecycle().locator('summary').allInnerTexts(),
    entry: await values(entry(0)),
    next: await values(added()),
    open: await lifecycle()
      .locator('details')
      .evaluateAll((all) => all.map((e) => e.open)),
    legends: await lifecycle().locator('legend').allInnerTexts(),
  };

  // Saving a version starts its form again; the unsaved new one stays.
  if (!(await added().evaluate((d) => d.open))) await open(added());
  await fill(added(), { trigger: 'Ещё не сохранено' });
  if (!(await entry(0).evaluate((d) => d.open))) await open(entry(0));
  await mark(entry(0));
  await fill(entry(0), { trigger: 'Скидка', 'contact.min': '0' });
  await fill(entry(0), { 'contact.max': '9' });
  const heldEntry = await holdPut(LIFECYCLE);
  await entry(0).locator('button[type=submit]').click();
  await heldEntry.reached;
  observed.entrySaving = await entry(0)
    .locator('button')
    .evaluateAll((all) => all.map((e) => e.disabled));
  heldEntry.release();
  await quiet();
  observed.entrySaved = {
    same: await same(entry(0)),
    values: await values(entry(0)),
    summary: await entry(0).locator('summary').innerText(),
    open: await entry(0).evaluate((d) => d.open),
    other: await input(added(), 'trigger').inputValue(),
  };

  // Changed in another window: a conflict, then the refresh shows the new one.
  await fill(entry(0), { barriers: 'Набрано' });
  await api(
    root + LIFECYCLE,
    'PUT',
    research(segments[1], { trigger: 'Другое окно' }),
    2,
  );
  await save(entry(0));
  observed.conflict = [
    await alerts(entry(0)),
    await input(entry(0), 'barriers').inputValue(),
  ];
  await refocus();
  observed.conflictRefreshed = [
    await alerts(entry(0)),
    await values(entry(0)),
    await input(added(), 'trigger').inputValue(),
  ];
  await fill(added(), { ...RESEARCH, segment: segments[1] });
  await save(added());
  observed.duplicate = await alerts(added());

  // The product has its own data; Unit Economics shows the saved research.
  const economics = page.locator('#unit-economics-block');
  await open(added('product'));
  await fill(added('product'), { ...RESEARCH, jtbd: job });
  observed.productSaveReads = await readsOf(() => save(added('product')));
  await open(entry(0, 'product'));
  observed.product = {
    entry: await values(entry(0, 'product')),
    texts: await lifecycle('product').locator('summary').allInnerTexts(),
    company: await lifecycle().locator('summary').allInnerTexts(),
    economics: (await economics.innerText()).split('\n').filter(Boolean),
  };
  await open(market(first));
  observed.productMarket = await values(market(first));

  // A failed background read hides the forms, the next one brings them back.
  await fill(added(), { trigger: 'Пропадёт' });
  await fill(market(), { category: 'Пропадёт' });
  let failing = true;
  await page.route(
    (u) =>
      u.pathname === `/api${root}${LIFECYCLE}` ||
      u.pathname === `/api${root}${MARKET}`,
    (route) =>
      failing && route.request().method() === 'GET'
        ? route.fulfill({
            status: 500,
            json: { error: { code: 'internal', message: 'Чтение закрыто' } },
          })
        : route.fallback(),
  );
  await refocus();
  // Failed reads are repeated a few times first.
  for (const block of [market(), lifecycle()])
    await block.getByText('Чтение закрыто').waitFor({ timeout: 30000 });
  observed.failed = [
    await alerts(market()),
    await alerts(lifecycle()),
    await page.locator('#market-assessment-company form').count(),
    await lifecycle().locator('form').count(),
  ];
  failing = false;
  await refocus();
  await lifecycle().locator('form').first().waitFor({ state: 'attached' });
  observed.recovered = [
    await values(market()),
    await input(added(), 'trigger').inputValue(),
    await market().evaluate((d) => d.open),
    await added().evaluate((d) => d.open),
  ];

  // Leaving the gate during a save does not lose it.
  await fill(market(), { category: 'Сохранено по пути' });
  const leaving = await holdPut(MARKET);
  await market().locator('button[type=submit]').click();
  await leaving.reached;
  await page.locator(`a[href="${root}/gates/starting-point"]`).first().click();
  await page.waitForURL('**/gates/starting-point*');
  leaving.release();
  await quiet();
  await page.goBack();
  await lifecycle().locator('summary').first().waitFor();
  await quiet();
  observed.left = await values(market());

  // Another product starts new forms, and so does coming back to the first.
  const choose = async (id) => {
    await page
      .getByLabel('Для какого продукта фиксируем данные?')
      .selectOption(id);
    await market(id).waitFor();
    await quiet();
  };
  await open(market(first));
  await fill(market(first), { category: 'Чужой текст' });
  if (!(await added('product').evaluate((d) => d.open)))
    await open(added('product'));
  await fill(added('product'), { trigger: 'Чужой триггер' });
  observed.switched = [];
  for (const id of [second, first]) {
    await choose(id);
    observed.switched.push({
      market: await values(market(id)),
      lifecycle: await values(lifecycle('product')),
      open: await page
        .locator(
          '[id^="market-assessment-"][open], #product-customer-lifecycle details[open]',
        )
        .count(),
    });
  }
  observed.writes = writes;
  observed.bodies = bodies;
  assert.deepEqual(errors, []);
  await context.close();
  return { observed, refusals };
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  if (process.env.GURU_JOURNEY_PRINT)
    console.log(JSON.stringify({ react, rust }, null, 1));
  assert.deepEqual(rust.observed, react.observed);
  // React sends what the API refuses, Rust refuses it with the same text.
  assert.deepEqual(react.refusals, [[422], [422]]);
  assert.deepEqual(rust.refusals, [[], []]);
  // The reference itself must show the behavior these steps look for.
  const seen = react.observed;
  assert.equal(seen.linked, true);
  assert.equal(seen.marketRequired[0], 'category');
  assert.equal(seen.marketSaved.same, true);
  assert.equal(seen.marketSaved.focus[1], 'Москва и область');
  assert.equal(seen.marketElsewhere.same, true);
  assert.equal(seen.researchKept[0], true);
  assert.equal(seen.entrySaved.same, false);
  assert.deepEqual(seen.conflictRefreshed[0], []);
  assert.deepEqual(seen.failed.slice(2), [0, 0]);
  assert.equal(seen.recovered[1], '');
  assert.equal(seen.left[0][2], 'Сохранено по пути');
  // Nothing typed for one product appears at another.
  assert(!JSON.stringify(seen.switched).includes('Чуж'));
  assert.equal(seen.entrySaved.other, 'Ещё не сохранено');
  for (const shown of [
    seen.marketNoDate,
    seen.researchHalf,
    seen.researchFraction,
    seen.conflict[0],
    seen.duplicate,
    seen.failed[0],
  ])
    assert.equal(shown.length, 1);
  console.log(
    `G01Ab journey: React and Rust observations are identical (${seen.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
