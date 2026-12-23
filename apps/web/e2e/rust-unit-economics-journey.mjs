// G01C.2 / F03.2c: after a real Unit Economics save, the shared cache must
// refresh exactly the block-owned dependents React refreshes (the project list
// and the business limits) without refetching the saved calculator, and the
// block header must show the refreshed status. Runs the same steps on both
// frontends against one isolated local API and compares the observations.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { localVisualOrigin } from './visual-browser.mjs';

const origins = {
  react: localVisualOrigin(
    process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5402',
  ).origin,
  rust: localVisualOrigin(
    process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5403',
  ).origin,
};
const browser = await chromium.launch();
const observed = {};
try {
  for (const [side, origin] of Object.entries(origins)) {
    const context = await browser.newContext({ locale: 'ru-RU' });
    const api = async (path, method = 'GET', data) => {
      const response = await context.request.fetch(origin + '/api' + path, {
        method,
        data,
        headers: method === 'PUT' ? { 'If-Match': '0' } : {},
      });
      assert(response.ok(), await response.text());
      return response.json();
    };
    await api('/auth/register', 'POST', {
      email: `g01c-journey-${randomUUID()}@example.com`,
      name: 'Проверка кэша',
      password: randomUUID(),
    });
    const project = await api('/projects', 'POST', { name: 'Кэш' });
    const root = `/projects/${project.id}`;
    const category = await api(root + '/categories', 'POST', { name: 'Сумки' });
    const product = await api(root + '/products', 'POST', {
      name: 'Сумка',
      primary_category_id: category.id,
      continuum: 'pure_product',
    });
    await api(root + '/product-selection', 'PUT', {
      category_id: category.id,
      product_id: product.id,
      uncategorized: false,
    });
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', (error) => errors.push(error.message));
    const reads = [];
    let saved = false;
    page.on('request', (request) => {
      const url = new URL(request.url());
      if (
        request.method() === 'PUT' &&
        url.pathname.endsWith('/unit-economics')
      )
        saved = true;
      if (!saved || request.method() !== 'GET') return;
      if (url.pathname.startsWith('/api' + root))
        reads.push(url.pathname + url.search);
    });
    await page.goto(origin + root + '/gates/analytics');
    const block = page.locator('#unit-economics-block');
    const pill = block.locator('summary').first().locator('span.rounded-full');
    const markup = block.getByRole('spinbutton', { name: /Целевая наценка/ });
    await markup.waitFor();
    await page.waitForLoadState('networkidle');
    const before = await pill.innerText();
    const calculator = `${root}/products/${product.id}/unit-economics`;
    const save = page.waitForResponse(
      (r) =>
        r.request().method() === 'PUT' &&
        r.url().endsWith(calculator) &&
        r.status() === 200,
    );
    await markup.fill('100');
    await save;
    await page.waitForLoadState('networkidle');
    await block.getByText('Изменения сохраняются на сервере').waitFor();
    await page.waitForTimeout(1000);
    if (process.env.GURU_G01C_JOURNEY_SHOTS)
      await block.screenshot({
        path: `${process.env.GURU_G01C_JOURNEY_SHOTS}/${side}.png`,
      });
    const after = await pill.innerText();
    const status = await block
      .getByText('Изменения сохраняются на сервере')
      .count();
    const owned = (path) =>
      path === `/api${root}/unit-economics` ||
      path.startsWith(`/api${root}/business`) ||
      path === `/api${calculator}`;
    observed[side] = {
      before,
      after,
      savedStatus: status,
      reads: reads.filter(owned).sort(),
      errors,
    };
    await context.close();
  }
} finally {
  await browser.close();
}
console.log(JSON.stringify(observed, null, 2));
const relative = (o) => ({
  ...o,
  reads: o.reads.map((path) =>
    path
      .replace(/\/projects\/[^/]+/, '/projects/P')
      .replace(/product_id=[^&]+/, 'product_id=X')
      .replace(/products\/[^/]+/, 'products/X'),
  ),
});
assert.deepEqual(relative(observed.rust), relative(observed.react));
assert.equal(observed.rust.errors.length, 0);
assert.notEqual(observed.rust.before, observed.rust.after);
assert(!observed.rust.reads.some((path) => path.includes('/products/')));
console.log('Rust save refreshed the same block-owned queries as React.');
