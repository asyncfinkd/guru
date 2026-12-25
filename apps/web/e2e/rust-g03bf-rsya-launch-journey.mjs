// G03Bf behavior journey of the step «Запуск» of «Яндекс Директ / РСЯ ·
// Продукт/Услуга» on the React reference and the Rust candidate against one
// isolated local API. The observed requests, bodies, statuses and values must be
// identical. The approved plan and the answers of Direct are made here.
// - the fields of the campaign, the promotion, the own estimate and the volume
//   check; a refused one keeps what was typed;
// - the checks before launch: held and refused;
// - the excluded places: copied, the starter list, added, edited, removed;
// - the groups with their ads and the links to Direct;
// - the plan: its limits, a refused approval that reads the block again, an
//   approval, the campaign of Gate 4;
// - what is remembered and the link to the goal step of Gate 2.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import {
  adLinks,
  approvedRsya,
  control,
  launchStatus,
  ownClipboard,
  seedPhrases,
} from './rust-g03-fixture.mjs';

const account = {
  email: `g03bf-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка запуска РСЯ',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await ownClipboard(context);
  const { first, second } = await seedProducts(api, root);
  await seedPhrases(api, root, first);
  const own = `${root}/products/${first}/implementation`;
  const rsya = own + '/rsya';
  const seeded = await api(rsya + '/groups', 'POST', { jtbd: 'primary' });
  await api(rsya + '/groups', 'POST', { jtbd: 'primary' });
  const [group] = seeded.rsya.groups;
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
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, request.postDataJSON()]);
    else if (
      /paid-tools|direct-|visualization|sidebar|approved-comp|business/.test(
        path,
      )
    )
      reads.push(path);
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const block = page.locator('#g4-product-paid-tools');
  const card = page.locator('#g4-product-direct-rsya');
  const row = block.locator('details', { has: card }).first();
  const launch = card
    .locator('section', {
      has: page.locator(':scope > button[aria-expanded]'),
    })
    .nth(1);
  const form = launch.locator('form').first();
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  const press = async (scope, name) => {
    await button(scope, name).click();
    await quiet();
  };
  const look = async (scope) => [
    await scope.innerText(),
    await scope.evaluate((node) =>
      [...node.querySelectorAll('button, input, select, textarea, a')].map(
        (control) => [
          control.matches('select')
            ? [...control.options].map((option) => option.text)
            : [control.innerText, control.placeholder, control.type],
          control.type === 'checkbox' ? control.checked : control.value,
          control.disabled,
          ['aria-label', 'aria-expanded', 'href', 'min', 'max', 'required']
            .map((name) => control.getAttribute(name))
            .join('|'),
        ],
      ),
    ),
  ];
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/implementation');
    const plan = page.locator('#g4-product-plan');
    await plan
      .locator('[data-plan-direction]')
      .first()
      .waitFor({ state: 'attached', timeout: 60000 });
    for (const part of [plan, block, row, card]) {
      await part.waitFor();
      if (!(await part.evaluate((node) => node.open)))
        await part.locator(':scope > summary').click();
    }
    await quiet();
  };
  const save = async (field, value) => {
    await field.fill(value);
    // Tab only moves to the next part of a date, so the field is left by hand.
    await field.press('Tab');
    await field.blur();
    await quiet();
  };
  const refuse = (code, message, status = 422) => ({
    status,
    json: { error: { code, message } },
  });
  /** Holds the next write of `path` until released, or answers it. */
  const nextWrite = async (path, answer) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      `**/api${rsya}/${path}`,
      async (route) => {
        await held;
        if (answer) await route.fulfill(answer);
        else await route.continue();
      },
      { times: 1 },
    );
    return release;
  };
  const line = (title) =>
    launch
      .locator('div.grid.border-t', {
        has: page.locator(':scope > span', { hasText: title }),
      })
      .first();
  const details = (title) =>
    launch
      .locator('details', {
        has: page.locator(':scope > summary', { hasText: title }),
      })
      .first();

  // The campaign.
  await visit();
  read();
  await launch.locator(':scope > button').click();
  await quiet();
  observed.launch = [await look(launch), read()];
  const name = line(/^2\. /).locator('input');
  await save(name, 'Платья · РСЯ');
  observed.name = [await look(launch), read()];
  (await nextWrite('field', refuse('validation', 'Проверьте название.')))();
  await save(name, 'Другое название');
  observed.nameRefused = [await look(launch), await card.innerText()];
  await save(name, '');
  await save(control(launch, 'География для всех групп'), 'Москва');
  const start = line(/^7\. /).locator('input[type=date]').first();
  await save(start, '2027-01-04');
  observed.monday = await look(launch);
  await save(start, '2027-01-05');
  observed.tuesday = [await look(launch), read()];
  const utm = line(/^9\. /).locator('input');
  await save(utm, 'utm_source=yandex&utm_campaign={campaign_id}');
  observed.utm = await look(line(/^9\. /));
  await press(launch, 'Подставить рекомендуемый');
  observed.utmRecommended = await look(line(/^9\. /));
  const promotion = line(/^10\. /);
  await promotion.locator('select').selectOption('скидка');
  await quiet();
  for (const [label, value] of [
    ['Описание промоакции', 'Скидка на примерку'],
    ['Размер скидки', '10'],
    ['Промокод', 'NIT10'],
    ['Дата начала', '2027-01-04'],
    ['Дата окончания', '2027-01-31'],
    ['Отдельная страница акции', 'https://atelier.example.com/sale'],
  ])
    await save(control(promotion, label), value);
  observed.promotion = [await look(launch), read()];

  // The strategy.
  await details(/^Как посчитано/)
    .locator(':scope > summary')
    .click();
  const estimate = control(launch, 'Своя оценка цены заявки');
  observed.volumes = [];
  await save(estimate, 'много');
  observed.volumes.push(await look(launch));
  await save(estimate, '20');
  observed.volumes.push(await look(launch));
  await save(estimate, '755,5');
  observed.estimate = [await look(launch), read()];
  const volume = details(/^Проверка объёма конверсий/);
  await volume.locator(':scope > summary').click();
  for (const [label, value] of [
    ['Начало периода', '2026-12-01'],
    ['Конец периода', '2026-12-05'],
    ['Достижений выбранной цели', '14'],
    ['Ссылка на отчёт Метрики', 'https://metrika.yandex.ru/report'],
  ]) {
    await save(control(volume, label), value);
    observed.volumes.push(await look(volume));
  }

  // Checks: a click waits for the answer, a refused one is not ticked.
  const box = (at) => launch.getByRole('checkbox').nth(at);
  const release = await nextWrite('checks');
  await box(0).click();
  await page.waitForTimeout(300);
  observed.heldCheck = [await box(0).isChecked(), await look(form)];
  release();
  await quiet();
  observed.checked = [await look(launch), read()];
  (await nextWrite('checks', refuse('validation', 'Проверьте пункт.')))();
  await box(2).click();
  await quiet();
  observed.refusedCheck = [await box(2).isChecked(), await card.innerText()];
  await box(2).click();
  await quiet();
  await box(0).click();
  await quiet();
  observed.unchecked = await look(launch);

  // The excluded places.
  const advanced = line(/^12\. /);
  await press(advanced, 'Показать стартовый список');
  observed.starter = await look(advanced);
  await press(advanced, '+ Добавить площадку');
  await press(advanced, '+ Добавить площадку');
  const place = (at) => advanced.getByPlaceholder('Площадка / домен').nth(at);
  const reason = (at) =>
    advanced.getByPlaceholder('Причина исключения').nth(at);
  await save(place(0), 'news.example.com');
  await save(reason(0), 'Случайные нажатия');
  await save(place(1), 'news.example.com');
  observed.places = [await look(launch), read()];
  await button(advanced, 'Копировать').click();
  await button(advanced, 'Скопировано').waitFor();
  observed.copied = [
    await page.evaluate(() => navigator.clipboard.readText()),
    await look(advanced),
  ];
  await page.evaluate(() => {
    navigator.clipboard.writeText = () => Promise.reject(new Error('no'));
  });
  await button(advanced, 'Скопировано').click();
  await button(advanced, 'Копировать').waitFor();
  (await nextWrite('placements/*', refuse('validation', 'Не сохранено.')))();
  await save(reason(1), 'Повтор');
  observed.placeRefused = [await look(advanced), await card.innerText()];
  await press(advanced, 'Удалить площадку');
  observed.placeRemoved = await look(advanced);

  // The groups and the links of their ads to Direct.
  const [ad] = group.ads;
  for (const edit of [
    { op: 'name', value: 'Невесты' },
    { op: 'interests', value: 'свадьба, платья;\n фата' },
    {
      op: 'audience',
      value: {
        ...group.audience,
        keywords: 'свадебное платье\nпошив',
        include: 'помолвка',
        autotargeting: false,
      },
    },
    { op: 'item', ad: ad.ad.id, list: 'headings', index: 0, value: 'Платье' },
    { op: 'item', ad: ad.ad.id, list: 'texts', index: 0, value: 'За месяц' },
    { op: 'item', ad: ad.ad.id, list: 'callouts', index: 0, value: 'Сами' },
    { op: 'cta', ad: ad.ad.id, value: 'order' },
    { op: 'ad_add' },
  ])
    await api(`${rsya}/groups/${group.id}`, 'PUT', edit);
  await visit();
  observed.remembered = [await look(launch), read()];
  const groups = launch.locator('details', {
    has: page.locator(':scope > summary', { hasText: /^Шаг 2 · Группа/ }),
  });
  await groups.first().locator(':scope > summary').click();
  await groups.nth(1).locator(':scope > summary').click();
  observed.groups = await look(launch);
  await page.route(`**/api${root}/implementation/direct-ad-links/**`, (route) =>
    route.fulfill({ json: adLinks() }),
  );
  await page.route(`**/api${own}/direct-status/rsya`, (route) =>
    route.fulfill({ json: launchStatus() }),
  );
  await press(groups.first(), 'Связь с объявлением Директа');
  observed.links = [await look(groups.first()), read()];

  // The plan. A click that the browser refuses sends nothing.
  const field = (label) => control(form, label);
  await field('Начало периода плана').fill('2027-02-10');
  await field('Конец периода плана').fill('2027-02-02');
  observed.budgets = [];
  for (const value of ['0', '1,234', 'много', ' 15100,5 ']) {
    await field('Бюджет на весь период').fill(value);
    observed.budgets.push(await look(form));
  }
  await field('Конец периода плана').fill('');
  observed.halfPeriod = await look(form);
  let approve = (json) => approvedRsya(json.rsya, first);
  await page.route(`**/api${own}/paid-tools`, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    approve(json);
    await route.fulfill({ response, json });
  });
  await visit();
  observed.approved = [await look(launch), read()];
  await field('Конец периода плана').fill('2027-01-01');
  observed.wrongPeriod = await look(form);
  await field('Конец периода плана').fill('2027-02-10');
  await field('Бюджет на весь период').fill('20000');
  (
    await nextWrite(
      'plan-versions',
      refuse('conflict', 'Источники изменились.', 409),
    )
  )();
  await press(form, 'Утвердить план');
  observed.conflict = [await look(form), await card.innerText(), read()];
  approve = (json) => {
    approvedRsya(json.rsya, first);
    const { approved } = json.rsya.plan;
    approved.id = '0198f000-0000-7000-8000-0000000000b3';
    Object.assign(approved.snapshot, {
      budget: '20000',
      comparison: null,
      period: { start: '2027-01-04', end: '2027-02-10' },
    });
  };
  const current = await page.evaluate(
    (path) => fetch(path).then((answer) => answer.json()),
    '/api' + own + '/paid-tools',
  );
  read();
  (await nextWrite('plan-versions', { json: current }))();
  await press(form, 'Утвердить план');
  observed.approval = [await look(form), await card.innerText(), read()];
  await page.route(
    `**/api${root}/evaluation/approved-comparisons?**`,
    (route) => route.fulfill({ json: [] }),
  );
  await line(/^7\. /).locator('details > summary').last().click();
  await quiet();
  observed.campaigns = [await look(line(/^7\. /)), read()];

  // The goal step of Gate 2.
  await launch.getByRole('link', { name: 'Открыть шаг 2' }).click();
  await page.waitForURL(/traffic-readiness/);
  const goal = page.locator('#g2-product-yandex-metrika-goal');
  await goal.waitFor();
  await quiet();
  await page.waitForTimeout(500);
  observed.goal = [
    page.url().replace(/.*\/gates/, ''),
    await goal.evaluate((node) => Math.round(node.getBoundingClientRect().top)),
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
  assert.match(react.nameRefused[1], /Проверьте название/);
  assert.deepEqual([react.heldCheck[0], react.refusedCheck[0]], [false, false]);
  assert.match(react.places[0][0], /Повторяет другую площадку/);
  assert.match(react.conflict[1], /Источники изменились/);
  assert.match(react.approval[0][0], /20\s000,00/);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G03Bf journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
