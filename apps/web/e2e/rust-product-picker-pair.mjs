// Paired React/Rust verification of the shared gate product picker
// (F05.2b2). Both fixtures mount the production component against the same
// disposable API project, through a same-origin proxy. Exact RGBA comparison;
// no masks or tolerance.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium, request } from 'playwright';

import { capturePair, localVisualOrigin } from './visual-browser.mjs';

assert(process.env.GURU_PICKER_OUTPUT, 'Set GURU_PICKER_OUTPUT');
const output = process.env.GURU_PICKER_OUTPUT;
const api = localVisualOrigin(
  process.env.GURU_PICKER_API_ORIGIN ?? 'http://127.0.0.1:5351',
);
const origins = {
  react: localVisualOrigin(
    process.env.GURU_PICKER_REACT_ORIGIN ??
      'http://127.0.0.1:5352/e2e/product-picker/',
  ),
  rust: localVisualOrigin(
    process.env.GURU_PICKER_RUST_ORIGIN ?? 'http://127.0.0.1:5353/',
  ),
};
// The real applications (production React preview, optimized Trunk build) for
// the root not-found route.
const apps = {
  react: localVisualOrigin(
    process.env.GURU_APP_REACT_ORIGIN ?? 'http://127.0.0.1:5354/',
  ),
  rust: localVisualOrigin(
    process.env.GURU_APP_RUST_ORIGIN ?? 'http://127.0.0.1:5355/',
  ),
};
const only = process.env.GURU_PICKER_SCENARIO;
const onlyCombination = process.env.GURU_PICKER_COMBINATION;
await mkdir(output, { recursive: true });
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');

const CATEGORY_LABEL = 'Для какой категории фиксируем данные?';
const PRODUCT_LABEL = 'Для какого продукта фиксируем данные?';

// ---- Disposable fixture data through the real API. ----
const client = await request.newContext({ baseURL: api.origin });
async function call(method, path, data) {
  const response = await client.fetch(path, { method, data });
  assert(
    response.ok(),
    `${method} ${path}: ${response.status()} ${await response.text()}`,
  );
  return response.status() === 204 ? null : response.json();
}
await call('POST', '/api/auth/register', {
  email: `picker-${Date.now()}@example.test`,
  name: 'Picker fixture',
  password: 'picker-fixture-password',
});
const me = await call('GET', '/api/auth/me');
const cookies = (await client.storageState()).cookies;
const main = await call('POST', '/api/projects', { name: 'Picker' });
const empty = await call('POST', '/api/projects', { name: 'Empty' });
const ceramics = await call('POST', `/api/projects/${main.id}/categories`, {
  name: 'Керамика',
});
const unused = await call('POST', `/api/projects/${main.id}/categories`, {
  name: 'Пустая категория',
});
const product = (name, primary, additional = []) =>
  call('POST', `/api/projects/${main.id}/products`, {
    name,
    primary_category_id: primary,
    additional_category_ids: additional,
  });
const a = await product('A', ceramics.id);
const b = await product('B', ceramics.id);
const long = await product(
  'Керамическая фигурка ручной работы в подарочной упаковке',
  null,
  [ceramics.id],
);
const c = await product('C', null);
const select = (project, body) =>
  call('PUT', `/api/projects/${project}/product-selection`, {
    category_id: null,
    product_id: null,
    uncategorized: false,
    ...body,
  });

const fixtureUrl = (side, project) => {
  const url = new URL(origins[side]);
  url.search = new URLSearchParams({ user: me.id, project }).toString();
  return url.href;
};

async function open(side, { page, context }, project, routes) {
  await context.addCookies(cookies);
  await routes?.(page);
  await page.goto(fixtureUrl(side, project));
  await page.locator('#picker-fixture').waitFor({ timeout: 60000 });
}
const loaded = (page) =>
  page.getByLabel(CATEGORY_LABEL, { exact: true }).waitFor({ timeout: 60000 });

