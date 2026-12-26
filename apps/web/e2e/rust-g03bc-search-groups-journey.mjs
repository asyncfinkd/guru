// G03Bc behavior journey of «Яндекс Директ / Поиск · Продукт/Услуга» with its
// first step on the React reference and the Rust candidate against one isolated
// local API. The observed requests, bodies, statuses and values must be
// identical. What Direct knows of a group is answered here; the steps «Запуск»
// and «План» come later and are hidden on the reference.
// - the audience: the segment and the targeting fields;
// - groups of two JTBD: created, opened, copied, fixed and removed;
// - phrases: filters, moved, excluded and restored, the copy button;
// - the editor: minus phrases, ads, callouts, quick links, limits, the desired
//   leads; held and refused saves;
// - the facts of Direct, read again and refused; what is remembered.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedPortraits, seedSegments } from './rust-g01ad-fixture.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import {
  PHRASES,
  UNPORTED,
  control,
  directGroups,
  ownClipboard,
  seedPhrases,
} from './rust-g03-fixture.mjs';

const account = {
  email: `g03bc-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Поиска',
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
  await page.addInitScript((unported) => {
    document.addEventListener('DOMContentLoaded', () => {
      const style = document.createElement('style');
      style.textContent = `${unported} { display: none !important; }`;
      document.head.append(style);
    });
  }, UNPORTED);
  const { first, second } = await seedProducts(api, root);
  const segments = await seedPortraits(
    api,
    root,
    await seedSegments(api, root),
  );
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(segments[0], ':brides')
        .replaceAll(root, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id'),
    );
  const observed = {};
  const bodies = [];
  let reads = [];
  /** The API reads no old group and `null` alike: React omits it, Rust does not. */
  const body = (path, request) => {
    const json = request.postDataJSON();
    return path.endsWith('/phrase') ? { move_from: null, ...json } : json;
  };
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, body(path, request)]);
    // Links and the status of a launch are read by the next step only.
    else if (/paid-tools|direct-ad-links|visualization|sidebar/.test(path))
      reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const block = page.locator('#g4-product-paid-tools');
  const card = page.locator('#g4-product-direct-search');
  const step = card.locator('section', {
    has: page.locator(':scope > button[aria-expanded]'),
  });
  const groups = card.locator('[id^=product-search-group-]');
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  const press = async (scope, name) => {
    await button(scope, name).click();
    await quiet();
  };
  const controls = (scope) =>
    scope.evaluate(
      (node, unported) =>
        [...node.querySelectorAll('button, input, select, textarea')]
          .filter((control) => !control.closest(unported))
          .map((control) => [
            control.matches('select')
              ? [...control.options].map((option) => option.text)
              : [control.innerText, control.placeholder, control.maxLength],
            control.value,
            control.disabled,
            control.getAttribute('aria-label'),
          ]),
      UNPORTED,
    );
  const look = async (scope) => [
    await scope.innerText(),
    await controls(scope),
  ];
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/implementation');
    const plan = page.locator('#g4-product-plan');
    await plan
      .locator('[data-plan-direction]')
      .first()
      .waitFor({ state: 'attached', timeout: 60000 });
    for (const part of [plan, block, card]) {
      await part.waitFor();
      if (!(await part.evaluate((node) => node.open)))
        await part.locator(':scope > summary').click();
    }
    await quiet();
  };
  /** Fills a field and leaves it with Tab. */
  const save = async (field, value) => {
    await field.fill(value);
    await field.press('Tab');
    await quiet();
  };
  /** Holds the next write of `path` until released, or refuses it. */
  const nextWrite = async (path, refused) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      `**/api${root}/products/${first}/implementation/search/${path}`,
      async (route) => {
        await held;
        if (!refused) return route.continue();
        await route.fulfill({
          status: 422,
          json: {
            error: { code: 'validation', message: refused, field: 'value' },
          },
        });
      },
      { times: 1 },
    );
    return release;
  };

  // Without phrases and JTBD, then the audience.
  await visit();
  observed.empty = await look(card);
  await step.first().locator(':scope > button').click();
  await quiet();
  observed.emptyStep = [await look(card), read()];
  await seedPhrases(api, root, first);
  await visit();
  await card
    .locator('details', {
      has: page.locator(':scope > summary', {
        hasText: /Настройки поиска аудитории/,
      }),
    })
    .first()
    .evaluate((node) => {
      node.open = true;
    });
  await control(card, 'Сегмент').selectOption(segments[0]);
  await quiet();
  await save(control(card, 'География'), 'Москва');
  observed.audience = [await look(card), read()];

  // Groups.
  const jobs = card.locator('details', {
    has: page.locator(':scope > summary', { hasText: /^JTBD \d/ }),
  });
  await jobs.first().locator(':scope > summary').click();
  observed.job = await look(jobs.first());
  await press(jobs.first(), '+ Создать группу объявлений');
  observed.created = [await look(card), read()];
  const group = groups.first();
  const filters = group.locator('select');
  observed.filters = [];
  for (const [index, value] of [
    [0, 'unknown'],
    [0, 'low'],
    [0, 'high'],
    [0, 'medium'],
    [0, 'all'],
    [1, 'commercial'],
    [1, 'unknown'],
    [1, 'all'],
  ]) {
    await filters.nth(index).selectOption(value);
    observed.filters.push([
      value,
      await group.locator('table').first().innerText(),
    ]);
  }
  await press(group, 'Исключить');
  observed.excluded = await look(group);
  await group.locator('details > summary').last().click();
  await press(group, 'Вернуть');
  observed.restored = await look(group);
  await press(group, 'Добавить');
  observed.phraseBack = await look(group);

  // The editor.
  const field = (label, at = 0) =>
    group.getByLabel(label, { exact: true }).nth(at);
  await save(field('Минус-фразы этой группы'), 'прокат\nбу');
  await press(group, '+ Добавить объявление');
  for (const [at, title, extra, text] of [
    [0, 'Платье к вашей дате', 'Две примерки', 'Сошьём за три недели'],
    [1, 'Свадебное ателье', '', 'Подгоним по фигуре'],
  ]) {
    await save(field('Заголовок (≤ 56)', at), title);
    await save(field('Доп. заголовок (≤ 30)', at), extra);
    await save(field('Текст (≤ 81)', at), text);
  }
  observed.ads = [await look(group), read()];
  for (const [at, text] of [
    'Ручная работа',
    'На заказ',
    'Ручная работа',
    'Две примерки включены',
    'Подгонка после года',
  ].entries()) {
    if (!(await field(`Уточнение ${at + 1}`).count()))
      await press(group, '+ Добавить уточнение');
    await save(field(`Уточнение ${at + 1}`), text);
  }
  observed.callouts = await look(group);
  await field('Уточнение 1')
    .locator('xpath=../../..')
    .getByRole('button')
    .click();
  await quiet();
  observed.calloutRemoved = await look(group);
  await press(group, '+ Добавить быструю ссылку');
  for (const [label, value] of [
    ['Заголовок (≤ 30)', 'Примерка'],
    ['Описание (≤ 60)', 'Запись на удобный день'],
    ['Ссылка', 'https://atelier.example.com/try'],
  ])
    await save(field(label), value);
  observed.sitelinks = await look(group);
  const typing = field('Заголовок (≤ 56)');
  // Coming here saves the field left behind; that answer must not cross the next.
  await typing.focus();
  await quiet();
  await typing.fill('Я'.repeat(60));
  observed.typed = await controls(group);
  const release = await nextWrite('groups/*');
  await typing.press('Tab');
  await page.waitForTimeout(300);
  observed.held = await look(group);
  release();
  await quiet();
  observed.long = await look(group);
  await save(field('Заголовок (≤ 56)'), 'Платье к вашей дате');
  (await nextWrite('groups/*', 'Проверьте текст.'))();
  await save(field('Текст (≤ 81)'), 'Другой текст');
  observed.refused = await look(card);
  await save(field('Текст (≤ 81)'), 'Сошьём за три недели');
  observed.leads = [];
  for (const value of ['10', '1000', '-1', 'много', '']) {
    await save(field('Желаемое количество заявок за 30 дней'), value);
    observed.leads.push([value, await look(group)]);
  }
  await save(field('Желаемое количество заявок за 30 дней'), '5');
  await control(group, 'Сценарий').selectOption('optimistic');
  await quiet();
  observed.scenario = [await look(card), read()];
  const copy = group.getByRole('button', { name: /Копировать все фразы/ });
  await copy.click();
  await group.getByRole('button', { name: 'Скопировано' }).waitFor();
  observed.copied = [
    await page.evaluate(() => navigator.clipboard.readText()),
    await group.getByRole('status').last().innerText(),
  ];
  await copy.waitFor();
  await page.evaluate(() => {
    navigator.clipboard.writeText = () => Promise.reject(new Error('no'));
  });
  await copy.click();
  await group.getByText('Не удалось скопировать').waitFor();
  observed.notCopied = await look(group);

  // A copy of the group takes a phrase; fixed groups keep theirs.
  await press(group, 'Дублировать');
  observed.duplicated = await look(card);
  const other = groups.nth(1);
  await press(other, 'Редактировать');
  await press(other, 'Перенести в эту группу');
  observed.moved = await look(card);
  await press(other, 'Убрать из группы');
  observed.unassigned = await look(card);
  await press(group, 'Редактировать');
  await press(group, 'Добавить');
  await group
    .getByRole('button', { name: 'Зафиксировать группу' })
    .last()
    .click();
  await quiet();
  observed.fixed = [await look(card), read()];
  await press(other, 'Редактировать');
  observed.fixedElsewhere = await look(other);
  await press(group, 'Редактировать');
  observed.locked = await look(group);
  await press(group, 'Вернуть в редактирование');
  await press(group, 'Зафиксировать группу');
  await press(other, 'Удалить');
  observed.removed = [await look(card), read()];

  // The second JTBD, and what is remembered.
  await jobs.nth(1).locator(':scope > summary').click();
  await press(jobs.nth(1), '+ Создать группу объявлений');
  await visit();
  observed.remembered = [
    await look(card),
    await card.evaluate((node) =>
      [...node.querySelectorAll('details')].map((item) => item.open),
    ),
  ];
  await press(groups.nth(1), 'Удалить группу');
  observed.lastRemoved = await look(card);

  // The facts of Direct.
  let answer = directGroups();
  await page.route(
    `**/api${root}/implementation/direct-ad-links/**`,
    (route) => (answer ? route.fulfill({ json: answer }) : route.fallback()),
  );
  await visit();
  await press(group, 'Редактировать');
  read();
  const ads = group.locator('summary', { hasText: /^Объявления · / });
  await ads.click();
  observed.direct = await look(group);
  answer = { ...directGroups() };
  answer.search_groups.pop();
  answer.search_groups[0].checked_at = '2026-12-21T07:05:09Z';
  await press(group, 'Обновить из Директа');
  observed.directAgain = [await look(group), read()];
  answer = null;
  await page.route(
    `**/api${root}/implementation/direct-ad-links/**from_direct=true**`,
    (route) =>
      route.fulfill({
        status: 502,
        json: { error: { code: 'upstream', message: 'Директ не ответил.' } },
      }),
  );
  await press(group, 'Обновить из Директа');
  observed.directRefused = [await look(group), read()];

  observed.bodies = [...bodies];
  observed.writes = [...writes];
  observed.errors = [...errors];
  if (origin === origins.rust) {
    // React applies delayed whole-card responses out of order. Leptos keeps
    // the second edit queued until the first response has been applied.
    const unlock = button(group, 'Вернуть в редактирование');
    if (await unlock.count()) await press(group, 'Вернуть в редактирование');
    const title = field('Заголовок (≤ 56)');
    const text = field('Текст (≤ 81)');
    const productPath = `${root}/products/${first}/implementation`;
    const path = `**/api${productPath}/search/groups/*`;
    const firstSaved = Promise.withResolvers();
    const releaseFirst = Promise.withResolvers();
    let sent = 0;
    await page.route(path, async (route) => {
      sent += 1;
      if (sent !== 1) return route.continue();
      const response = await route.fetch();
      firstSaved.resolve();
      await releaseFirst.promise;
      await route.fulfill({ response });
    });
    try {
      await title.fill('Первое сохранение');
      await title.press('Tab');
      await firstSaved.promise;
      await text.fill('Второе сохранение');
      await text.press('Tab');
      await page.evaluate(
        () => new Promise((resolve) => requestAnimationFrame(resolve)),
      );
      assert.equal(sent, 1, 'The second edit waits for the first response');
    } finally {
      releaseFirst.resolve();
    }
    await quiet();
    await page.unroute(path);
    assert.equal(sent, 2);
    const { search } = await api(`${productPath}/paid-tools`);
    const [ad] = search.jtbd[0].groups[0].ads;
    assert.deepEqual(
      [ad.title, ad.text],
      ['Первое сохранение', 'Второе сохранение'],
    );
    assert.deepEqual(
      [await title.inputValue(), await text.inputValue()],
      [ad.title, ad.text],
    );
  }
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
  assert.equal(react.filters.length, 8);
  assert.match(react.refused[0], /Проверьте текст/);
  assert.ok(react.copied[0].includes(PHRASES[1]));
  assert.match(react.directRefused[0][0], /Директ не ответил/);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log(
    'G03Bc journey: React and Rust observations are identical. Queued Leptos saves passed.',
  );
} finally {
  await browser.close();
}
