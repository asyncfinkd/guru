// G01C.2 paired React/Rust Gate 1 verification against one isolated local API.
// Every capture gets its own freshly seeded project with identical data, so
// server-side writes (conflicts, saves) never leak between sides. The full page
// (shell, gate header, section headings, product picker, Unit Economics) is
// compared as exact decoded RGBA without masks, tolerance or retries. The blocks
// that are not completely ported yet (G01A/G01B `WorkflowGroup`s) are hidden with
// `display: none` on both pages, so everything below them moves up to the same
// place. Their ported blocks have their own pairs, rust-g01a-demand-pair.mjs and
// rust-g01ab-pair.mjs.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { createHash, randomUUID } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import {
  comparePng,
  focusedScreenshot,
  localVisualOrigin,
  openVisualPage,
  settleVisualPage,
} from './visual-browser.mjs';

const reactOrigin = localVisualOrigin(
  process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5402',
).origin;
const rustOrigin = localVisualOrigin(
  process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5403',
).origin;
assert(process.env.GURU_G01C_OUTPUT, 'Set GURU_G01C_OUTPUT.');
const dir = process.env.GURU_G01C_OUTPUT;
await mkdir(dir, { recursive: true });
const workers = Number(process.env.GURU_G01C_WORKERS ?? 4);
assert(Number.isInteger(workers) && workers > 0, 'Invalid GURU_G01C_WORKERS');
const UNPORTED = 'main section > div > section[aria-labelledby]';
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');

const MODEL = {
  materials: [
    {
      id: 'm-1',
      name: 'Ткань',
      cost: '12000',
      qty: '40',
      unit: 'м',
      start: '5',
      end: '3',
    },
  ],
  labor: [{ id: 'l-1', name: 'Швея', cost: '60000', hours: '160' }],
  budgets: [
    {
      id: 'b-1',
      name: 'Аренда',
      category: 'Производственные расходы',
      amount: '30000',
    },
    { id: 'b-2', name: '', category: 'Реклама и продажи', amount: '15000' },
  ],
  product: {
    name: 'Сумка',
    type: 'product',
    base_materials: [
      {
        id: 'bm-1',
        material_id: 'm-1',
        width: '',
        length: '',
        usage: '1,5',
        usage_unit: 'м',
        loss: '5',
      },
    ],
    work: [{ id: 'w-1', labor_id: 'l-1', hours: '2' }],
    extra_materials: [
      {
        id: 'em-1',
        name: 'Фурнитура',
        cost: '500',
        qty: '100',
        unit: 'шт.',
        usage: '2',
        usage_unit: 'шт.',
        loss: '0',
      },
    ],
    individual: [{ id: 'i-1', name: 'Упаковка', amount: '50' }],
    quality_loss: '20',
  },
  pricing: {
    markup: '100',
    fees: '6',
    round: '100',
    actual: '1890',
    order_units: '1',
    order_revenue: '',
    order_refunds: '',
    target_order_profit: '',
  },
};
const INVALID = { ...MODEL, pricing: { ...MODEL.pricing, fees: '120' } };