// Each scenario prepares the server state, then the same browser actions.
const scenarios = [
  {
    name: 'loading',
    prepare: () => select(main.id, {}),
    async action(side, opened) {
      const held = [];
      await open(side, opened, main.id, (page) =>
        page.route('**/api/projects/*/catalog', (route) => held.push(route)),
      );
      await opened.page
        .getByRole('status', { name: 'Загрузка…' })
        .waitFor({ timeout: 60000 });
      assert(held.length > 0);
      return {
        waitForNetworkIdle: false,
        cleanup: () => Promise.all(held.map((route) => route.abort())),
      };
    },
  },
  {
    name: 'empty-catalog',
    prepare: () => select(empty.id, {}),
    async action(side, opened) {
      await open(side, opened, empty.id);
      await loaded(opened.page);
    },
  },
  {
    name: 'no-selection',
    prepare: () => select(main.id, {}),
    async action(side, opened) {
      await open(side, opened, main.id);
      await loaded(opened.page);
    },
  },
  {
    name: 'selected',
    prepare: () =>
      select(main.id, { category_id: ceramics.id, product_id: a.id }),
    async action(side, opened) {
      await open(side, opened, main.id);
      await opened.page.locator('#selected', { hasText: 'A' }).waitFor();
    },
  },
  {
    name: 'filter-filled',
    prepare: () =>
      select(main.id, { category_id: ceramics.id, product_id: a.id }),
    async action(side, opened) {
      await open(side, opened, main.id);
      await opened.page.locator('#selected', { hasText: 'A' }).waitFor();
      await opened.page.getByRole('button', { name: 'Заполнены 1' }).click();
      await opened.page.mouse.move(0, 0);
    },
  },
  {
    name: 'filter-not-filled',
    prepare: () =>
      select(main.id, { category_id: ceramics.id, product_id: a.id }),
    async action(side, opened) {
      await open(side, opened, main.id);
      await opened.page.locator('#selected', { hasText: 'A' }).waitFor();
      await opened.page.getByRole('button', { name: 'Не заполнены 2' }).click();
      await opened.page.mouse.move(0, 0);
    },
  },
  {
    // Nothing in «Без категории» is ready: «Заполнены 0» leaves no option.
    name: 'no-filtered',
    prepare: () => select(main.id, { uncategorized: true, product_id: c.id }),
    async action(side, opened) {
      await open(side, opened, main.id);
      await opened.page.locator('#selected', { hasText: 'C' }).waitFor();
      await opened.page.getByRole('button', { name: 'Заполнены 0' }).click();
      await opened.page.mouse.move(0, 0);
    },
  },
  {
    name: 'empty-category',
    prepare: () => select(main.id, { category_id: unused.id }),
    async action(side, opened) {
      await open(side, opened, main.id);
      await loaded(opened.page);
    },
  },
  {
    name: 'uncategorized',
    prepare: () => select(main.id, { uncategorized: true, product_id: c.id }),
    async action(side, opened) {
      await open(side, opened, main.id);
      await opened.page.locator('#selected', { hasText: 'C' }).waitFor();
    },
  },
  {
    name: 'catalog-error',
    prepare: () => select(main.id, {}),
    async action(side, opened) {
      await open(side, opened, main.id, (page) =>
        page.route('**/api/projects/*/catalog', (route) =>
          route.fulfill({
            status: 500,
            contentType: 'application/json',
            body: JSON.stringify({
              error: { code: 'internal', message: 'Каталог недоступен' },
            }),
          }),
        ),
      );
      await opened.page
        .getByText('Каталог недоступен')
        .waitFor({ timeout: 60000 });
    },
  },
  ...[
    ['not-found-anonymous', '/projects', false],
    ['not-found-authenticated', '/missing/page?x=1', true],
  ].map(([name, path, signedIn]) => ({
    name,
    app: true,
    prepare: () => undefined,
    async action(side, { page, context }) {
      if (signedIn) await context.addCookies(cookies);
      await page.goto(new URL(path, apps[side]).href);
      await page
        .getByText('Страница не найдена.', { exact: true })
        .waitFor({ timeout: 60000 });
      assert.equal(new URL(page.url()).pathname, path.split('?')[0]);
    },
  })),
].filter((scenario) => !only || scenario.name === only);

