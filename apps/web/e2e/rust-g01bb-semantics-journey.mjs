// G01Bb behavior journey of «Семантика страницы» on the React reference and the
// Rust candidate against one isolated local API. After every step the section,
// the import dialog and the focus must be identical, and so must the requests
// with their bodies.
// - rows: add, type, the 0.8 second pause, remove, repeats and blanks;
// - a save in flight with later edits, a refusal and its retry;
// - values changed in another window while a query is being typed in;
// - analysis of the page's text, copy, export;
// - import of CSV in both formats, cancelled, added, replaced and refused;
// - leaving the page before the pause ends.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  block,
  button,
  openHome,
  openSemantics,
  seedCtas,
  seedHome,
  seedSemantics,
  semantics,
  servePictures,
} from './rust-g01b-fixture.mjs';

const account = {
  email: `g01bb-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка семантики',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  const audit = root + '/site-audit';
  const category = await api(root + '/categories', 'POST', { name: 'Платья' });
  await seedCtas(api, { root });
  await seedHome(api, { audit, categories: [category.id] });
  await seedSemantics(api, { audit });
  await servePictures(page);
  const bodies = [];
  page.on('request', (request) => {
    if (request.method() === 'GET' || !request.url().includes(audit)) return;
    bodies.push([
      request.method(),
      new URL(request.url()).pathname.split('/site-audit')[1],
      request.postDataJSON(),
    ]);
  });
  const steps = {};
  const state = () =>
    semantics(page).evaluate((node) => {
      const active = document.activeElement;
      return {
        text: node.innerText,
        rows: [...node.querySelectorAll('input[type=text]')].map((e) => [
          e.value,
          e.ariaLabel,
          e.readOnly,
          e.closest('[id]').id,
        ]),
        dialog: document.querySelector('dialog[open]')?.innerText ?? null,
        error: [...document.querySelectorAll('#site-audit [role=alert]')].map(
          (e) => e.innerText,
        ),
        focus: [active?.tagName, active?.ariaLabel, active?.value],
      };
    });
  const step = async (name, action) => {
    try {
      await action();
      await quiet();
      steps[name] = await state();
    } catch (error) {
      error.message = `${origin} step ${name}: ${error.message}`;
      throw error;
    }
  };
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(`${origin}${root}/gates/analytics`);
    await block(page).waitFor({ timeout: 60000 });
    await openHome(page);
    await openSemantics(page);
    await quiet();
  };
  const leave = () => page.evaluate(() => document.activeElement?.blur());
  const query = (n) =>
    semantics(page).getByLabel(`Поисковый запрос ${n}`, { exact: true });
  const act = (name) => button(semantics(page), name).click();
  const matches = (url) => url.pathname.startsWith('/api' + audit);
  const route = async (handler) => {
    const own = (request) =>
      request.request().method() === 'GET'
        ? request.fallback()
        : handler(request);
    await page.route(matches, own);
    return () => page.unroute(matches, own);
  };
  const refuse = () =>
    route((request) =>
      request.fulfill({
        status: 500,
        json: { error: { code: 'internal', message: 'Запись закрыта' } },
      }),
    );
  const hold = async () => {
    let release;
    let arrived;
    const held = new Promise((resolve) => (release = resolve));
    const reached = new Promise((resolve) => (arrived = resolve));
    let holding = true;
    const stop = await route(async (request) => {
      if (!holding) return request.fallback();
      holding = false;
      arrived();
      await held;
      await request.continue();
    });
    return { release, reached, stop };
  };
  const refocus = async () => {
    await page.clock.fastForward(60000);
    await page.evaluate(() => {
      window.dispatchEvent(new Event('focus'));
      window.dispatchEvent(new Event('visibilitychange'));
      document.dispatchEvent(new Event('visibilitychange'));
    });
    await quiet();
  };
  const file = (text, name = 'запросы.csv') =>
    semantics(page)
      .locator('input[type=file]')
      .setInputFiles({ name, mimeType: 'text/csv', buffer: Buffer.from(text) });

  // Playwright's clock counts timers from 1e12, which the i32 handles of Rust
  // cannot clear; browsers count from 1.
  await page.clock.install();
  await page.addInitScript(() => {
    const base = 1e12;
    for (const kind of ['Timeout', 'Interval']) {
      const set = window[`set${kind}`].bind(window);
      const clear = window[`clear${kind}`].bind(window);
      window[`set${kind}`] = (...args) => {
        const id = set(...args);
        return id > base ? id - base : id;
      };
      window[`clear${kind}`] = (id) =>
        clear(typeof id === 'number' && id < base ? id + base : id);
    }
    // `about:blank` has no clipboard.
    if (!navigator.clipboard) return;
    window.copied = [];
    navigator.clipboard.writeText = async (text) => {
      if (window.copyFails) throw new Error('denied');
      window.copied.push(text);
    };
  });
  await step('open', () => visit());
  await step('add', async () => {
    await act('Добавить запрос');
    await page.waitForFunction(
      () => document.activeElement?.ariaLabel === 'Поисковый запрос 4',
    );
  });
  await step('addAgain', () => act('Добавить запрос'));
  await step('typed', async () => {
    await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1000);
    await query(4).fill('платье');
    await page.clock.runFor(700);
    await query(4).fill('платье невесты');
    await page.clock.runFor(790);
    steps.before = bodies.length;
    await page.clock.runFor(20);
    await quiet();
    await page.clock.resume();
  });
  await step('left', () => leave());
  await step('repeat', async () => {
    await act('Добавить запрос');
    await query(5).fill('  Платье невесты ');
    await leave();
  });
  await step('removed', () => act('Удалить запрос ателье рядом'));
  await step('emptied', async () => {
    await query(1).fill('');
    await leave();
  });
  await step('laterEdit', async () => {
    const held = await hold();
    await query(1).fill('первый вариант');
    await leave();
    await held.reached;
    await query(1).fill('второй вариант');
    held.release();
    await quiet();
    await held.stop();
  });
  await step('laterEditLeft', () => leave());
  await step('refused', async () => {
    const stop = await refuse();
    await query(1).fill('третий вариант');
    await leave();
    await semantics(page).getByRole('alert').waitFor();
    await stop();
  });
  await step('retried', () => act('Повторить сохранение'));
  await step('elsewhere', async () => {
    await query(1).fill('недописанный');
    await api(`${audit}/semantics`, 'PUT', {
      page: 'home',
      keywords: ['из другого окна'],
    });
    await refocus();
  });
  await step('elsewhereLeft', () => leave());
  await step('elsewhereShown', async () => {
    await api(`${audit}/semantics`, 'PUT', {
      page: 'home',
      keywords: ['ещё из другого окна', 'второй'],
    });
    await refocus();
  });
  await step('analyzed', () => act('Анализировать текст'));
  await step('copied', () => act('Копировать все'));
  steps.copied.text = await page.evaluate(() => window.copied);
  await step('copyFailed', async () => {
    await page.evaluate(() => (window.copyFails = true));
    await act('Копировать все');
  });

  await step('emptyFile', () => file('\n\n'));
  await step('refusedFile', async () => {
    const stop = await refuse();
    await file('пошив\n');
    await quiet();
    await stop();
  });
  await step('brokenFile', () => file('не таблица', 'запросы.xlsx'));
  await step('importList', () => file('Пошив платья\nпошив пальто\n'));
  await step('importEscape', () => page.keyboard.press('Escape'));
  const pick = (name) =>
    page.locator('dialog[open]').getByRole('button', { name }).click();
  await step('importAdded', async () => {
    await file('Пошив платья\nпошив пальто\nпошив пальто\n');
    await pick(/Добавить к существующим/);
  });
  await step('importReplaced', async () => {
    await file(
      'phrase,source,status,vol,forecast_clicks\nпошив шубы,manual,draft,"1 200",15\n',
    );
    await pick(/Заменить полностью/);
  });
  const [download] = await Promise.all([
    page.waitForEvent('download'),
    act('Экспорт CSV'),
  ]);
  steps.exported = [
    download.suggestedFilename(),
    await readFile(await download.path(), 'utf8'),
  ];
  await step('elsewhereSnippet', async () => {
    await api(`${audit}/cards/home/fields`, 'PATCH', {
      key: 'seo_keywords',
      value: 'шубы, пальто на заказ',
    });
    await refocus();
  });

  // The page goes before the pause ends; the query is still saved.
  await query(1).fill('сохранено после ухода');
  await page.goBack();
  await quiet();
  await page.clock.runFor(1000);
  await quiet();
  await step('back', () => visit());
  await context.close();
  return { steps, writes, bodies, errors };
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  if (process.env.GURU_JOURNEY_PRINT)
    console.log(JSON.stringify({ react, rust }, null, 1));
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log(
    `G01Bb journey: ${Object.keys(react.steps).length} React and Rust observations are identical (${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