// Partial raster makes either frontend alternate between two rasters.
const launch = () => chromium.launch({ args: ['--disable-partial-raster'] });
const browser = await launch();
const account = {
  email: `g01c-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка юнит-экономики',
};
const results = { account: account.email, pairs: [], behavior: [] };

async function login(context, origin) {
  const response = await context.request.post(origin + '/api/auth/login', {
    data: { email: account.email, password: account.password },
  });
  assert(response.ok(), await response.text());
}

async function api(context, origin, path, method = 'GET', data, version) {
  const response = await context.request.fetch(origin + '/api' + path, {
    method,
    data,
    headers: method === 'PUT' ? { 'If-Match': String(version ?? 0) } : {},
  });
  assert(response.ok(), `${method} ${path}: ${await response.text()}`);
  return response.json();
}

/** One project, direction and product; optionally a saved calculator model. */
async function seed(context, origin, { model, unselected }) {
  const project = await api(context, origin, '/projects', 'POST', {
    name: 'Юнит-экономика',
  });
  const root = `/projects/${project.id}`;
  const category = await api(context, origin, root + '/categories', 'POST', {
    name: 'Сумки',
  });
  const product = await api(context, origin, root + '/products', 'POST', {
    name: 'Сумка',
    primary_category_id: category.id,
    continuum: 'pure_product',
  });
  await api(context, origin, root + '/product-selection', 'PUT', {
    category_id: category.id,
    product_id: unselected ? null : product.id,
    uncategorized: false,
  });
  const calculator = `${root}/products/${product.id}/unit-economics`;
  if (model) await api(context, origin, calculator, 'PUT', model, 0);
  return { root, calculator, list: `${root}/unit-economics` };
}

const block = (page) => page.locator('#unit-economics-block');
const field = (page, name) =>
  block(page).getByRole('spinbutton', { name }).first();
const isSave = (calculator) => (request) =>
  request.method() === 'PUT' && request.url().endsWith(calculator);

async function openAll(page) {
  // Every calculator subsection shares one remembered preference.
  await block(page).locator('details:not([open]) > summary').first().click();
  await page.waitForFunction(
    () =>
      document.querySelectorAll('#unit-economics-block details:not([open])')
        .length === 0,
  );
}

async function blur(page) {
  await page.evaluate(() => document.activeElement?.blur());
}

async function download(page, name) {
  const [file] = await Promise.all([
    page.waitForEvent('download'),
    block(page).getByRole('button', { name }).click(),
  ]);
  return {
    filename: file.suggestedFilename(),
    bytes: await readFile(await file.path()),
  };
}

const failure = {
  status: 500,
  contentType: 'application/json',
  body: JSON.stringify({
    error: { code: 'internal', message: 'Расчёт недоступен' },
  }),
};
const skeleton = (page) =>
  page.locator('main section .animate-pulse:visible').first().waitFor();
/** Keep one read pending for the whole capture. */
const hold = (path) => (page, seeded) =>
  page.route('**/api' + seeded[path], () => {});
const fail = (path) => (page, seeded) =>
  page.route('**/api' + seeded[path], (route) => route.fulfill(failure));

const scenarios = [
  {
    name: 'no-product',
    unselected: true,
    action: ({ page }) =>
      page
        .getByRole('heading', { name: 'Продукт/Услуга', exact: true })
        .waitFor(),
  },
  {
    name: 'block-loading',
    pending: true,
    before: hold('list'),
    action: ({ page }) => skeleton(page),
  },
  {
    name: 'calculator-loading',
    pending: true,
    before: hold('calculator'),
    action: ({ page }) => skeleton(page),
  },
  ...['list', 'calculator'].map((path) => ({
    name: `${path === 'list' ? 'block' : 'calculator'}-error`,
    before: fail(path),
    action: ({ page }) =>
      page.getByText('Расчёт недоступен').first().waitFor({ timeout: 60000 }),
  })),
  {
    name: 'import-error',
    model: MODEL,
    action: async ({ page }) => {
      await block(page)
        .locator('input[type=file]')
        .setInputFiles({
          name: 'broken.json',
          mimeType: 'application/json',
          buffer: Buffer.from('{"materials": ['),
        });
      await block(page).getByRole('alert').first().waitFor();
    },
  },
  {
    name: 'print-open',
    model: MODEL,
    action: async ({ page }) => {
      await openAll(page);
      await page.emulateMedia({ media: 'print' });
    },
  },
  { name: 'empty', model: null, action: async () => {} },
  { name: 'saved-collapsed', model: MODEL, action: async () => {} },
  { name: 'saved-open', model: MODEL, action: ({ page }) => openAll(page) },
  {
    name: 'validation-open',
    model: INVALID,
    action: ({ page }) => openAll(page),
  },
  {
    name: 'show-all',
    model: MODEL,
    action: async ({ page }) => {
      await block(page).getByText('Показать все направления').click();
      await block(page)
        .getByRole('button', { name: 'Свернуть расчёт' })
        .waitFor();
    },
  },
  {
    name: 'conflict',
    model: MODEL,
    action: async ({ page, context, origin, seeded }) => {
      const current = await api(context, origin, seeded.calculator);
      await api(
        context,
        origin,
        seeded.calculator,
        'PUT',
        { ...current.model, pricing: { ...current.model.pricing, fees: '7' } },
        current.version,
      );
      await Promise.all([
        page.waitForResponse(
          (r) => isSave(seeded.calculator)(r.request()) && r.status() === 409,
        ),
        field(page, /Комиссии и налоги/).fill('12'),
      ]);
      await block(page)
        .getByText(/Расчёт обновлён в другом окне/)
        .waitFor();
      await blur(page);
      // The conflicting draft can be exported before the saved version is loaded.
      return { export: await download(page, 'Экспортировать JSON') };
    },
  },
  {
    name: 'failed-request',
    model: MODEL,
    action: async ({ page, seeded }) => {
      await page.route('**/api' + seeded.calculator, (route) =>
        isSave(seeded.calculator)(route.request())
          ? route.abort()
          : route.continue(),
      );
      await field(page, /Комиссии и налоги/).fill('14');
      await block(page)
        .getByRole('button', { name: 'Повторить сохранение' })
        .waitFor();
      await blur(page);
      return { csv: await download(page, 'Экспортировать CSV') };
    },
  },
];

async function capture(browser, origin, theme, viewport, scenario, rust) {
  const opened = await openVisualPage(browser, { origin, theme, viewport });
  const { page } = opened;
  const wasm = new Set();
  page.on('response', (response) => {
    const url = new URL(response.url());
    if (
      url.origin === origin &&
      url.pathname.endsWith('.wasm') &&
      response.ok()
    )
      wasm.add(url.pathname);
  });
  // While one read is held the network never becomes idle; wait until every
  // other request has finished instead.
  const open = new Set();
  let changed = Date.now();
  page.on('request', (request) => {
    open.add(request);
    changed = Date.now();
  });
  for (const event of ['requestfinished', 'requestfailed'])
    page.on(event, (request) => {
      open.delete(request);
      changed = Date.now();
    });
  const settle = async () => {
    if (scenario.pending) {
      const deadline = Date.now() + 60000;
      while (open.size !== 1 || Date.now() - changed < 500) {
        assert(Date.now() < deadline, `${open.size} requests are still open`);
        await new Promise((resolve) => setTimeout(resolve, 50));
      }
    }
    await settleVisualPage(page, { waitForNetworkIdle: !scenario.pending });
  };
  try {
    await login(opened.context, origin);
    const seeded = await seed(opened.context, origin, scenario);
    await scenario.before?.(page, seeded);
    await page.goto(origin + seeded.root + '/gates/analytics');
    await page
      .getByRole('combobox', { name: /категори/i })
      .first()
      .waitFor({
        timeout: 60000,
      });
    if (!scenario.before && !scenario.unselected)
      await block(page)
        .getByText('5. Проверка, источники и сохранение')
        .waitFor({ timeout: 60000 });
    const hidden = await page.locator(UNPORTED).count();
    const groups = scenario.unselected ? 1 : 2;
    // G01Bf and G01Bg: the product audit group.
    assert.equal(hidden, rust ? groups + 1 : 2 * groups);
    await page.addStyleTag({ content: `${UNPORTED} { display: none; }` });
    await settle();
    const extra =
      (await scenario.action({ ...opened, origin, seeded })) ?? undefined;
    // A click can leave the pointer over a control; park it on both sides.
    await page.mouse.move(0, 0);
    await settle();
    await page.evaluate(() => window.scrollTo(0, 0));
    const bytes = await focusedScreenshot(page, {
      fullPage: true,
      animations: 'disabled',
      caret: 'hide',
      scale: 'css',
    });
    const state = await page.evaluate(() => {
      const main = document.querySelector('main');
      const box = (node) => {
        if (!node) return null;
        const { x, y, width, height } = node.getBoundingClientRect();
        return { x, y, width, height };
      };
      const shown = (nodes) => [...nodes].filter((e) => e.checkVisibility());
      return {
        theme: document.documentElement.dataset.theme,
        font: getComputedStyle(document.body).fontFamily,
        document: [
          document.documentElement.scrollWidth,
          document.documentElement.scrollHeight,
        ],
        main: box(main),
        block: box(document.querySelector('#unit-economics-block')),
        open: shown(main.querySelectorAll('details[open] > summary')).map((e) =>
          e.innerText.trim(),
        ),
        inputs: shown(main.querySelectorAll('input, select')).map((e) =>
          e.type === 'checkbox'
            ? String(e.checked)
            : e.matches('select')
              ? e.selectedOptions[0]?.text
              : e.value,
        ),
        text: main.innerText,
      };
    });
    assert.equal(state.theme, theme);
    assert.deepEqual(opened.errors, [], 'Browser page errors');
    if (rust) assert(wasm.size > 0, 'Rust candidate must load its WASM.');
    return { bytes, state, extra, wasm: [...wasm] };
  } finally {
    await opened.context.close();
  }
}

try {
  {
    const context = await browser.newContext();
    const response = await context.request.post(
      reactOrigin + '/api/auth/register',
      { data: account },
    );
    assert(response.ok(), await response.text());
    await context.close();
  }
  const queue = [];
  for (const theme of ['light', 'dark'])
    for (const viewport of [
      { width: 1440, height: 900 },
      { width: 390, height: 844 },
    ])
      for (const scenario of scenarios) {
        const combination = `${theme}-${viewport.width}`;
        const { GURU_G01C_COMBINATION, GURU_G01C_SCENARIO } = process.env;
        if (
          (!GURU_G01C_COMBINATION || GURU_G01C_COMBINATION === combination) &&
          (!GURU_G01C_SCENARIO || GURU_G01C_SCENARIO === scenario.name)
        )
          queue.push({ theme, viewport, scenario });
      }
  assert(queue.length > 0, 'No matching scenario');
  await Promise.all(
    Array.from({ length: workers }, async () => {
      const browser = await launch();
      try {
        for (let job; (job = queue.shift());) await comparePair(browser, job);
      } finally {
        await browser.close();
      }
    }),
  );
  results.pairs.sort((a, b) => a.name.localeCompare(b.name));
} finally {
  await browser.close();
  await writeFile(
    join(dir, 'manifest.json'),
    JSON.stringify(results, null, 2) + '\n',
  );
}

async function comparePair(browser, { theme, viewport, scenario }) {
  const name = `${theme}-${viewport.width}-${scenario.name}`;
  const side = (origin, rust) =>
    capture(browser, origin, theme, viewport, scenario, rust);
  const react = await side(reactOrigin, false);
  const rust = await side(rustOrigin, true);
  const comparer = await browser.newPage();
  const { diff, ...comparison } = await comparePng(
    comparer,
    react.bytes,
    rust.bytes,
  );
  await comparer.close();
  await writeFile(join(dir, name + '-react.png'), react.bytes);
  await writeFile(join(dir, name + '-rust.png'), rust.bytes);
  if (diff) await writeFile(join(dir, name + '-diff.png'), diff);
  const files = {};
  for (const [label, side] of [
    ['react', react],
    ['rust', rust],
  ])
    for (const [kind, file] of Object.entries(side.extra ?? {})) {
      await writeFile(
        join(dir, `${name}-${label}-${file.filename}`),
        file.bytes,
      );
      (files[kind] ??= {})[label] = {
        filename: file.filename,
        sha256: digest(file.bytes),
      };
    }
  const filesEqual = Object.values(files).every(
    (f) =>
      f.react.sha256 === f.rust.sha256 && f.react.filename === f.rust.filename,
  );
  const stateEqual = JSON.stringify(react.state) === JSON.stringify(rust.state);
  const entry = {
    name,
    theme,
    viewport,
    scenario: scenario.name,
    react: {
      sha256: digest(react.bytes),
      state: react.state,
    },
    rust: {
      sha256: digest(rust.bytes),
      state: rust.state,
      wasm: rust.wasm,
    },
    comparison,
    stateEqual,
    files,
    filesEqual,
  };
  results.pairs.push(entry);
  console.log(
    `${name}: ${comparison.differingPixels === 0 ? 'exact' : `DIFF ${comparison.differingPixels} px, max delta ${comparison.maxChannelDelta}`} state=${stateEqual} files=${filesEqual}`,
  );
}
const failed = results.pairs.filter(
  (p) => p.comparison.differingPixels !== 0 || !p.stateEqual || !p.filesEqual,
);
assert.equal(failed.length, 0, `${failed.length} differing pairs`);
console.log(`${results.pairs.length} exact pairs.`);