const browser = await chromium.launch();
const results = [];
try {
  for (const theme of ['light', 'dark'])
    for (const viewport of [
      { width: 1440, height: 900 },
      { width: 390, height: 844 },
    ]) {
      const combination = `${theme}-${viewport.width}`;
      if (onlyCombination && onlyCombination !== combination) continue;
      for (const scenario of scenarios) {
        const name = `${combination}-${scenario.name}`;
        await scenario.prepare();
        const side = (key) => ({
          origin: (scenario.app ? apps : origins)[key].origin,
          action: (opened) => scenario.action(key, opened).then((x) => x ?? {}),
        });
        const pair = await capturePair(browser, {
          theme,
          viewport,
          reference: side('react'),
          candidate: side('rust'),
          screenshotOptions: { fullPage: true },
        });
        const { diff, ...comparison } = pair.comparison;
        await writeFile(
          join(output, `${name}-react.png`),
          pair.reference.bytes,
        );
        await writeFile(join(output, `${name}-rust.png`), pair.candidate.bytes);
        if (diff) await writeFile(join(output, `${name}-diff.png`), diff);
        // The fixtures are served under different base paths; compare the
        // route relative to each fixture root (the query identifies the state).
        const relative = (key, path) => {
          const base = (scenario.app ? apps : origins)[key].pathname;
          assert(path.startsWith(base), path);
          return path.slice(base.length);
        };
        const stateDifferences = pair.stateDifferences.filter(
          (field) =>
            field !== 'path' ||
            relative('react', pair.reference.state.path) !==
              relative('rust', pair.candidate.state.path),
        );
        pair.stateDifferences = stateDifferences;
        const exact =
          comparison.differingPixels === 0 && stateDifferences.length === 0;
        results.push({
          name,
          exact,
          react: {
            sha256: digest(pair.reference.bytes),
            dimensions: pair.reference.dimensions,
            state: pair.reference.state,
          },
          rust: {
            sha256: digest(pair.candidate.bytes),
            dimensions: pair.candidate.dimensions,
            state: pair.candidate.state,
            wasmAssets: pair.candidate.wasmAssets,
          },
          stateDifferences: pair.stateDifferences,
          comparison,
        });
        assert(pair.candidate.wasmAssets.length > 0, `${name}: no WASM`);
        console.log(
          `${exact ? 'EXACT' : 'DIFF '} ${name}` +
            (exact
              ? ''
              : ` pixels=${comparison.differingPixels} max=${comparison.maxChannelDelta} state=${JSON.stringify(pair.stateDifferences)}`),
        );
      }
    }

  // ---- Behavior: identical server writes and visible state on both. ----
  const behavior = {};
  if (!only && !onlyCombination)
    for (const key of ['react', 'rust']) {
      await select(main.id, {});
      const context = await browser.newContext({
        viewport: { width: 1440, height: 900 },
        locale: 'ru-RU',
        timezoneId: 'Europe/Moscow',
      });
      const page = await context.newPage();
      const errors = [];
      const writes = [];
      page.on('pageerror', (error) => errors.push(error.message));
      page.on('request', (req) => {
        if (req.method() === 'PUT' && req.url().endsWith('/product-selection'))
          writes.push(req.postDataJSON());
      });
      await open(key, { page, context }, main.id);
      await loaded(page);
      const category = page.getByLabel(CATEGORY_LABEL, { exact: true });
      const productSelect = page.getByLabel(PRODUCT_LABEL, { exact: true });
      const pressed = () =>
        page
          .locator('[role=group] button[aria-pressed=true]')
          .allTextContents();
      const settle = () => page.waitForLoadState('networkidle');
      assert(await productSelect.isDisabled());
      await category.selectOption(ceramics.id);
      await page.locator('#selected', { hasText: 'A' }).waitFor();
      await settle();
      await productSelect.selectOption(b.id);
      await page.locator('#selected', { hasText: 'B' }).waitFor();
      await settle();
      await page.getByRole('button', { name: 'Не заполнены 2' }).click();
      const optionsNotFilled = await productSelect
        .locator('option')
        .allTextContents();
      await productSelect.selectOption(long.id);
      await settle();
      await category.selectOption('');
      await page.locator('#selected', { hasText: 'C' }).waitFor();
      const pressedAfterCategory = await pressed();
      await settle();
      await page.reload();
      await page.locator('#selected', { hasText: 'C' }).waitFor();
      const reloaded = {
        category: await category.inputValue(),
        product: await productSelect.inputValue(),
      };
      await category.selectOption('__none');
      await page.waitForFunction(
        () => document.querySelector('#selected')?.textContent === '',
      );
      await settle();
      const disabledAfterNone = await productSelect.isDisabled();
      behavior[key] = {
        writes,
        optionsNotFilled,
        pressedAfterCategory,
        reloaded,
        disabledAfterNone,
        errors,
      };
      await context.close();
    }
  if (behavior.react) {
    const sel = (category_id, product_id, uncategorized = false) => ({
      category_id,
      product_id,
      uncategorized,
    });
    assert.deepEqual(behavior.react.writes, [
      sel(ceramics.id, a.id),
      sel(ceramics.id, b.id),
      sel(ceramics.id, long.id),
      sel(null, c.id, true),
      sel(null, null),
    ]);
    assert.deepEqual(behavior.rust, behavior.react);
    assert.deepEqual(behavior.react.errors, []);
    assert.deepEqual(behavior.react.pressedAfterCategory, ['Все 1']);
    assert.deepEqual(behavior.react.reloaded, { category: '', product: c.id });
    assert.equal(behavior.react.disabledAfterNone, true);
    console.log('BEHAVIOR identical', JSON.stringify(behavior.react));
  }
  const failed = results.filter((result) => !result.exact);
  await writeFile(
    join(output, 'manifest.json'),
    `${JSON.stringify(
      {
        generatedAt: new Date().toISOString(),
        browser: browser.version(),
        origins: Object.fromEntries(
          Object.entries(origins).map(([k, v]) => [k, v.href]),
        ),
        exact: results.length - failed.length,
        total: results.length,
        results,
        behavior,
      },
      null,
      2,
    )}\n`,
  );
  console.log(`${results.length - failed.length}/${results.length} exact`);
  if (failed.length) process.exitCode = 1;
} finally {
  await browser.close();
  await client.dispose();
}
