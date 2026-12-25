// G06d behavior journey of «История развития» and «Действия календаря» on the
// React reference and the Rust candidate against one isolated local API. The
// observed requests, statuses, texts and places must be identical.
// - the events of the company and a product, and what an edited journal and a
//   new snapshot change while «Более ранние события» stays open;
// - every kind of source: the passport, a goal, a snapshot, a task in its
//   closed section; an archived goal and a deleted task;
// - an action opened in the calendar with its day and scope.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  seedCalendar,
  seedJournal,
  seedReport,
  seedSnapshots,
} from './rust-g06-fixture.mjs';

const account = {
  email: `g06d-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка истории',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  const seeded = await seedReport(api, root);
  const { first, second } = seeded;
  const project = root.split('/').at(-1);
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
    if (request.method() === 'GET' && /journal|report|sidebar/.test(path))
      reads.push(path);
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const section = (name, scope = 'company') =>
    page.locator(`#report-${scope}-${name}`);
  const toggle = (scope, title) =>
    scope
      .locator('summary')
      .filter({ hasText: title })
      .first()
      .click({ position: { x: 5, y: 5 } });
  const events = (scope) =>
    section('history', scope)
      .locator('ol')
      .evaluateAll((lists) =>
        lists.map((list) => [
          list.start,
          list.checkVisibility(),
          [...list.children].map((event) => [
            event.innerText,
            event.querySelector('a')?.getAttribute('href'),
            event.querySelector('button')?.innerText,
          ]),
        ]),
      );
  const state = async (scope) => [
    await section('history', scope).innerText(),
    await events(scope),
    await section('history', scope)
      .locator('details')
      .evaluateAll((all) => all.map((details) => details.open)),
  ];
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/reports');
    await section('journal', 'product').waitFor({ timeout: 60000 });
    await quiet();
  };
  const stored = () =>
    page.evaluate(
      (project) =>
        Object.entries(
          JSON.parse(
            localStorage.getItem(`guru-calendar-view:${project}`) ?? 'null',
          ) ?? {},
        ).sort(),
      project,
    );
  const place = async (id) => {
    await page.waitForFunction(
      (id) =>
        document.getElementById(id)?.checkVisibility() ||
        !document.getElementById(id),
      id,
    );
    await quiet();
    return page.evaluate((id) => {
      const target = document.getElementById(id);
      return [
        location.pathname + location.hash,
        id,
        target?.checkVisibility() ?? null,
        target?.closest('details')?.open ?? null,
      ];
    }, id);
  };
  /** Follows the first link of an event whose text matches. */
  const follow = async (text, scope) => {
    const event = section('history', scope)
      .locator('li')
      .filter({ hasText: text })
      .first();
    await event.locator('a, button').click();
    await page.waitForTimeout(600);
  };
  const openHistory = async () => {
    await visit();
    for (const [scope, title] of [
      ['company', 'История развития'],
      ['company', 'Более ранние события'],
      ['product', 'История развития'],
    ]) {
      const details = section('history', scope)
        .locator('summary')
        .filter({ hasText: title });
      if (
        (await details.count()) &&
        !(await details.first().evaluate((node) => node.parentElement.open))
      )
        await toggle(section('history', scope), title);
    }
  };

  await visit();
  await toggle(section('history'), 'История развития');
  await toggle(section('history', 'product'), 'История развития');
  observed.start = [await state('company'), await state('product'), read()];

  const goal = await seedSnapshots(api, seeded);
  await seedJournal(api, root);
  await visit();
  observed.filled = [await state('company'), await state('product')];
  await toggle(section('history'), 'Более ранние события');
  observed.earlier = await state('company');
  read();

  // An edit of the journal is an event at once; the list stays open.
  await page
    .locator('#journal-section-new summary')
    .click({ position: { x: 5, y: 5 } });
  const row = page.locator('#journal-section-new li').first();
  await row.getByRole('combobox').first().selectOption('in_progress');
  await quiet();
  observed.moved = [await state('company'), read()];
  const title = page
    .locator('#journal-section-new')
    .getByPlaceholder('Название задачи')
    .first();
  await title.fill('Новое название задачи');
  await page.locator('#journal-section-new summary').focus();
  await quiet();
  observed.renamed = [await state('company'), read()];
  await page.locator('#report-baseline').getByRole('button').last().click();
  await quiet();
  observed.captured = [await state('company'), read()];

  // The sources.
  await openHistory();
  await follow('Паспорт проекта', 'company');
  observed.passport = await place('passport-metrics-title');
  await openHistory();
  await follow('Gate 0 · Цель', 'company');
  observed.goal = await place('gate0-block-project-goal');
  await openHistory();
  await toggle(page.locator('#report-baseline'), 'Точка отсчёта');
  await follow('Исторический снимок', 'company');
  observed.checkpoint = await page
    .locator('#report-baseline details, #report-baseline')
    .evaluateAll((all) => all.map((details) => details.open));
  await follow('Обновить витрину', 'company');
  observed.task = await page
    .locator('details[id^="journal-section"]')
    .evaluateAll((all) => all.map((details) => [details.id, details.open]));

  // What is gone has no link.
  await api(`${root}/goals/${goal}/archive`, 'POST');
  const { sections } = await api(root + '/journal');
  const done = sections.find(({ section }) => section === 'done').tasks[0];
  await api(`${root}/journal/tasks/${done.id}`, 'DELETE');
  await openHistory();
  observed.gone = [await state('company'), await state('product')];

  // The calendar.
  await seedCalendar(api, root, first);
  await visit();
  const calendar = (scope) =>
    section('journal', scope).locator('h4', {
      hasText: 'Действия календаря',
    });
  observed.calendar = [
    await calendar('company').locator('..').innerText(),
    await calendar('product').locator('..').innerText(),
  ];
  observed.days = [];
  for (const [scope, at] of [
    ['company', 0],
    ['product', 3],
  ]) {
    await visit();
    const link = calendar(scope).locator('..').locator('a').nth(at);
    const href = await link.getAttribute('href');
    await link.click();
    await page.waitForURL('**/gates/implementation*');
    observed.days.push([href, page.url(), await stored()]);
  }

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
  assert.equal(react.earlier[1].length, 2);
  assert.equal(react.earlier[1][1][0], 11);
  assert.notDeepEqual(react.renamed[0], react.moved[0]);
  assert(react.task.some(([, open]) => open));
  assert.match(react.calendar[0], /Подтверждённое выполнение/);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log(
    `G06d journey: ${Object.keys(react).length} observations and ${react.writes.length} writes are identical.`,
  );
} finally {
  await browser.close();
}
