// G06c behavior journey of «Журнал и выводы» with «Все задачи проекта» on the
// React reference and the Rust candidate against one isolated local API. The
// observed requests, bodies, statuses and values must be identical. Every
// write of the journal is saved for real.
// - adding a task and a regular one, each focused; title, date and result with
//   a held and a refused save; the status moving a task; a daily task done;
// - the order by dragging before and after a row; deletion asked and refused;
// - what is remembered: open sections and results, not a sidebar step's;
// - the printed pages, the blocked window and both CSV files.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedReport } from './rust-g06-fixture.mjs';

const account = {
  email: `g06c-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка журнала',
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
        .replaceAll(/\d{4}-\d\d-\d\dT[\d:.]+Z/g, ':time'),
    );
  await context.addInitScript(() => {
    window.print = () => {
      document.documentElement.dataset.printed = 'yes';
    };
  });
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    if (request.method() !== 'GET') {
      if (/journal/.test(path)) bodies.push([path, request.postDataJSON()]);
    } else if (/journal|sidebar|report(\?|$)/.test(path)) reads.push(path);
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const report = page.locator('#report-company-journal');
  const section = (name) => page.locator(`#journal-section-${name}`);
  const button = (name, scope = report) =>
    scope.getByRole('button', { name, exact: true });
  const title = (name, at = 0) =>
    section(name).getByPlaceholder('Название задачи').nth(at);
  const row = (name, at = 0) => section(name).locator('li').nth(at);
  const toggle = async (name) => {
    await section(name)
      .locator('summary')
      .click({ position: { x: 5, y: 5 } });
    await page.waitForTimeout(100);
  };
  const titles = (name) =>
    section(name)
      .getByPlaceholder('Название задачи')
      .evaluateAll((fields) => fields.map((field) => field.value));
  const stored = () =>
    page.evaluate(() =>
      Object.entries(localStorage)
        .filter(([key]) => /journal/.test(key))
        .sort(),
    );
  const focused = () =>
    page.evaluate(() => {
      const { activeElement: field } = document;
      return [
        field?.tagName,
        field?.getAttribute('placeholder'),
        field?.value,
        field?.closest('details')?.id,
      ];
    });
  const state = async () => [
    await report.innerText(),
    await report
      .locator('input, select, textarea')
      .evaluateAll((fields) => fields.map((field) => field.value)),
    await page
      .locator('details[id^="journal-section"]')
      .evaluateAll((all) => all.map((details) => details.open)),
  ];
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/reports');
    await section('new').waitFor({ timeout: 60000 });
    await quiet();
  };
  const refuse = (path) =>
    page.route(
      path,
      (route) =>
        route.fulfill({
          status: 500,
          json: { error: { code: 'internal', message: 'Внутренняя ошибка.' } },
        }),
      { times: 1 },
    );
  /** Keeps the next answer back until it is let go. */
  const holding = async (path) => {
    let release;
    const gate = new Promise((done) => (release = done));
    await page.route(
      path,
      async (route) => {
        await gate;
        await route.continue();
      },
      { times: 1 },
    );
    return release;
  };

  await visit();
  observed.start = [await state(), await stored(), read()];
  observed.product = await page.locator('#report-product-journal').innerText();

  // A new task opens its section and is typed into.
  await button('+ Добавить задачу').click();
  await quiet();
  observed.added = [await state(), await focused(), await stored(), read()];
  await page.keyboard.type('Первая задача');
  await button('PDF').focus();
  await quiet();
  observed.titled = [await state(), read()];
  await title('new').focus();
  await button('PDF').focus();
  await quiet();
  observed.sameTitle = bodies.length;
  for (const name of ['Вторая задача', 'Третья задача']) {
    await button('+ Добавить задачу').click();
    await quiet();
    await page.keyboard.type(name);
    await button('PDF').focus();
    await quiet();
  }
  observed.three = await titles('new');

  // A date shows what is saved while it is held and once it is refused.
  const date = row('new').locator('input[type="date"]');
  for (const [i, day] of ['2027-01-10', '2027-01-20', '2027-01-30'].entries()) {
    await row('new', i).locator('input[type="date"]').fill(day);
    await quiet();
  }
  observed.dated = await state();
  const release = await holding('**/field');
  await date.fill('2027-02-02');
  await page.waitForTimeout(300);
  observed.heldDate = await date.inputValue();
  release();
  await quiet();
  observed.date = await date.inputValue();
  await refuse('**/field');
  await date.fill('2027-03-03');
  await quiet();
  observed.refusedDate = [await date.inputValue(), await state()];
  await date.fill('');
  await quiet();
  observed.noDate = await state();

  // A refused title stays typed and is sent again.
  await refuse('**/field');
  await title('new', 1).fill('Вторая задача с уточнением');
  await button('PDF').focus();
  await quiet();
  observed.refusedTitle = await state();
  await title('new', 1).focus();
  await button('PDF').focus();
  await quiet();
  observed.savedTitle = await state();

  // The order within a section.
  const drag = async (from, to, y) => {
    await row('new', from)
      .locator('[draggable]')
      .dragTo(row('new', to), { targetPosition: { x: 200, y } });
    await quiet();
    return titles('new');
  };
  observed.dragged = [
    await titles('new'),
    await drag(0, 2, 38),
    await drag(2, 0, 3),
    await drag(0, 1, 3),
    await row('new', 0)
      .getAttribute('class')
      .then((name) => name.trim()),
  ];
  await refuse('**/position');
  observed.refusedDrag = [await drag(0, 1, 38), await state()];

  // The status moves a task into another section.
  const status = (name, at = 0) => row(name, at).getByRole('combobox').first();
  await status('new').selectOption('in_progress');
  await quiet();
  observed.inWork = [await state(), read()];
  await toggle('work');
  observed.workOpen = [await state(), await stored()];
  await refuse('**/status');
  await status('work').selectOption('ready');
  await quiet();
  observed.refusedStatus = [await status('work').inputValue(), await state()];

  // The result, remembered as open.
  await row('work')
    .getByRole('button', { name: /Результат/ })
    .click();
  const result = row('work').getByPlaceholder(/Что сделано/);
  await result.fill('Сделано\nИ проверено');
  await button('PDF').focus();
  await quiet();
  observed.result = [await state(), await stored()];
  await status('work').selectOption('ready');
  await quiet();
  await toggle('done');
  observed.done = [await state(), await stored()];

  // A daily task leaves a record and stays.
  await toggle('regular');
  await button('+ Добавить регулярную задачу').click();
  await quiet();
  observed.regular = [await state(), await focused()];
  await page.keyboard.type('Каждый день');
  await button('PDF').focus();
  await quiet();
  await status('regular').selectOption('ready');
  await quiet();
  observed.dailyDone = await state();

  // The pages opened again; a sidebar step opens a section only for now.
  await toggle('work');
  await toggle('new');
  await visit();
  observed.again = [await state(), await stored()];
  const step = page
    .locator('aside a')
    .filter({ hasText: 'Третья задача' })
    .first();
  if (!(await step.isVisible()))
    await page
      .locator('aside')
      .getByRole('button', { name: 'Показать блоки гейта «6. ' })
      .click();
  await step.click();
  await quiet();
  observed.step = [await state(), await stored()];
  await visit();
  observed.forgotten = await state();

  // «+ Новая задача» of the sidebar opens «Новые».
  await button('+ Новая задача', page.locator('aside')).click();
  await page.locator('#quick-task-input').fill('Быстрая задача');
  await button('Создать задачу', page.locator('aside')).click();
  await quiet();
  observed.quick = [await state(), await stored()];

  // Deleting asks first.
  const questions = [];
  let agree = false;
  page.on('dialog', (dialog) => {
    questions.push(dialog.message());
    return agree ? dialog.accept() : dialog.dismiss();
  });
  const remove = async (name) => {
    await button('Удалить задачу', row(name)).click();
    await quiet();
    return titles(name);
  };
  observed.kept = await remove('new');
  agree = true;
  await refuse('**/journal/tasks/*');
  observed.refusedDelete = [await remove('new'), await state()];
  observed.deleted = [await remove('new'), await state()];
  observed.questions = questions;

  // The files.
  const printed = async (name) => {
    const [popup] = await Promise.all([
      page.waitForEvent('popup'),
      button(name).click(),
    ]);
    await popup.waitForFunction(
      () => document.documentElement.dataset.printed === 'yes',
    );
    const content = await popup.content();
    await popup.close();
    return content;
  };
  observed.printed = [await printed('PDF'), await printed('Отчёт PDF')];
  const saved = async (name) => {
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      button(name).click(),
    ]);
    return [
      download.suggestedFilename(),
      await readFile(await download.path(), 'utf8'),
    ];
  };
  observed.saved = [await saved('CSV'), await saved('Отчёт CSV')];
  await refuse('**/journal/export.csv');
  await button('CSV').click();
  await refuse('**/report/export.csv*');
  await button('Отчёт CSV').click();
  await quiet();
  observed.refusedFiles = await report.getByRole('alert').allInnerTexts();
  await page.evaluate(() => {
    window.open = () => null;
  });
  await button('PDF').click();
  await button('Отчёт PDF').click();
  observed.blocked = await report.getByRole('alert').allInnerTexts();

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
  if (process.env.GURU_JOURNEY_PRINT)
    console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.equal(react.added[1][1], 'Название задачи');
  assert.equal(react.heldDate, '2027-01-10');
  assert.equal(react.refusedDate[0], '2027-02-02');
  assert.notDeepEqual(react.dragged[1], react.dragged[0]);
  assert.equal(react.blocked.length, 2);
  assert.equal(react.questions.length, 3);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log(
    `G06c journey: ${Object.keys(react).length} observations and ${react.writes.length} writes are identical.`,
  );
} finally {
  await browser.close();
}
