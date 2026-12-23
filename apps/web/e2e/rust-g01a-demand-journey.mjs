// G01Aa behavior journey of Gate 1 «Спрос · Компания» on the React reference
// and the Rust candidate against one isolated local API. The observed requests,
// statuses, files, texts, focus and values must be identical.
// - summary button, remembered order, metric saves in sequence;
// - a save that moves rows while another cell is typed in, or while a button is
//   pressed; text typed during a refresh; a value, a row and
//   phrases changed in another window;
// - Wordstat form: native validation, server error, save, stale default values,
//   withdrawal;
// - add, remove, CSV and XLSX import with their errors, export, copy;
// - a failed read, going back with an unsaved cell, and a save queued by the
//   click that leaves the gate.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import {
  openGate0,
  origins,
  pressDuringRefresh,
  register,
} from './rust-g00-gate0-page.mjs';
import { xlsx } from './xlsx-fixture.mjs';

const account = {
  email: `g01aa-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 1',
};
const browser = await chromium.launch();
const HEADER =
  'Ключевое слово;Показы в месяц;Количество запросов;Переходы в месяц;Цена клика;Ставка;Бюджет';

async function journey(origin) {
  const { context, page, errors, writes, api, root, blur, settle, quiet } =
    await openGate0(browser, origin, account, 'Ателье «Нить» 24/7');
  const observed = {};
  const metric = (key, name, value) =>
    api(root + '/company-demand/metric', 'PUT', { key, metric: name, value });
  await api(root + '/keywords/import', 'POST', {
    mode: 'add',
    entries: ['Пошив платья', 'ателье на дому', 'ремонт, одежды', 'лекала'].map(
      (value) => ({ value, source: 'manual', status: 'confirmed' }),
    ),
  });
  await metric('пошив платья', 'query_count', '100');
  await metric('ателье на дому', 'query_count', '1 200,5');
  await metric('ремонт одежды', 'query_count', '30');

  const demandReads = [];
  page.on('request', (request) => {
    if (
      request.method() === 'GET' &&
      request.url().endsWith(root + '/company-demand')
    )
      demandReads.push(request.url());
  });
  const url = origin + root + '/gates/analytics';
  const block = page.locator('#analytics-company-demand');
  const rows = block.locator('details', { hasText: 'Показать строки' });
  const table = rows.locator('.overflow-x-auto > div > div');
  const phrases = () =>
    table
      .locator('span:first-child')
      .evaluateAll((all) =>
        all.filter((e) => e.closest('.break-words')).map((e) => e.innerText),
      );
  const row = (phrase) =>
    table.filter({ has: page.getByText(phrase, { exact: true }) });
  const cell = (phrase, name) =>
    page.getByLabel(`${phrase} · ${name}`, { exact: true });
  const QUERIES = 'Примерное количество запросов';
  const alerts = () => block.getByRole('alert').allInnerTexts();
  const refocus = () =>
    page.evaluate(() => {
      window.dispatchEvent(new Event('focus'));
      window.dispatchEvent(new Event('visibilitychange'));
      document.dispatchEvent(new Event('visibilitychange'));
    });
  const answered = (path, method) =>
    page.waitForResponse(
      (r) => r.request().method() === method && r.url().endsWith(root + path),
    );
  /** Hold the next request of this method and path until released. */
  const holdNext = async (path, method) => {
    let release;
    let arrived;
    const held = new Promise((resolve) => (release = resolve));
    const reached = new Promise((resolve) => (arrived = resolve));
    let holding = true;
    await page.route('**/api' + root + path, async (route) => {
      if (!holding || route.request().method() !== method)
        return route.fallback();
      holding = false;
      arrived();
      await held;
      return route.continue();
    });
    return { release, reached };
  };

  await page.goto(url);
  await block.waitFor({ timeout: 60000 });
  const unrated = block.getByRole('button', { name: /Без оценки/ });
  await unrated.waitFor();
  await quiet();
  observed.summary = await block.locator(':scope > summary').innerText();
  await unrated.click();
  observed.openAfterUnrated = await block.evaluate((d) => d.open);
  observed.readsBeforeOpen = demandReads.length;
  await block.locator(':scope > summary').click();
  await rows.locator(':scope > summary').click();
  await settle();
  const sort = rows.getByRole('combobox');
  observed.order = { default: await phrases() };
  for (const value of ['asc', 'none']) {
    await sort.selectOption(value);
    observed.order[value] = await phrases();
  }
  await page.reload();
  await rows.waitFor();
  await quiet();
  observed.reloaded = {
    order: await phrases(),
    sort: await sort.inputValue(),
    open: await rows.evaluate((d) => d.open),
    stored: await page.evaluate(() =>
      Object.entries(localStorage)
        .filter(([key]) => /demand/.test(key))
        .map(([key, value]) => [key.replace(/[0-9a-f-]{36}/g, ':id'), value])
        .sort(),
    ),
  };
  await sort.selectOption('desc');

  // Two edits in a row; the answer of a save is the block, so it is not reread.
  const reads = demandReads.length;
  await cell('лекала', 'Объём показов/мес').fill('  500 ');
  await cell('лекала', 'Переходы/мес').fill('20');
  await cell('лекала', 'Цена клика, руб.').fill('15,5');
  await blur();
  await quiet();
  observed.metrics = {
    values: await row('лекала')
      .locator('textarea')
      .evaluateAll((all) => all.map((e) => e.value)),
    totals: await block.locator('.font-medium.bg-canvas').innerText(),
    summary: await block.locator(':scope > summary').innerText(),
    reads: demandReads.length - reads,
  };

  // The saved count moves its row while the next cell is typed in.
  const held = await holdNext('/company-demand/metric', 'PUT');
  await cell('ремонт, одежды', QUERIES).fill('5000');
  await page.keyboard.press('Tab');
  await held.reached;
  await page.keyboard.type('1234');
  await page.keyboard.press('ArrowLeft');
  const typed = writes.length;
  held.release();
  await page.waitForFunction(
    () =>
      document.querySelector('#analytics-company-demand textarea').ariaLabel ===
      'ремонт, одежды · Объём показов/мес',
  );
  await quiet();
  const focus = () =>
    page.evaluate(() => ({
      label: document.activeElement?.ariaLabel,
      value: document.activeElement?.value,
      caret: document.activeElement?.selectionStart,
    }));
  observed.moved = {
    order: await phrases(),
    focus: await focus(),
    writes: writes.length - typed,
  };
  await page.keyboard.type('9');
  await blur();
  await quiet();
  observed.movedSaved = await cell(
    'ремонт, одежды',
    'Переходы/мес',
  ).inputValue();

  // A button pressed while the save of the blurred cell reorders the rows. The
  // first two presses move the pressed row away from the pointer, the others
  // reorder rows below and above it.
  observed.pressed = [];
  for (const [edited, value, phrase] of [
    ['лекала', '6000', 'ателье на дому'],
    ['лекала', '4000', 'ремонт, одежды'],
    ['Пошив платья', '2000', 'ремонт, одежды'],
    ['лекала', '7000', 'ателье на дому'],
  ]) {
    const button = row(phrase).getByRole('button').first();
    await cell(edited, QUERIES).fill(value);
    const press = await pressDuringRefresh(page, root, quiet, button);
    const opened = await row(phrase).locator('form').count();
    observed.pressed.push({ ...press, opened, order: await phrases() });
    if (opened) await button.click();
  }

  // Typed while a refresh runs: kept. Changed in another window: replaced.
  await cell('лекала', 'Ставка, руб.').fill('7');
  await cell('ателье на дому', 'Ставка, руб.').focus();
  await page.keyboard.type('не');
  await quiet();
  await page.keyboard.type('т');
  observed.typedDuringRefresh = await focus();
  await metric('ателье на дому', 'vol', '77');
  let reread = answered('/company-demand', 'GET');
  await api(root + '/company-demand');
  await page.clock.install();
  await page.clock.fastForward(31000);
  await refocus();
  await reread;
  await page.clock.resume();
  await quiet();
  observed.otherCellChanged = await focus();
  await metric('ателье на дому', 'bid', '42');
  reread = answered('/company-demand', 'GET');
  await page.clock.fastForward(31000);
  await refocus();
  await reread;
  await quiet();
  observed.sameCellChanged = await focus();
  // Its row removed in another window while it holds an unsaved text.
  await page.keyboard.type('5');
  const beforeRemoval = writes.length;
  await api(root + '/company-demand/keywords/remove', 'POST', {
    key: 'ателье на дому',
  });
  reread = answered('/company-demand', 'GET');
  await page.clock.fastForward(31000);
  await refocus();
  await reread;
  await quiet();
  observed.removedElsewhere = {
    order: await phrases(),
    writes: writes.slice(beforeRemoval),
    alerts: await alerts(),
  };

  // A phrase replaced by another one there: the rows around stay as they are.
  await cell('Пошив платья', 'Ставка, руб.').fill('88');
  const beforeReplace = writes.length;
  await api(root + '/company-demand/keywords/remove', 'POST', {
    key: 'ремонт одежды',
  });
  await api(root + '/company-demand/keywords', 'POST', {
    value: 'ремонт, одежды',
  });
  await api(root + '/company-demand/keywords', 'POST', { value: 'подгонка' });
  await api(root + '/company-demand/keywords/remove', 'POST', {
    key: 'лекала',
  });
  await api(root + '/company-demand/keywords', 'POST', { value: 'лекала' });
  reread = answered('/company-demand', 'GET');
  await page.clock.fastForward(31000);
  await refocus();
  await reread;
  await quiet();
  observed.replacedElsewhere = {
    order: await phrases(),
    focus: await focus(),
    writes: writes.length - beforeReplace,
  };
  await api(root + '/company-demand/keywords/remove', 'POST', {
    key: 'ремонт одежды',
  });
  await api(root + '/company-demand/keywords', 'POST', { value: 'пиджак' });
  reread = answered('/company-demand', 'GET');
  await page.clock.fastForward(31000);
  await refocus();
  await reread;
  await quiet();
  observed.replacedAgain = {
    order: await phrases(),
    focus: await focus(),
    writes: writes.length - beforeReplace,
  };
  await api(root + '/company-demand/keywords', 'POST', {
    value: 'ремонт, одежды',
  });
  await blur();
  await quiet();

  // Wordstat.
  const wordstat = row('лекала');
  const toggle = wordstat.getByRole('button').first();
  const save = wordstat.getByRole('button', { name: 'Сохранить' });
  const form = () =>
    wordstat
      .locator('form input')
      .evaluateAll((all) => all.map((e) => e.value));
  await toggle.click();
  const beforeForm = writes.length;
  await save.click();
  observed.requiredField = await page.evaluate(
    () => document.activeElement?.name,
  );
  const fill = async (values) => {
    for (const [name, value] of Object.entries(values))
      await wordstat.locator(`input[name="${name}"]`).fill(value);
  };
  await fill({
    count: '1234567',
    region: '  Москва ',
    period_start: '2026-11-30',
    period_end: '2026-11-01',
    query_type: '"лекала"',
    received_on: '2026-12-01',
  });
  observed.requiredWrites = writes.length - beforeForm;
  await save.click();
  await block.getByRole('alert').waitFor();
  await quiet();
  observed.wordstatRefused = { alerts: await alerts(), form: await form() };
  await wordstat.locator('input[name="period_start"]').evaluate((input) => {
    input.value = '12026-11-01';
  });
  const beforeYear = writes.length;
  await save.click();
  await quiet();
  observed.wordstatYear = { alerts: await alerts(), form: await form() };
  // The one known difference: React sends this date and the API refuses it, the
  // typed Rust request cannot hold it. What the user sees is compared.
  const yearWrites = writes.splice(beforeYear).map(({ status }) => status);
  assert.deepEqual(yearWrites, origin === origins.react ? [422] : []);
  await fill({ period_start: '2026-11-01' });
  const slow = await holdNext('/company-demand/wordstat', 'PUT');
  await save.click();
  await slow.reached;
  observed.savingDisabled = await save.isDisabled();
  slow.release();
  await wordstat.getByRole('button', { name: 'Снять подтверждение' }).waitFor();
  await quiet();
  observed.wordstatSaved = {
    text: await wordstat.locator('.break-words').innerText(),
    title: await wordstat.locator('p[title]').getAttribute('title'),
    form: await form(),
    alerts: await alerts(),
    disabled: await save.isDisabled(),
  };
  await toggle.click();
  await toggle.click();
  observed.wordstatReopened = await form();
  await wordstat.getByRole('button', { name: 'Снять подтверждение' }).click();
  await wordstat.getByText('Частота Wordstat не подтверждена').waitFor();
  await quiet();
  observed.wordstatCleared = {
    form: await form(),
    buttons: await wordstat.locator('form button').allInnerTexts(),
  };
  await toggle.click();

  // Add: beside the button, never as an alert.
  const word = block.getByLabel('Новое ключевое слово');
  const status = block.getByRole('status');
  const add = async (text) => {
    await word.fill(text);
    await page.keyboard.press('Enter');
    await answered('/company-demand/keywords', 'POST');
    await quiet();
    return {
      status: await status.innerText(),
      input: await word.inputValue(),
      alerts: await alerts(),
    };
  };
  observed.added = [
    await add('  '),
    await add('ЛЕКАЛА'),
    await add(' выкройки "мини" '),
  ];
  const slowAdd = await holdNext('/company-demand/keywords', 'POST');
  await word.fill('костюм');
  await block.getByRole('button', { name: '+ Добавить слово' }).click();
  await slowAdd.reached;
  observed.addingStatus = await status.innerText();
  await word.pressSequentially(' тройка');
  slowAdd.release();
  await status.getByText('Добавлено: костюм').waitFor();
  await quiet();
  observed.typedWhileAdding = await word.inputValue();
  // × of the row whose cell is being edited: the save goes first.
  const beforeRemove = writes.length;
  await cell('костюм', 'Ставка, руб.').fill('3');
  observed.pressRemove = await pressDuringRefresh(
    page,
    root,
    quiet,
    block.getByRole('button', { name: 'Удалить ключевое слово костюм' }),
  );
  await quiet();
  observed.removed = {
    writes: writes.slice(beforeRemove),
    order: await phrases(),
  };

  // Import.
  const choose = async (name, buffer) => {
    await block
      .locator('input[type="file"]')
      .setInputFiles({ name, mimeType: 'text/csv', buffer });
    await page.waitForTimeout(200);
    await quiet();
    return {
      line: await block.getByText(/Последний импорт/).allInnerTexts(),
      alerts: await alerts(),
    };
  };
  const line = (phrase) => `${phrase};1000;200;30;12,5;15;375`;
  observed.imports = {
    empty: await choose('пусто.csv', Buffer.from('')),
    csv: await choose(
      'прогноз.csv',
      Buffer.from(
        `\uFEFF${HEADER}\r\n${line('Лекала')}\r\n${line('чужая фраза')}\r\nпошив платья;много;1;1;1;1;1\r\nИтого;1`,
      ),
    ),
    csvOrder: await phrases(),
    unmatched: await block
      .locator('details', { hasText: 'Не импортировано' })
      .allInnerTexts(),
    broken: await choose('книга.xlsx', Buffer.from('не книга')),
    xlsx: await choose(
      'Прогноз.XLSX',
      xlsx([
        [HEADER.split(';'), line('ремонт, одежды').split(';')],
        [HEADER.split(';'), line('лекала').replace('1000', '9').split(';')],
      ]),
    ),
  };
  observed.afterImports = (await api(root + '/company-demand')).rows.map(
    (r) => [r.phrase, r.values],
  );

  // Files and clipboard.
  const [file] = await Promise.all([
    page.waitForEvent('download'),
    block.getByRole('button', { name: 'Экспорт CSV' }).click(),
  ]);
  observed.exported = {
    name: file.suggestedFilename(),
    text: await readFile(await file.path(), 'utf8'),
  };
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  const copyAll = block.getByRole('button', { name: 'Копировать все слова' });
  await copyAll.click();
  observed.copied = await block.getByText(/^Скопировано/).innerText();
  observed.clipboard = await page.evaluate(() =>
    navigator.clipboard.readText(),
  );
  await page.evaluate(() => {
    Object.defineProperty(navigator, 'clipboard', {
      value: undefined,
      configurable: true,
    });
  });
  await copyAll.click();
  observed.copyFailed = await block.getByText('Не удалось').innerText();

  // A failed read replaces the block; a later one brings it back with what the
  // block itself remembers.
  await word.fill('набранное слово');
  const read = '**/api' + root + '/company-demand';
  await page.route(read, (route) =>
    route.fulfill({
      status: 500,
      json: { error: { code: 'internal', message: 'Внутренняя ошибка.' } },
    }),
  );
  await page.clock.fastForward(31000);
  await refocus();
  await block.getByText('Внутренняя ошибка.').waitFor({ timeout: 20000 });
  observed.failedRead = {
    body: await block.locator(':scope > div').innerText(),
    summary: await block.locator(':scope > summary').innerText(),
  };
  await page.unroute(read);
  await refocus();
  await word.waitFor();
  await quiet();
  observed.recovered = {
    word: await word.inputValue(),
    status: await status.innerText(),
    copy: await block.getByText('Не удалось').count(),
    rows: await phrases(),
  };

  // Another failed read, then leaving and coming back at once: read again.
  await page.route(read, (route) => route.abort());
  await page.clock.fastForward(31000);
  await refocus();
  await word.waitFor({ state: 'detached', timeout: 20000 });
  await page.unroute(read);
  await page
    .locator('aside')
    .getByRole('link', { name: 'Паспорт проекта' })
    .click();
  await block.waitFor({ state: 'detached' });
  await page.goBack();
  await word.waitFor();
  await quiet();
  observed.returned = { word: await word.inputValue(), rows: await phrases() };

  // Leaving: the first save is held, the second is queued by the click.
  const leaving = await holdNext('/company-demand/metric', 'PUT');
  await cell('лекала', 'Объём показов/мес').fill('111');
  await blur();
  await leaving.reached;
  await cell('лекала', 'Объём показов/мес').fill('222');
  await page
    .locator('aside')
    .getByRole('link', { name: 'Паспорт проекта' })
    .click();
  await page.waitForURL('**' + root + '/passport');
  await block.waitFor({ state: 'detached' });
  leaving.release();
  await quiet();
  const saved = async () =>
    (await api(root + '/company-demand')).rows.find((r) => r.key === 'лекала')
      .values[0];
  observed.left = await saved();
  // Going back does not blur the cell for the page: its text is not saved.
  await page.goBack();
  await block.waitFor();
  await quiet();
  const beforeBack = writes.length;
  await cell('лекала', 'Объём показов/мес').fill('333');
  await page.goForward();
  await block.waitFor({ state: 'detached' });
  await quiet();
  observed.wentForward = {
    writes: writes.slice(beforeBack),
    value: await saved(),
  };
  // A link of the foundation panel opens its Gate 0 block.
  await page.goBack();
  await block.waitFor();
  await page
    .getByRole('button', { name: 'Показать подробности' })
    .first()
    .click();
  await page.getByText('→ Gate 0 · Оффер и CTA · Компания').click();
  await page.waitForURL('**' + root + '/gates/starting-point*');
  await quiet();
  await page.waitForTimeout(1500);
  observed.jumped = await page.evaluate(() => ({
    path: location.pathname.replace(/[0-9a-f-]{36}/, ':id') + location.hash,
    open: [...document.querySelectorAll('details[open][id]')].map((e) => e.id),
  }));
  observed.writes = writes;
  assert.deepEqual(errors, []);
  await context.close();
  return observed;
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
  assert.equal(react.openAfterUnrated, false);
  assert.equal(react.metrics.reads, 0);
  assert.deepEqual(react.moved.focus, {
    label: 'ремонт, одежды · Переходы/мес',
    value: '1234',
    caret: 3,
  });
  // The move itself blurs nothing for the page, so it saves nothing.
  assert.equal(react.moved.writes, 0);
  assert.equal(react.movedSaved, '12394');
  assert.deepEqual(
    react.pressed.map((press) => press.opened),
    [0, 0, 1, 1],
  );
  assert.equal(react.typedDuringRefresh.value, 'нет');
  assert.equal(react.sameCellChanged.value, '42');
  assert.deepEqual(react.removedElsewhere.writes, []);
  assert.equal(react.replacedAgain.focus.value, '88');
  assert.equal(react.wordstatRefused.alerts.length, 1);
  assert.equal(react.recovered.word, 'набранное слово');
  assert.equal(react.left, '222');
  assert.deepEqual(react.wentForward, { writes: [], value: '222' });
  assert.deepEqual(rust, react);
  console.log(
    `G01Aa journey: React and Rust observations are identical (${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
