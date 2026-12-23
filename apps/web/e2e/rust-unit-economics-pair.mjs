// G01C.2 paired React/Rust Unit Economics verification against one isolated
// local API. Every capture gets its own freshly seeded project with identical
// data, so server-side writes (conflicts, saves) never leak between sides.
// The element `#unit-economics-block` is compared with exact decoded RGBA:
// the project shell around it belongs to F05.2b and is out of scope here.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { createHash, randomUUID } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import {
  comparePng,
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

const browser = await chromium.launch();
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
async function seed(context, origin, model) {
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
    product_id: product.id,
    uncategorized: false,
  });
  const calculator = `${root}/products/${product.id}/unit-economics`;
  if (model) await api(context, origin, calculator, 'PUT', model, 0);
  return { root, calculator };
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

const scenarios = [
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

async function capture(origin, theme, viewport, scenario, rust, alignTo) {
  const opened = await openVisualPage(browser, { origin, theme, viewport });
  const wasm = new Set();
  opened.page.on('response', (response) => {
    const url = new URL(response.url());
    if (
      url.origin === origin &&
      url.pathname.endsWith('.wasm') &&
      response.ok()
    )
      wasm.add(url.pathname);
  });
  try {
    await login(opened.context, origin);
    const seeded = await seed(opened.context, origin, scenario.model);
    await opened.page.goto(origin + seeded.root + '/gates/analytics');
    await block(opened.page)
      .getByText('5. Проверка, источники и сохранение')
      .waitFor({ timeout: 60000 });
    await settleVisualPage(opened.page);
    const extra =
      (await scenario.action({ ...opened, origin, seeded })) ?? undefined;
    await settleVisualPage(opened.page);
    const element = block(opened.page);
    const offset = () =>
      element.evaluate((node) => node.getBoundingClientRect().top + scrollY);
    if (alignTo !== undefined) {
      // The React gate page renders unmigrated F05.2b/gate content above the
      // block. Chromium rasterizes anti-aliased rounded borders relative to the
      // document, so the candidate block is placed at the same document offset
      // with an empty spacer before the product section. The block itself and
      // its pixels are untouched.
      const delta = alignTo - (await offset());
      assert(delta >= 0, `React block is above the candidate by ${-delta}px`);
      await element.evaluate((node, height) => {
        const spacer = document.createElement('div');
        spacer.dataset.g01cAlignment = '';
        spacer.style.height = `${height}px`;
        node.closest('main').prepend(spacer);
      }, delta);
      await settleVisualPage(opened.page);
      assert.equal(await offset(), alignTo);
    }
    // A click can leave the pointer over a different control once the
    // candidate is aligned; park it outside the block on both sides.
    await opened.page.mouse.move(0, 0);
    await settleVisualPage(opened.page);
    const documentOffset = await offset();
    const box = await element.boundingBox();
    const bytes = await element.screenshot({
      animations: 'disabled',
      caret: 'hide',
      scale: 'css',
    });
    const state = await opened.page.evaluate(() => ({
      theme: document.documentElement.dataset.theme,
      font: getComputedStyle(document.body).fontFamily,
      open: [
        ...document.querySelectorAll(
          '#unit-economics-block details[open] > summary',
        ),
      ].map((e) => e.innerText.trim()),
      inputs: [
        ...document.querySelectorAll(
          '#unit-economics-block input, #unit-economics-block select',
        ),
      ].map((e) => (e.type === 'checkbox' ? String(e.checked) : e.value)),
      text: document.querySelector('#unit-economics-block').innerText,
    }));
    assert.equal(state.theme, theme);
    assert.deepEqual(opened.errors, [], 'Browser page errors');
    if (rust) assert(wasm.size > 0, 'Rust candidate must load its WASM.');
    return { bytes, box, state, extra, wasm: [...wasm], documentOffset };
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
  const comparer = await browser.newPage();
  for (const theme of ['light', 'dark'])
    for (const viewport of [
      { width: 1440, height: 900 },
      { width: 390, height: 844 },
    ])
      for (const scenario of scenarios) {
        const combination = `${theme}-${viewport.width}`;
        if (
          process.env.GURU_G01C_COMBINATION &&
          process.env.GURU_G01C_COMBINATION !== combination
        )
          continue;
        if (
          process.env.GURU_G01C_SCENARIO &&
          process.env.GURU_G01C_SCENARIO !== scenario.name
        )
          continue;
        const name = `${combination}-${scenario.name}`;
        const react = await capture(
          reactOrigin,
          theme,
          viewport,
          scenario,
          false,
        );
        const rust = await capture(
          rustOrigin,
          theme,
          viewport,
          scenario,
          true,
          process.env.GURU_G01C_UNALIGNED ? undefined : react.documentOffset,
        );
        const { diff, ...comparison } = await comparePng(
          comparer,
          react.bytes,
          rust.bytes,
        );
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
            f.react.sha256 === f.rust.sha256 &&
            f.react.filename === f.rust.filename,
        );
        const stateEqual =
          JSON.stringify(react.state) === JSON.stringify(rust.state) &&
          react.box.width === rust.box.width &&
          react.box.height === rust.box.height;
        const entry = {
          name,
          theme,
          viewport,
          scenario: scenario.name,
          react: {
            sha256: digest(react.bytes),
            box: react.box,
            documentOffset: react.documentOffset,
          },
          rust: {
            sha256: digest(rust.bytes),
            box: rust.box,
            documentOffset: rust.documentOffset,
            wasm: rust.wasm,
          },
          comparison,
          stateEqual,
          files,
          filesEqual,
        };
        if (!stateEqual)
          entry.stateDifference = { react: react.state, rust: rust.state };
        results.pairs.push(entry);
        console.log(
          `${name}: ${comparison.differingPixels === 0 ? 'exact' : `DIFF ${comparison.differingPixels} px, max delta ${comparison.maxChannelDelta}`} state=${stateEqual} files=${filesEqual}`,
        );
      }
  await comparer.close();
} finally {
  await browser.close();
  await writeFile(
    join(dir, 'manifest.json'),
    JSON.stringify(results, null, 2) + '\n',
  );
}
const failed = results.pairs.filter(
  (p) => p.comparison.differingPixels !== 0 || !p.stateEqual || !p.filesEqual,
);
assert.equal(failed.length, 0, `${failed.length} differing pairs`);
console.log(`${results.pairs.length} exact pairs.`);
