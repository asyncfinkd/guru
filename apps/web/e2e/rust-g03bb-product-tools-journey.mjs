// G03Bb behavior journey of «Платные инструменты продукта» on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical. The Search and РСЯ
// cards, which come later, are hidden on the reference.
// - «Мастер кампаний»: fields saved when left, unchanged ones not, a held
//   select, a refused value, the segment and its JTBD;
// - VK Ads: the fields of every stage, a refused date, the stage status, plans
//   of the formats, creative cards added, changed and removed, the launch;
// - the campaign card of VK Ads, whose values reach the stages;
// - remembered details, channels that Gate 0 does not need, another product.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import { seedPortraits, seedSegments } from './rust-g01ad-fixture.mjs';
import { UNPORTED, control, setChannels } from './rust-g03-fixture.mjs';

const account = {
  email: `g03bb-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка инструментов',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await page.addInitScript((unported) => {
    document.addEventListener('DOMContentLoaded', () => {
      const style = document.createElement('style');
      style.textContent = `${unported} { display: none !important; }`;
      document.head.append(style);
    });
  }, UNPORTED);
  const { first, second } = await seedProducts(api, root);
  // Portraits of Gate 1: with a Gate 0 segment and offer, with own values, bare.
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
        .replaceAll(segments[1], ':guests')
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
    else if (/paid-tools|\/vk$|visualization|sidebar/.test(path))
      reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const block = page.locator('#g4-product-paid-tools');
  const master = page.locator('#g4-product-direct-master');
  const target = page.locator('#g4-product-vk-target');
  const vk = block
    .locator('details', {
      has: page.locator(':scope > summary', { hasText: /Лента, клипы/ }),
    })
    .last();
  const inside = (title) =>
    vk
      .locator('details', {
        has: page.locator(':scope > summary', { hasText: new RegExp(title) }),
      })
      .last();
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  /** A field of a stage; the campaign card after them has some of the names. */
  const stageField = (label) => vk.getByLabel(label, { exact: true }).first();
  const openAll = (scope) =>
    scope.evaluate((node) => {
      node.open = true;
      for (const details of node.querySelectorAll('details'))
        details.open = true;
    });
  const controls = (scope) =>
    scope.evaluate(
      (node, unported) =>
        [...node.querySelectorAll('button, input, select, textarea, progress')]
          .filter((control) => !control.closest(unported))
          .map((control) => [
            control.matches('select')
              ? [...control.options].map((option) => option.text)
              : [control.type, control.innerText, control.placeholder],
            control.type === 'checkbox' ? control.checked : control.value,
            control.disabled,
            control.getAttribute('aria-invalid'),
            control.getAttribute('aria-label'),
          ]),
      UNPORTED,
    );
  const look = async (scope) => [
    await scope.innerText(),
    await controls(scope),
  ];
  const details = () =>
    block.evaluate(
      (node, unported) =>
        [node, ...node.querySelectorAll('details')]
          .filter((item) => !item.closest(unported))
          .map((item) => [item.id, item.innerText.split('\n')[0], item.open]),
      UNPORTED,
    );
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/implementation');
    const plan = page.locator('#g4-product-plan');
    await plan
      .locator('[data-plan-direction]')
      .first()
      .waitFor({ state: 'attached', timeout: 60000 });
    if (!(await plan.evaluate((node) => node.open)))
      await plan.locator(':scope > summary').click();
    if (!(await block.evaluate((node) => node.open)))
      await block.locator(':scope > summary').click();
    await quiet();
  };
  /** Fills a field and leaves it with Tab. */
  const save = async (field, value) => {
    await field.fill(value);
    // Tab only moves to the next part of a date, so the field is left by hand.
    await field.press('Tab');
    await field.blur();
    await quiet();
  };
  /** Answers the next write of `path` after `release`, or refuses it. */
  const nextWrite = async (path, refused) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      `**/api${root}/products/${first}/implementation/${path}`,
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

  // «Мастер кампаний».
  await visit();
  observed.closed = [await details(), await look(block), read()];
  await block
    .locator('details', {
      has: page.locator(':scope > summary', { hasText: /Баннер, видео/ }),
    })
    .first()
    .locator(':scope > summary')
    .click();
  await master.locator(':scope > summary').click();
  observed.master = await look(master);
  const name = control(master, 'Название кампании');
  await name.focus();
  await name.press('Tab');
  await quiet();
  observed.untouched = [bodies.length, read()];
  await save(name, 'Свадьба · осень');
  await save(control(master, 'Оффер / цель'), 'Дать охват\nи записать');
  observed.named = [await look(master), read()];
  const release = await nextWrite('master/field');
  await control(master, 'Решение').selectOption('hold');
  await page.waitForTimeout(300);
  observed.held = await look(master);
  release();
  await quiet();
  observed.hold = await look(master);
  await control(master, 'Решение').selectOption('launched');
  await quiet();
  await control(master, 'Статус запуска').selectOption('paused');
  await quiet();
  observed.launched = await look(master);
  (await nextWrite('master/field', 'Слишком длинное значение.'))();
  await save(control(master, 'UTM'), 'utm_source=yandex');
  observed.refused = await look(master);
  await save(control(master, 'Бюджет'), '30 000');
  observed.recovered = await look(master);
  await control(master, 'Сегмент аудитории').selectOption(segments[0]);
  await quiet();
  observed.segment = [await look(master), read()];
  await save(control(master, 'География'), 'Казань');
  observed.geography = await look(master);
  await control(master, 'Сегмент аудитории').selectOption('');
  await quiet();
  observed.noSegment = await look(master);

  // The stages of VK Ads.
  await vk.locator(':scope > summary').click();
  observed.vkClosed = await look(vk);
  await openAll(vk);
  observed.vk = await look(vk);
  await save(control(target, 'Оффер / цель'), 'Охват невест');
  await control(target, 'Сегмент аудитории').selectOption(segments[1]);
  await quiet();
  await control(target, 'Решение').selectOption('prepare');
  await quiet();
  observed.target = [await look(vk), read()];
  const labels = await vk
    .locator('select[aria-label], input[aria-label], textarea[aria-label]')
    .evaluateAll((nodes) =>
      nodes
        .filter((node) => !node.getAttribute('aria-label').startsWith('План:'))
        .map((node) => [
          node.getAttribute('aria-label'),
          node.tagName,
          node.type,
        ]),
    );
  observed.labels = labels;
  observed.fields = [];
  for (const [label, tag, type] of labels) {
    const field = stageField(label);
    if (tag === 'SELECT') {
      const options = await field
        .locator('option')
        .evaluateAll((nodes) => nodes.map((node) => node.value));
      if (options.length > 1) await field.selectOption(options[1]);
      await quiet();
    } else if (type === 'checkbox') {
      await field.click();
      await quiet();
    } else {
      const value = {
        number: '1200.5',
        date: '2026-12-31',
        url: 'https://atelier.example.com/vk',
      }[type];
      await save(field, value ?? 'Значение: ' + label);
    }
    observed.fields.push([
      label,
      await field.evaluate((node) =>
        node.type === 'checkbox' ? node.checked : node.value,
      ),
    ]);
  }
  observed.filled = [await look(vk), read()];
  (await nextWrite('vk/field', 'Проверьте дату.'))();
  await save(stageField('Конец периода'), '2026-12-01');
  observed.refusedDate = await look(vk);
  await save(stageField('Возраст'), '');
  const override = inside('Размещения').getByLabel('Статус этапа');
  observed.overrides = [];
  for (const value of ['problem', 'not_required', 'needs_attention', 'auto']) {
    await override.selectOption(value);
    await quiet();
    observed.overrides.push(await inside('Размещения').innerText());
  }

  // Plans, creative cards and the launch.
  const plan = stageField('План: Изображение');
  observed.plans = [];
  for (const value of ['2', '3.7', '-4', '', '2']) {
    await save(plan, value);
    observed.plans.push([value, await plan.inputValue(), bodies.length]);
  }
  await button(vk, '+ Креатив').click();
  await quiet();
  const cards = vk.locator('details', {
    has: page.getByText('Удалить карточку'),
  });
  const card = cards.filter({ hasText: 'Удалить карточку' }).last();
  observed.added = await look(card);
  for (const [label, value] of [
    ['Креативный угол', 'Скорость'],
    ['Визуал', 'https://atelier.example.com/v.mp4'],
    ['Текст', 'Сошьём за\nтри недели'],
    ['Заголовок', 'Платье к дате'],
    ['Destination URL', 'https://atelier.example.com/vk'],
    ['Бюджет', '5000'],
    ['Потрачено', '1200.5'],
    ['Результат', '14 заявок'],
  ])
    await save(control(card, label), value);
  await control(card, 'Формат').selectOption('image');
  await quiet();
  await control(card, 'Статус').selectOption('ready');
  await quiet();
  observed.creative = await look(vk);
  await save(control(card, 'Destination URL'), '');
  observed.inherited = await look(card);
  await button(vk, 'Создать из идеи').click();
  await button(vk, '+ Креатив').click();
  await quiet();
  observed.second = [await details(), await look(vk)];
  observed.questions = [];
  for (const accept of [false, true]) {
    page.once('dialog', (dialog) => {
      observed.questions.push(dialog.message());
      return accept ? dialog.accept() : dialog.dismiss();
    });
    await button(card, 'Удалить карточку').click();
    await quiet();
    observed.questions.push(await look(vk));
  }
  for (const name of ['Готово к запуску', 'Зафиксировать запуск']) {
    const press = button(vk, name);
    if (await press.isEnabled()) await press.click();
    await quiet();
  }
  observed.launch = [await look(vk), read()];

  // What is remembered, and the channels of Gate 0.
  await master.locator(':scope > summary').click();
  await quiet();
  await visit();
  observed.remembered = [await details(), await look(block)];
  observed.channels = [];
  for (const statuses of [
    { 'direct-rsya': 'not_needed' },
    { 'direct-master': 'not_needed', 'direct-search': 'works' },
    { 'direct-search': 'not_needed', 'direct-rsya': 'broken' },
    { 'vk-target': 'not_needed' },
    {
      'direct-rsya': 'not_needed',
      'direct-master': 'not_needed',
      'vk-target': 'not_needed',
    },
  ]) {
    await setChannels(api, root, statuses);
    await visit();
    observed.channels.push([await details(), await look(block)]);
  }
  await setChannels(api, root, { 'direct-rsya': 'not_needed' });
  await page.evaluate(() => localStorage.clear());
  await visit();
  observed.onlyMaster = [await details(), await look(block)];

  // Another product has its own values.
  read();
  await page
    .getByLabel('Для какого продукта фиксируем данные?')
    .selectOption({ label: 'Вечернее платье' });
  await quiet();
  await visit();
  observed.otherProduct = [await details(), await look(block), read()];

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
  assert.equal(react.untouched[0], 0);
  assert.match(react.refused[0], /Слишком длинное значение/);
  assert.match(react.refusedDate[0], /Проверьте дату/);
  assert.ok(react.labels.length > 25);
  assert.equal(react.questions.length, 4);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G03Bb journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
