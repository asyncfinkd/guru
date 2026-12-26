// G03Ag behavior journey of «Маркетинговый календарь событий» on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical. Everything is saved
// for real.
// - the view: scope, product, range, platform and day, held, failed and
//   remembered by the browser; today is not a chosen day;
// - an event: the browser's own checks, refused and created; «Добавить
//   публикацию»; another day starts a new form;
// - its card: changed, moved, in conflict, taken to work, done, its task,
//   a yearly series cancelled;
// - an occasion with the plans of the company and a product;
// - preparations, overdue entries, the note, and the links from the calendar
//   to the plan and from Gate 5 to the calendar.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import {
  UNPORTED,
  labelled,
  creative,
  routeClock,
  routeMedia,
  seedActivities,
  seedCalendar,
  seedMessage,
} from './rust-g03-fixture.mjs';

const account = {
  email: `g03ag-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка событий',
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
  await routeClock(page);
  const { first, second } = await seedProducts(api, root);
  await seedMessage(api, root);
  const { day } = await seedCalendar(api, root, { first });
  await seedActivities(api, root, [['pr', 'newsbreak', day(1)]]);
  const plan = await api(root + '/implementation/plan/materials');
  await api(root + '/implementation/plan/materials', 'PUT', {
    id: randomUUID(),
    creative_id: plan.creative.id,
    date: day(1),
    bind_existing: false,
    content: { ...creative(), row: 'carousel', platform: 'vk' },
  });
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(root, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id')
        // The moments of this side's own saves.
        .replaceAll(/"revision":"[^"]*"/g, '"revision":":time"')
        .replaceAll(/\d\d:\d\d:\d\d UTC/g, ':time'),
    );
  /** React leaves out what the Rust client sends as `null`. */
  const known = (value) =>
    value && typeof value === 'object' && !Array.isArray(value)
      ? Object.fromEntries(
          Object.entries(value)
            .filter(([, item]) => item !== null)
            .sort(([a], [b]) => (a < b ? -1 : 1)),
        )
      : value;
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '');
    const query = [...url.searchParams].sort().join('&');
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, known(request.postDataJSON())]);
    // The others are read by blocks that the Leptos page does not have yet.
    else if (/calendar|visualization|materials|sidebar/.test(path))
      reads.push(path + '?' + query);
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
  const block = page.locator('[data-calendar-embedded]');
  const visit = async (path = '/gates/implementation') => {
    await page.goto('about:blank');
    await page.goto(origin + root + path);
    await block.getByText('План периода').waitFor({ timeout: 60000 });
    await quiet();
  };
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  // The options of a form can hold the same text as the title of a card.
  const card = (title) =>
    block
      .locator('details[data-date]')
      .filter({ has: page.locator(':scope > summary', { hasText: title }) })
      .first();
  const status = () => block.getByRole('status').first().innerText();
  const stored = () =>
    page.evaluate(
      (key) => JSON.parse(localStorage.getItem(key)),
      'guru-calendar-view:' + root.split('/').at(-1),
    );
  /** The texts, the controls, the days and the disclosures of the block. */
  const state = () =>
    block.evaluate((node) => ({
      text: node.innerText,
      controls: [
        ...node.querySelectorAll('button, input, select, textarea'),
      ].map((item) => [
        item.ariaLabel ??
          (item.innerText || item.closest('label, div')?.innerText),
        item.matches('select')
          ? [...item.selectedOptions].map((option) => option.text)
          : item.value,
        item.getAttribute('aria-pressed'),
        item.ariaCurrent,
        item.disabled,
      ]),
      open: [...node.querySelectorAll('details')].map((item) => item.open),
      links: [...node.querySelectorAll('a')].map((link) => [
        link.innerText,
        link.getAttribute('href').replace(/.*(?=\/projects)/, ''),
      ]),
    }));
  const changed = async (label, value) => {
    await labelled(block, label).selectOption(value);
    await quiet();
    return [await state(), read(), await stored()];
  };

  await visit();
  observed.start = [await state(), read(), await stored()];

  // The view.
  const settings = block
    .locator('details')
    .filter({ hasText: 'Дополнительные настройки' });
  await settings.locator('summary').click();
  observed.company = await changed('Представление', 'company');
  observed.product = await changed('Представление', 'product');
  observed.second = await changed('Выбранный продукт', second);
  observed.tools = await changed('Представление', 'tool');
  observed.platform = await changed('Платформа', 'vk_ads');
  observed.everyPlatform = await changed('Платформа', '');
  observed.all = await changed('Представление', 'all');
  for (const range of ['day', 'week', 'month', 'quarter'])
    observed[range] = await changed('Показать', range);
  await button(block, 'Следующий квартал').click();
  await quiet();
  observed.nextQuarter = [await state(), read(), await stored()];
  await button(block, 'Предыдущий квартал').click();
  await quiet();
  observed.previousQuarter = [await state(), read(), await stored()];
  await button(block, 'Сегодня').click();
  await quiet();
  observed.today = [await state(), read(), await stored()];
  let release;
  const held = new Promise((resolve) => {
    release = resolve;
  });
  await page.route(
    '**/calendar?*scope=company*',
    async (route) => {
      await held;
      await route.fallback();
    },
    { times: 1 },
  );
  await labelled(block, 'Показать').selectOption('week');
  await quiet();
  await labelled(block, 'Представление').selectOption('company');
  await page.waitForTimeout(300);
  observed.held = await state();
  release();
  await quiet();
  observed.released = await state();
  await labelled(block, 'Представление').selectOption('all');
  await labelled(block, 'Показать').selectOption('quarter');
  await quiet();
  observed.settingsOpen = await state();
  const date = labelled(settings, 'Выбранная дата');
  await date.fill('');
  observed.dateCleared = await date.inputValue();
  await date.fill(day(2));
  await quiet();
  observed.dateChosen = [await state(), await stored()];
  await visit();
  observed.remembered = await state();
  await page.route('**/calendar?*', (route) =>
    route.fulfill({ status: 500, json: {} }),
  );
  await button(block, 'Следующий квартал').click();
  await block.getByRole('alert').waitFor({ timeout: 30000 });
  observed.failed = await state();
  await page.unroute('**/calendar?*');
  await routeClock(page);
  await visit();
  await button(block, 'Сегодня').click();
  await quiet();
  read();

  // A new event.
  const add = block.locator('details').filter({ hasText: 'Добавить действие' });
  await add.locator('summary').first().click();
  let count = bodies.length;
  await button(add, 'Утвердить мероприятие').click();
  observed.unnamed = [
    bodies.length - count,
    await add
      .locator('input[name=title]')
      .evaluate((node) => [
        node.validity.valid,
        node === document.activeElement,
      ]),
  ];
  await add.locator('input[name=title]').fill('Мастер-класс');
  await labelled(add, 'Тип').selectOption('external');
  await page.waitForTimeout(100);
  observed.external = await state();
  await button(add, 'Утвердить мероприятие').click();
  await quiet();
  observed.sourceless = [await status(), bodies.at(-1), await state()];
  await labelled(add, 'Ссылка').fill('https://example.com/class');
  // With a link the source is no longer opened for the user.
  const source = add.locator('details');
  await page.waitForTimeout(100);
  observed.sourceClosed = await source.evaluate((node) => node.open);
  if (!observed.sourceClosed) await source.locator('summary').click();
  await labelled(add, 'Дата проверки').fill(day(-1));
  await labelled(add, 'География события').fill('Казань');
  await labelled(add, 'Начать подготовку').fill(day(-4));
  await labelled(add, 'Инструмент').selectOption('telegram_ads');
  await labelled(add, 'Формат').fill('Урок');
  await labelled(add, 'Продукты или услуги').selectOption([first, second]);
  await labelled(add, 'Повторение').selectOption('yearly');
  await labelled(add, 'Действие и подготовка').fill('Раскрой\nи сборка');
  await button(add, 'Утвердить мероприятие').click();
  observed.saving = await button(add, 'Утвердить мероприятие').isDisabled();
  await quiet();
  observed.created = [await status(), bodies.at(-1), await state(), read()];
  await button(block, 'Добавить публикацию').click();
  await page.waitForTimeout(200);
  observed.publication = [
    await page.evaluate(() => document.activeElement.name),
    await labelled(add, 'Тип').inputValue(),
  ];
  await page.keyboard.type('Черновик');
  await block
    .locator('button[aria-pressed=false]')
    .filter({ hasText: /^15$/ })
    .first()
    .click();
  await quiet();
  observed.otherDay = await state();
  await button(block, 'Сегодня').click();
  await quiet();
  read();

  // Its card.
  const lesson = card('Мастер-класс');
  await lesson.locator('details > summary').first().click();
  await labelled(lesson, 'Название').fill('Урок кроя');
  await button(lesson, 'Сохранить изменения').click();
  await quiet();
  observed.renamed = [await status(), bodies.at(-1), await state(), read()];
  const launch = card('Запуск коллекции');
  if (
    !(await launch
      .locator('details')
      .first()
      .evaluate((node) => node.open))
  )
    await launch.locator('details > summary').first().click();
  await page.route(
    '**/calendar/events/*',
    (route) =>
      route.fulfill({
        status: 409,
        json: { error: { code: 'conflict', message: 'Конфликт' } },
      }),
    { times: 1 },
  );
  await labelled(launch, 'Формат').fill('Прогон');
  await button(launch, 'Сохранить изменения').click();
  await quiet();
  observed.conflict = [await status(), await state()];
  await labelled(launch, 'Дата выполнения').fill(day(3));
  await button(launch, 'Сохранить изменения').click();
  await quiet();
  observed.moved = [await status(), bodies.at(-1), await state()];
  if (!(await launch.evaluate((node) => node.open)))
    await launch.locator(':scope > summary').click();
  for (const action of ['Взять в работу', 'Создать связанную задачу']) {
    await button(launch, action).click();
    await quiet();
    observed[action] = [await status(), bodies.at(-1), await state()];
  }
  await button(launch, 'Отметить выполненным').click();
  await quiet();
  observed.done = [await status(), bodies.at(-1), await state()];
  const story = card('Рассказ о ткани');
  observed.storyOpen = await story.evaluate((node) => node.open);
  await button(story, 'Отменить серию').click();
  await quiet();
  observed.series = [await status(), bodies.at(-1), await state()];

  // An occasion.
  const occasion = block
    .locator('details[data-date]')
    .filter({ hasText: 'Скидка на примерку' })
    .first();
  if (!(await occasion.isVisible()))
    await block
      .locator('summary')
      .filter({ hasText: 'Периоды и записи без точной даты' })
      .click();
  await occasion.locator(':scope > summary').click();
  await occasion
    .locator('summary')
    .filter({ hasText: 'Изменить план' })
    .first()
    .click();
  await page.waitForTimeout(300);
  await labelled(occasion, 'Решение').selectOption('not_use');
  await labelled(occasion, 'Кампания').fill('Без скидки');
  await button(occasion, 'Сохранить план').click();
  await quiet();
  observed.planned = [await status(), bodies.at(-1), await state()];
  await page.route(
    '**/calendar/plans',
    (route) => route.fulfill({ status: 500, json: {} }),
    { times: 1 },
  );
  const planned = block
    .locator('details[data-date]')
    .filter({ hasText: 'Без скидки' })
    .first();
  await labelled(planned, 'Кампания').fill('Не сохранено');
  await button(planned, 'Сохранить план').click();
  await quiet();
  observed.planRefused = [await status(), await state()];

  // Preparations, overdue entries and the note.
  await button(block, 'Открыть мероприятие').click();
  await quiet();
  observed.preparation = [await state(), await stored()];
  await block
    .locator('summary')
    .filter({ hasText: 'Просроченные действия' })
    .click({ trial: true });
  await button(block, 'Перейти').click();
  await quiet();
  observed.overdue = [await state(), await stored()];
  const note = labelled(settings, 'Примечание о периоде');
  await note.fill('Склад закрыт до 9 января');
  await button(settings, 'Сохранить примечание').click();
  await quiet();
  observed.note = [await state(), bodies.at(-1)];
  await page.route(
    '**/calendar/note',
    (route) => route.fulfill({ status: 500, json: {} }),
    { times: 1 },
  );
  await note.fill('Иначе');
  await button(settings, 'Сохранить примечание').click();
  await quiet();
  observed.noteRefused = await state();

  // The links to and from the plan.
  await button(block, 'Сегодня').click();
  await quiet();
  const focused = () =>
    page.evaluate(() => [
      document.activeElement.localName,
      document.activeElement.innerText.split('\n')[0],
      location.pathname.split('/').slice(3).join('/') + location.hash,
    ]);
  for (const [name, title] of [
    ['activity', 'PR · Публикации'],
    ['material', 'Контент сообщества'],
  ]) {
    const entry = card(title);
    observed[name] = [await entry.count()];
    if (!observed[name][0]) continue;
    if (!(await entry.evaluate((node) => node.open)))
      await entry.locator(':scope > summary').click();
    await button(entry, 'Открыть версию материала').click();
    await quiet();
    await page.waitForTimeout(700);
    observed[name].push(await focused());
  }
  await visit('/gates/calendar');
  await page.waitForTimeout(700);
  observed.fromGate = [
    await focused(),
    await page.evaluate(() => {
      const { top } = document
        .querySelector('#marketing-calendar')
        .getBoundingClientRect();
      return top >= 0 && top < innerHeight;
    }),
  ];
  observed.reloaded = await state();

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
  assert.equal(react.unnamed[0], 0);
  assert.equal(react.publication[0], 'title');
  assert.equal(react.publication[1], 'content');
  assert.equal(react.created[0], 'Изменение сохранено.');
  assert.match(react.conflict[0], /Событие изменилось/);
  assert.equal(react.activity[0], 1);
  assert.equal(react.material[0], 1);
  assert.deepEqual(react.fromGate[0], [
    'h2',
    'Маркетинговый календарь событий',
    'gates/implementation#marketing-calendar',
  ]);
  assert.equal(
    react.fromGate[1],
    true,
    'Calendar heading remains in view after loading',
  );
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G03Ag journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
