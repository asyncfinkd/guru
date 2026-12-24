// G01Aa paired React/Rust verification of the first blocks of Gate 1 «Спрос и
// аудитория · Компания»: the group heading, the company foundation panel and
// «Спрос · Компания». Every capture seeds its own project with identical data
// on one isolated local API. The page area from the heading to the end of the
// demand block is compared with exact decoded RGBA; React's next blocks of the
// group are not ported yet.
import { chromium, request } from 'playwright';
import assert from 'node:assert/strict';
import { createHash, randomUUID } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import {
  comparePng,
  focusedScreenshot,
  localVisualOrigin,
  openVisualPage,
  settleVisualPage,
} from './visual-browser.mjs';

const origins = [
  process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5402',
  process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5403',
].map((value) => localVisualOrigin(value).origin);
const dir = process.env.GURU_G01A_OUTPUT;
assert(dir, 'Set GURU_G01A_OUTPUT.');
await mkdir(dir, { recursive: true });
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');
const account = {
  email: `g01aa-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 1',
};
const results = { account: account.email, pairs: [] };

const block = (page) => page.locator('#analytics-company-demand');
const rows = (page) =>
  block(page).locator('details', { hasText: 'Показать строки' });
const row = (page, phrase) =>
  rows(page)
    .locator('.overflow-x-auto > div > div')
    .filter({ has: page.getByText(phrase, { exact: true }) });
const group = (page) =>
  page
    .getByRole('heading', { level: 3, name: 'Спрос и аудитория · Компания' })
    .locator('xpath=..');

const OBSERVATION = {
  source: 'wordstat',
  region: 'Москва',
  period_start: '2026-11-01',
  period_end: '2026-11-30',
  query_type: '"фраза"',
  received_on: '2026-12-01',
};

async function seed(api, scenario) {
  const { id } = await api('/projects', 'POST', { name: 'Ателье «Нить»' });
  const root = `/projects/${id}`;
  if (!scenario.filled) return { root };
  await api(root + '/goals', 'POST', {
    description: 'Получить заявки с действующим контактом',
    metric: 'leads',
    target_value: '155',
  });
  await api(root + '/keywords/import', 'POST', {
    mode: 'add',
    entries: [
      'купить платье на заказ',
      'как сшить платье своими руками',
      'ателье на дому',
      'ремонт одежды срочно в день обращения с выездом мастера на дом',
      'лекала',
    ].map((value) => ({ value, source: 'manual', status: 'confirmed' })),
  });
  const metric = (key, values) =>
    values.reduce(
      (done, [metric, value]) =>
        done.then(() =>
          api(root + '/company-demand/metric', 'PUT', { key, metric, value }),
        ),
      Promise.resolve(),
    );
  await metric('купить платье на заказ', [
    ['vol', '12 000'],
    ['query_count', '3400'],
    ['forecast_clicks', '120'],
    ['click_price', '35,50'],
    ['bid', '40'],
    ['forecast_budget', '4260'],
  ]);
  await metric('ателье на дому', [
    ['query_count', '9000'],
    ['bid', 'от 40 до 95 рублей, уточнить у подрядчика до конца месяца'],
  ]);
  await metric('лекала', [['query_count', 'нет данных']]);
  for (const [phrase_key, count] of [
    ['купить платье на заказ', 1234567],
    ['ателье на дому', 1200],
    ['лекала', 0],
  ])
    await api(root + '/company-demand/wordstat', 'PUT', {
      key: phrase_key,
      observation: { ...OBSERVATION, phrase_key, count },
    });
  await api(root + '/company-comparison/phrase', 'PUT', {
    key: 'ателье на дому',
    relevance: 'high',
  });
  await api(root + '/company-demand/import', 'POST', {
    file_name: 'прогноз.csv',
    rows: [
      ['Ключевое слово', 'Показы в месяц', 'Количество запросов'],
      ['лекала', '500', '40'],
      ['чужая фраза', '1', '1'],
      ['', '5', '5'],
      ['купить платье на заказ', 'много', '1'],
    ],
  });
  return { root };
}

const hold = () => new Promise(() => {});
const serverError = (route) =>
  route.fulfill({
    status: 500,
    json: { error: { code: 'internal', message: 'Внутренняя ошибка.' } },
  });
const READS = ['/company-demand', '/company-comparison', '/company-foundation'];
async function onRequest(page, seeded, method, paths, handler) {
  await page.route('**/api' + seeded.root + '/**', (route) => {
    const path = new URL(route.request().url()).pathname;
    return route.request().method() === method &&
      paths.some((p) => path === '/api' + seeded.root + p)
      ? handler(route)
      : route.fallback();
  });
}

async function open(page, withRows = true) {
  await block(page).locator(':scope > summary').click();
  if (!withRows) return;
  await rows(page).locator(':scope > summary').click();
  await rows(page).getByRole('combobox').waitFor();
}
const editor = (page, phrase) => row(page, phrase).getByRole('button').first();
async function fillForm(page, phrase, values) {
  for (const [name, value] of Object.entries(values))
    await row(page, phrase).locator(`input[name="${name}"]`).fill(value);
}
const FORM = {
  count: '15',
  region: 'Казань',
  period_start: '2026-11-01',
  period_end: '2026-11-30',
  query_type: '"фраза"',
  received_on: '2026-12-01',
};
const LONG = 'ремонт одежды срочно в день обращения с выездом мастера на дом';

const scenarios = [
  {
    name: 'loading',
    pending: true,
    before: ({ page, seeded }) => onRequest(page, seeded, 'GET', READS, hold),
    action: async ({ page }) => {
      await open(page, false);
      await block(page).locator(':scope > div > *').waitFor();
    },
  },
  {
    name: 'load-error',
    before: ({ page, seeded }) =>
      onRequest(page, seeded, 'GET', READS, serverError),
    action: async ({ page }) => {
      await open(page, false);
      await block(page).getByRole('alert').waitFor({ timeout: 30000 });
      await block(page).getByText('Нет данных').waitFor({ timeout: 30000 });
    },
  },
  { name: 'empty-collapsed', action: async () => {} },
  { name: 'empty-open', action: ({ page }) => open(page) },
  { name: 'filled-collapsed', filled: true, action: async () => {} },
  {
    name: 'filled-open',
    filled: true,
    action: async ({ page }) => {
      await group(page)
        .getByRole('button', { name: 'Показать подробности' })
        .click();
      await open(page);
      await block(page)
        .getByText('Не импортировано: 3', { exact: true })
        .click();
      await block(page).getByText('чужая фраза').waitFor();
    },
  },
  {
    // The wide tables scrolled to their end; a repeated confirmed phrase, which
    // the API itself no longer creates, is added to the real answer.
    name: 'scrolled-duplicates',
    filled: true,
    before: ({ page, seeded }) =>
      onRequest(page, seeded, 'GET', ['/company-demand'], async (route) => {
        const response = await route.fetch();
        const json = await response.json();
        json.duplicates = ['Лекала', 'ателье на  дому'];
        await route.fulfill({ response, json });
      }),
    action: async ({ page }) => {
      await open(page);
      await rows(page).getByRole('combobox').selectOption('asc');
      await block(page)
        .locator('.overflow-x-auto')
        .evaluateAll((all) => all.forEach((e) => (e.scrollLeft = 9999)));
    },
  },
  {
    name: 'wordstat-forms',
    filled: true,
    action: async ({ page }) => {
      await open(page);
      await editor(page, LONG).click();
      await editor(page, 'купить платье на заказ').click();
      await row(page, 'купить платье на заказ')
        .getByRole('button', { name: 'Снять подтверждение' })
        .waitFor();
    },
  },
  {
    name: 'wordstat-refused',
    filled: true,
    action: async ({ page }) => {
      await open(page);
      await editor(page, LONG).click();
      await fillForm(page, LONG, { ...FORM, period_start: '2026-12-15' });
      await row(page, LONG).getByRole('button', { name: 'Сохранить' }).click();
      await block(page).getByRole('alert').waitFor();
    },
  },
  {
    name: 'wordstat-saving',
    filled: true,
    pending: true,
    before: ({ page, seeded }) =>
      onRequest(page, seeded, 'PUT', ['/company-demand/wordstat'], hold),
    action: async ({ page }) => {
      await open(page);
      await editor(page, 'лекала').click();
      await fillForm(page, 'лекала', FORM);
      const save = row(page, 'лекала').getByRole('button', {
        name: 'Сохранить',
      });
      await save.click();
      await page.waitForFunction(
        (button) => button.disabled,
        await save.elementHandle(),
      );
    },
  },
  {
    name: 'metric-failed',
    filled: true,
    before: ({ page, seeded }) =>
      onRequest(page, seeded, 'PUT', ['/company-demand/metric'], (route) =>
        route.abort(),
      ),
    action: async ({ page }) => {
      await open(page);
      await page.getByLabel('лекала · Ставка, руб.').fill('12');
      await page.evaluate(() => document.activeElement.blur());
      await block(page).getByRole('alert').waitFor();
    },
  },
  {
    name: 'metric-saved',
    filled: true,
    action: async ({ page }) => {
      await open(page);
      await page
        .getByLabel('лекала · Примерное количество запросов')
        .fill('10 000');
      await page.evaluate(() => document.activeElement.blur());
      await page.waitForFunction(
        () =>
          document.querySelector('#analytics-company-demand textarea')
            .ariaLabel === 'лекала · Объём показов/мес',
      );
    },
  },
  ...[
    ['word-added', 'выкройки', 'Добавлено: выкройки'],
    ['word-refused', 'Лекала', ''],
  ].map(([name, word, text]) => ({
    name,
    filled: true,
    action: async ({ page }) => {
      await open(page);
      await block(page).getByLabel('Новое ключевое слово').fill(word);
      await block(page)
        .getByRole('button', { name: '+ Добавить слово' })
        .click();
      const status = block(page).getByRole('status');
      await status.getByText(text || /./).waitFor();
    },
  })),
  {
    name: 'import-failed-copied',
    filled: true,
    action: async ({ page, context }) => {
      await context.grantPermissions(['clipboard-read', 'clipboard-write']);
      await open(page);
      await block(page)
        .getByRole('button', { name: 'Копировать все слова' })
        .click();
      await block(page).getByText('Скопировано: 5').waitFor();
      await block(page)
        .locator('input[type="file"]')
        .setInputFiles({
          name: 'пусто.csv',
          mimeType: 'text/csv',
          buffer: Buffer.from('\n'),
        });
      await block(page).getByRole('alert').waitFor();
    },
  },
];

async function capture(browser, side, { theme, viewport, scenario }, reactTop) {
  const origin = origins[side];
  const opened = await openVisualPage(browser, { origin, theme, viewport });
  const { page, context } = opened;
  const wasm = new Set();
  page.on('response', (response) => {
    if (response.ok() && response.url().endsWith('.wasm'))
      wasm.add(new URL(response.url()).pathname);
  });
  const api = async (path, method = 'GET', data) => {
    const response = await context.request.fetch(origin + '/api' + path, {
      method,
      data,
    });
    assert(response.ok(), `${method} ${path}: ${await response.text()}`);
    return response.json();
  };
  try {
    await api('/auth/login', 'POST', {
      email: account.email,
      password: account.password,
    });
    const seeded = await seed(api, scenario);
    await scenario.before?.({ page, seeded });
    const settle = () =>
      settleVisualPage(page, { waitForNetworkIdle: !scenario.pending });
    await page.goto(origin + seeded.root + '/gates/analytics');
    await block(page).waitFor({ timeout: 60000 });
    await settle();
    await scenario.action({ page, context, seeded });
    await page.mouse.move(0, 0);
    await page.evaluate(() => window.scrollTo(0, 0));
    await settle();
    const from = await group(page).boundingBox();
    const to = await block(page).boundingBox();
    const clip = {
      x: from.x,
      y: from.y,
      width: from.width,
      height: to.y + to.height - from.y,
    };
    if (reactTop !== undefined) assert.equal(from.y, reactTop, 'Page offset');
    const bytes = await focusedScreenshot(page, {
      fullPage: true,
      clip,
      animations: 'disabled',
      caret: 'hide',
      scale: 'css',
    });
    const state = await group(page).evaluate((node) => {
      const parts = [...node.children].slice(0, 3);
      const all = (selector) =>
        parts.flatMap((part) => [
          ...(part.matches(selector) ? [part] : []),
          ...part.querySelectorAll(selector),
        ]);
      return {
        theme: document.documentElement.dataset.theme,
        text: parts.map((part) => part.innerText),
        open: all('details[open] > summary').map((e) => e.innerText.trim()),
        inputs: all('input, select, textarea').map((e) => [
          e.ariaLabel,
          e.value,
        ]),
        disabled: all('button:disabled').map((e) => e.innerText.trim()),
        titles: all('[title]').map((e) => e.title),
        scroll: all('.overflow-x-auto').map((e) => e.scrollLeft),
      };
    });
    assert.equal(state.theme, theme);
    assert.deepEqual(opened.errors, [], 'Browser page errors');
    if (side) assert(wasm.size > 0, 'Rust candidate must load its WASM.');
    return { bytes, clip, state, wasm: [...wasm] };
  } finally {
    await context.close();
  }
}

async function pair(browser, comparer, job) {
  const { theme, viewport, scenario } = job;
  const name = `${theme}-${viewport.width}-${scenario.name}`;
  // Two captures prove that the reference is reproducible.
  const [react, repeat] = await Promise.all([
    capture(browser, 0, job),
    capture(browser, 0, job),
  ]);
  const rust = await capture(browser, 1, job, react.clip.y);
  const { diff, ...comparison } = await comparePng(
    comparer,
    react.bytes,
    rust.bytes,
  );
  await writeFile(join(dir, name + '-react.png'), react.bytes);
  await writeFile(join(dir, name + '-rust.png'), rust.bytes);
  if (diff) await writeFile(join(dir, name + '-diff.png'), diff);
  const stateEqual =
    JSON.stringify([react.state, react.clip]) ===
    JSON.stringify([rust.state, rust.clip]);
  const reproducible = digest(react.bytes) === digest(repeat.bytes);
  const side = ({ bytes, clip, wasm }) => ({
    sha256: digest(bytes),
    clip,
    wasm,
  });
  results.pairs.push({
    name,
    react: side(react),
    rust: side(rust),
    comparison,
    reproducible,
    stateEqual,
    ...(!stateEqual && {
      stateDifference: { react: react.state, rust: rust.state },
    }),
  });
  const exact = comparison.differingPixels === 0;
  console.log(
    `${name}: ${exact ? 'exact' : `DIFF ${comparison.differingPixels} px, max delta ${comparison.maxChannelDelta}`} state=${stateEqual}${reproducible ? '' : ' REFERENCE NOT REPRODUCIBLE'}`,
  );
  return exact && stateEqual && reproducible;
}

const context = await request.newContext();
const registered = await context.post(origins[0] + '/api/auth/register', {
  data: account,
});
assert(registered.ok(), await registered.text());
await context.dispose();
const only = (name, value) => !process.env[name] || process.env[name] === value;
const jobs = ['light', 'dark'].flatMap((theme) =>
  [
    { width: 1440, height: 900 },
    { width: 390, height: 844 },
  ].flatMap((viewport) =>
    scenarios
      .filter(
        ({ name }) =>
          only('GURU_G01A_COMBINATION', `${theme}-${viewport.width}`) &&
          only('GURU_G01A_SCENARIO', name),
      )
      .map((scenario) => ({ theme, viewport, scenario })),
  ),
);
const total = jobs.length;
const failed = [];
try {
  await Promise.all(
    Array.from(
      { length: Number(process.env.GURU_G01A_WORKERS ?? 6) },
      async () => {
        // Full raster on both sides: partial raster varies between captures.
        const browser = await chromium.launch({
          args: ['--disable-partial-raster'],
        });
        try {
          const comparer = await browser.newPage();
          for (let job; (job = jobs.shift());) {
            const name = `${job.theme}-${job.viewport.width}-${job.scenario.name}`;
            const passed = await pair(browser, comparer, job).catch((error) => {
              console.error(`${name}: FAILED`, error);
              return false;
            });
            if (!passed) failed.push(name);
          }
        } finally {
          await browser.close();
        }
      },
    ),
  );
} finally {
  await writeFile(
    join(dir, 'manifest.json'),
    JSON.stringify(results, null, 2) + '\n',
  );
}
assert.deepEqual(failed, [], 'Differing pairs');
console.log(`${total} exact pairs.`);
