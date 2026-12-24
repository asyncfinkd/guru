// G01Ae behavior journey of «Спрос, ценность, позиционирование · Продукт/Услуга»
// on the React reference and the Rust candidate against one isolated local API.
// After every step the whole block (texts, values, pressed, checked, disabled
// and opened controls), the open popover, the focus and the requests with their
// bodies must be identical.
// - tabs, search, «Источник» and import filters, sorting, copying, export;
// - metrics: a row that moves during a save, text typed meanwhile, refusals;
// - names, relevance, Wordstat, JTBD and page of a phrase, «Отменить»;
// - a JTBD: its parts saved at once, a new and a removed one;
// - the candidates: editing, a conflict, import, confirming, deleting;
// - values changed in another window, a failed read, leaving during a save.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import {
  installClock,
  openGate0,
  origins,
  register,
  withClockPaused,
} from './rust-g00-gate0-page.mjs';
import {
  ANOMALY,
  FIRST,
  GATE0,
  IMPORTED,
  MOVED,
  SECOND,
  seedDemand,
  seedProduct,
} from './rust-g01ae-fixture.mjs';

const account = {
  email: `g01ae-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 1',
};
const browser = await chromium.launch();
const UUID = /[0-9a-f]{8}-[0-9a-f-]{27}/g;

async function journey(origin) {
  const opened = await openGate0(browser, origin, account, 'Другой проект');
  const { context, page, errors, writes, quiet } = opened;
  const seeded = await seedDemand(
    opened.api,
    await seedProduct(opened.api, 'Ателье «Нить»'),
  );
  const { root, demand, productRoot } = seeded;
  const api = opened.api;
  writes.length = 0;

  // Ids in the order in which they first appear.
  const ids = [];
  const named = (text) =>
    text.replace(UUID, (id) => {
      if (!ids.includes(id)) ids.push(id);
      return `id${ids.indexOf(id)}`;
    });
  const bodies = [];
  page.on('request', (request) => {
    if (['GET', 'HEAD'].includes(request.method())) return;
    const url = new URL(request.url());
    if (!url.pathname.startsWith('/api' + root)) return;
    // React leaves out what it does not set, Rust sends null.
    const body = JSON.parse(named(request.postData() ?? '{}'));
    const said = Object.entries(body).filter(([, value]) => value !== null);
    bodies.push([
      request.method(),
      named(url.pathname),
      Object.fromEntries(said),
    ]);
  });
  const files = [];
  page.on('download', async (download) => {
    const text = await readFile(await download.path(), 'utf8');
    files.push([download.suggestedFilename(), text]);
  });
  const dialogs = [];
  page.on('dialog', (dialog) => {
    dialogs.push([dialog.type(), dialog.message()]);
    return dialog.accept();
  });

  const block = page.locator('#product-demand-block');
  const button = (name, within = block) =>
    within.getByRole('button', { name, exact: typeof name === 'string' });
  const tab = (name) =>
    button(name, block.getByRole('group', { name: 'Фильтр по JTBD' })).click();
  const row = (key) => block.locator(`[data-phrase="${key}"]`);
  const metric = (key, name) => row(key).getByLabel(name, { exact: true });
  const QUERIES = 'Примерное количество запросов';
  const search = block.getByLabel('Поиск по фразам');
  const popover = page.getByRole('dialog', { name: 'Источник' });
  const source = (key) => row(key).locator('button[aria-haspopup]').click();
  const steps = {};
  const look = async () => ({
    focus: await page.evaluate(() => {
      const e = document.activeElement;
      return [
        e?.tagName,
        e?.ariaLabel ?? e?.innerText?.slice(0, 80),
        e?.value,
        ['text', 'search', 'textarea'].includes(e?.type)
          ? e.selectionStart
          : null,
      ];
    }),
    popover: await page.evaluate(() =>
      [...document.querySelectorAll('[role="dialog"]')].map(
        (node) => node.innerText,
      ),
    ),
    choices: await popover
      .locator('input')
      .evaluateAll((all) => all.map((e) => [e.checked, e.disabled])),
    ...(await block.evaluate((node) => ({
      text: node.innerText,
      inputs: [...node.querySelectorAll('input, select, textarea')].map((e) => [
        e.type,
        ['checkbox', 'radio'].includes(e.type) ? e.checked : e.value,
        e.ariaLabel,
        e.title,
      ]),
      buttons: [...node.querySelectorAll('button')].map((e) => [
        e.innerText,
        e.disabled,
        e.ariaPressed,
        e.ariaExpanded,
        e.ariaLabel,
        e.title,
      ]),
      marks: [...node.querySelectorAll('[data-phrase],[data-candidate]')].map(
        (e) => [
          e.dataset.phrase ?? e.dataset.candidate,
          e.dataset.notRelevant ?? null,
        ],
      ),
      open: [...node.querySelectorAll('details')].map((e) => e.open),
    }))),
  });
  const step = async (name, action) => {
    await action();
    await quiet();
    steps[name] = JSON.parse(named(JSON.stringify(await look())));
  };
  const stepPaused = (name, action) =>
    withClockPaused(page, () => step(name, action));
  /** Hold the next write; `reached` tells when it has been sent. */
  const holdNext = async (method) => {
    let release;
    let arrived;
    const held = new Promise((resolve) => (release = resolve));
    const reached = new Promise((resolve) => (arrived = resolve));
    let holding = true;
    await page.route(`**/api${root}/**`, async (route) => {
      if (!holding || route.request().method() !== method)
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
  const csv = (name, text) => ({
    name,
    mimeType: 'text/csv',
    buffer: Buffer.from(text),
  });

  await installClock(page);
  await page.addInitScript(() => {
    window.copied = [];
    navigator.clipboard.writeText = async (text) => {
      if (window.copyFails) throw new Error('denied');
      window.copied.push(text);
    };
  });
  await page.goto(origin + root + '/gates/analytics');
  await block.waitFor({ timeout: 60000 });
  await step('open', async () => {});

  // Tabs, search and filters.
  await step('primary', () => tab(/^JTBD №1/));
  await step('additional', () => tab(/^JTBD №2/));
  await step('additionalEmpty', () => tab(/^JTBD №3/));
  await step('finalLink', () => button(/^Фундамент ключевых слов/).click());
  await step('outside', () => tab(/^Вне JTBD/));
  await step('exportOutside', () => button('Экспорт CSV').first().click());
  await step('all', () => tab(/^Все/));
  await step('search', () => search.fill(' Плать'));
  await step('exportFound', () => button('Экспорт CSV').first().click());
  await step('searchNone', () => search.fill('нет такой'));
  await step('searchCleared', () => search.fill(''));
  const membership = block.getByLabel('Фильтр по источнику');
  for (const value of ['jtbd', 'page', 'both', 'neither', 'all'])
    await step(`membership_${value}`, () => membership.selectOption(value));
  await step('newOnly', () =>
    block.getByText('Только новые из импорта').click(),
  );
  await step('newOnlyGone', async () => {
    // The only imported phrase gets a place: the filter goes with its checkbox.
    await source(IMPORTED);
    await popover.getByRole('radio', { name: 'JTBD №1' }).click();
  });
  await step('popoverClosed', () => page.keyboard.press('Escape'));
  await step('sortAsc', () => button(/^Сортировать Примерное кол/).click());
  await step('sortRelevance', () =>
    button(/^Сортировать Релевантность/).click(),
  );
  await step('sortBudget', () => button(/^Сортировать Примерный/).click());
  await step('sortQueries', () => button(/^Сортировать Примерное кол/).click());
  await stepPaused('copyAll', () => button('Копировать все').click());
  await step('copyAllOver', () => page.clock.fastForward(1700));
  await stepPaused('copy', () =>
    button(/^Копировать ключевое/, row(FIRST)).click(),
  );
  await step('copyOver', () => page.clock.fastForward(1300));
  await stepPaused('copyFailed', async () => {
    await page.evaluate(() => (window.copyFails = true));
    await button(/^Копировать ключевое/, row(FIRST)).click();
    await button('Копировать все').click();
  });
  await step('copyFailedOver', () => page.clock.fastForward(1700));

  // Metrics.
  await step('rowMoves', async () => {
    const held = await holdNext('PUT');
    await metric(FIRST, QUERIES).fill('99999');
    await page.keyboard.press('Tab');
    await held.reached;
    await page.keyboard.type('7');
    held.release();
  });
  await step('rowMovedText', () => page.keyboard.press('Tab'));
  await step('metricSame', async () => {
    await metric(FIRST, QUERIES).fill(' 99999 ');
    await metric(FIRST, QUERIES).blur();
  });
  await step('metricsQueued', async () => {
    await metric(SECOND, 'Объём показов/мес').fill('10');
    await metric(SECOND, QUERIES).fill('');
    await metric(SECOND, 'Цена клика, руб.').fill('1,5');
    await metric(SECOND, 'Цена клика, руб.').blur();
  });
  await step('metricRefused', async () => {
    const failing = (route) =>
      route.fulfill({
        status: 422,
        json: { error: { code: 'validation', message: 'Не число.' } },
      });
    await page.route('**/demand/metric', failing);
    await metric(SECOND, 'Ставка, руб.').fill('много');
    await metric(SECOND, 'Ставка, руб.').blur();
    await block.getByText('Не число.').waitFor();
    await page.unroute('**/demand/metric', failing);
  });

  // The phrase itself.
  const name = (key) => row(key).getByLabel('Ключевое слово', { exact: true });
  await step('renameEmpty', async () => {
    await name(ANOMALY).fill('  ');
    await name(ANOMALY).blur();
  });
  await step('rename', async () => {
    await name(ANOMALY).fill(' Платье за три дня ');
    await name(ANOMALY).blur();
  });
  const renamed = 'платье за три дня';
  await step('renameTaken', async () => {
    await name(renamed).fill(FIRST);
    await name(renamed).blur();
  });
  await step('relevanceHeld', async () => {
    const held = await holdNext('PUT');
    const select = row(FIRST).getByRole('combobox');
    await select.selectOption('high');
    await held.reached;
    steps.relevanceWhileSaving = await select.inputValue();
    held.release();
  });
  await step('notRelevant', () =>
    row(FIRST).getByRole('combobox').selectOption('not_relevant'),
  );
  await step('relevanceNone', () =>
    row(FIRST).getByRole('combobox').selectOption(''),
  );
  await step('wordstatOpen', () =>
    button('Внести данные Wordstat', row(FIRST)).click(),
  );
  await step('wordstat', async () => {
    const field = (label) => row(FIRST).getByLabel(label, { exact: true });
    await field('Частота').fill('800');
    await field('Регион отчёта').fill('Тверь');
    await field('Период с').fill('2026-11-01');
    await field('Период по').fill('2026-11-30');
    await field('Тип запроса и операторы').fill('фраза');
    await field('Дата получения').fill('2026-12-02');
    await button('Сохранить', row(FIRST)).click();
  });
  await step('wordstatCleared', () =>
    button('Снять подтверждение', row(FIRST)).click(),
  );
  await step('wordstatClosed', () => button('Закрыть', row(FIRST)).click());

  // «Источник».
  await step('source', () => source(FIRST));
  await step('sourceHeld', async () => {
    const held = await holdNext('PUT');
    await popover.getByRole('radio', { name: 'JTBD №2' }).click();
    await held.reached;
    steps.sourceWhileSaving = await look().then(({ choices }) => choices);
    held.release();
  });
  await step('undone', () => button('Отменить').click());
  await step('onPageHeld', async () => {
    await source(SECOND);
    const held = await holdNext('POST');
    await popover.getByRole('checkbox').click();
    await held.reached;
    steps.pageWhileSaving = await popover.getByRole('checkbox').isChecked();
    held.release();
  });
  await step('offPage', () => popover.getByRole('checkbox').click());
  await step('sourceClosed', () => page.mouse.click(5, 5));
  await step('sourceLeaves', async () => {
    // The phrase leaves the open tab together with its popover.
    await tab(/^JTBD №2/);
    await source(SECOND);
    await popover.getByRole('radio', { name: 'Вне JTBD' }).click();
  });

  // A JTBD.
  // The text of the label also has the initial text of its field.
  const part = (label) =>
    block.locator('label', { hasText: label }).locator('textarea');
  await step('part', async () => {
    await part('Какой результат нужен').fill(' спокойна и красива ');
    await part('Какой результат нужен').blur();
  });
  await step('partsAtOnce', async () => {
    await part('В какой ситуации').fill('до свадьбы неделя');
    await part('Что клиент хочет').fill('');
    await part('Что клиент хочет').blur();
  });
  await step('jtbdDeleted', () => button('Удалить JTBD').click());
  await step('jtbdAdded', () => button('+ JTBD').click());
  await step('jtbdFull', () => tab(/^JTBD №3/));

  // Import with metrics from the open tab.
  const inputs = block.locator('input[type=file]');
  await step('import', () =>
    inputs
      .first()
      .setInputFiles(
        csv(
          'новые.csv',
          'Фраза;Показы в месяц\nпышное платье;11\nплатье на заказ;12\nИтого;23\n',
        ),
      ),
  );
  await step('unmatched', () => block.getByText(/^Не сопоставлено/).click());
  await step('importEmpty', () =>
    inputs.first().setInputFiles(csv('пусто.csv', ' ;\n')),
  );

  // «+ Добавить запрос в анализ».
  const add = '+ Добавить запрос в анализ';
  const adding = block.getByLabel('Новый запрос');
  await step('adding', () => button(add).click());
  await step('addingLeft', () => adding.blur());
  await step('addingEmpty', async () => {
    await button(add).click();
    await page.keyboard.press('Enter');
  });
  await step('added', async () => {
    await adding.fill(' Платье напрокат ');
    await page.keyboard.press('Enter');
  });
  await step('addRefused', async () => {
    await button(add).click();
    await adding.fill('!!!');
    await button(add).click();
  });
  await step('addAgain', async () => {
    await adding.fill('платье напрокат');
    await page.keyboard.press('Enter');
  });

  // The candidates.
  await step('allAgain', () => tab(/^Все/));
  const card = block.locator('#product-card-candidates');
  const candidate = (key) => card.locator(`[data-candidate="${key}"]`);
  const phrase = (within) =>
    within.getByLabel('Ключевая фраза', { exact: true });
  await step('toCandidates', () =>
    button(/^Перенести фразу/, row('пышное платье')).click(),
  );
  await step('card', () => card.locator('summary').click());
  await step('candidateMetric', async () => {
    const cell = candidate(MOVED).getByLabel(QUERIES, { exact: true });
    await cell.fill('33');
    await cell.blur();
  });
  await step('candidateRating', () =>
    candidate(MOVED).getByRole('combobox').selectOption('not_relevant'),
  );
  await step('candidateText', async () => {
    await phrase(candidate(MOVED)).fill('Фата за полцены');
    await phrase(candidate(MOVED)).blur();
  });
  await step('candidateRefused', async () => {
    const added = candidate('фата за полцены');
    await phrase(added).fill('ф'.repeat(600));
    await phrase(added).blur();
  });
  await step('candidateConflict', async () => {
    const { card: now } = await api(demand);
    const { id, version } = now.keywords.find((k) => k.value.startsWith('Фат'));
    await api(
      `${root}/keywords/${id}`,
      'PATCH',
      { value: 'фата длинная' },
      version,
    );
    const added = candidate('фата за полцены');
    await phrase(added).fill('фата короткая');
    await phrase(added).blur();
  });
  await step('candidateAdded', async () => {
    await button('+ Добавить вручную').click();
    await quiet();
    await page.keyboard.type('вуаль');
  });
  await step('candidateSaved', () => page.keyboard.press('Tab'));
  await step('confirmed', () => button('✓ Подтвердить', card).first().click());
  await step('toCard', async () => {
    // Only a confirmed candidate has this link; it opens the closed card.
    await card.locator('summary').click();
    await button('Gate 1').first().click();
  });
  await step('deleted', () =>
    button(/^Удалить кандидата/)
      .first()
      .click(),
  );
  await step('generated', () => button('Сгенерировать кандидатов').click());
  await step('cardExport', () => button('Экспорт CSV', card).click());
  await step('cardFileEmpty', () =>
    inputs.nth(1).setInputFiles(csv('пусто.csv', '\n')),
  );
  const chosen = () =>
    inputs.nth(1).setInputFiles(csv('фразы.csv', 'шлейф\nкринолин\nшлейф\n'));
  const dialog = page.locator('dialog');
  await step('cardFile', async () => {
    await chosen();
    await dialog.waitFor();
    steps.dialog = await dialog.innerText();
  });
  await step('cardFileCancelled', () => button('Отмена', dialog).click());
  await step('cardFileAdded', async () => {
    await chosen();
    await button(/^Добавить к существующим/, dialog).click();
  });
  await step('cardFileReplaced', async () => {
    await chosen();
    await button(/^Заменить полностью/, dialog).click();
  });

  // Another window, a failed read, leaving.
  await step('elsewhere', async () => {
    await metric(SECOND, 'Ставка, руб.').fill('8');
    await api(demand + '/metric', 'PUT', {
      key: GATE0,
      metric: 'query_count',
      value: '100000',
    });
    await api(demand + '/phrases', 'POST', { value: 'из другого окна' });
    await refocus();
  });
  await search.fill('плать');
  // The failed read removes the field with the focus: its text is not saved.
  await metric(FIRST, QUERIES).fill('123');
  // The save of the field left above answers before the data becomes stale.
  await quiet();
  const failing = (route) =>
    route.request().method() === 'GET'
      ? route.fulfill({
          status: 500,
          json: { error: { code: 'internal', message: 'Ошибка чтения.' } },
        })
      : route.fallback();
  await page.route(`**/api${demand}`, failing);
  await refocus();
  for (let wait = 0; wait < 20; wait += 1) {
    if (await page.getByText('Ошибка чтения.').count()) break;
    await page.clock.fastForward(1000);
    await quiet();
  }
  steps.failed = [
    await page.getByText('Ошибка чтения.').count(),
    await block.count(),
  ];
  await page.unroute(`**/api${demand}`, failing);
  await step('recovered', async () => {
    await refocus();
    await block.waitFor();
  });
  const leaving = await holdNext('PUT');
  await metric(FIRST, QUERIES).fill('321');
  await page.locator(`a[href="${root}/gates/starting-point"]`).first().click();
  await leaving.reached;
  await page.waitForURL('**/gates/starting-point*');
  leaving.release();
  await quiet();
  await step('left', async () => {
    await page.goBack();
    await block.waitFor();
  });
  await button('Gate 0').first().click();
  await page.waitForURL('**/gates/starting-point*');
  await quiet();
  const stored = JSON.parse(named(JSON.stringify(await api(demand))));
  const keywords = await api(productRoot + '/keywords');
  assert.deepEqual(errors, []);
  await context.close();
  return {
    steps,
    writes,
    bodies,
    files,
    dialogs,
    stored: { ...stored, last_import: null },
    keywords: keywords.keywords.map(({ value, status }) => [value, status]),
  };
}

/** Names the side of a failed step. */
const side = (origin) =>
  journey(origin).catch((error) => {
    throw new Error(`Failed on ${origin}`, { cause: error });
  });

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    side(origins.react),
    side(origins.rust),
  ]);
  if (process.env.GURU_JOURNEY_PRINT)
    console.log(JSON.stringify({ react, rust }, null, 1));
  assert.deepEqual(rust, react);
  console.log(
    `G01Ae journey: React and Rust observations are identical (${Object.keys(react.steps).length} steps, ${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
